//! Dispatch tipado de ops de cápsula (v1 + v2).

use serde::Deserialize;
use serde_json::{json, Value};
use sddia_core::ports::cycle_artifact_store::{
    ArtifactIdentity, ArtifactProducer, DualArtifactStore, DualPatchStateRequest, DualReadRequest,
    DualSealRequest, DualValidateRequest, DualWriteRequest, ReadMode,
};
use sddia_core::primitives::Rfc3339Timestamp;
use sw_cycle_persist::domain_computer::SeDomainComputer;
use sw_cycle_persist::epoch::detect_epoch;
use sw_cycle_persist::fs_dual_store::{
    expediente_locators, guard_v2_op, reseal_forbidden_in_v2, FsDualArtifactStore,
};
use sw_cycle_persist::ops::{
    check_open_acs, close_objectives_criteria_from_validacion, read_validacion,
    reseal_validacion, resolve_persist_ref, verify_diff_seal,
};
use sw_cycle_persist::slots::locator_for;
use sw_cycle_persist::{ArtifactFsPort, GitRevResolverPort, GitSha40, PersistRef};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactSlot {
    Objectives,
    Plan,
    Execution,
    Validacion,
}

impl ArtifactSlot {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Objectives => "objectives",
            Self::Plan => "plan",
            Self::Execution => "execution",
            Self::Validacion => "validacion",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadModeDto {
    StateOnly,
    NarrativeOnly,
    Full,
}

impl From<ReadModeDto> for ReadMode {
    fn from(m: ReadModeDto) -> Self {
        match m {
            ReadModeDto::StateOnly => ReadMode::StateOnly,
            ReadModeDto::NarrativeOnly => ReadMode::NarrativeOnly,
            ReadModeDto::Full => ReadMode::Full,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProducerDto {
    pub agent: String,
    pub execution_id: String,
}

impl From<ProducerDto> for ArtifactProducer {
    fn from(p: ProducerDto) -> Self {
        Self {
            agent: p.agent,
            execution_id: p.execution_id,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
#[allow(dead_code)]
pub enum CapsuleOp {
    ResolvePersistRef {
        kind: Option<String>,
        slug: Option<String>,
        path: Option<String>,
    },
    ReadValidacion {
        persist_ref: String,
        use_fake_fs: Option<bool>,
        seed_validacion: Option<String>,
    },
    CheckOpenAcs {
        persist_ref: String,
        use_fake_fs: Option<bool>,
    },
    VerifyDiffSeal {
        persist_ref: String,
        base_sha: String,
        head_sha: String,
        diff_digest: Option<String>,
        tree_sha: Option<String>,
        use_fake_fs: Option<bool>,
        seed_validacion: Option<String>,
    },
    ResealValidacion {
        persist_ref: String,
        base_sha: String,
        head_sha: String,
        diff_digest: Option<String>,
        tree_sha: Option<String>,
        use_fake_fs: Option<bool>,
    },
    Read {
        persist_ref: String,
        artifact: ArtifactSlot,
        mode: ReadModeDto,
        use_fake_fs: Option<bool>,
    },
    Write {
        persist_ref: String,
        artifact: ArtifactSlot,
        payload: Value,
        narrative_md: String,
        producer: ProducerDto,
        use_fake_fs: Option<bool>,
    },
    PatchState {
        persist_ref: String,
        artifact: ArtifactSlot,
        payload: Value,
        producer: ProducerDto,
        use_fake_fs: Option<bool>,
    },
    Seal {
        persist_ref: String,
        artifact: ArtifactSlot,
        sealer: String,
        sealed_at: String,
        use_fake_fs: Option<bool>,
    },
    Validate {
        persist_ref: String,
        artifact: ArtifactSlot,
        use_fake_fs: Option<bool>,
    },
}

fn persist_from(path: &str) -> Result<PersistRef, String> {
    resolve_persist_ref(Some(path), None).map_err(|e| e.to_string())
}

pub fn dispatch(
    op: CapsuleOp,
    fs_real: &dyn ArtifactFsPort,
    fs_fake: &dyn ArtifactFsPort,
    git_fake: &dyn GitRevResolverPort,
    git_real: &dyn GitRevResolverPort,
) -> Result<Value, String> {
    match op {
        CapsuleOp::ResolvePersistRef { kind, slug, path } => {
            let resolved = if let Some(p) = path.as_deref() {
                resolve_persist_ref(Some(p), None).map_err(|e| e.to_string())?
            } else {
                resolve_persist_ref(kind.as_deref(), slug.as_deref()).map_err(|e| e.to_string())?
            };
            Ok(json!({
                "persist_ref": resolved.as_relative_path(),
                "canonical": resolved.canonical_relative_path(),
                "legacy_alias": resolved.is_legacy_alias(),
            }))
        }
        CapsuleOp::ReadValidacion {
            persist_ref,
            use_fake_fs,
            ..
        } => {
            let persist = persist_from(&persist_ref)?;
            let fs = if use_fake_fs.unwrap_or(false) {
                fs_fake
            } else {
                fs_real
            };
            let manifest = read_validacion(fs, &persist)?;
            Ok(serde_json::to_value(manifest).map_err(|e| e.to_string())?)
        }
        CapsuleOp::CheckOpenAcs {
            persist_ref,
            use_fake_fs,
        } => {
            let persist = persist_from(&persist_ref)?;
            let fs = if use_fake_fs.unwrap_or(false) {
                fs_fake
            } else {
                fs_real
            };
            let open = check_open_acs(fs, &persist)?;
            Ok(json!({ "open_acs": open }))
        }
        CapsuleOp::VerifyDiffSeal {
            persist_ref,
            base_sha,
            head_sha,
            use_fake_fs,
            ..
        } => {
            let persist = persist_from(&persist_ref)?;
            let base = GitSha40::parse(&base_sha).map_err(|e| e.to_string())?;
            let head = GitSha40::parse(&head_sha).map_err(|e| e.to_string())?;
            let git = if use_fake_fs.unwrap_or(false) {
                git_fake
            } else {
                git_real
            };
            let fs = if use_fake_fs.unwrap_or(false) {
                fs_fake
            } else {
                fs_real
            };
            let verdict = verify_diff_seal(fs, git, &persist, &base, &head)?;
            Ok(json!({ "verdict": format!("{verdict:?}") }))
        }
        CapsuleOp::ResealValidacion {
            persist_ref,
            base_sha,
            head_sha,
            use_fake_fs,
            ..
        } => {
            let persist = persist_from(&persist_ref)?;
            let fs = if use_fake_fs.unwrap_or(false) {
                fs_fake
            } else {
                fs_real
            };
            reseal_forbidden_in_v2(fs, &persist).map_err(|e| e.to_string())?;
            let base = GitSha40::parse(&base_sha).map_err(|e| e.to_string())?;
            let head = GitSha40::parse(&head_sha).map_err(|e| e.to_string())?;
            let git = if use_fake_fs.unwrap_or(false) {
                git_fake
            } else {
                git_real
            };
            let m = reseal_validacion(fs, git, &persist, &base, &head)?;
            Ok(serde_json::to_value(m).map_err(|e| e.to_string())?)
        }
        CapsuleOp::Read {
            persist_ref,
            artifact,
            mode,
            use_fake_fs,
        } => {
            let persist = persist_from(&persist_ref)?;
            let fs = if use_fake_fs.unwrap_or(false) {
                fs_fake
            } else {
                fs_real
            };
            detect_epoch(fs, &persist).map_err(|e| e.to_string())?;
            guard_v2_op(fs, &persist).map_err(|e| e.to_string())?;
            let slot = artifact.as_str();
            let dir = persist
                .as_rel_repo_path()
                .map_err(|e| e.to_string())?
                .as_str()
                .to_string();
            let loc = locator_for(&dir, slot).map_err(|e| e.to_string())?;
            let store = FsDualArtifactStore::new(fs);
            let computer = SeDomainComputer::for_kind(slot).map_err(|e| e.to_string())?;
            let res = store
                .read(
                    DualReadRequest {
                        locator: loc,
                        mode: mode.into(),
                    },
                    &computer,
                )
                .map_err(|e| e.to_string())?;
            Ok(json!({
                "envelope": res.envelope,
                "narrative_md": res.narrative_md,
            }))
        }
        CapsuleOp::Write {
            persist_ref,
            artifact,
            payload,
            narrative_md,
            producer,
            use_fake_fs,
        } => {
            let persist = persist_from(&persist_ref)?;
            let fs = if use_fake_fs.unwrap_or(false) {
                fs_fake
            } else {
                fs_real
            };
            guard_v2_op(fs, &persist).map_err(|e| e.to_string())?;
            let slot = artifact.as_str();
            let dir = persist
                .as_rel_repo_path()
                .map_err(|e| e.to_string())?
                .as_str()
                .to_string();
            let loc = locator_for(&dir, slot).map_err(|e| e.to_string())?;
            let identity = ArtifactIdentity {
                artifact_id: format!("{dir}/{slot}"),
                kind: loc.kind.clone(),
            };
            let agent = producer.agent.clone();
            let execution_id = producer.execution_id.clone();
            let is_validacion = matches!(artifact, ArtifactSlot::Validacion);
            let store = FsDualArtifactStore::new(fs);
            let computer = SeDomainComputer::for_kind(slot).map_err(|e| e.to_string())?;
            let out = store
                .write(
                    DualWriteRequest {
                        locator: loc,
                        payload,
                        narrative_md,
                        identity,
                        producer: producer.into(),
                    },
                    &computer,
                )
                .map_err(|e| e.to_string())?;
            if is_validacion {
                close_objectives_criteria_from_validacion(fs, &persist, &agent, &execution_id)
                    .map_err(|e| e.to_string())?;
            }
            Ok(json!({ "envelope": out.envelope }))
        }
        CapsuleOp::PatchState {
            persist_ref,
            artifact,
            payload,
            producer,
            use_fake_fs,
        } => {
            let persist = persist_from(&persist_ref)?;
            let fs = if use_fake_fs.unwrap_or(false) {
                fs_fake
            } else {
                fs_real
            };
            guard_v2_op(fs, &persist).map_err(|e| e.to_string())?;
            let slot = artifact.as_str();
            let dir = persist
                .as_rel_repo_path()
                .map_err(|e| e.to_string())?
                .as_str()
                .to_string();
            let loc = locator_for(&dir, slot).map_err(|e| e.to_string())?;
            let agent = producer.agent.clone();
            let execution_id = producer.execution_id.clone();
            let is_validacion = matches!(artifact, ArtifactSlot::Validacion);
            let store = FsDualArtifactStore::new(fs);
            let computer = SeDomainComputer::for_kind(slot).map_err(|e| e.to_string())?;
            let out = store
                .patch_state(
                    DualPatchStateRequest {
                        locator: loc,
                        payload,
                        producer: producer.into(),
                    },
                    &computer,
                )
                .map_err(|e| e.to_string())?;
            if is_validacion {
                close_objectives_criteria_from_validacion(fs, &persist, &agent, &execution_id)
                    .map_err(|e| e.to_string())?;
            }
            Ok(json!({ "envelope": out.envelope }))
        }
        CapsuleOp::Seal {
            persist_ref,
            artifact,
            sealer,
            sealed_at,
            use_fake_fs,
        } => {
            let persist = persist_from(&persist_ref)?;
            let fs = if use_fake_fs.unwrap_or(false) {
                fs_fake
            } else {
                fs_real
            };
            guard_v2_op(fs, &persist).map_err(|e| e.to_string())?;
            let slot = artifact.as_str();
            let dir = persist
                .as_rel_repo_path()
                .map_err(|e| e.to_string())?
                .as_str()
                .to_string();
            let loc = locator_for(&dir, slot).map_err(|e| e.to_string())?;
            let ts = Rfc3339Timestamp::parse(&sealed_at).map_err(|e| e.to_string())?;
            let store = FsDualArtifactStore::new(fs);
            let out = store
                .seal(DualSealRequest {
                    locator: loc,
                    sealer,
                    sealed_at: ts,
                })
                .map_err(|e| e.to_string())?;
            Ok(json!({ "envelope": out.envelope }))
        }
        CapsuleOp::Validate {
            persist_ref,
            artifact,
            use_fake_fs,
        } => {
            let persist = persist_from(&persist_ref)?;
            let fs = if use_fake_fs.unwrap_or(false) {
                fs_fake
            } else {
                fs_real
            };
            detect_epoch(fs, &persist).map_err(|e| e.to_string())?;
            guard_v2_op(fs, &persist).map_err(|e| e.to_string())?;
            let slot = artifact.as_str();
            let dir = persist
                .as_rel_repo_path()
                .map_err(|e| e.to_string())?
                .as_str()
                .to_string();
            let loc = locator_for(&dir, slot).map_err(|e| e.to_string())?;
            let paired = expediente_locators(fs, &persist).map_err(|e| e.to_string())?;
            let store = FsDualArtifactStore::new(fs);
            let computer = SeDomainComputer::for_kind(slot).map_err(|e| e.to_string())?;
            let out = store
                .validate(
                    DualValidateRequest {
                        locator: loc,
                        expediente_paired_locators: paired,
                    },
                    &computer,
                )
                .map_err(|e| e.to_string())?;
            Ok(json!({ "ok": out.ok }))
        }
    }
}
