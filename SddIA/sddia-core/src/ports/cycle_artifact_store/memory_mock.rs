//! Doble in-memory para suite de contrato Core.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use super::derivable::DerivableComputer;
use super::dual_port::{
    DualArtifactStore, DualPatchStateRequest, DualReadRequest, DualReadResult, DualSealRequest,
    DualValidateRequest, DualValidateResult, DualWriteRequest, DualWriteResult,
};
use super::dual_store::{DualInMemoryBackend, DualStoreInner};

use super::contract::{
    ArtifactRef, CriteriaState, CriterionStateItem, GetCriteriaStateRequest,
    GetValidationVerdictRequest, RecordScopeTrimRequest, ResolveArtifactRefRequest,
    ScopeTrimEvidence, ValidationVerdict,
};
use super::error::CycleArtifactStoreError;
use super::port::CycleArtifactStorePort;

#[derive(Debug, Default)]
struct Inner {
    refs: BTreeMap<String, ArtifactRef>,
    criteria: BTreeMap<String, CriteriaState>,
    verdicts: BTreeMap<String, ValidationVerdict>,
    trims: Vec<ScopeTrimEvidence>,
}

#[derive(Debug)]
pub struct InMemoryCycleArtifactStore {
    inner: Mutex<Inner>,
    _dual_inner: Arc<Mutex<DualStoreInner>>,
    dual_backend: DualInMemoryBackend,
}

impl Default for InMemoryCycleArtifactStore {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryCycleArtifactStore {
    pub fn new() -> Self {
        let dual_inner = Arc::new(Mutex::new(DualStoreInner::default()));
        let dual_backend = DualInMemoryBackend::new_shared(Arc::clone(&dual_inner));
        Self {
            inner: Mutex::new(Inner::default()),
            _dual_inner: dual_inner,
            dual_backend,
        }
    }

    pub fn seed_legacy_narrative(
        &self,
        locator: &super::dual_port::DualLocator,
        narrative_md: String,
    ) -> Result<(), CycleArtifactStoreError> {
        self.dual_backend
            .seed_legacy_narrative(locator, narrative_md)
    }

    pub fn tamper_state_hash(
        &self,
        locator: &super::dual_port::DualLocator,
    ) -> Result<(), CycleArtifactStoreError> {
        self.dual_backend.tamper_state_hash(locator)
    }

    pub fn drop_narrative(
        &self,
        locator: &super::dual_port::DualLocator,
    ) -> Result<(), CycleArtifactStoreError> {
        self.dual_backend.drop_narrative(locator)
    }

    pub fn tamper_narrative(
        &self,
        locator: &super::dual_port::DualLocator,
        narrative_md: String,
    ) -> Result<(), CycleArtifactStoreError> {
        self.dual_backend.tamper_narrative(locator, narrative_md)
    }

    pub fn seed_criteria(&self, artifact_id: &str, items: Vec<CriterionStateItem>) {
        let mut g = self.inner.lock().expect("cycle mock lock");
        g.criteria
            .insert(artifact_id.to_string(), CriteriaState { items });
    }

    pub fn seed_verdict(&self, artifact_id: &str, verdict: ValidationVerdict) {
        let mut g = self.inner.lock().expect("cycle mock lock");
        g.verdicts.insert(artifact_id.to_string(), verdict);
    }
}

impl CycleArtifactStorePort for InMemoryCycleArtifactStore {
    fn resolve_ref(
        &self,
        req: ResolveArtifactRefRequest,
    ) -> Result<ArtifactRef, CycleArtifactStoreError> {
        let hint = req.hint.trim();
        if hint.is_empty() {
            return Err(CycleArtifactStoreError::InvalidRequest("hint vacío".into()));
        }
        let art = ArtifactRef {
            id: hint.to_string(),
        };
        let mut g = self.inner.lock().expect("cycle mock lock");
        g.refs.insert(art.id.clone(), art.clone());
        Ok(art)
    }

    fn get_criteria_state(
        &self,
        req: GetCriteriaStateRequest,
    ) -> Result<CriteriaState, CycleArtifactStoreError> {
        let g = self.inner.lock().expect("cycle mock lock");
        g.criteria
            .get(&req.artifact.id)
            .cloned()
            .ok_or(CycleArtifactStoreError::NotFound(req.artifact.id))
    }

    fn get_validation_verdict(
        &self,
        req: GetValidationVerdictRequest,
    ) -> Result<ValidationVerdict, CycleArtifactStoreError> {
        let g = self.inner.lock().expect("cycle mock lock");
        g.verdicts
            .get(&req.artifact.id)
            .cloned()
            .ok_or(CycleArtifactStoreError::NotFound(req.artifact.id))
    }

    fn record_scope_trim(
        &self,
        req: RecordScopeTrimRequest,
    ) -> Result<ScopeTrimEvidence, CycleArtifactStoreError> {
        let evidence = ScopeTrimEvidence {
            kind: req.kind,
            amount: req.amount,
            note: req.note,
        };
        let mut g = self.inner.lock().expect("cycle mock lock");
        g.trims.push(evidence.clone());
        let _ = req.artifact;
        Ok(evidence)
    }
}

impl DualArtifactStore for InMemoryCycleArtifactStore {
    fn read(
        &self,
        req: DualReadRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualReadResult, CycleArtifactStoreError> {
        self.dual_backend.read(req, computer)
    }

    fn write(
        &self,
        req: DualWriteRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError> {
        self.dual_backend.write(req, computer)
    }

    fn patch_state(
        &self,
        req: DualPatchStateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError> {
        self.dual_backend.patch_state(req, computer)
    }

    fn seal(&self, req: DualSealRequest) -> Result<DualWriteResult, CycleArtifactStoreError> {
        self.dual_backend.seal(req)
    }

    fn validate(
        &self,
        req: DualValidateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualValidateResult, CycleArtifactStoreError> {
        self.dual_backend.validate(req, computer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::cycle_artifact_store::CriterionStatus;

    #[test]
    fn resolve_and_criteria_roundtrip() {
        let store = InMemoryCycleArtifactStore::new();
        let art = store
            .resolve_ref(ResolveArtifactRefRequest {
                hint: "cycle-1".into(),
            })
            .unwrap();
        store.seed_criteria(
            &art.id,
            vec![CriterionStateItem {
                id: "c1".into(),
                status: CriterionStatus::Open,
            }],
        );
        let state = store
            .get_criteria_state(GetCriteriaStateRequest {
                artifact: art.clone(),
            })
            .unwrap();
        assert_eq!(state.items.len(), 1);
        assert_eq!(state.items[0].status, CriterionStatus::Open);
    }
}
