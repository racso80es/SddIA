//! Espejo JsonSchema del envelope en disco (v2.0.0).

use crate::dto_v2::execution::{ExecutionDerivedV2, ExecutionPayloadV2};
use crate::dto_v2::objectives::{ObjectivesDerivedV2, ObjectivesPayloadV2};
use crate::dto_v2::plan::{PlanDerivedV2, PlanPayloadV2};
use crate::dto_v2::validacion::{ValidacionDerivedV2, ValidacionPayloadV2};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactKindSchema {
    pub id: String,
    pub paired: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactProducerSchema {
    pub agent: String,
    pub execution_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IntegrityBlockSchema {
    pub state_sha256: String,
    pub narrative_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SealBlockSchema {
    pub payload_sha256: String,
    pub sealed_at: String,
    pub sealer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactIdentitySchema {
    pub artifact_id: String,
    pub kind: ArtifactKindSchema,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ObjectivesEnvelopeSchema {
    pub schema_version: String,
    pub identity: ArtifactIdentitySchema,
    pub producer: ArtifactProducerSchema,
    pub payload: ObjectivesPayloadV2,
    pub derived: ObjectivesDerivedV2,
    pub integrity: IntegrityBlockSchema,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<SealBlockSchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlanEnvelopeSchema {
    pub schema_version: String,
    pub identity: ArtifactIdentitySchema,
    pub producer: ArtifactProducerSchema,
    pub payload: PlanPayloadV2,
    pub derived: PlanDerivedV2,
    pub integrity: IntegrityBlockSchema,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<SealBlockSchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExecutionEnvelopeSchema {
    pub schema_version: String,
    pub identity: ArtifactIdentitySchema,
    pub producer: ArtifactProducerSchema,
    pub payload: ExecutionPayloadV2,
    pub derived: ExecutionDerivedV2,
    pub integrity: IntegrityBlockSchema,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<SealBlockSchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ValidacionEnvelopeSchema {
    pub schema_version: String,
    pub identity: ArtifactIdentitySchema,
    pub producer: ArtifactProducerSchema,
    pub payload: ValidacionPayloadV2,
    pub derived: ValidacionDerivedV2,
    pub integrity: IntegrityBlockSchema,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<SealBlockSchema>,
}