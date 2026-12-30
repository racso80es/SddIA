//! Errores del contrato de auditoría, mapeables a InvalidRequest.

use sddia_core::ports::cycle_artifact_store::CycleArtifactStoreError;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AuditContractError {
    #[error("{0}")]
    Invalid(String),
}

impl AuditContractError {
    pub fn msg(s: impl Into<String>) -> Self {
        Self::Invalid(s.into())
    }
}

impl From<CycleArtifactStoreError> for AuditContractError {
    fn from(value: CycleArtifactStoreError) -> Self {
        Self::Invalid(value.to_string())
    }
}

impl From<AuditContractError> for CycleArtifactStoreError {
    fn from(value: AuditContractError) -> Self {
        CycleArtifactStoreError::InvalidRequest(value.to_string())
    }
}
