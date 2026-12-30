//! Derivación determinista de AuditReportPayload (L-DERIVE / L-WAVE / D-COUNTS).

use schemars::JsonSchema;
use sddia_core::ports::cycle_artifact_store::DerivableState;
use serde::{Deserialize, Serialize};

use crate::enums::{AuditSeverity, AuditVerdict};
use crate::payload::AuditReportPayload;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeverityCounts {
    pub critical: u32,
    pub high: u32,
    pub medium: u32,
    pub low: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AuditReportDerived {
    pub counts_by_severity: SeverityCounts,
    pub total_findings: u32,
    pub verdict: AuditVerdict,
}

impl DerivableState for AuditReportPayload {
    type Derived = AuditReportDerived;

    fn compute_derived(payload: &Self) -> Self::Derived {
        let mut counts = SeverityCounts {
            critical: 0,
            high: 0,
            medium: 0,
            low: 0,
        };
        for finding in &payload.findings {
            match finding.severity {
                AuditSeverity::Critical => counts.critical += 1,
                AuditSeverity::High => counts.high += 1,
                AuditSeverity::Medium => counts.medium += 1,
                AuditSeverity::Low => counts.low += 1,
            }
        }
        let total_findings = payload.findings.len() as u32;
        let verdict = if total_findings > 0 {
            AuditVerdict::AuditFindings
        } else if !payload.unverified_gaps.is_empty() {
            AuditVerdict::AuditPartial
        } else {
            AuditVerdict::AuditOk
        };
        AuditReportDerived {
            counts_by_severity: counts,
            total_findings,
            verdict,
        }
    }
}
