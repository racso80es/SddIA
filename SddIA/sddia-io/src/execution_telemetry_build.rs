//! Builder puro ProcessExecutionTelemetry (AUT-163).

use crate::execution_telemetry_contracts::{
    map_friction_code, normalize_friction_prose, FrictionCodeDto, FrictionCodeEntryDto, LlmUsageDto,
    PhaseTelemetryDto, ProcessExecutionStatusDto, ProcessExecutionTelemetryDto,
};
use serde_json::Value;

const CODE_KEYS: &[&str] = &[
    "friction_id",
    "cerbero_di_code",
    "cerbero_envelope_di_code",
    "di_gate_code",
    "di_resolve_code",
    "error_code",
    "failed_phase_code",
];

fn trim_friction_token(token: &str) -> &str {
    token.trim_matches(|c: char| {
        matches!(
            c,
            '"' | '\'' | ',' | ';' | ')' | '(' | '[' | ']' | '`' | '.'
        )
    })
}

fn normalize_friction_raw_message(message: &str) -> Option<String> {
    let n = normalize_friction_prose(message);
    if n.is_empty() {
        return None;
    }
    let raw = if map_friction_code(&n).code != FrictionCodeDto::Unclassified {
        n.clone()
    } else {
        let mut extracted = None;
        for token in n.split_whitespace() {
            let tok = trim_friction_token(token);
            if tok.is_empty() {
                continue;
            }
            if map_friction_code(tok).code != FrictionCodeDto::Unclassified {
                extracted = Some(tok.to_string());
                break;
            }
        }
        extracted.unwrap_or(n)
    };
    Some(raw)
}

