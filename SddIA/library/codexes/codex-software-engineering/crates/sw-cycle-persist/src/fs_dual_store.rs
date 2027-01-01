//! FsDualArtifactStore — `DualArtifactStore` sobre `ArtifactFsPort`.

use crate::epoch::census_is_mixed;
use crate::persist_ref::PersistRef;
use crate::ports::ArtifactFsPort;
use crate::slots::PAIRED_SLOTS;
use sddia_core::ports::cycle_artifact_store::{
    ArtifactEnvelope, CycleArtifactStoreError, DerivableComputer, DualArtifactStore, DualLocator,
    DualPatchStateRequest, DualReadRequest, DualReadResult, DualSealRequest, DualValidateRequest,
    DualValidateResult, DualWriteRequest, DualWriteResult, IntegrityBlock, ReadMode, SealBlock,
};
use sddia_core::primitives::Sha256Digest;
use serde_json::Value;

const SCHEMA_V2: &str = "2.0.0";

pub struct FsDualArtifactStore<'a> {
    fs: &'a dyn ArtifactFsPort,
}

impl<'a> FsDualArtifactStore<'a> {
    pub fn new(fs: &'a dyn ArtifactFsPort) -> Self {
        Self { fs }
    }
}

fn paths(loc: &DualLocator) -> (String, String) {
    let dir = loc.directory.as_str();
    let json = format!("{dir}/{}.json", loc.base_name);
    let md = format!("{dir}/{}.md", loc.base_name);
    (json, md)
}

fn state_object_for_hash(env: &ArtifactEnvelope<Value, Value>) -> Result<Value, CycleArtifactStoreError> {
    Ok(serde_json::json!({
        "schema_version": env.schema_version,
        "identity": serde_json::to_value(&env.identity).map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?,
        "producer": serde_json::to_value(&env.producer).map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?,
        "derived": env.derived,
        "payload": env.payload,
    }))
}

fn compute_integrity(
    env: &ArtifactEnvelope<Value, Value>,
    narrative_md: &str,
) -> Result<(Sha256Digest, Sha256Digest), CycleArtifactStoreError> {
    let state_obj = state_object_for_hash(env)?;
    let state_sha256 = Sha256Digest::of_jcs(&state_obj)?;
    let narrative_sha256 = Sha256Digest::of_bytes(narrative_md.as_bytes());
    Ok((state_sha256, narrative_sha256))
}

fn verify_state_hash(env: &ArtifactEnvelope<Value, Value>) -> Result<(), CycleArtifactStoreError> {
    let state_obj = state_object_for_hash(env)?;
    let expected = Sha256Digest::of_jcs(&state_obj)?;
    if expected.as_str() != env.integrity.state_sha256.as_str() {
        return Err(CycleArtifactStoreError::StateIntegrityMismatch(
            "state_sha256".into(),
        ));
    }
    Ok(())
}

fn verify_narrative_hash(narrative: &str, expected: &Sha256Digest) -> Result<(), CycleArtifactStoreError> {
    let actual = Sha256Digest::of_bytes(narrative.as_bytes());
    if actual.as_str() != expected.as_str() {
        return Err(CycleArtifactStoreError::NarrativeIntegrityMismatch(
            "narrative_sha256".into(),
        ));
    }
    Ok(())
}

fn read_verified_narrative(
    fs: &dyn ArtifactFsPort,
    loc: &DualLocator,
    md_path: &str,
    env: &ArtifactEnvelope<Value, Value>,
) -> Result<String, CycleArtifactStoreError> {
    let md_exists = fs.exists(md_path);
    if loc.kind.paired {
        if !md_exists {
            return Err(CycleArtifactStoreError::PairIncomplete(
                loc.base_name.clone(),
            ));
        }
        let narrative = fs
            .read_text(md_path)
            .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?;
        verify_narrative_hash(&narrative, &env.integrity.narrative_sha256)?;
        return Ok(narrative);
    }
    if md_exists {
        let narrative = fs
            .read_text(md_path)
            .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?;
        verify_narrative_hash(&narrative, &env.integrity.narrative_sha256)?;
        Ok(narrative)
    } else {
        Ok(String::new())
    }
}

fn write_envelope_only(
    fs: &dyn ArtifactFsPort,
    json_path: &str,
    env: &ArtifactEnvelope<Value, Value>,
) -> Result<(), CycleArtifactStoreError> {
    let mut body = serde_json::to_string_pretty(env)
        .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
    body.push('\n');
    fs.write_text(json_path, &body)
        .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
    Ok(())
}

