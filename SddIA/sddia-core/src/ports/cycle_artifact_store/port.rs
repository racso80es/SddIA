//! Trait CycleArtifactStorePort — mínimo Ola 1.

use super::contract::{
    ArtifactRef, CriteriaState, GetCriteriaStateRequest, GetValidationVerdictRequest,
    RecordScopeTrimRequest, ResolveArtifactRefRequest, ScopeTrimEvidence, ValidationVerdict,
};
use super::error::CycleArtifactStoreError;

pub trait CycleArtifactStorePort: Send + Sync {
    fn resolve_ref(
        &self,
        req: ResolveArtifactRefRequest,
    ) -> Result<ArtifactRef, CycleArtifactStoreError>;

    fn get_criteria_state(
        &self,
        req: GetCriteriaStateRequest,
    ) -> Result<CriteriaState, CycleArtifactStoreError>;

    fn get_validation_verdict(
        &self,
        req: GetValidationVerdictRequest,
    ) -> Result<ValidationVerdict, CycleArtifactStoreError>;

    fn record_scope_trim(
        &self,
        req: RecordScopeTrimRequest,
    ) -> Result<ScopeTrimEvidence, CycleArtifactStoreError>;
}
