//! Implementación in-memory de `DualArtifactStore`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use serde_json::Value;

use crate::primitives::Sha256Digest;

use super::derivable::DerivableComputer;
use super::dual_port::{
    DualArtifactStore, DualLocator, DualPatchStateRequest, DualReadRequest, DualReadResult,
    DualSealRequest, DualValidateRequest, DualValidateResult, DualWriteRequest, DualWriteResult,
    ReadMode,
};
use super::envelope::ArtifactEnvelope;
use super::error::CycleArtifactStoreError;

const SCHEMA_V2: &str = "2.0.0";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct ArtifactKey {
    directory: String,
    kind_id: String,
    base_name: String,
}

impl ArtifactKey {
    fn from_locator(loc: &DualLocator) -> Result<Self, CycleArtifactStoreError> {
        if loc.base_name.is_empty() || loc.base_name.starts_with('/') {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "base_name inválido".into(),
            ));
        }
        Ok(Self {
            directory: loc.directory.as_str().to_string(),
            kind_id: loc.kind.id.clone(),
            base_name: loc.base_name.clone(),
        })
    }
}

fn is_ephemeral_base(base: &str) -> bool {
    base.starts_with('_') || base == "backfill-manifest"
}

#[derive(Debug, Default)]
pub struct DualStoreInner {
    envelopes: BTreeMap<ArtifactKey, ArtifactEnvelope<Value, Value>>,
    narratives: BTreeMap<ArtifactKey, String>,
    /// Narrativa legacy v1 sin JSON paired.
    legacy_narrative_only: BTreeMap<ArtifactKey, String>,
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

fn directory_write_gate(
    inner: &DualStoreInner,
    directory: &str,
) -> Result<(), CycleArtifactStoreError> {
    let mut any_paired_json = false;
    let mut orphan_narrative = false;

    for (key, env) in &inner.envelopes {
        if key.directory != directory || is_ephemeral_base(&key.base_name) {
            continue;
        }
        if env.schema_version != SCHEMA_V2 {
            return Err(CycleArtifactStoreError::MixedSchemaVersion(directory.into()));
        }
        if env.identity.kind.paired {
            any_paired_json = true;
        }
    }

    let mut keys: Vec<&ArtifactKey> = inner.narratives.keys().collect();
    keys.extend(inner.legacy_narrative_only.keys());
    for key in keys {
        if key.directory != directory || is_ephemeral_base(&key.base_name) {
            continue;
        }
        if !inner.envelopes.contains_key(key) {
            orphan_narrative = true;
        }
    }

    if any_paired_json && orphan_narrative {
        return Err(CycleArtifactStoreError::MixedSchemaVersion(
            directory.into(),
        ));
    }
    if !any_paired_json && orphan_narrative {
        return Err(CycleArtifactStoreError::InvalidRequest(
            "directorio legacy v1: write dual prohibido".into(),
        ));
    }
    Ok(())
}

#[derive(Debug)]
pub(crate) struct DualInMemoryBackend {
    inner: Arc<Mutex<DualStoreInner>>,
}

impl DualInMemoryBackend {
    pub(crate) fn new_shared(inner: Arc<Mutex<DualStoreInner>>) -> Self {
        Self { inner }
    }

    pub fn seed_legacy_narrative(
        &self,
        locator: &DualLocator,
        narrative_md: String,
    ) -> Result<(), CycleArtifactStoreError> {
        let key = ArtifactKey::from_locator(locator)?;
        let mut g = self.inner.lock().expect("dual lock");
        g.legacy_narrative_only.insert(key, narrative_md);
        Ok(())
    }

    pub fn tamper_state_hash(
        &self,
        locator: &DualLocator,
    ) -> Result<(), CycleArtifactStoreError> {
        let key = ArtifactKey::from_locator(locator)?;
        let mut g = self.inner.lock().expect("dual lock");
        let env = g
            .envelopes
            .get_mut(&key)
            .ok_or_else(|| CycleArtifactStoreError::NotFound(key.base_name.clone()))?;
        env.integrity.state_sha256 =
            Sha256Digest::parse("sha256:0000000000000000000000000000000000000000000000000000000000000000")?;
        Ok(())
    }

