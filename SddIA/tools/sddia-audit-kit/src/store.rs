//! LocalAuditDualStore — DualArtifactStore confinado a `.SddIA/audits/`.

use sddia_audit_contracts::envelope_schema::AUDIT_REPORT_KIND_ID;
use sddia_core::atomic_write::write_bytes_atomic;
use sddia_core::ports::cycle_artifact_store::{
    ArtifactEnvelope, CycleArtifactStoreError, DerivableComputer, DualArtifactStore,
    DualLocator, DualPatchStateRequest, DualReadRequest, DualReadResult, DualSealRequest,
    DualValidateRequest, DualValidateResult, DualWriteRequest, DualWriteResult, IntegrityBlock,
    ReadMode,
};
use sddia_core::primitives::Sha256Digest;
use serde_json::Value;
use std::io::ErrorKind;
use std::path::PathBuf;

pub const AUDITS_ROOT: &str = ".SddIA/audits";
const ENVELOPE_SCHEMA_VERSION: &str = "2.0.0";

#[derive(Debug, Clone)]
pub struct LocalAuditDualStore {
    pub base: PathBuf,
}

#[derive(Debug, Clone)]
pub struct AuditWriteOutcome {
    pub result: DualWriteResult,
    pub idempotent: bool,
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

impl LocalAuditDualStore {
    pub fn new(base: PathBuf) -> Self {
        Self { base }
    }

    fn abs_path(&self, rel: &str) -> PathBuf {
        self.base.join(rel)
    }

    pub fn guard_locator(&self, loc: &DualLocator) -> Result<(), CycleArtifactStoreError> {
        let segs: Vec<&str> = loc.directory.as_str().split('/').collect();
        if segs.len() != 4 || segs[0] != ".SddIA" || segs[1] != "audits" {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "locator directory fuera de .SddIA/audits".into(),
            ));
        }
        let ym = segs[2];
        if ym.len() != 7 || ym.as_bytes()[4] != b'-' {
            return Err(CycleArtifactStoreError::InvalidRequest("YYYY-MM".into()));
        }
        let exec = segs[3];
        if exec.is_empty() || exec.len() > 64 {
            return Err(CycleArtifactStoreError::InvalidRequest("execution_id".into()));
        }
        if !exec
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(CycleArtifactStoreError::InvalidRequest("execution_id charset".into()));
        }
        if loc.base_name != "audit-report" {
            return Err(CycleArtifactStoreError::InvalidRequest("base_name".into()));
        }
        if loc.kind.id != AUDIT_REPORT_KIND_ID || !loc.kind.paired {
            return Err(CycleArtifactStoreError::InvalidRequest("kind".into()));
        }
        for comp in loc
            .directory
            .as_str()
            .split('/')
            .chain([loc.base_name.as_str()])
        {
            if comp.len() > 128 {
                return Err(CycleArtifactStoreError::InvalidRequest("ecryptfs component".into()));
            }
        }
        self.reject_symlinks_in_chain(loc.directory.as_str())?;
        Ok(())
    }

    fn reject_symlinks_in_chain(&self, rel_dir: &str) -> Result<(), CycleArtifactStoreError> {
        let mut full = self.base.clone();
        for seg in rel_dir.split('/').filter(|s| !s.is_empty()) {
            full.push(seg);
            match std::fs::symlink_metadata(&full) {
                Ok(meta) if meta.file_type().is_symlink() => {
                    return Err(CycleArtifactStoreError::InvalidRequest(
                        "symlink en cadena".into(),
                    ));
                }
                Ok(_) => {}
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(CycleArtifactStoreError::Storage(e.to_string())),
            }
        }
        Ok(())
    }

    fn paths(&self, loc: &DualLocator) -> (PathBuf, PathBuf) {
        let dir = loc.directory.as_str();
        (
            self.abs_path(&format!("{dir}/{}.json", loc.base_name)),
            self.abs_path(&format!("{dir}/{}.md", loc.base_name)),
        )
    }

    pub fn write_audit(
        &self,
        req: DualWriteRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<AuditWriteOutcome, CycleArtifactStoreError> {
        self.guard_locator(&req.locator)?;
        let derived = computer.compute_derived(&req.payload)?;
        let mut envelope = ArtifactEnvelope {
            schema_version: ENVELOPE_SCHEMA_VERSION.to_string(),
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
        let (json_path, md_path) = self.paths(&req.locator);
        if json_path.is_file() {
            let raw = std::fs::read_to_string(&json_path)
                .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
            let existing: ArtifactEnvelope<Value, Value> = serde_json::from_str(&raw)
                .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
            let md_existing = std::fs::read_to_string(&md_path).ok();
            if existing.integrity.state_sha256.as_str() == envelope.integrity.state_sha256.as_str()
                && md_existing.as_deref() == Some(req.narrative_md.as_str())
                && md_existing
                    .as_ref()
                    .map(|m| {
                        Sha256Digest::of_bytes(m.as_bytes()).as_str()
                            == envelope.integrity.narrative_sha256.as_str()
                    })
                    .unwrap_or(false)
            {
                return Ok(AuditWriteOutcome {
                    result: DualWriteResult { envelope: existing },
                    idempotent: true,
                });
            }
            return Err(CycleArtifactStoreError::InvalidRequest(
                "pair conflict: integridad distinta".into(),
            ));
        }
        if let Some(parent) = json_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
        }
        write_bytes_atomic(&md_path, req.narrative_md.as_bytes())
            .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
        let mut body = serde_json::to_string_pretty(&envelope)
            .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
        body.push('\n');
        if let Err(e) = write_bytes_atomic(&json_path, body.as_bytes()) {
            let rollback = std::fs::remove_file(&md_path).is_ok();
            return Err(CycleArtifactStoreError::Storage(format!(
                "json write failed: {e}; rollback: {}",
                if rollback { "ok" } else { "failed" }
            )));
        }
        Ok(AuditWriteOutcome {
            result: DualWriteResult { envelope },
            idempotent: false,
        })
    }
}

