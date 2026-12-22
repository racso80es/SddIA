use serde_json::Value;

use crate::primitives::{ArtifactKind, RelRepoPath, Rfc3339Timestamp};

use super::derivable::DerivableComputer;
use super::envelope::{ArtifactEnvelope, ArtifactIdentity, ArtifactProducer};
use super::error::CycleArtifactStoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadMode {
    StateOnly,
    NarrativeOnly,
    Full,
}

#[derive(Debug, Clone)]
pub struct DualLocator {
    pub directory: RelRepoPath,
    pub kind: ArtifactKind,
    pub base_name: String,
}

#[derive(Debug, Clone)]
pub struct DualReadRequest {
    pub locator: DualLocator,
    pub mode: ReadMode,
}

#[derive(Debug, Clone)]
pub struct DualReadResult {
    pub envelope: Option<ArtifactEnvelope<Value, Value>>,
    pub narrative_md: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DualWriteRequest {
    pub locator: DualLocator,
    pub payload: Value,
    pub narrative_md: String,
    pub identity: ArtifactIdentity,
    pub producer: ArtifactProducer,
}

#[derive(Debug, Clone)]
pub struct DualPatchStateRequest {
    pub locator: DualLocator,
    pub payload: Value,
    pub producer: ArtifactProducer,
}

#[derive(Debug, Clone)]
pub struct DualSealRequest {
    pub locator: DualLocator,
    pub sealer: String,
    pub sealed_at: Rfc3339Timestamp,
}

#[derive(Debug, Clone)]
pub struct DualWriteResult {
    pub envelope: ArtifactEnvelope<Value, Value>,
}

#[derive(Debug, Clone)]
pub struct DualValidateRequest {
    pub locator: DualLocator,
    pub expediente_paired_locators: Vec<DualLocator>,
}

#[derive(Debug, Clone)]
pub struct DualValidateResult {
    pub ok: bool,
}

pub trait DualArtifactStore: Send + Sync {
    fn read(
        &self,
        req: DualReadRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualReadResult, CycleArtifactStoreError>;

    fn write(
        &self,
        req: DualWriteRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError>;

    fn patch_state(
        &self,
        req: DualPatchStateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError>;

    fn seal(&self, req: DualSealRequest) -> Result<DualWriteResult, CycleArtifactStoreError>;

    fn validate(
        &self,
        req: DualValidateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualValidateResult, CycleArtifactStoreError>;
}