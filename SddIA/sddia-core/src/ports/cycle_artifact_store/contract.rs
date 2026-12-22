//! DTOs agnósticos — cero dominio SE (sin paths docs/, YAML, Git/SHA).

use serde::{Deserialize, Serialize};

/// Identificador de contrato Genoma.
pub const CONTRACT_ID: &str = "sddia.cycle.artifact-store";

/// Versión de contrato (superficie aditiva dual / errores).
pub const CONTRACT_VERSION: &str = "1.1.0";

/// Rango exigido por consumidores Ola 1 (`^1.0.0` acepta 1.1.0).
pub const REQUIRED_CONTRACT_RANGE: &str = "^1.0.0";

// Sha256Digest (primitiva Piso 1) = integridad de contenido (RFC 8785 / UTF-8).
// Distinto de Git SHA (40 hex) — Git SHA no vive en sddia-core.
// ArtifactRef permanece opaco (id: String) y no es un path.

/// Referencia opaca a un artefacto de ciclo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ArtifactRef {
    pub id: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum CriterionStatus {
    Open,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CriterionStateItem {
    pub id: String,
    pub status: CriterionStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct CriteriaState {
    pub items: Vec<CriterionStateItem>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ValidationVerdict {
    Apto,
    NoApto,
    Inconcluso,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ScopeTrimKind {
    Bytes,
    Tokens,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScopeTrimEvidence {
    pub kind: ScopeTrimKind,
    pub amount: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolveArtifactRefRequest {
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GetCriteriaStateRequest {
    pub artifact: ArtifactRef,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GetValidationVerdictRequest {
    pub artifact: ArtifactRef,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecordScopeTrimRequest {
    pub artifact: ArtifactRef,
    pub kind: ScopeTrimKind,
    pub amount: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}
