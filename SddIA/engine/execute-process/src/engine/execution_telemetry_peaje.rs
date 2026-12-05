//! Cableado peaje → ProcessExecutionTelemetry (AUT-163 / AUT-169).

use chrono::{Duration, Utc};
use sddia_io::{
    build_llm_usage_from_provider, build_process_execution_telemetry, BuildProcessExecutionTelemetryArgs,
    ProcessExecutionTelemetryDto,
};
use serde_json::{json, Map, Value};
use std::path::Path;

fn as_nonneg_number(v: &Value) -> Option<f64> {
    v.as_f64()
        .filter(|n| n.is_finite() && *n >= 0.0)
        .or_else(|| v.as_u64().map(|n| n as f64))
        .or_else(|| v.as_i64().filter(|&n| n >= 0).map(|n| n as f64))
}

fn merge_usage_object(acc: &mut Map<String, Value>, usage: &Value) {
    let Some(obj) = usage.as_object() else {
        return;
    };
    const NUM_KEYS: &[&str] = &[
        "input_tokens",
        "inputTokens",
        "prompt_tokens",
        "tokens_in",
        "output_tokens",
        "outputTokens",
        "completion_tokens",
        "tokens_out",
        "total_tokens",
        "totalTokens",
        "cached_tokens",
        "cacheReadTokens",
        "cache_read_tokens",
        "cache_read_input_tokens",
        "cost_usd",
        "cost",
    ];
    for key in NUM_KEYS {
        if let Some(raw) = obj.get(*key) {
            if let Some(n) = as_nonneg_number(raw) {
                let canon = match *key {
                    "inputTokens" | "prompt_tokens" | "tokens_in" => "input_tokens",
                    "outputTokens" | "completion_tokens" | "tokens_out" => "output_tokens",
                    "totalTokens" => "total_tokens",
                    "cacheReadTokens" | "cache_read_tokens" | "cache_read_input_tokens" => {
                        "cached_tokens"
                    }
                    "cost" => "cost_usd",
                    other => other,
                };
                let prev = acc
                    .get(canon)
                    .and_then(as_nonneg_number)
                    .unwrap_or(0.0);
                let sum = prev + n;
                if canon == "cost_usd" {
                    acc.insert(canon.to_string(), json!(sum));
                } else {
                    acc.insert(canon.to_string(), json!(sum as u64));
                }
            }
        }
    }
    for attr in ["model", "provider"] {
        if let Some(s) = obj
            .get(attr)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            match acc.get(attr).and_then(|v| v.as_str()) {
                Some(prev) if prev != s => {
                    // varios distintos → último con usage
                    acc.insert(attr.to_string(), json!(s));
                }
                Some(_) => {}
                None => {
                    acc.insert(attr.to_string(), json!(s));
                }
            }
        }
    }
}

/// Acumula literales de /data/usage|/result/data/usage de todas las fases.
/// Numéricos: suma saturada de Option presentes.
/// model/provider: único valor distinto → ese; varios distintos → último con usage.
pub(crate) fn provider_usage_from_state(state: &Value) -> (Option<Value>, Option<Value>) {
    let mut acc = Map::new();
    let mut saw_usage = false;
    if let Some(arr) = state.get("phase_reports").and_then(|v| v.as_array()) {
        for report in arr {
            if let Some(rr) = report.get("runtime_response") {
                let u = rr
                    .pointer("/data/usage")
                    .or_else(|| rr.pointer("/result/data/usage"));
                if let Some(obj) = u.filter(|v| v.is_object()) {
                    saw_usage = true;
                    merge_usage_object(&mut acc, obj);
                }
            }
        }
    }
    let usage = if saw_usage && !acc.is_empty() {
        Some(Value::Object(acc))
    } else {
        None
    };

    let mut cost: Option<Value> = None;
    if usage.is_none() {
        if let Some(arr) = state.get("telemetry_receipts").and_then(|v| v.as_array()) {
            if let Some(last) = arr.last() {
                if last.get("thermodynamic_cost").is_some() {
                    cost = last.get("thermodynamic_cost").cloned();
                }
            }
        }
    } else if let Some(arr) = state.get("telemetry_receipts").and_then(|v| v.as_array()) {
        // Conservar last-wins de recibos como coste auxiliar solo si el merge no aportó cost_usd.
        let has_cost = usage
            .as_ref()
            .and_then(|u| u.get("cost_usd"))
            .is_some();
        if !has_cost {
            if let Some(last) = arr.last() {
                if last.get("thermodynamic_cost").is_some() {
                    cost = last.get("thermodynamic_cost").cloned();
                }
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

    #[test]
    fn provider_usage_sums_multi_phase_literals() {
        let state = json!({
            "execution_id": "22222222-2222-4222-8222-222222222222",
            "phase_reports": [
                {
                    "runtime_response": {
                        "data": {"usage": {"input_tokens": 10, "output_tokens": 2, "cached_tokens": 1, "model": "m1"}}
                    }
                },
                {
                    "runtime_response": {
                        "data": {"usage": {"input_tokens": 5, "cost_usd": 0.02, "model": "m2", "provider": "cursor"}}
                    }
                },
                {
                    "runtime_response": {
                        "data": {"message": "sin usage"}
                    }
                }
            ]
        });
        let (u, _) = provider_usage_from_state(&state);
        let usage = u.expect("merged usage");
        assert_eq!(usage.get("input_tokens").and_then(|v| v.as_u64()), Some(15));
        assert_eq!(usage.get("output_tokens").and_then(|v| v.as_u64()), Some(2));
        assert_eq!(usage.get("cached_tokens").and_then(|v| v.as_u64()), Some(1));
        assert!((usage.get("cost_usd").and_then(|v| v.as_f64()).unwrap() - 0.02).abs() < 1e-12);
        // model distinto → último
        assert_eq!(usage.get("model").and_then(|v| v.as_str()), Some("m2"));
        assert_eq!(usage.get("provider").and_then(|v| v.as_str()), Some("cursor"));

        let dto = build_peaje_execution_telemetry(
            std::path::Path::new("."),
            "ev2",
            "feature",
            &state,
            &json!({"tracker_ref": "AUT-169"}),
            0,
            2000,
            "2026-12-05T08:00:00Z",
        )
        .expect("dto");
        assert_eq!(dto.llm_usage.source, sddia_io::LlmUsageSourceDto::ProviderReported);
        assert_eq!(dto.llm_usage.input_tokens, Some(15));
        assert_eq!(dto.llm_usage.output_tokens, Some(2));
        assert_eq!(dto.llm_usage.cached_tokens, Some(1));
        assert_eq!(dto.llm_usage.model.as_deref(), Some("m2"));
        assert_eq!(dto.llm_usage.provider.as_deref(), Some("cursor"));
    }

    #[test]
    fn provider_usage_absent_stays_unavailable() {
        let state = json!({
            "execution_id": "33333333-3333-4333-8333-333333333333",
            "phase_reports": [{
                "runtime_response": {"data": {"status": "executed"}}
            }]
        });
        let (u, c) = provider_usage_from_state(&state);
        assert!(u.is_none());
        assert!(c.is_none());
        let dto = build_peaje_execution_telemetry(
            std::path::Path::new("."),
            "ev3",
            "feature",
            &state,
            &json!({}),
            0,
            10,
            "2026-12-05T08:00:00Z",
        )
        .expect("dto");
        assert_eq!(dto.llm_usage.source, sddia_io::LlmUsageSourceDto::Unavailable);
        assert!(dto.llm_usage.input_tokens.is_none());
        assert!(dto.llm_usage.cached_tokens.is_none());
    }
}
