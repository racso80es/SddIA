//! Bloque opcional WaveZeroMatrix (P2 / L-P2 / L-WAVE).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::wrappers::{AuditRelPath, AuditSlug, ConstitutionRef};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WaveZeroAxis {
    pub id: String,
    pub title: String,
    pub objective: String,
    pub summary: String,
    pub coupled_paths: Vec<AuditRelPath>,
    pub linked_findings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WaveZeroMatrix {
    pub initiative_id: AuditSlug,
    pub constitution_ref: ConstitutionRef,
    pub axes: Vec<WaveZeroAxis>,
    pub pbi_sequence: Vec<String>,
}
