//! Doble in-memory para suite de contrato Core.

use std::collections::BTreeMap;
use std::sync::Mutex;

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

#[derive(Debug, Default)]
pub struct InMemoryCycleArtifactStore {
    inner: Mutex<Inner>,
}

impl InMemoryCycleArtifactStore {
    pub fn new() -> Self {
        Self::default()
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
            .ok_or_else(|| CycleArtifactStoreError::NotFound(req.artifact.id))
    }

    fn get_validation_verdict(
        &self,
        req: GetValidationVerdictRequest,
    ) -> Result<ValidationVerdict, CycleArtifactStoreError> {
        let g = self.inner.lock().expect("cycle mock lock");
        g.verdicts
            .get(&req.artifact.id)
            .cloned()
            .ok_or_else(|| CycleArtifactStoreError::NotFound(req.artifact.id))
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
