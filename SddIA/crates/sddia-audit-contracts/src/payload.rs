//! Payload cerrado de informe de auditoría (P1 / L-NARR / L-CLOSED).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::enums::{AuditCategory, AuditEffortEst, AuditKind, AuditLayer, AuditSeverity};
use crate::git_sha40::GitSha40;
use crate::wave_zero::WaveZeroMatrix;
use crate::wrappers::{AuditRelPath, AuditSlug};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AuditLocation {
    pub path: AuditRelPath,
    pub line_start: u32,
    pub line_end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AuditFinding {
    pub id: String,
    pub severity: AuditSeverity,
    pub category: AuditCategory,
    pub invariant_ref: String,
    pub location: AuditLocation,
    pub evidence: String,
    pub recommended_action: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PbiCandidate {
    pub title: String,
    pub layer: AuditLayer,
    pub effort_est: AuditEffortEst,
    pub linked_findings: Vec<String>,
    pub acceptance_hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AuditReportPayload {
    pub schema_version: String,
    pub audit_kind: AuditKind,
    pub profile_or_initiative: AuditSlug,
    pub base_head_sha: GitSha40,
    pub findings: Vec<AuditFinding>,
    pub pbi_candidates: Vec<PbiCandidate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wave_zero_matrix: Option<WaveZeroMatrix>,
    pub unverified_gaps: Vec<String>,
}