impl DualArtifactStore for LocalAuditDualStore {
    fn read(
        &self,
        req: DualReadRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualReadResult, CycleArtifactStoreError> {
        self.guard_locator(&req.locator)?;
        let (json_path, md_path) = self.paths(&req.locator);
        match req.mode {
            ReadMode::StateOnly => {
                let raw = std::fs::read_to_string(&json_path)
                    .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?;
                let env: ArtifactEnvelope<Value, Value> = serde_json::from_str(&raw)
                    .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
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
                let env: ArtifactEnvelope<Value, Value> = {
                    let raw = std::fs::read_to_string(&json_path)
                        .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?;
                    serde_json::from_str(&raw)
                        .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?
                };
                let narrative = std::fs::read_to_string(&md_path)
                    .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?;
                verify_narrative_hash(&narrative, &env.integrity.narrative_sha256)?;
                Ok(DualReadResult {
                    envelope: None,
                    narrative_md: Some(narrative),
                })
            }
            ReadMode::Full => {
                let raw = std::fs::read_to_string(&json_path)
                    .map_err(|e| CycleArtifactStoreError::NotFound(e.to_string()))?;
                let env: ArtifactEnvelope<Value, Value> = serde_json::from_str(&raw)
                    .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
                let narrative = if md_path.is_file() {
                    Some(std::fs::read_to_string(&md_path).map_err(|e| {
                        CycleArtifactStoreError::NotFound(e.to_string())
                    })?)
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
        self.write_audit(req, computer).map(|o| o.result)
    }

    fn patch_state(
        &self,
        _req: DualPatchStateRequest,
        _computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError> {
        Err(CycleArtifactStoreError::InvalidRequest(
            "sddia-audit-kit: patch_state fuera de alcance".into(),
        ))
    }

    fn seal(&self, _req: DualSealRequest) -> Result<DualWriteResult, CycleArtifactStoreError> {
        Err(CycleArtifactStoreError::InvalidRequest(
            "sddia-audit-kit: seal fuera de alcance".into(),
        ))
    }

    fn validate(
        &self,
        req: DualValidateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualValidateResult, CycleArtifactStoreError> {
        for loc in &req.expediente_paired_locators {
            let _ = self.read(
                DualReadRequest {
                    locator: loc.clone(),
                    mode: ReadMode::Full,
                },
                computer,
            )?;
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