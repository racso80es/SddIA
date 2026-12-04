//! DTOs ProcessExecutionTelemetry (AUT-163).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProcessExecutionStatusDto {
    Completed,
    StoppedAfter,
    Blocked,
    Failed,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FrictionCodeDto {
    QaAttestationRequired,
    InputValidationMissing,
    YamlFrontmatterInvalid,
    AptoCoherenceOpenPhases,
    EntityAnemiaViolation,
    ProcessFracturedStalled,
    ProcessFracturedHardCap,
    ProcessFracturedLoop,
    HeadlessShellDenied,
    CosmeticMdDirty,
    EvolMaterialUnregistered,
    KaTor01Drift,
    Unclassified,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FrictionCodeEntryDto {
    pub code: FrictionCodeDto,
    pub raw_code: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LlmUsageSourceDto {
    ProviderReported,
    Unavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LlmUsageDto {
    pub source: LlmUsageSourceDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_usd: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PhaseTelemetryDto {
    pub phase_name: String,
    pub status: ProcessExecutionStatusDto,
    pub started_at_utc: Option<String>,
    pub finished_at_utc: Option<String>,
    pub duration_ms: Option<i64>,
    pub reason: Option<String>,
    pub friction_code: Option<FrictionCodeEntryDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ProcessExecutionTelemetryDto {
    pub event_id: String,
    pub execution_id: String,
    pub correlation_id: Option<String>,
    pub tracker_ref: Option<String>,
    pub process_name: String,
    pub started_at_utc: String,
    pub finished_at_utc: String,
    pub duration_ms: i64,
    pub exit_code: i32,
    pub status: ProcessExecutionStatusDto,
    pub phases: Vec<PhaseTelemetryDto>,
    pub friction_codes: Vec<FrictionCodeEntryDto>,
    pub llm_usage: LlmUsageDto,
}

impl ProcessExecutionTelemetryDto {
    pub const SCHEMA_ID: &'static str = "sddia.process.execution-telemetry";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";
}

pub fn execution_telemetry_schema_catalog() -> &'static [(&'static str, &'static str, &'static str)] {
    &[(
        ProcessExecutionTelemetryDto::SCHEMA_ID,
        ProcessExecutionTelemetryDto::SCHEMA_VERSION,
        "sddia.process.execution-telemetry",
    )]
}

pub fn map_friction_code(raw: &str) -> FrictionCodeEntryDto {
    let code = match raw {
        "qa_attestation_required" => FrictionCodeDto::QaAttestationRequired,
        "INPUT_VALIDATION" => FrictionCodeDto::InputValidationMissing,
        "validacion_unreadable" => FrictionCodeDto::YamlFrontmatterInvalid,
        "apto_coherence_execution_blocked" => FrictionCodeDto::AptoCoherenceOpenPhases,
        "gate_entity_no_anemia" => FrictionCodeDto::EntityAnemiaViolation,
        "process_stalled" => FrictionCodeDto::ProcessFracturedStalled,
        "hard_cap_exceeded" => FrictionCodeDto::ProcessFracturedHardCap,
        "loop_detected" => FrictionCodeDto::ProcessFracturedLoop,
        "HEADLESS_SHELL_DENIED" => FrictionCodeDto::HeadlessShellDenied,
        "COSMETIC_MD_DIRTY" => FrictionCodeDto::CosmeticMdDirty,
        "EVOL_MATERIAL_UNREGISTERED" => FrictionCodeDto::EvolMaterialUnregistered,
        "KA_TOR_01_DRIFT" => FrictionCodeDto::KaTor01Drift,
        _ => FrictionCodeDto::Unclassified,
    };
    FrictionCodeEntryDto {
        code,
        raw_code: raw.to_string(),
    }
}

fn u64_field(v: &Value, keys: &[&str]) -> Option<u64> {
    for k in keys {
        if let Some(n) = v.get(*k).and_then(|x| x.as_u64()) {
            return Some(n);
        }
    }
    None
}

fn f64_field(v: &Value, keys: &[&str]) -> Option<f64> {
    for k in keys {
        if let Some(n) = v.get(*k).and_then(|x| x.as_f64()) {
            return Some(n);
        }
    }
    None
}

/// Filtro A: solo literales del proveedor / thermodynamic_cost; nunca `unwrap_or(0)` sintético.
pub fn build_llm_usage_from_provider(
    usage: Option<&Value>,
    thermodynamic_cost: Option<&Value>,
) -> LlmUsageDto {
    let mut input: Option<u64> = None;
    let mut output: Option<u64> = None;
    let mut total: Option<u64> = None;
    let mut cost: Option<f64> = None;

    if let Some(u) = usage.filter(|v| v.is_object()) {
        input = u64_field(u, &["input_tokens", "prompt_tokens", "tokens_in"]);
        output = u64_field(u, &["output_tokens", "completion_tokens", "tokens_out"]);
        total = u64_field(u, &["total_tokens"]);
        cost = f64_field(u, &["cost_usd", "cost"]);
    }

    if let Some(tc) = thermodynamic_cost.filter(|v| v.is_object()) {
        if input.is_none() {
            input = u64_field(tc, &["tokens_in", "input_tokens", "prompt_tokens"]);
        }
        if output.is_none() {
            output = u64_field(tc, &["tokens_out", "output_tokens", "completion_tokens"]);
        }
        if total.is_none() {
            total = u64_field(tc, &["total_tokens"]);
        }
        if cost.is_none() {
            cost = f64_field(tc, &["cost_usd", "cost"]);
        }
    }

    if input.is_none()
        && output.is_none()
        && total.is_none()
        && cost.is_none()
    {
        return LlmUsageDto {
            source: LlmUsageSourceDto::Unavailable,
            input_tokens: None,
            output_tokens: None,
            total_tokens: None,
            cost_usd: None,
        };
    }

    if total.is_none() {
        if let (Some(i), Some(o)) = (input, output) {
            total = Some(i.saturating_add(o));
        }
    }

    LlmUsageDto {
        source: LlmUsageSourceDto::ProviderReported,
        input_tokens: input,
        output_tokens: output,
        total_tokens: total,
        cost_usd: cost,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn friction_table_known_codes() {
        let e = map_friction_code("loop_detected");
        assert_eq!(e.code, FrictionCodeDto::ProcessFracturedLoop);
        assert_eq!(e.raw_code, "loop_detected");
    }

    #[test]
    fn friction_unclassified_preserves_raw() {
        let e = map_friction_code("custom_noise");
        assert_eq!(e.code, FrictionCodeDto::Unclassified);
        assert_eq!(e.raw_code, "custom_noise");
    }

    #[test]
    fn llm_usage_unavailable_when_empty() {
        let u = build_llm_usage_from_provider(None, None);
        assert_eq!(u.source, LlmUsageSourceDto::Unavailable);
        assert!(u.input_tokens.is_none());
        assert!(u.output_tokens.is_none());
    }

    #[test]
    fn llm_usage_null_not_zero() {
        let u = build_llm_usage_from_provider(Some(&json!({"input_tokens": 3})), None);
        assert_eq!(u.source, LlmUsageSourceDto::ProviderReported);
        assert_eq!(u.input_tokens, Some(3));
        assert!(u.output_tokens.is_none());
        assert!(u.total_tokens.is_none());
    }

    #[test]
    fn llm_usage_sum_literals_only_when_both_present() {
        let u = build_llm_usage_from_provider(
            Some(&json!({"input_tokens": 2, "output_tokens": 5})),
            None,
        );
        assert_eq!(u.total_tokens, Some(7));
    }

    #[test]
    fn llm_usage_thermodynamic_cost_keys() {
        let u = build_llm_usage_from_provider(
            None,
            Some(&json!({"tokens_in": 1, "tokens_out": 4})),
        );
        assert_eq!(u.input_tokens, Some(1));
        assert_eq!(u.output_tokens, Some(4));
        assert_eq!(u.total_tokens, Some(5));
    }
}