    pub fn drop_narrative(&self, locator: &DualLocator) -> Result<(), CycleArtifactStoreError> {
        let key = ArtifactKey::from_locator(locator)?;
        let mut g = self.inner.lock().expect("dual lock");
        g.narratives.remove(&key);
        Ok(())
    }

    pub fn tamper_narrative(
        &self,
        locator: &DualLocator,
        narrative_md: String,
    ) -> Result<(), CycleArtifactStoreError> {
        let key = ArtifactKey::from_locator(locator)?;
        let mut g = self.inner.lock().expect("dual lock");
        g.narratives.insert(key, narrative_md);
        Ok(())
    }
}

impl DualArtifactStore for DualInMemoryBackend {
    fn read(
        &self,
        req: DualReadRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualReadResult, CycleArtifactStoreError> {
        let key = ArtifactKey::from_locator(&req.locator)?;
        let g = self.inner.lock().expect("dual lock");

        match req.mode {
            ReadMode::StateOnly => {
                let env = g
                    .envelopes
                    .get(&key)
                    .cloned()
                    .ok_or_else(|| CycleArtifactStoreError::NotFound(key.base_name.clone()))?;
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
                    let env = g.envelopes.get(&key).cloned().ok_or_else(|| {
                        CycleArtifactStoreError::NotFound(key.base_name.clone())
                    })?;
                    let narrative = g.narratives.get(&key).cloned().ok_or_else(|| {
                        CycleArtifactStoreError::NotFound("narrative".into())
                    })?;
                    verify_narrative_hash(&narrative, &env.integrity.narrative_sha256)?;
                    Ok(DualReadResult {
                        envelope: None,
                        narrative_md: Some(narrative),
                    })
                } else {
                    let narrative = g
                        .narratives
                        .get(&key)
                        .or_else(|| g.legacy_narrative_only.get(&key))
                        .cloned()
                        .ok_or_else(|| CycleArtifactStoreError::NotFound(key.base_name.clone()))?;
                    Ok(DualReadResult {
                        envelope: None,
                        narrative_md: Some(narrative),
                    })
                }
            }
            ReadMode::Full => {
                let env = g
                    .envelopes
                    .get(&key)
                    .cloned()
                    .ok_or_else(|| CycleArtifactStoreError::NotFound(key.base_name.clone()))?;
                let narrative = g.narratives.get(&key).cloned();
                if req.locator.kind.paired && narrative.is_none() {
                    return Err(CycleArtifactStoreError::PairIncomplete(
                        key.base_name.clone(),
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
        let key = ArtifactKey::from_locator(&req.locator)?;
        let mut g = self.inner.lock().expect("dual lock");
        directory_write_gate(&g, req.locator.directory.as_str())?;

        let derived = computer.compute_derived(&req.payload)?;
        let mut envelope = ArtifactEnvelope {
            schema_version: SCHEMA_V2.to_string(),
            identity: req.identity,
            producer: req.producer,
            payload: req.payload,
            derived,
            integrity: super::envelope::IntegrityBlock {
                state_sha256: Sha256Digest::parse("sha256:0000000000000000000000000000000000000000000000000000000000000000")?,
                narrative_sha256: Sha256Digest::parse("sha256:0000000000000000000000000000000000000000000000000000000000000000")?,
            },
            sealed: None,
        };
        let (state_h, narr_h) = compute_integrity(&envelope, &req.narrative_md)?;
        envelope.integrity.state_sha256 = state_h;
        envelope.integrity.narrative_sha256 = narr_h;

        if req.locator.kind.paired {
            g.narratives.insert(key.clone(), req.narrative_md);
        } else {
            g.narratives.insert(key.clone(), req.narrative_md);
        }
        g.legacy_narrative_only.remove(&key);
        g.envelopes.insert(key, envelope.clone());
        Ok(DualWriteResult { envelope })
    }

    fn patch_state(
        &self,
        req: DualPatchStateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError> {
        let key = ArtifactKey::from_locator(&req.locator)?;
        let mut g = self.inner.lock().expect("dual lock");
        let narrative = g
            .narratives
            .get(&key)
            .cloned()
            .unwrap_or_default();
        let env = g
            .envelopes
            .get_mut(&key)
            .ok_or_else(|| CycleArtifactStoreError::NotFound(key.base_name.clone()))?;
        let preserved_narr_hash = env.integrity.narrative_sha256.clone();
        let derived = computer.compute_derived(&req.payload)?;
        env.payload = req.payload;
        env.derived = derived;
        env.producer = req.producer;
        let (state_h, _) = compute_integrity(env, &narrative)?;
        env.integrity.state_sha256 = state_h;
        env.integrity.narrative_sha256 = preserved_narr_hash;
        Ok(DualWriteResult {
            envelope: env.clone(),
        })
    }

    fn seal(&self, req: DualSealRequest) -> Result<DualWriteResult, CycleArtifactStoreError> {
        let key = ArtifactKey::from_locator(&req.locator)?;
        let mut g = self.inner.lock().expect("dual lock");
        let env = g
            .envelopes
            .get_mut(&key)
            .ok_or_else(|| CycleArtifactStoreError::NotFound(key.base_name.clone()))?;
        verify_state_hash(env)?;
        let state_digest = env.integrity.state_sha256.clone();
        if let Some(ref existing) = env.sealed {
            if existing.payload_sha256.as_str() == state_digest.as_str() {
                return Ok(DualWriteResult {
                    envelope: env.clone(),
                });
            }
            return Err(CycleArtifactStoreError::InvalidRequest(
                "ya sellado con digest distinto".into(),
            ));
        }
        env.sealed = Some(super::envelope::SealBlock {
            payload_sha256: state_digest,
            sealed_at: req.sealed_at,
            sealer: req.sealer,
        });
        Ok(DualWriteResult {
            envelope: env.clone(),
        })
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::{ArtifactKind, RelRepoPath};
    use crate::ports::cycle_artifact_store::envelope::{ArtifactIdentity, ArtifactProducer};
    use crate::ports::cycle_artifact_store::derivable::DerivableComputer;

    struct EchoComputer;

    impl DerivableComputer for EchoComputer {
        fn compute_derived(&self, payload: &Value) -> Result<Value, CycleArtifactStoreError> {
            Ok(payload.clone())
        }
    }

    fn locator(dir: &str, slot: &str) -> DualLocator {
        DualLocator {
            directory: RelRepoPath::parse(dir).unwrap(),
            kind: ArtifactKind::parse("slot-paired", true).unwrap(),
            base_name: slot.into(),
        }
    }

    #[test]
    fn empty_dir_allows_first_v2_write() {
        let backend = DualInMemoryBackend::new_shared(Arc::new(Mutex::new(DualStoreInner::default())));
        let computer = EchoComputer;
        let loc = locator("exp/empty", "slot-0");
        let res = backend.write(
            DualWriteRequest {
                locator: loc.clone(),
                payload: Value::from(1),
                narrative_md: "# n".into(),
                identity: ArtifactIdentity {
                    artifact_id: "a1".into(),
                    kind: loc.kind.clone(),
                },
                producer: ArtifactProducer {
                    agent: "t".into(),
                    execution_id: "e".into(),
                },
            },
            &computer,
        );
        assert!(res.is_ok());
    }

    #[test]
    fn legacy_v1_rejects_dual_write() {
        let inner = DualStoreInner::default();
        let backend = DualInMemoryBackend::new_shared(Arc::new(Mutex::new(inner)));
        let loc = locator("exp/legacy", "slot-0");
        backend
            .seed_legacy_narrative(&loc, "# old".into())
            .unwrap();
        let computer = EchoComputer;
        let err = backend
            .write(
                DualWriteRequest {
                    locator: loc,
                    payload: Value::from(1),
                    narrative_md: "# n".into(),
                    identity: ArtifactIdentity {
                        artifact_id: "a1".into(),
                        kind: ArtifactKind::parse("slot-paired", true).unwrap(),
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
}