fn read_envelope(
    fs: &dyn ArtifactFsPort,
    json_path: &str,
) -> Result<ArtifactEnvelope<Value, Value>, CycleArtifactStoreError> {
    let raw = fs
        .read_text(json_path)
        .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?;
    serde_json::from_str(&raw).map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))
}

fn write_envelope_and_md(
    fs: &dyn ArtifactFsPort,
    json_path: &str,
    md_path: &str,
    env: &ArtifactEnvelope<Value, Value>,
    narrative_md: &str,
) -> Result<(), CycleArtifactStoreError> {
    let mut body = serde_json::to_string_pretty(env)
        .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
    body.push('\n');
    // D-WRITE: narrativa primero, estado JSON después.
    fs.write_text(md_path, narrative_md)
        .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
    fs.write_text(json_path, &body)
        .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
    Ok(())
}

fn directory_write_gate(
    fs: &dyn ArtifactFsPort,
    directory: &str,
) -> Result<(), CycleArtifactStoreError> {
    if census_is_mixed(fs, directory)? {
        return Err(CycleArtifactStoreError::MixedSchemaVersion(
            directory.to_string(),
        ));
    }
    let mut any_json = false;
    let mut orphan_md = false;
    for slot in PAIRED_SLOTS {
        let json = format!("{directory}/{slot}.json");
        let md = format!("{directory}/{slot}.md");
        if fs.exists(&json) {
            any_json = true;
        }
        if fs.exists(&md) && !fs.exists(&json) {
            orphan_md = true;
        }
    }
    if any_json && orphan_md {
        return Err(CycleArtifactStoreError::MixedSchemaVersion(
            directory.to_string(),
        ));
    }
    if !any_json && orphan_md {
        return Err(CycleArtifactStoreError::InvalidRequest(
            "directorio legacy v1: write dual prohibido".into(),
        ));
    }
    Ok(())
}

fn paired_locators_in_dir(
    fs: &dyn ArtifactFsPort,
    directory: &str,
) -> Result<Vec<DualLocator>, CycleArtifactStoreError> {
    use sddia_core::primitives::RelRepoPath;
    let mut out = Vec::new();
    let dir = RelRepoPath::parse(directory)?;
    for slot in PAIRED_SLOTS {
        let json = format!("{directory}/{slot}.json");
        if fs.exists(&json) {
            out.push(DualLocator {
                directory: dir.clone(),
                kind: crate::slots::artifact_kind_for_slot(slot)?,
                base_name: slot.to_string(),
            });
        }
    }
    Ok(out)
}

