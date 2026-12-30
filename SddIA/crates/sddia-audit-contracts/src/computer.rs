//! AuditReportComputer y assert_derived_matches (D-COMPUTER / D-ASSERT).

use sddia_core::ports::cycle_artifact_store::{
    CycleArtifactStoreError, DerivableComputer, DerivableState,
};
use serde_json::Value;

use crate::derived::AuditReportDerived;
use crate::payload::AuditReportPayload;
use crate::validate::validate_audit_report_payload;

pub struct AuditReportComputer;

impl DerivableComputer for AuditReportComputer {
    fn compute_derived(&self, payload: &Value) -> Result<Value, CycleArtifactStoreError> {
        let parsed: AuditReportPayload = serde_json::from_value(payload.clone())
            .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
        validate_audit_report_payload(&parsed)
            .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
        serde_json::to_value(AuditReportPayload::compute_derived(&parsed))
            .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))
    }
}

pub fn assert_derived_matches(
    payload: &AuditReportPayload,
    stored: &AuditReportDerived,
) -> Result<(), CycleArtifactStoreError> {
    validate_audit_report_payload(payload)
        .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
    let computed = AuditReportPayload::compute_derived(payload);
    if computed != *stored {
        return Err(CycleArtifactStoreError::DerivedMismatch(format!(
            "audit derived mismatch: computed={computed:?} stored={stored:?}"
        )));
    }
    Ok(())
}
