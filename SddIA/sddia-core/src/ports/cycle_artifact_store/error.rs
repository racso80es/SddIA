//! Errores tipados del puerto CycleArtifactStore.

use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CycleArtifactStoreError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("derived mismatch: {0}")]
    DerivedMismatch(String),
    #[error("pair incomplete: {0}")]
    PairIncomplete(String),
    #[error("state integrity mismatch: {0}")]
    StateIntegrityMismatch(String),
    #[error("narrative integrity mismatch: {0}")]
    NarrativeIntegrityMismatch(String),
    #[error("mixed schema version: {0}")]
    MixedSchemaVersion(String),
}
