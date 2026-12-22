use serde::{Deserialize, Serialize};

use crate::primitives::{ArtifactKind, Rfc3339Timestamp, Sha256Digest};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactEnvelope<P, D> {
    pub schema_version: String,
    pub identity: ArtifactIdentity,
    pub producer: ArtifactProducer,
    pub payload: P,
    pub derived: D,
    pub integrity: IntegrityBlock,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<SealBlock>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct IntegrityBlock {
    pub state_sha256: Sha256Digest,
    pub narrative_sha256: Sha256Digest,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SealBlock {
    pub payload_sha256: Sha256Digest,
    pub sealed_at: Rfc3339Timestamp,
    pub sealer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactIdentity {
    pub artifact_id: String,
    pub kind: ArtifactKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactProducer {
    pub agent: String,
    pub execution_id: String,
}