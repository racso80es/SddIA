//! Espejo JsonSchema del envelope persistible (D-ENVELOPE-SCHEMA / D-ENV-VER).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::derived::AuditReportDerived;
use crate::payload::AuditReportPayload;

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
pub struct AuditReportEnvelopeSchema {
    pub schema_version: String,
    pub identity: ArtifactIdentitySchema,
    pub producer: ArtifactProducerSchema,
    pub payload: AuditReportPayload,
    pub derived: AuditReportDerived,
    pub integrity: IntegrityBlockSchema,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<SealBlockSchema>,
}

/// Kind opaco de referencia; este corte no cablea writers (D-KIND).
pub const AUDIT_REPORT_KIND_ID: &str = "audit-report";
pub const AUDIT_REPORT_KIND_PAIRED: bool = true;