impl DualArtifactStore for FsDualArtifactStore<'_> {
    fn read(
        &self,
        req: DualReadRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualReadResult, CycleArtifactStoreError> {
        let (json_path, md_path) = paths(&req.locator);
        match req.mode {
            ReadMode::StateOnly => {
                let env = read_envelope(self.fs, &json_path)?;
                verify_state_hash(&env)?;
                let derived = computer.compute_derived(&env.payload)?;
                if derived != env.derived {
                    return Err(CycleArtifactStoreError::DerivedMismatch("read".into()));
                }
                Ok(DualReadResult {
                    envelope: Some(env),
                    narrative_md: None,
                })
            }
            ReadMode::NarrativeOnly => {
                if req.locator.kind.paired {
                    let env = read_envelope(self.fs, &json_path)?;
                    let narrative = self
                        .fs
                        .read_text(&md_path)
                        .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?;
                    verify_narrative_hash(&narrative, &env.integrity.narrative_sha256)?;
                    Ok(DualReadResult {
                        envelope: None,
                        narrative_md: Some(narrative),
                    })
                } else {
                    let narrative = self
                        .fs
                        .read_text(&md_path)
                        .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?;
                    Ok(DualReadResult {
                        envelope: None,
                        narrative_md: Some(narrative),
                    })
                }
            }
            ReadMode::Full => {
                let env = read_envelope(self.fs, &json_path)?;
                let narrative = if self.fs.exists(&md_path) {
                    Some(
                        self.fs
                            .read_text(&md_path)
                            .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?,
                    )
                } else {
                    None
                };
                if req.locator.kind.paired && narrative.is_none() {
                    return Err(CycleArtifactStoreError::PairIncomplete(
                        req.locator.base_name.clone(),
                    ));
                }
                verify_state_hash(&env)?;
                if let Some(ref narr) = narrative {
                    verify_narrative_hash(narr, &env.integrity.narrative_sha256)?;
                }
                let derived = computer.compute_derived(&env.payload)?;
                if derived != env.derived {
                    return Err(CycleArtifactStoreError::DerivedMismatch("full".into()));
                }
                Ok(DualReadResult {
                    envelope: Some(env),
                    narrative_md: narrative,
                })
            }
        }
    }

    fn write(
        &self,
        req: DualWriteRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError> {
        directory_write_gate(self.fs, req.locator.directory.as_str())?;
        let derived = computer.compute_derived(&req.payload)?;
        let mut envelope = ArtifactEnvelope {
            schema_version: SCHEMA_V2.to_string(),
            identity: req.identity,
            producer: req.producer,
            payload: req.payload,
            derived,
            integrity: IntegrityBlock {
                state_sha256: Sha256Digest::parse("sha256:0000000000000000000000000000000000000000000000000000000000000000")?,
                narrative_sha256: Sha256Digest::parse("sha256:0000000000000000000000000000000000000000000000000000000000000000")?,
            },
            sealed: None,
        };
        let (state_h, narr_h) = compute_integrity(&envelope, &req.narrative_md)?;
        envelope.integrity.state_sha256 = state_h;
        envelope.integrity.narrative_sha256 = narr_h;
        let (json_path, md_path) = paths(&req.locator);
        write_envelope_and_md(self.fs, &json_path, &md_path, &envelope, &req.narrative_md)?;
        Ok(DualWriteResult { envelope })
    }

    fn patch_state(
        &self,
        req: DualPatchStateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError> {
        let (json_path, md_path) = paths(&req.locator);
        let mut env = read_envelope(self.fs, &json_path)?;
        verify_state_hash(&env)?;
        let narrative = read_verified_narrative(self.fs, &req.locator, &md_path, &env)?;
        let preserved_narr_hash = env.integrity.narrative_sha256.clone();
        let derived = computer.compute_derived(&req.payload)?;
        env.payload = req.payload;
        env.derived = derived;
        env.producer = req.producer;
        let (state_h, _) = compute_integrity(&env, &narrative)?;
        env.integrity.state_sha256 = state_h;
        env.integrity.narrative_sha256 = preserved_narr_hash;
        write_envelope_only(self.fs, &json_path, &env)?;
        Ok(DualWriteResult { envelope: env })
    }

    fn seal(&self, req: DualSealRequest) -> Result<DualWriteResult, CycleArtifactStoreError> {
        let (json_path, md_path) = paths(&req.locator);
        let mut env = read_envelope(self.fs, &json_path)?;
        verify_state_hash(&env)?;
        let _narrative = read_verified_narrative(self.fs, &req.locator, &md_path, &env)?;
        let state_digest = env.integrity.state_sha256.clone();
        if let Some(ref existing) = env.sealed {
            if existing.payload_sha256.as_str() == state_digest.as_str() {
                return Ok(DualWriteResult { envelope: env });
            }
            return Err(CycleArtifactStoreError::InvalidRequest(
                "ya sellado con digest distinto".into(),
            ));
        }
        env.sealed = Some(SealBlock {
            payload_sha256: state_digest.clone(),
            sealed_at: req.sealed_at,
            sealer: req.sealer,
        });
        if env.sealed.as_ref().unwrap().payload_sha256.as_str() != env.integrity.state_sha256.as_str() {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "sealed.payload_sha256 debe coincidir con integrity.state_sha256".into(),
            ));
        }
        write_envelope_only(self.fs, &json_path, &env)?;
        Ok(DualWriteResult { envelope: env })
    }

    fn validate(
        &self,
        req: DualValidateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualValidateResult, CycleArtifactStoreError> {
        for loc in &req.expediente_paired_locators {
            let read = self.read(
                DualReadRequest {
                    locator: loc.clone(),
                    mode: ReadMode::Full,
                },
                computer,
            )?;
            if loc.kind.paired && read.narrative_md.is_none() {
                return Err(CycleArtifactStoreError::PairIncomplete(
                    loc.base_name.clone(),
                ));
            }
        }
        let _ = self.read(
            DualReadRequest {
                locator: req.locator,
                mode: ReadMode::Full,
            },
            computer,
        )?;
        Ok(DualValidateResult { ok: true })
    }
}

/// Retira `sealed` del envelope v2 reescribiendo solo `{slot}.json`.
/// No muta `{slot}.md` ni `integrity.narrative_sha256`.
/// No-op si `sealed` ya es `None`.
pub fn clear_sealed_block(
    fs: &dyn ArtifactFsPort,
    locator: &DualLocator,
) -> Result<(), CycleArtifactStoreError> {
    let (json_path, _) = paths(locator);
    let mut env = read_envelope(fs, &json_path)?;
    if env.sealed.is_none() {
        return Ok(());
    }
    env.sealed = None;
    write_envelope_only(fs, &json_path, &env)
}

/// Helpers públicos para ops v2 de cápsula.
pub fn expediente_locators(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<Vec<DualLocator>, CycleArtifactStoreError> {
    let dir = persist
        .as_rel_repo_path()
        .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
    paired_locators_in_dir(fs, dir.as_str())
}

pub fn guard_v2_op(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<(), CycleArtifactStoreError> {
    let dir = persist
        .as_rel_repo_path()
        .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
    if census_is_mixed(fs, dir.as_str())? {
        return Err(CycleArtifactStoreError::MixedSchemaVersion(
            dir.as_str().to_string(),
        ));
    }
    for slot in PAIRED_SLOTS {
        let json = format!("{}/{slot}.json", dir.as_str());
        let md = format!("{}/{slot}.md", dir.as_str());
        if fs.exists(&md) && !fs.exists(&json) {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "época v1: op v2 prohibida".into(),
            ));
        }
    }
    Ok(())
}

pub fn reseal_forbidden_in_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<(), CycleArtifactStoreError> {
    let dir = persist
        .as_rel_repo_path()
        .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
    if any_slot_json(fs, dir.as_str())? {
        return Err(CycleArtifactStoreError::InvalidRequest(
            "reseal_validacion prohibido en época v2".into(),
        ));
    }
    Ok(())
}

fn any_slot_json(fs: &dyn ArtifactFsPort, directory: &str) -> Result<bool, CycleArtifactStoreError> {
    Ok(PAIRED_SLOTS
        .iter()
        .any(|slot| fs.exists(&format!("{directory}/{slot}.json"))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto_v2::objectives::{CriterionStatusV2, CriterionV2, ObjectivesPayloadV2};
    use crate::persist_ref::{PersistKind, PersistRef};
    use crate::testing::FakeArtifactFs;
    use crate::domain_computer::SeDomainComputer;
    use sddia_core::ports::cycle_artifact_store::{
        ArtifactIdentity, ArtifactProducer, DualPatchStateRequest, DualSealRequest,
    };
    use sddia_core::primitives::{ArtifactKind, RelRepoPath, Rfc3339Timestamp};

    fn sample_objectives_payload() -> Value {
        let p = ObjectivesPayloadV2 {
            feature_name: "f".into(),
            process: "feature".into(),
            criteria: vec![CriterionV2 {
                id: "c1".into(),
                name: "n".into(),
                status: CriterionStatusV2::Open,
            }],
        };
        serde_json::to_value(p).unwrap()
    }

    fn objectives_locator(dir: &str) -> DualLocator {
        DualLocator {
            directory: RelRepoPath::parse(dir).unwrap(),
            kind: ArtifactKind::parse("objectives", true).unwrap(),
            base_name: "objectives".into(),
        }
    }

    fn write_sample(fs: &FakeArtifactFs, dir: &str) -> DualLocator {
        let store = FsDualArtifactStore::new(fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let loc = objectives_locator(dir);
        store
            .write(
                DualWriteRequest {
                    locator: loc.clone(),
                    payload: sample_objectives_payload(),
                    narrative_md: "# n".into(),
                    identity: ArtifactIdentity {
                        artifact_id: format!("{dir}/objectives"),
                        kind: loc.kind.clone(),
                    },
                    producer: ArtifactProducer {
                        agent: "t".into(),
                        execution_id: "e".into(),
                    },
                },
                &computer,
            )
            .unwrap();
        loc
    }

    #[test]
    fn legacy_v1_dir_rejects_dual_write() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "legacy-v1").unwrap();
        let dir = persist.as_relative_path();
        fs.seed(&format!("{dir}/objectives.md"), "# v1");
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let err = store
            .write(
                DualWriteRequest {
                    locator: objectives_locator(dir),
                    payload: sample_objectives_payload(),
                    narrative_md: "# n".into(),
                    identity: ArtifactIdentity {
                        artifact_id: format!("{dir}/objectives"),
                        kind: ArtifactKind::parse("objectives", true).unwrap(),
                    },
                    producer: ArtifactProducer {
                        agent: "t".into(),
                        execution_id: "e".into(),
                    },
                },
                &computer,
            )
            .unwrap_err();
        assert!(matches!(err, CycleArtifactStoreError::InvalidRequest(_)));
    }

    #[test]
    fn v2_write_read_full_roundtrip() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-roundtrip";
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let loc = objectives_locator(dir);
        store
            .write(
                DualWriteRequest {
                    locator: loc.clone(),
                    payload: sample_objectives_payload(),
                    narrative_md: "# narr".into(),
                    identity: ArtifactIdentity {
                        artifact_id: format!("{dir}/objectives"),
                        kind: loc.kind.clone(),
                    },
                    producer: ArtifactProducer {
                        agent: "t".into(),
                        execution_id: "e".into(),
                    },
                },
                &computer,
            )
            .unwrap();
        let read = store
            .read(
                DualReadRequest {
                    locator: loc,
                    mode: ReadMode::Full,
                },
                &computer,
            )
            .unwrap();
        assert!(read.envelope.is_some());
        assert_eq!(read.narrative_md.as_deref(), Some("# narr"));
    }

    #[test]
    fn tamper_derived_fails_read() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-tamper";
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let loc = write_sample(&fs, dir);
        let (json_path, _) = paths(&loc);
        let mut env: ArtifactEnvelope<Value, Value> = read_envelope(&fs, &json_path).unwrap();
        env.derived = serde_json::json!({"criterion_count":99,"open_ids":[]});
        let mut body = serde_json::to_string_pretty(&env).unwrap();
        body.push('\n');
        fs.seed(&json_path, &body);
        let err = store
            .read(
                DualReadRequest {
                    locator: loc,
                    mode: ReadMode::Full,
                },
                &computer,
            )
            .unwrap_err();
        assert!(matches!(
            err,
            CycleArtifactStoreError::DerivedMismatch(_)
                | CycleArtifactStoreError::StateIntegrityMismatch(_)
        ));
    }

    #[test]
    fn tamper_state_hash_fails_read() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-state";
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let loc = write_sample(&fs, dir);
        let (json_path, _) = paths(&loc);
        let mut env: ArtifactEnvelope<Value, Value> = read_envelope(&fs, &json_path).unwrap();
        env.integrity.state_sha256 =
            Sha256Digest::parse("sha256:0000000000000000000000000000000000000000000000000000000000000000")
                .unwrap();
        let mut body = serde_json::to_string_pretty(&env).unwrap();
        body.push('\n');
        fs.seed(&json_path, &body);
        let err = store
            .read(
                DualReadRequest {
                    locator: loc,
                    mode: ReadMode::Full,
                },
                &computer,
            )
            .unwrap_err();
        assert!(matches!(err, CycleArtifactStoreError::StateIntegrityMismatch(_)));
    }

    #[test]
    fn tamper_narrative_fails_read() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-narr";
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let loc = write_sample(&fs, dir);
        let (_, md_path) = paths(&loc);
        fs.seed(&md_path, "# tampered");
        let err = store
            .read(
                DualReadRequest {
                    locator: loc,
                    mode: ReadMode::Full,
                },
                &computer,
            )
            .unwrap_err();
        assert!(matches!(err, CycleArtifactStoreError::NarrativeIntegrityMismatch(_)));
    }

    #[test]
    fn missing_narrative_is_pair_incomplete() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-pair";
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let loc = write_sample(&fs, dir);
        let fs2 = FakeArtifactFs::new();
        let (json_path, _) = paths(&loc);
        let raw = fs.read_text(&json_path).unwrap();
        fs2.seed(&json_path, raw);
        let store2 = FsDualArtifactStore::new(&fs2);
        let err = store2
            .read(
                DualReadRequest {
                    locator: loc,
                    mode: ReadMode::Full,
                },
                &computer,
            )
            .unwrap_err();
        assert!(matches!(err, CycleArtifactStoreError::PairIncomplete(_)));
    }

    #[test]
    fn patch_state_does_not_rewrite_md() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-patch-md";
        let loc = write_sample(&fs, dir);
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let (_, md_path) = paths(&loc);
        let md_before = fs.read_text(&md_path).unwrap();
        let snap_before = fs.snapshot();
        store
            .patch_state(
                DualPatchStateRequest {
                    locator: loc.clone(),
                    payload: sample_objectives_payload(),
                    producer: ArtifactProducer {
                        agent: "t2".into(),
                        execution_id: "e2".into(),
                    },
                },
                &computer,
            )
            .unwrap();
        assert_eq!(fs.read_text(&md_path).unwrap(), md_before);
        assert_eq!(fs.snapshot().get(&md_path), snap_before.get(&md_path));
    }

    #[test]
    fn patch_state_tampered_narrative_fails_without_json_change() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-patch-narr";
        let loc = write_sample(&fs, dir);
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let (json_path, md_path) = paths(&loc);
        let json_before = fs.read_text(&json_path).unwrap();
        fs.seed(&md_path, "# tampered");
        let err = store
            .patch_state(
                DualPatchStateRequest {
                    locator: loc,
                    payload: sample_objectives_payload(),
                    producer: ArtifactProducer {
                        agent: "t".into(),
                        execution_id: "e".into(),
                    },
                },
                &computer,
            )
            .unwrap_err();
        assert!(matches!(
            err,
            CycleArtifactStoreError::NarrativeIntegrityMismatch(_)
        ));
        assert_eq!(fs.read_text(&json_path).unwrap(), json_before);
    }

    #[test]
    fn patch_state_missing_md_pair_incomplete() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-patch-missing";
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let loc = write_sample(&fs, dir);
        let (json_path, md_path) = paths(&loc);
        let fs2 = FakeArtifactFs::new();
        fs2.seed(&json_path, &fs.read_text(&json_path).unwrap());
        let store2 = FsDualArtifactStore::new(&fs2);
        let err = store2
            .patch_state(
                DualPatchStateRequest {
                    locator: loc,
                    payload: sample_objectives_payload(),
                    producer: ArtifactProducer {
                        agent: "t".into(),
                        execution_id: "e".into(),
                    },
                },
                &computer,
            )
            .unwrap_err();
        assert!(matches!(err, CycleArtifactStoreError::PairIncomplete(_)));
        assert!(!fs2.exists(&md_path));
    }

    #[test]
    fn patch_state_tampered_state_hash_fails() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-patch-state";
        let loc = write_sample(&fs, dir);
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let (json_path, _) = paths(&loc);
        let mut env: ArtifactEnvelope<Value, Value> = read_envelope(&fs, &json_path).unwrap();
        env.integrity.state_sha256 =
            Sha256Digest::parse("sha256:0000000000000000000000000000000000000000000000000000000000000000")
                .unwrap();
        let mut body = serde_json::to_string_pretty(&env).unwrap();
        body.push('\n');
        fs.seed(&json_path, &body);
        let err = store
            .patch_state(
                DualPatchStateRequest {
                    locator: loc,
                    payload: sample_objectives_payload(),
                    producer: ArtifactProducer {
                        agent: "t".into(),
                        execution_id: "e".into(),
                    },
                },
                &computer,
            )
            .unwrap_err();
        assert!(matches!(err, CycleArtifactStoreError::StateIntegrityMismatch(_)));
    }

    #[test]
    fn clear_sealed_block_removes_sealed_without_touching_md() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-clear-seal";
        let loc = write_sample(&fs, dir);
        let store = FsDualArtifactStore::new(&fs);
        let ts = Rfc3339Timestamp::parse("2026-01-01T00:00:00Z").unwrap();
        store
            .seal(DualSealRequest {
                locator: loc.clone(),
                sealer: "t".into(),
                sealed_at: ts,
            })
            .unwrap();
        let (_, md_path) = paths(&loc);
        let md_before = fs.read_text(&md_path).unwrap();
        clear_sealed_block(&fs, &loc).unwrap();
        assert_eq!(fs.read_text(&md_path).unwrap(), md_before);
        let env = read_envelope(&fs, &paths(&loc).0).unwrap();
        assert!(env.sealed.is_none());
    }

    #[test]
    fn seal_validacion_converges_with_state_hash() {
        let fs = FakeArtifactFs::new();
        let dir = "docs/features/exp-seal";
        let loc = write_sample(&fs, dir);
        let store = FsDualArtifactStore::new(&fs);
        let ts = Rfc3339Timestamp::parse("2026-12-22T10:00:00Z").unwrap();
        let out = store
            .seal(DualSealRequest {
                locator: loc.clone(),
                sealer: "tekton".into(),
                sealed_at: ts,
            })
            .unwrap();
        let sealed = out.envelope.sealed.expect("sealed");
        assert_eq!(
            sealed.payload_sha256.as_str(),
            out.envelope.integrity.state_sha256.as_str()
        );
    }
}
