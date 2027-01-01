//! Guards AUT-308 / PBI-MEM2-05 (AC-2, AC-4) sobre ProcessExecutionTelemetryDto.

use crate::execution_telemetry_contracts::{
    LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto, ProcessExecutionTelemetryDto,
};
use serde_json::json;

fn unavailable_llm() -> LlmUsageDto {
    LlmUsageDto {
        source: LlmUsageSourceDto::Unavailable,
        input_tokens: None,
        output_tokens: None,
        total_tokens: None,
        cached_tokens: None,
        cost_usd: None,
        model: None,
        provider: None,
        by_phase: Vec::new(),
    }
}

fn minimal_execution_dto() -> ProcessExecutionTelemetryDto {
    ProcessExecutionTelemetryDto {
        event_id: "e-mem2-05".into(),
        execution_id: "exec-mem2-05".into(),
        correlation_id: None,
        tracker_ref: None,
        process_name: "feature".into(),
        started_at_utc: "2026-12-20T10:00:00Z".into(),
        finished_at_utc: "2026-12-20T10:01:00Z".into(),
        duration_ms: 1000,
        exit_code: 0,
        status: ProcessExecutionStatusDto::Completed,
        phases: vec![],
        friction_codes: vec![],
        llm_usage: unavailable_llm(),
    }
}

#[test]
fn mem2_05_ac2_execution_dto_denies_memory_fields() {
    assert_eq!(ProcessExecutionTelemetryDto::SCHEMA_VERSION, "1.1.0");
    let dto = minimal_execution_dto();
    let mut v = serde_json::to_value(&dto).expect("serialize valid dto");
    v.as_object_mut()
        .expect("object")
        .insert("useful_hit_rate".into(), json!(0.5));
    assert!(
        serde_json::from_value::<ProcessExecutionTelemetryDto>(v).is_err(),
        "deny_unknown_fields must reject useful_hit_rate on ProcessExecutionTelemetryDto"
    );
}

#[test]
fn mem2_05_ac4_sddia_io_has_no_session_memory_usage_symbol() {
    let dto = minimal_execution_dto();
    let v = serde_json::to_value(&dto).expect("serialize");
    let obj = v.as_object().expect("object");
    assert!(!obj.contains_key("useful_hit_rate"));
    assert!(!obj.contains_key("memory_usage"));
    assert!(!obj.contains_key("memory_tokens_injected"));
    let wire = serde_json::to_string(&dto).expect("stringify");
    assert!(
        !wire.contains("SessionMemoryUsage"),
        "sddia-io execution DTO must not embed SessionMemoryUsage"
    );
}
