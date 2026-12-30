//! Códigos de error cerrados (capsule-json-io v2).

use sddia_core::ports::cycle_artifact_store::CycleArtifactStoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditKitError {
    MetaInvalid(String),
    RequestInvalid(String),
    PayloadInvalid(String),
    DerivedMismatch(String),
    PathRejected(String),
    PairConflict(String),
    StorageError(String),
    PostWriteVerifyFailed(String),
}

impl AuditKitError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::MetaInvalid(_) => "META_INVALID",
            Self::RequestInvalid(_) => "REQUEST_INVALID",
            Self::PayloadInvalid(_) => "PAYLOAD_INVALID",
            Self::DerivedMismatch(_) => "DERIVED_MISMATCH",
            Self::PathRejected(_) => "PATH_REJECTED",
            Self::PairConflict(_) => "PAIR_CONFLICT",
            Self::StorageError(_) => "STORAGE_ERROR",
            Self::PostWriteVerifyFailed(_) => "POST_WRITE_VERIFY_FAILED",
        }
    }

    pub fn message(&self) -> String {
        format!("{}: {}", self.code(), self.detail())
    }

    fn detail(&self) -> String {
        match self {
            Self::MetaInvalid(s)
            | Self::RequestInvalid(s)
            | Self::PayloadInvalid(s)
            | Self::DerivedMismatch(s)
            | Self::PathRejected(s)
            | Self::PairConflict(s)
            | Self::StorageError(s)
            | Self::PostWriteVerifyFailed(s) => s.clone(),
        }
    }
}

pub fn map_store_error(e: CycleArtifactStoreError) -> AuditKitError {
    match e {
        CycleArtifactStoreError::DerivedMismatch(m) => AuditKitError::DerivedMismatch(m),
        CycleArtifactStoreError::InvalidRequest(m) if m.contains("pair conflict") => {
            AuditKitError::PairConflict(m)
        }
        CycleArtifactStoreError::InvalidRequest(m)
        | CycleArtifactStoreError::MixedSchemaVersion(m)
        | CycleArtifactStoreError::PairIncomplete(m) => AuditKitError::PathRejected(m),
        CycleArtifactStoreError::StateIntegrityMismatch(m)
        | CycleArtifactStoreError::NarrativeIntegrityMismatch(m) => {
            AuditKitError::PostWriteVerifyFailed(m)
        }
        CycleArtifactStoreError::Storage(m) => AuditKitError::StorageError(m),
        CycleArtifactStoreError::NotFound(m) => AuditKitError::StorageError(m),
        other => AuditKitError::StorageError(other.to_string()),
    }
}