//! DTOs de ciclo para paridad Draft 2020-12 (MAN-60 / AC-6). Agnósticos — sin dominio SE.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct ArtifactRefDto {
    pub id: String,
}

impl ArtifactRefDto {
    pub const SCHEMA_ID: &'static str = "sddia.cycle.artifact-ref";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CriterionStatusDto {
    Open,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct CriterionStateItemDto {
    pub id: String,
    pub status: CriterionStatusDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct CriteriaStateDto {
    pub items: Vec<CriterionStateItemDto>,
}

impl CriteriaStateDto {
    pub const SCHEMA_ID: &'static str = "sddia.cycle.criteria-state";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ValidationVerdictKindDto {
    Apto,
    NoApto,
    Inconcluso,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct ValidationVerdictDto {
    pub verdict: ValidationVerdictKindDto,
}

impl ValidationVerdictDto {
    pub const SCHEMA_ID: &'static str = "sddia.cycle.validation-verdict";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScopeTrimKindDto {
    Bytes,
    Tokens,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct ScopeTrimEvidenceDto {
    pub kind: ScopeTrimKindDto,
    pub amount: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl ScopeTrimEvidenceDto {
    pub const SCHEMA_ID: &'static str = "sddia.cycle.scope-trim-evidence";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";
}

/// Catálogo schemas de ciclo (MAN-60): (schema_id, semver, stem).
pub fn cycle_schema_catalog() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        (
            ArtifactRefDto::SCHEMA_ID,
            ArtifactRefDto::SCHEMA_VERSION,
            "sddia.cycle.artifact-ref",
        ),
        (
            CriteriaStateDto::SCHEMA_ID,
            CriteriaStateDto::SCHEMA_VERSION,
            "sddia.cycle.criteria-state",
        ),
        (
            ValidationVerdictDto::SCHEMA_ID,
            ValidationVerdictDto::SCHEMA_VERSION,
            "sddia.cycle.validation-verdict",
        ),
        (
            ScopeTrimEvidenceDto::SCHEMA_ID,
            ScopeTrimEvidenceDto::SCHEMA_VERSION,
            "sddia.cycle.scope-trim-evidence",
        ),
    ]
}
