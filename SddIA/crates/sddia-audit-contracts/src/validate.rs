//! Invariantes que serde no cubre (D-VALIDATE).

use crate::error::AuditContractError;
use crate::payload::AuditReportPayload;

pub const AUDIT_PAYLOAD_SCHEMA_VERSION: &str = "1.0.0";

pub fn validate_audit_report_payload(p: &AuditReportPayload) -> Result<(), AuditContractError> {
    if p.schema_version != AUDIT_PAYLOAD_SCHEMA_VERSION {
        return Err(AuditContractError::msg(format!(
            "schema_version debe ser {AUDIT_PAYLOAD_SCHEMA_VERSION}"
        )));
    }
    for finding in &p.findings {
        if finding.id.trim().is_empty() {
            return Err(AuditContractError::msg("finding.id vacío"));
        }
        if finding.location.line_start < 1 {
            return Err(AuditContractError::msg("line_start debe ser >= 1"));
        }
        if finding.location.line_end < finding.location.line_start {
            return Err(AuditContractError::msg(
                "line_end debe ser >= line_start",
            ));
        }
    }
    if let Some(matrix) = &p.wave_zero_matrix {
        let n = matrix.axes.len();
        if !(1..=4).contains(&n) {
            return Err(AuditContractError::msg(
                "wave_zero_matrix.axes debe tener 1..=4 elementos",
            ));
        }
    }
    Ok(())
}