fn phase_name_of(report: &Value) -> String {
    report
        .get("phase_name")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

fn extract_raw_codes(report: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for key in CODE_KEYS {
        if let Some(s) = report.get(*key).and_then(|v| v.as_str()) {
            let t = s.trim();
            if !t.is_empty() {
                out.push(t.to_string());
            }
        }
    }
    if let Some(s) = report.get("message").and_then(|v| v.as_str()) {
        let t = s.trim();
        if !t.is_empty() && report_status(report) == "blocked" {
            if let Some(raw) = normalize_friction_raw_message(t) {
                out.push(raw);
            }
        }
    }
    out
}

fn report_status(report: &Value) -> &str {
    report.get("status").and_then(|v| v.as_str()).unwrap_or("")
}

fn report_fail_soft(report: &Value) -> bool {
    report
        .get("fail_soft")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn map_phase_status(report: &Value) -> ProcessExecutionStatusDto {
    let reason = report.get("reason").and_then(|v| v.as_str()).unwrap_or("");
    if reason == "stop_after" {
        return ProcessExecutionStatusDto::StoppedAfter;
    }
    if reason == "prior_agent_phase_not_executed" {
        return ProcessExecutionStatusDto::AwaitingAgents;
    }
    match report_status(report) {
        "blocked" => ProcessExecutionStatusDto::Blocked,
        "failed" => ProcessExecutionStatusDto::Failed,
        "awaiting_agents" | "awaiting" | "simulated" => ProcessExecutionStatusDto::AwaitingAgents,
        _ => ProcessExecutionStatusDto::Completed,
    }
}

fn optional_string(report: &Value, key: &str) -> Option<String> {
    report
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn optional_i64(report: &Value, key: &str) -> Option<i64> {
    report.get(key).and_then(|v| v.as_i64())
}

pub fn project_phase_telemetry(report: &Value) -> PhaseTelemetryDto {
    let raw_codes = extract_raw_codes(report);
    let friction_code = raw_codes
        .first()
        .map(|r| map_friction_code(r.as_str()));
    PhaseTelemetryDto {
        phase_name: phase_name_of(report),
        status: map_phase_status(report),
        started_at_utc: optional_string(report, "started_at_utc")
            .or_else(|| optional_string(report, "started_at")),
        finished_at_utc: optional_string(report, "finished_at_utc")
            .or_else(|| optional_string(report, "finished_at")),
        duration_ms: optional_i64(report, "duration_ms").or_else(|| optional_i64(report, "elapsed_ms")),
        reason: optional_string(report, "reason"),
        friction_code,
    }
}

pub fn collect_friction_codes(phase_reports: &[Value], state: &Value) -> Vec<FrictionCodeEntryDto> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    let mut push_raw = |raw: String| {
        if seen.insert(raw.clone()) {
            out.push(map_friction_code(raw.as_str()));
        }
    };

    for report in phase_reports {
        for raw in extract_raw_codes(report) {
            push_raw(raw);
        }
    }
    if let Some(fp) = state.get("failed_phase_code").and_then(|v| v.as_str()) {
        push_raw(fp.trim().to_string());
    }
    out
}

/// Deriva status global (L-STATUS) — precedencia cerrada; sin duplicar `aggregate_execution_terminal`.
pub fn derive_process_execution_status(
    phase_reports: &[Value],
    state: &Value,
) -> ProcessExecutionStatusDto {
    for report in phase_reports {
        if report_fail_soft(report) {
            continue;
        }
        let st = report_status(report);
        if st == "failed" {
            return ProcessExecutionStatusDto::Failed;
        }
        if st == "blocked" {
            return ProcessExecutionStatusDto::Blocked;
        }
    }
    if state.get("argos_verdict") == Some(&Value::String("block".into())) {
        return ProcessExecutionStatusDto::Blocked;
    }
    for report in phase_reports {
        if report_fail_soft(report) {
            continue;
        }
        if map_phase_status(report) == ProcessExecutionStatusDto::AwaitingAgents {
            return ProcessExecutionStatusDto::AwaitingAgents;
        }
    }
    if phase_reports.iter().any(|p| {
        p.get("reason").and_then(|v| v.as_str()) == Some("stop_after")
    }) {
        return ProcessExecutionStatusDto::StoppedAfter;
    }
    ProcessExecutionStatusDto::Completed
}

pub struct BuildProcessExecutionTelemetryArgs<'a> {
    pub event_id: &'a str,
    pub execution_id: &'a str,
    pub correlation_id: Option<String>,
    pub tracker_ref: Option<String>,
    pub process_name: &'a str,
    pub started_at_utc: String,
    pub finished_at_utc: String,
    pub duration_ms: i64,
    pub exit_code: i32,
    pub phase_reports: &'a [Value],
    pub state: &'a Value,
    pub llm_usage: LlmUsageDto,
}

pub fn build_process_execution_telemetry(
    args: BuildProcessExecutionTelemetryArgs<'_>,
) -> ProcessExecutionTelemetryDto {
    let status = derive_process_execution_status(args.phase_reports, args.state);
    let phases: Vec<PhaseTelemetryDto> = args
        .phase_reports
        .iter()
        .map(project_phase_telemetry)
        .collect();
    let friction_codes = collect_friction_codes(args.phase_reports, args.state);

    ProcessExecutionTelemetryDto {
        event_id: args.event_id.to_string(),
        execution_id: args.execution_id.to_string(),
        correlation_id: args.correlation_id,
        tracker_ref: args.tracker_ref,
        process_name: args.process_name.to_string(),
        started_at_utc: args.started_at_utc,
        finished_at_utc: args.finished_at_utc,
        duration_ms: args.duration_ms,
        exit_code: args.exit_code,
        status,
        phases,
        friction_codes,
        llm_usage: args.llm_usage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution_telemetry_contracts::{
        build_llm_usage_from_provider, FrictionCodeDto, LlmUsageSourceDto,
    };
    use serde_json::json;

    const P1: &str = "Veredicto: **blocked**.";
    const P3: &str = "- **Bloqueos (`NO_APTO`, BF-1…BF-7):** (1) las 3 acciones omiten";
    const P6: &str = " - `BF-3R` (`AC-4`) y `BF-4R` (`AC-5`): `cerbero_di_rbac.rs` duplica";

    #[test]
    fn derive_stop_after_global_status() {
        let reports = vec![
            json!({"phase_name": "A", "status": "executed"}),
            json!({"phase_name": "B", "status": "skipped", "reason": "stop_after"}),
        ];
        assert_eq!(
            derive_process_execution_status(&reports, &json!({})),
            ProcessExecutionStatusDto::StoppedAfter
        );
    }

    #[test]
    fn phase_maps_stop_after_status() {
        let p = project_phase_telemetry(&json!({
            "phase_name": "Ejecución",
            "status": "skipped",
            "reason": "stop_after"
        }));
        assert_eq!(p.status, ProcessExecutionStatusDto::StoppedAfter);
    }

    #[test]
    fn aut232_phase_maps_simulated_to_awaiting_agents() {
        let p = project_phase_telemetry(&json!({
            "phase_name": "Ejecución",
            "status": "simulated"
        }));
        assert_eq!(p.status, ProcessExecutionStatusDto::AwaitingAgents);
    }

    #[test]
    fn aut232_phase_maps_awaiting_agents_status() {
        let p = project_phase_telemetry(&json!({
            "phase_name": "Diseño",
            "status": "awaiting_agents"
        }));
        assert_eq!(p.status, ProcessExecutionStatusDto::AwaitingAgents);
    }

    #[test]
    fn aut232_skipped_prior_agent_maps_awaiting_agents() {
        let p = project_phase_telemetry(&json!({
            "phase_name": "Verificación",
            "status": "skipped",
            "reason": "prior_agent_phase_not_executed"
        }));
        assert_eq!(p.status, ProcessExecutionStatusDto::AwaitingAgents);
    }

    #[test]
    fn aut232_skipped_forge_neutral_stays_completed() {
        let p = project_phase_telemetry(&json!({
            "phase_name": "Forja",
            "status": "skipped",
            "reason": "forge_already_present"
        }));
        assert_eq!(p.status, ProcessExecutionStatusDto::Completed);
    }

    #[test]
    fn aut232_derive_global_awaiting_agents_not_completed() {
        let reports = vec![
            json!({"phase_name": "A", "status": "executed"}),
            json!({"phase_name": "B", "status": "simulated"}),
            json!({"phase_name": "C", "status": "skipped", "reason": "prior_agent_phase_not_executed"}),
        ];
        assert_eq!(
            derive_process_execution_status(&reports, &json!({})),
            ProcessExecutionStatusDto::AwaitingAgents
        );
    }

    #[test]
    fn aut232_derive_failed_beats_simulated() {
        let reports = vec![
            json!({"phase_name": "A", "status": "failed", "error_code": "ERR_PROVIDER_UNATTENDED_UNSUPPORTED"}),
            json!({"phase_name": "B", "status": "simulated"}),
        ];
        assert_eq!(
            derive_process_execution_status(&reports, &json!({})),
            ProcessExecutionStatusDto::Failed
        );
    }

    #[test]
    fn build_includes_friction_dedup() {
        let reports = vec![json!({
            "phase_name": "X",
            "status": "failed",
            "error_code": "loop_detected"
        })];
        let dto = build_process_execution_telemetry(BuildProcessExecutionTelemetryArgs {
            event_id: "e1",
            execution_id: "ex1",
            correlation_id: None,
            tracker_ref: Some("AUT-163".into()),
            process_name: "feature",
            started_at_utc: "2026-01-01T00:00:00Z".into(),
            finished_at_utc: "2026-01-01T00:01:00Z".into(),
            duration_ms: 60_000,
            exit_code: 0,
            phase_reports: &reports,
            state: &json!({}),
            llm_usage: build_llm_usage_from_provider(None, None),
        });
        assert_eq!(dto.friction_codes.len(), 1);
        assert_eq!(dto.friction_codes[0].code, FrictionCodeDto::ProcessFracturedLoop);
        assert_eq!(dto.llm_usage.source, LlmUsageSourceDto::Unavailable);
    }

    #[test]
    fn aut365_builder_blocked_message_normalized_raw_code() {
        for (msg, expected) in [
            (P1, FrictionCodeDto::AgentVerdictBlocked),
            (P3, FrictionCodeDto::AgentVerdictBlocked),
            (P6, FrictionCodeDto::AgentVerdictBlocked),
        ] {
            let phase = project_phase_telemetry(&json!({
                "phase_name": "Verificación",
                "status": "blocked",
                "message": msg,
            }));
            let fc = phase.friction_code.expect("friction");
            assert_eq!(fc.code, expected);
            assert!(!fc.raw_code.contains("**"));
            assert!(!fc.raw_code.contains('`'));
            assert!(fc.raw_code.chars().count() <= 200);
        }
        let p1 = project_phase_telemetry(&json!({
            "phase_name": "V",
            "status": "blocked",
            "message": P1,
        }));
        assert_eq!(p1.friction_code.unwrap().raw_code, "Veredicto: blocked.");
    }

    #[test]
    fn aut365_builder_extracts_canonical_token_from_prose() {
        let msg = "Fase bloqueada por HEADLESS_SHELL_DENIED tras reintento";
        let phase = project_phase_telemetry(&json!({
            "phase_name": "Ejecución",
            "status": "blocked",
            "message": msg,
        }));
        let fc = phase.friction_code.expect("fc");
        assert_eq!(fc.code, FrictionCodeDto::HeadlessShellDenied);
        assert_eq!(fc.raw_code, "HEADLESS_SHELL_DENIED");
    }

    #[test]
    fn aut365_builder_dedups_typographic_variants() {
        let reports = vec![
            json!({"phase_name": "A", "status": "blocked", "message": P1}),
            json!({"phase_name": "B", "status": "blocked", "message": "Veredicto: blocked."}),
        ];
        let codes = collect_friction_codes(&reports, &json!({}));
        assert_eq!(codes.len(), 1);
        assert_eq!(codes[0].code, FrictionCodeDto::AgentVerdictBlocked);
    }

    #[test]
    fn aut365_builder_non_blocked_message_ignored() {
        let phase = project_phase_telemetry(&json!({
            "phase_name": "Ejecución",
            "status": "executed",
            "message": P1,
        }));
        assert!(phase.friction_code.is_none());
    }

    #[test]
    fn aut386_structured_friction_id_before_blocked_message_prose() {
        let phase = project_phase_telemetry(&json!({
            "phase_name": "doc_closure",
            "status": "blocked",
            "friction_id": "apto_coherence_v2_narrative_integrity",
            "message": "Veredicto: **blocked** por ruido narrativo",
        }));
        let fc = phase.friction_code.expect("friction");
        assert_eq!(fc.code, FrictionCodeDto::DocCoherence);
        assert_eq!(fc.raw_code, "apto_coherence_v2_narrative_integrity");
    }

    #[test]
    fn aut386_blocked_message_narrative_integrity_fallback_when_no_friction_id() {
        let raw = "plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256";
        let phase = project_phase_telemetry(&json!({
            "phase_name": "doc_closure",
            "status": "blocked",
            "message": raw,
        }));
        let fc = phase.friction_code.expect("friction");
        assert_eq!(fc.code, FrictionCodeDto::DocCoherence);
        assert_eq!(fc.raw_code, raw);
    }
}
