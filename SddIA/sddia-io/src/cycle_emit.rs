//! Emisión schemars de DTOs de ciclo (paridad MAN-60).

use crate::cycle_contracts::{
    ArtifactRefDto, CriteriaStateDto, ScopeTrimEvidenceDto, ValidationVerdictDto,
};
use schemars::schema_for;
use serde_json::Value;

pub fn emit_artifact_ref_schema() -> Value {
    serde_json::to_value(schema_for!(ArtifactRefDto)).unwrap_or(Value::Null)
}

pub fn emit_criteria_state_schema() -> Value {
    serde_json::to_value(schema_for!(CriteriaStateDto)).unwrap_or(Value::Null)
}

pub fn emit_validation_verdict_schema() -> Value {
    serde_json::to_value(schema_for!(ValidationVerdictDto)).unwrap_or(Value::Null)
}

pub fn emit_scope_trim_evidence_schema() -> Value {
    serde_json::to_value(schema_for!(ScopeTrimEvidenceDto)).unwrap_or(Value::Null)
}
