//! Cableado peaje → ProcessExecutionTelemetry (AUT-163 / AUT-169).

use chrono::{Duration, Utc};
use sddia_io::{
    build_llm_usage_from_provider, build_process_execution_telemetry, BuildProcessExecutionTelemetryArgs,
    LlmPhaseUsageDto, ProcessExecutionTelemetryDto,
};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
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
}

fn phase_label(report: &Value) -> String {
    report
        .get("phase_name")
        .or_else(|| report.get("phase_id"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| "unknown".to_string())
}

fn usage_object_from_rr(rr: &Value) -> Option<&Value> {
    rr.pointer("/data/usage")
        .or_else(|| rr.pointer("/result/data/usage"))
        .or_else(|| rr.pointer("/result/usage"))
        .filter(|v| v.is_object())
}

fn telemetry_receipt_from_rr(rr: &Value) -> Option<&Value> {
    rr.pointer("/data/telemetry_receipt")
        .or_else(|| rr.pointer("/result/telemetry_receipt"))
        .filter(|v| v.is_object())
}

fn str_field_obj(obj: &Value, key: &str) -> Option<String> {
    obj.get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn u64_field_obj(obj: &Value, keys: &[&str]) -> Option<u64> {
    for key in keys {
        if let Some(n) = obj.get(*key).and_then(as_nonneg_number) {
            return Some(n as u64);
        }
    }
    None
}

fn f64_field_obj(obj: &Value, keys: &[&str]) -> Option<f64> {
    for key in keys {
        if let Some(n) = obj.get(*key).and_then(as_nonneg_number) {
            return Some(n);
        }
    }
    None
}

fn seal_provider_model(usage: &Value, receipt: Option<&Value>) -> (Option<String>, Option<String>) {
    let provider = str_field_obj(usage, "provider").or_else(|| {
        receipt.and_then(|r| str_field_obj(r, "provider"))
    });
    let model = str_field_obj(usage, "model").or_else(|| {
        receipt
            .and_then(|r| str_field_obj(r, "llm_model"))
            .or_else(|| receipt.and_then(|r| str_field_obj(r, "model")))
    });
    (provider, model)
}

fn phase_slice_from_usage(
    phase: String,
    usage: &Value,
    receipt: Option<&Value>,
) -> Option<LlmPhaseUsageDto> {
    let input = u64_field_obj(
        usage,
        &["input_tokens", "inputTokens", "prompt_tokens", "tokens_in"],
    );
    let output = u64_field_obj(
        usage,
        &[
            "output_tokens",
            "outputTokens",
            "completion_tokens",
            "tokens_out",
        ],
    );
    let mut total = u64_field_obj(usage, &["total_tokens", "totalTokens"]);
    let cached = u64_field_obj(
        usage,
        &[
            "cached_tokens",
            "cacheReadTokens",
            "cache_read_tokens",
            "cache_read_input_tokens",
        ],
    );
    let cost = f64_field_obj(usage, &["cost_usd", "cost"]);
    let (provider, model) = seal_provider_model(usage, receipt);
    if input.is_none()
        && output.is_none()
        && total.is_none()
        && cached.is_none()
        && cost.is_none()
        && provider.is_none()
        && model.is_none()
    {
        return None;
    }
    if total.is_none() {
        if let (Some(i), Some(o)) = (input, output) {
            total = Some(i.saturating_add(o));
        }
    }
    Some(LlmPhaseUsageDto {
        phase,
        provider,
        model,
        input_tokens: input,
        output_tokens: output,
        total_tokens: total,
        cached_tokens: cached,
        cost_usd: cost,
    })
}

fn merge_phase_slices(slices: Vec<LlmPhaseUsageDto>) -> Vec<LlmPhaseUsageDto> {
    let mut map: BTreeMap<(String, Option<String>, Option<String>), LlmPhaseUsageDto> =
        BTreeMap::new();
    for s in slices {
        let key = (s.phase.clone(), s.provider.clone(), s.model.clone());
        map.entry(key)
            .and_modify(|acc| {
                if let Some(v) = s.input_tokens {
                    acc.input_tokens = Some(acc.input_tokens.unwrap_or(0).saturating_add(v));
                }
                if let Some(v) = s.output_tokens {
                    acc.output_tokens = Some(acc.output_tokens.unwrap_or(0).saturating_add(v));
                }
                if let Some(v) = s.cached_tokens {
                    acc.cached_tokens = Some(acc.cached_tokens.unwrap_or(0).saturating_add(v));
                }
                if let Some(v) = s.cost_usd {
                    acc.cost_usd = Some(acc.cost_usd.unwrap_or(0.0) + v);
                }
                if acc.total_tokens.is_none() {
                    if let (Some(i), Some(o)) = (acc.input_tokens, acc.output_tokens) {
                        acc.total_tokens = Some(i.saturating_add(o));
                    }
                }
            })
            .or_insert(s);
    }
    map.into_values().collect()
}

fn derive_flat_provider_model(by_phase: &[LlmPhaseUsageDto]) -> (Option<String>, Option<String>) {
    let mut pairs: BTreeMap<(String, String), ()> = BTreeMap::new();
    for s in by_phase {
        if let (Some(p), Some(m)) = (&s.provider, &s.model) {
            let p = p.trim();
            let m = m.trim();
            if !p.is_empty() && !m.is_empty() {
                pairs.insert((p.to_string(), m.to_string()), ());
            }
        }
    }
    match pairs.len() {
        0 => (None, None),
        1 => {
            let ((p, m), _) = pairs.into_iter().next().expect("one pair");
            (Some(p), Some(m))
        }
        _ => (None, None),
    }
}

fn apply_flat_pair_to_usage(usage: &mut Option<Value>, flat_p: Option<String>, flat_m: Option<String>) {
    let Some(Value::Object(map)) = usage.as_mut() else {
        return;
    };
    match (flat_p, flat_m) {
        (Some(p), Some(m)) => {
            map.insert("provider".to_string(), json!(p));
            map.insert("model".to_string(), json!(m));
        }
        _ => {
            map.remove("provider");
            map.remove("model");
        }
    }
}

/// Acumula literales de usage por fase (`/data/usage`, `/result/data/usage`, `/result/usage`).
/// Numéricos: suma saturada. Par plano `provider`/`model` se deriva del desglose `by_phase`.
pub fn provider_usage_from_state(state: &Value) -> (Option<Value>, Option<Value>, Vec<LlmPhaseUsageDto>) {
    let mut acc = Map::new();
    let mut saw_usage = false;
    let mut raw_slices = Vec::new();
    if let Some(arr) = state.get("phase_reports").and_then(|v| v.as_array()) {
        for report in arr {
            if let Some(rr) = report.get("runtime_response") {
                if let Some(obj) = usage_object_from_rr(rr) {
                    saw_usage = true;
                    merge_usage_object(&mut acc, obj);
                    let receipt = telemetry_receipt_from_rr(rr);
                    if let Some(slice) =
                        phase_slice_from_usage(phase_label(report), obj, receipt)
                    {
                        raw_slices.push(slice);
                    }
                }
            }
        }
    }
    let by_phase = merge_phase_slices(raw_slices);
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
    let mut usage = usage;
    if !by_phase.is_empty() {
        let (flat_p, flat_m) = derive_flat_provider_model(&by_phase);
        apply_flat_pair_to_usage(&mut usage, flat_p, flat_m);
    }
    (usage, cost, by_phase)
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
    crate::engine::ports::ports().persist_execution_telemetry_ledger(repo, execution_id, dto)
}

pub fn build_peaje_execution_telemetry(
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
    let tracker_ref = crate::engine::ports::ports()
        .resolve_tracker_ref_peaje(repo, process_inputs);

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

    let (usage, cost, by_phase) = provider_usage_from_state(state);
    let mut llm_usage = build_llm_usage_from_provider(usage.as_ref(), cost.as_ref());
    llm_usage.by_phase = by_phase;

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
        let ports_impl = std::sync::Arc::new(crate::engine::ports::test_ports::TestAduanaPorts::default());
        crate::engine::ports::install_ports_for_test(ports_impl);
        let state = json!({
            "execution_id": "11111111-1111-4111-8111-111111111111",
            "phase_reports": [{
                "runtime_response": {
                    "data": {"usage": {"input_tokens": 9, "output_tokens": 1}}
                }
            }]
        });
        let (u, _, _) = provider_usage_from_state(&state);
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
        let (u, _, by_phase) = provider_usage_from_state(&state);
        let usage = u.expect("merged usage");
        assert_eq!(usage.get("input_tokens").and_then(|v| v.as_u64()), Some(15));
        assert_eq!(usage.get("output_tokens").and_then(|v| v.as_u64()), Some(2));
        assert_eq!(usage.get("cached_tokens").and_then(|v| v.as_u64()), Some(1));
        assert!((usage.get("cost_usd").and_then(|v| v.as_f64()).unwrap() - 0.02).abs() < 1e-12);
        assert_eq!(usage.get("model").and_then(|v| v.as_str()), Some("m2"));
        assert_eq!(usage.get("provider").and_then(|v| v.as_str()), Some("cursor"));
        assert_eq!(by_phase.len(), 2);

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
        let (u, c, _) = provider_usage_from_state(&state);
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

    fn dto_from_state(state: &serde_json::Value) -> sddia_io::ProcessExecutionTelemetryDto {
        build_peaje_execution_telemetry(
            std::path::Path::new("."),
            "ev-aut346",
            "feature",
            state,
            &json!({"tracker_ref": "AUT-346"}),
            0,
            1000,
            "2026-12-29T19:00:00Z",
        )
        .expect("dto")
    }

    #[test]
    fn aut346_s1_seals_literal_model_and_provider() {
        let state = json!({
            "execution_id": "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
            "phase_reports": [{
                "runtime_response": {
                    "data": {"usage": {"input_tokens": 9, "output_tokens": 1, "model": "composer-2.5", "provider": "cursor"}}
                }
            }]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.source, sddia_io::LlmUsageSourceDto::ProviderReported);
        assert_eq!(dto.llm_usage.model.as_deref(), Some("composer-2.5"));
        assert_eq!(dto.llm_usage.provider.as_deref(), Some("cursor"));
    }

    #[test]
    fn aut346_s2_seals_cli_model_and_adapter_provider() {
        let state = json!({
            "execution_id": "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
            "phase_reports": [{
                "runtime_response": {
                    "data": {"usage": {"input_tokens": 11, "model": "cli-verified-model", "provider": "cursor"}}
                }
            }]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.model.as_deref(), Some("cli-verified-model"));
        assert_eq!(dto.llm_usage.provider.as_deref(), Some("cursor"));
    }

    #[test]
    fn aut346_s3_does_not_copy_local_resolved_model() {
        let state = json!({
            "execution_id": "cccccccc-cccc-4ccc-8ccc-cccccccccccc",
            "resolved_model": "composer-2.5",
            "phase_reports": [{
                "resolved_model": "composer-2.5",
                "llm_provider": "antigravity",
                "runtime_response": {
                    "data": {
                        "resolved_model": "composer-2.5",
                        "backend": "cli",
                        "usage": {"input_tokens": 156136, "output_tokens": 23128, "cached_tokens": 1509632}
                    }
                }
            }]
        });
        let (u, _, _) = provider_usage_from_state(&state);
        let usage = u.expect("usage");
        assert!(usage.get("model").is_none());
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.input_tokens, Some(156136));
        assert!(dto.llm_usage.model.is_none());
        assert_ne!(dto.llm_usage.model.as_deref(), Some("composer-2.5"));
    }

    #[test]
    fn aut346_s4_omits_pair_without_adapter_evidence() {
        let state = json!({
            "execution_id": "dddddddd-dddd-4ddd-8ddd-dddddddddddd",
            "phase_reports": [{
                "runtime_response": {
                    "data": {
                        "backend": "mock",
                        "resolved_model": "composer-2.5",
                        "usage": {"input_tokens": 4, "output_tokens": 1}
                    }
                }
            }]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.source, sddia_io::LlmUsageSourceDto::ProviderReported);
        assert!(dto.llm_usage.model.is_none());
        assert!(dto.llm_usage.provider.is_none());
    }

    #[test]
    fn aut379_homogeneous_keeps_flat_pair() {
        let state = json!({
            "execution_id": "eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee",
            "phase_reports": [
                {"phase_name": "design", "runtime_response": {"data": {"usage": {"input_tokens": 3, "provider": "cursor", "model": "grok"}}}},
                {"phase_name": "argos", "runtime_response": {"data": {"usage": {"input_tokens": 7, "provider": "cursor", "model": "grok"}}}}
            ]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.provider.as_deref(), Some("cursor"));
        assert_eq!(dto.llm_usage.model.as_deref(), Some("grok"));
        assert_eq!(dto.llm_usage.input_tokens, Some(10));
        assert_eq!(dto.llm_usage.by_phase.len(), 2);
    }

    #[test]
    fn aut379_heterogeneous_omits_flat_pair() {
        let state = json!({
            "execution_id": "ffffffff-ffff-4fff-8fff-ffffffffffff",
            "phase_reports": [
                {"phase_name": "a", "runtime_response": {"data": {"usage": {"input_tokens": 1, "provider": "p1", "model": "m1"}}}},
                {"phase_name": "b", "runtime_response": {"data": {"usage": {"input_tokens": 2, "provider": "p2", "model": "m2"}}}}
            ]
        });
        let dto = dto_from_state(&state);
        assert!(dto.llm_usage.provider.is_none());
        assert!(dto.llm_usage.model.is_none());
        assert_eq!(dto.llm_usage.input_tokens, Some(3));
        assert_eq!(dto.llm_usage.by_phase.len(), 2);
    }

    #[test]
    fn aut379_heterogeneous_phases_persist_breakdown() {
        let state = json!({
            "execution_id": "10101010-1010-4010-8010-101010101010",
            "phase_reports": [
                {"phase_name": "a", "runtime_response": {"data": {"usage": {"input_tokens": 10, "output_tokens": 1, "provider": "cursor", "model": "m1"}}}},
                {"phase_name": "b", "runtime_response": {"data": {"usage": {"input_tokens": 4, "output_tokens": 2, "provider": "openai", "model": "m2"}}}}
            ]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.by_phase[0].phase, "a");
        assert_eq!(dto.llm_usage.by_phase[0].input_tokens, Some(10));
        assert_eq!(dto.llm_usage.by_phase[1].phase, "b");
        assert_eq!(dto.llm_usage.by_phase[1].input_tokens, Some(4));
    }

    #[test]
    fn aut379_mixed_one_pair_and_phase_without_identity() {
        let state = json!({
            "execution_id": "20202020-2020-4020-8020-202020202020",
            "phase_reports": [
                {"phase_name": "x", "runtime_response": {"data": {"usage": {"input_tokens": 5, "provider": "cursor", "model": "solo"}}}},
                {"phase_name": "y", "runtime_response": {"data": {"usage": {"input_tokens": 8}}}}
            ]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.provider.as_deref(), Some("cursor"));
        assert_eq!(dto.llm_usage.model.as_deref(), Some("solo"));
        assert_eq!(dto.llm_usage.by_phase.len(), 2);
        assert!(dto.llm_usage.by_phase[1].provider.is_none());
        assert!(dto.llm_usage.by_phase[1].model.is_none());
    }

    #[test]
    fn aut379_extracts_result_usage_antigravity() {
        let state = json!({
            "execution_id": "30303030-3030-4030-8030-303030303030",
            "phase_reports": [{
                "phase_name": "run",
                "runtime_response": {
                    "result": {
                        "usage": {"input_tokens": 12, "output_tokens": 3},
                        "telemetry_receipt": {"provider": "antigravity-cli-executor", "llm_model": "gemini-test"}
                    }
                }
            }]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.source, sddia_io::LlmUsageSourceDto::ProviderReported);
        assert_eq!(dto.llm_usage.input_tokens, Some(12));
        assert_eq!(dto.llm_usage.provider.as_deref(), Some("antigravity-cli-executor"));
        assert_eq!(dto.llm_usage.model.as_deref(), Some("gemini-test"));
    }

    #[test]
    fn aut379_extracts_data_usage_and_result_data_usage() {
        let s1 = json!({
            "execution_id": "40404040-4040-4040-8040-404040404040",
            "phase_reports": [{"runtime_response": {"data": {"usage": {"input_tokens": 1}}}}]
        });
        let s2 = json!({
            "execution_id": "50505050-5050-4050-8050-505050505050",
            "phase_reports": [{"runtime_response": {"result": {"data": {"usage": {"input_tokens": 2}}}}}]
        });
        assert_eq!(
            dto_from_state(&s1).llm_usage.input_tokens,
            Some(1)
        );
        assert_eq!(
            dto_from_state(&s2).llm_usage.input_tokens,
            Some(2)
        );
    }

    #[test]
    fn aut379_empty_agy_usage_object_ignored() {
        let state = json!({
            "execution_id": "60606060-6060-4060-8060-606060606060",
            "phase_reports": [{
                "runtime_response": {"result": {"usage": {}}}
            }]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.source, sddia_io::LlmUsageSourceDto::Unavailable);
        assert!(dto.llm_usage.by_phase.is_empty());
    }

    #[test]
    fn aut379_historical_deserialize_without_by_phase() {
        let legacy = json!({
            "source": "provider_reported",
            "input_tokens": 1,
            "model": "m",
            "provider": "p"
        });
        let parsed: sddia_io::LlmUsageDto = serde_json::from_value(legacy).expect("legacy");
        assert!(parsed.by_phase.is_empty());
        let wire = serde_json::to_value(&parsed).expect("wire");
        assert!(wire.get("by_phase").is_none());
    }
}
