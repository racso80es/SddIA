//! Cableado peaje → ProcessExecutionTelemetry (AUT-163).

use chrono::{Duration, Utc};
use sddia_io::{
    build_llm_usage_from_provider, build_process_execution_telemetry, BuildProcessExecutionTelemetryArgs,
    ProcessExecutionTelemetryDto,
};
use serde_json::Value;
use std::path::Path;

pub(crate) fn provider_usage_from_state(state: &Value) -> (Option<Value>, Option<Value>) {
    let mut usage: Option<Value> = None;
    let mut cost: Option<Value> = None;
    if let Some(arr) = state.get("phase_reports").and_then(|v| v.as_array()) {
        for report in arr {
            if let Some(rr) = report.get("runtime_response") {
                let u = rr
                    .pointer("/data/usage")
                    .or_else(|| rr.pointer("/result/data/usage"));
                if u.is_some() {
                    usage = u.cloned();
                }
            }
        }
    }
    if let Some(arr) = state.get("telemetry_receipts").and_then(|v| v.as_array()) {
        if let Some(last) = arr.last() {
            if last.get("thermodynamic_cost").is_some() {
                cost = last.get("thermodynamic_cost").cloned();
            }
        }
    }
    (usage, cost)
}

pub(crate) fn attach_execution_telemetry_to_payload(
    payload: &mut Value,
    dto: &ProcessExecutionTelemetryDto,
) {
    match serde_json::to_value(dto) {
        Ok(v) => payload["execution_telemetry"] = v,
        Err(e) => eprintln!("[execution-telemetry] serialize: {e}"),
    }
}

pub(crate) fn maybe_persist_execution_telemetry_ledger(
    repo: &Path,
    execution_id: &str,
    dto: &ProcessExecutionTelemetryDto,
) -> Option<String> {
    super::telemetry_execution_ledger::persist_execution_telemetry(repo, execution_id, dto)
}

pub(crate) fn build_peaje_execution_telemetry(
    repo: &Path,
    telemetry_event_id: &str,
    process_name: &str,
    state: &Value,
    process_inputs: &Value,
    exit_code: i32,
    duration_ms: i64,
    finished_at_utc: &str,
) -> Option<ProcessExecutionTelemetryDto> {
    let execution_id = state.get("execution_id").and_then(|v| v.as_str())?;
    let correlation_id = process_inputs
        .get("correlation_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let tracker_ref = super::llm_interaction_audit::resolve_tracker_ref(process_inputs).or_else(
        || super::tracker_pbi_meta::resolve_tracker_ref_for_lifecycle(repo, process_inputs),
    );

    let finished = chrono::DateTime::parse_from_rfc3339(finished_at_utc)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now());
    let started = finished - Duration::milliseconds(duration_ms.max(0));
    let started_at_utc = started.format("%Y-%m-%dT%H:%M:%SZ").to_string();

    let phase_reports: Vec<Value> = state
        .get("phase_reports")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let (usage, cost) = provider_usage_from_state(state);
    let llm_usage = build_llm_usage_from_provider(usage.as_ref(), cost.as_ref());

    let dto = build_process_execution_telemetry(BuildProcessExecutionTelemetryArgs {
        event_id: telemetry_event_id,
        execution_id,
        correlation_id,
        tracker_ref,
        process_name,
        started_at_utc,
        finished_at_utc: finished_at_utc.to_string(),
        duration_ms,
        exit_code,
        phase_reports: &phase_reports,
        state,
        llm_usage,
    });
    Some(dto)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn provider_usage_from_runtime_response() {
        let state = json!({
            "execution_id": "11111111-1111-4111-8111-111111111111",
            "phase_reports": [{
                "runtime_response": {
                    "data": {"usage": {"input_tokens": 9, "output_tokens": 1}}
                }
            }]
        });
        let (u, _) = provider_usage_from_state(&state);
        assert!(u.is_some());
        let dto = build_peaje_execution_telemetry(
            std::path::Path::new("."),
            "ev1",
            "feature",
            &state,
            &json!({"tracker_ref": "AUT-163"}),
            0,
            1000,
            "2026-12-04T08:00:00Z",
        )
        .expect("dto");
        assert_eq!(dto.llm_usage.input_tokens, Some(9));
        assert_eq!(dto.tracker_ref.as_deref(), Some("AUT-163"));
    }
}