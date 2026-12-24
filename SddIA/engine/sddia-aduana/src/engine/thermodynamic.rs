//! Peaje Termodinámico — emisión fractal fail-soft (D3.13).

use super::fractal_dirs::load_fractal_dirs;
use crate::engine::ports;
use chrono::Utc;
use serde_json::{json, Value};
use std::path::Path;
use uuid::Uuid;

fn iso_now() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

const LIFECYCLE_PROCESSES: &[&str] = &[
    "bug-fix",
    "feature",
    "refactorization",
    "pull-request-review",
];

fn is_detached_child_run() -> bool {
    std::env::var("SDDIA_DETACHED_EXECUTION_ID")
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false)
}

fn env_truthy(key: &str) -> bool {
    std::env::var(key)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

fn truthy_flag(v: &Value, key: &str) -> bool {
    match v.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => matches!(s.to_lowercase().as_str(), "true" | "1" | "yes" | "on"),
        _ => false,
    }
}

fn first_nonempty(vals: &[Option<&str>]) -> Option<String> {
    vals.iter()
        .flatten()
        .map(|s| s.trim())
        .find(|s| !s.is_empty())
        .map(str::to_string)
}

/// ADU-CA13: branch desde source_branch | pr_branch | branch (inputs o state).
pub(crate) fn pec_branch_from_context(state: &Value, inputs: &Value) -> Option<String> {
    first_nonempty(&[
        inputs.get("source_branch").and_then(|v| v.as_str()),
        inputs.get("pr_branch").and_then(|v| v.as_str()),
        inputs.get("branch").and_then(|v| v.as_str()),
        state.get("source_branch").and_then(|v| v.as_str()),
        state.get("pr_branch").and_then(|v| v.as_str()),
        state.get("branch_name").and_then(|v| v.as_str()),
    ])
}

/// ADU-CA13 §3.6: una sola notice — higiene > merge_huérfano > merge ya materializado.
pub(crate) fn pec_notice_from_context(state: &Value, inputs: &Value) -> Option<String> {
    if let Some(hf) = state.get("hygiene_failure") {
        let branch = hf
            .get("survived_branch")
            .and_then(|v| v.as_str())
            .unwrap_or("?");
        let cause = hf
            .get("operations")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                arr.iter()
                    .find(|op| op.get("ok") == Some(&json!(false)))
                    .and_then(|op| op.get("error").and_then(|v| v.as_str()))
            })
            .unwrap_or("hygiene incompleta");
        let cause_short: String = cause.chars().take(80).collect();
        return Some(format!("hygiene incompleta ({branch}): {cause_short}"));
    }
    if state.get("orphan_merge").and_then(|v| v.as_bool()) == Some(true) {
        return Some("merge_huérfano".into());
    }
    if truthy_flag(inputs, "merge_already_done")
        || state.get("merge_already_done").and_then(|v| v.as_bool()) == Some(true)
    {
        return Some("merge ya materializado".into());
    }
    None
}

fn project_pec_operator_fields(payload: &mut Value, state: &Value, inputs: &Value) {
    if let Some(branch) = pec_branch_from_context(state, inputs) {
        payload["branch"] = json!(branch);
    }
    if let Some(url) = first_nonempty(&[
        inputs.get("pr_url").and_then(|v| v.as_str()),
        state.get("pr_url").and_then(|v| v.as_str()),
    ]) {
        payload["pr_url"] = json!(url);
    }
    if let Some(notice) = pec_notice_from_context(state, inputs) {
        payload["notice"] = json!(notice);
    }
}

/// Deriva `cycle_phase` desde `phase_reports` (laudo L5 kalma2-full-cycle).
/// Solo aplica a procesos de ciclo de vida; resto → None (compat bridge).
pub fn derive_cycle_phase(process_name: &str, phase_reports: Option<&Value>) -> Option<&'static str> {
    if !LIFECYCLE_PROCESSES.contains(&process_name) {
        return None;
    }
    let Some(arr) = phase_reports.and_then(|v| v.as_array()) else {
        return Some("completed");
    };
    let mut has_awaiting = false;
    let mut has_simulated = false;
    let mut has_stop_after = false;
    for p in arr {
        let st = p.get("status").and_then(|v| v.as_str()).unwrap_or("");
        let reason = p.get("reason").and_then(|v| v.as_str()).unwrap_or("");
        if reason == "stop_after" {
            has_stop_after = true;
        }
        if matches!(st, "awaiting" | "awaiting_agents") {
            has_awaiting = true;
        } else if st == "simulated" {
            has_simulated = true;
        }
    }
    if has_awaiting || has_stop_after {
        Some("awaiting_agents")
    } else if has_simulated {
        Some("initialized")
    } else {
        Some("completed")
    }
}

pub(crate) fn survival_cycle_phase(
    process_name: &str,
    phase_reports: Option<&Value>,
    success: bool,
) -> Option<&'static str> {
    if !success && LIFECYCLE_PROCESSES.contains(&process_name) {
        return Some("failed");
    }
    derive_cycle_phase(process_name, phase_reports)
}

fn phase_reports_lab_skip_closure(phase_reports: Option<&Value>) -> bool {
    let Some(arr) = phase_reports.and_then(|v| v.as_array()) else {
        return false;
    };
    arr.iter().any(|p| {
        let reason = p.get("reason").and_then(|v| v.as_str()).unwrap_or("");
        reason.contains("SDDIA_LAB_SKIP_PBI_ARCHIVE")
            || reason.contains("SDDIA_LAB_SKIP_DELIVERY_CLOSE")
    })
}

/// `lab_hollow` en REF: lab-skip de cierre (env o reason en phase_reports), no cycle_phase.
pub(crate) fn is_lab_hollow_sample(
    process_name: &str,
    _cycle_phase: Option<&str>,
    success: bool,
    lab_skip_closure: bool,
) -> bool {
    success && LIFECYCLE_PROCESSES.contains(&process_name) && lab_skip_closure
}

pub fn run(
    repo: &Path,
    process_name: &str,
    state: &Value,
    process_inputs: &Value,
    exit_code: i32,
    duration_ms: i64,
    success: bool,
) -> Value {
    let (tele_dir, orch_dir, _, _) = load_fractal_dirs(repo);

    let asset_id = state
        .get("asset_id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let execution_id = state.get("execution_id").and_then(|v| v.as_str());
    let workspace_path = state
        .get("workspace_path")
        .or_else(|| state.get("workspace").and_then(|w| w.get("workspace_path")))
        .and_then(|v| v.as_str());
    let persist_ref = process_inputs.get("persist_ref").and_then(|v| v.as_str());
    let correlation_id = process_inputs
        .get("correlation_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let mut result = json!({
        "asset_id": asset_id,
        "duration_ms": duration_ms,
        "exit_code": exit_code,
    });

    if std::env::var("SDDIA_CHAOS_SIMULATE_TELEMETRY_IO_FAIL")
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false)
    {
        result["telemetry_io_failed"] = json!(true);
        result["telemetry_error"] = json!("chaos lab: simulated telemetry I/O failure");
    } else {
        let telemetry_id = Uuid::new_v4().to_string();
        let mut payload = json!({
            "asset_id": asset_id,
            "exit_code": exit_code,
            "duration_ms": duration_ms,
            "process_name": process_name,
        });
        if let Some(eid) = execution_id {
            payload["execution_id"] = json!(eid);
        }
        if let Some(ws) = workspace_path {
            payload["workspace_path"] = json!(ws);
        }
        let phase_reports = state.get("phase_reports");
        let cycle = survival_cycle_phase(process_name, phase_reports, success);
        if let Some(phase) = cycle {
            payload["cycle_phase"] = json!(phase);
        }
        let lab_skip_closure = env_truthy("SDDIA_LAB_SKIP_PBI_ARCHIVE")
            || env_truthy("SDDIA_LAB_SKIP_DELIVERY_CLOSE")
            || phase_reports_lab_skip_closure(phase_reports);
        if is_lab_hollow_sample(process_name, cycle, success, lab_skip_closure) {
            payload["lab_hollow"] = json!(true);
        }
        // L-PPR-DETACH-SURVIVAL: hijo foreground post-CLI-detach; KO no envenena Radamanto.
        if is_detached_child_run() {
            payload["detached_child"] = json!(true);
        }
        // CA5 / EV-AUD-005: telemetría refleja fase causal (mismo agregador que envelope/PEC).
        if !success {
            if let Some(arr) = state.get("phase_reports").and_then(|v| v.as_array()) {
                if let Some(fp) = ports::ports().aggregate_failed_phase(arr, state) {
                    payload["failed_phase"] = json!(fp.phase_name);
                    if let Some(ref code) = fp.code {
                        payload["failed_phase_code"] = json!(code);
                    }
                    if let Some(ref err) = fp.error {
                        payload["failed_phase_error"] = json!(err);
                    }
                }
            }
        }
        ports::ports().attach_telemetry_receipt(&mut payload, state);
        let finished_at = iso_now();
        if !is_exempt(process_name) {
            if let Some(eid) = execution_id {
                if let Some(dto) = super::execution_telemetry_peaje::build_peaje_execution_telemetry(
                    repo,
                    &telemetry_id,
                    process_name,
                    state,
                    process_inputs,
                    exit_code,
                    duration_ms,
                    &finished_at,
                ) {
                    super::execution_telemetry_peaje::attach_execution_telemetry_to_payload(
                        &mut payload,
                        &dto,
                    );
                    if let Some(err) = super::execution_telemetry_peaje::maybe_persist_execution_telemetry_ledger(
                        repo,
                        eid,
                        &dto,
                    ) {
                        result["execution_telemetry_ledger_error"] = json!(err);
                    }
                }
            }
        }
        let telemetry_event = json!({
            "event_id": telemetry_id,
            "event_type": "Raw_Execution_Finished",
            "event_family": "telemetry",
            "timestamp": finished_at,
            "emitter_agent": "execute-process",
            "payload": payload,
            "delivery_state": {},
        });
        match ports::ports().write_fractal_event(repo, &telemetry_event, &tele_dir) {
            Ok(seal) => {
                result["telemetry"] = seal;
            }
            Err(e) => {
                result["telemetry_error"] = json!(e);
                result["telemetry_io_failed"] = json!(true);
                eprintln!("[THERMODYNAMIC-TOLL-EMERGENCY] process={process_name} channel=telemetry: {e}");
            }
        }
    }

    // PEC: éxito (legado) o fallo con correlation_id (lazo Kalma2 — evita 404/timeout ciego).
    let ws = workspace_path
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let emit_pec = (success && (ws.is_some() || correlation_id.is_some()))
        || (!success && correlation_id.is_some());
    if emit_pec {
        let orch_id = Uuid::new_v4().to_string();
        let phase_reports = state.get("phase_reports");
        let phase_count = phase_reports.and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0);
        let pec_status = if success { "success" } else { "failed" };
        let mut payload = json!({
            "asset_id": asset_id,
            "process_name": process_name,
            "status": pec_status,
            "exit_code": exit_code,
        });
        if let Some(ref path) = ws {
            payload["workspace_path"] = json!(path);
        }
        if let Some(eid) = execution_id {
            payload["execution_id"] = json!(eid);
        }
        if phase_count > 0 {
            payload["phase_count"] = json!(phase_count);
        }
        if let Some(pr) = persist_ref {
            payload["persist_ref"] = json!(pr);
        }
        if let Some(ref cid) = correlation_id {
            payload["correlation_id"] = json!(cid);
        }
        if success {
            if let Some(phase) = derive_cycle_phase(process_name, phase_reports) {
                payload["cycle_phase"] = json!(phase);
            }
        } else {
            payload["cycle_phase"] = json!("failed");
            // CA5 / EV-AUD-005: espejo de fase causal en PEC (mismo veredicto que envelope).
            if let Some(arr) = phase_reports.and_then(|v| v.as_array()) {
                if let Some(fp) = ports::ports().aggregate_failed_phase(arr, state) {
                    payload["failed_phase"] = json!(fp.phase_name);
                    if let Some(ref code) = fp.code {
                        payload["failed_phase_code"] = json!(code);
                    }
                    if let Some(ref err) = fp.error {
                        payload["failed_phase_error"] = json!(err);
                    }
                }
            }
        }
        // ADU-CA13: proyección branch/pr_url/notice para humanizador Telegram.
        project_pec_operator_fields(&mut payload, state, process_inputs);
        let orch_event = json!({
            "event_id": orch_id,
            "event_type": "Process_Execution_Completed",
            "event_family": "orchestration",
            "timestamp": iso_now(),
            "emitter_agent": "execute-process",
            "payload": payload,
            "delivery_state": {},
        });
        match ports::ports().write_fractal_event(repo, &orch_event, &orch_dir) {
            Ok(seal) => {
                result["orchestration"] = seal;
            }
            Err(e) => {
                result["orchestration_error"] = json!(e);
                result["orchestration_io_failed"] = json!(true);
                eprintln!("[THERMODYNAMIC-TOLL-EMERGENCY] process={process_name} channel=orchestration: {e}");
            }
        }
    }

    ports::ports().maybe_record_friction_on_failure(
        repo,
        process_name,
        process_inputs,
        state,
        success,
        exit_code,
    );

    let peaje = ports::ports().maybe_record_process_peaje(
        repo,
        process_name,
        process_inputs,
        state,
        success,
        exit_code,
    );
    if !peaje.is_null() {
        result["llm_process_peaje"] = peaje;
    }

    result
}

/// Emite PEC temprano post-dispatch (TQM → hijo lifecycle) para sondeo Kalma2.
/// `cycle_phase=awaiting_agents`: el hijo ya arrancó; el UI no debe congelarse en `initialized`.
pub fn emit_initialized_pec(
    repo: &Path,
    process_name: &str,
    correlation_id: &str,
) -> Result<Value, String> {
    let (_, orch_dir, _, _) = load_fractal_dirs(repo);
    let orch_id = Uuid::new_v4().to_string();
    let payload = json!({
        "process_name": process_name,
        "status": "success",
        "correlation_id": correlation_id,
        "cycle_phase": "awaiting_agents",
        "emitter_hint": "task-queue-manager-early-pec",
    });
    let orch_event = json!({
        "event_id": orch_id,
        "event_type": "Process_Execution_Completed",
        "event_family": "orchestration",
        "timestamp": iso_now(),
        "emitter_agent": "task-queue-manager",
        "payload": payload,
        "delivery_state": {},
    });
    ports::ports().write_fractal_event(repo, &orch_event, &orch_dir)
}

const THERMODYNAMIC_EXEMPT: &[&str] = &[
    "route-domain-event",
    "route-telemetry",
    "route-orchestration",
    "route-domain",
    "telemetry-batch-stub",
    "radamanto-batch",
    "memory-evolution-ingest",
    "cerbero-governance-react",
    "fix-tool-process",
    "kalma2-interact",
];

pub fn is_exempt(process_name: &str) -> bool {
    THERMODYNAMIC_EXEMPT.contains(&process_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attach_receipt_from_state_to_ref_payload() {
        use super::super::ports::{self, test_ports::TestAduanaPorts};
        use std::sync::Arc;
        ports::install_ports_for_test(Arc::new(TestAduanaPorts::default()));
        let state = json!({
            "telemetry_receipts": [
                {"prompt_tokens": 4, "completion_tokens": 2, "provider_latency_ms": 50, "cognitive-degraded": false, "capsule_id": "skill:mayeuta-llm"}
            ]
        });
        let mut payload = json!({"asset_id": "x", "exit_code": 0, "duration_ms": 1, "process_name": "feature"});
        ports::ports().attach_telemetry_receipt(&mut payload, &state);
        assert_eq!(payload["telemetry_receipt"]["prompt_tokens"], 4);
        assert_eq!(payload["capsule_id"], "skill:mayeuta-llm");
    }

    #[test]
    fn derive_initialized_when_simulated() {
        let reports = json!([
            {"phase_name": "Inicialización", "status": "executed"},
            {"phase_name": "Diseño", "status": "simulated"},
            {"phase_name": "Cierre", "status": "skipped"}
        ]);
        assert_eq!(
            derive_cycle_phase("bug-fix", Some(&reports)),
            Some("initialized")
        );
    }

    #[test]
    fn derive_awaiting_agents_priority() {
        let reports = json!([
            {"status": "simulated"},
            {"status": "awaiting_agents"}
        ]);
        assert_eq!(
            derive_cycle_phase("feature", Some(&reports)),
            Some("awaiting_agents")
        );
    }

    #[test]
    fn derive_completed_without_simulated() {
        let reports = json!([
            {"status": "executed"},
            {"status": "skipped"}
        ]);
        assert_eq!(
            derive_cycle_phase("bug-fix", Some(&reports)),
            Some("completed")
        );
    }

    #[test]
    fn derive_stop_after_is_awaiting_not_completed() {
        let reports = json!([
            {"phase_name": "Diseño del fix", "status": "executed"},
            {"phase_name": "Ejecución", "status": "skipped", "reason": "stop_after"}
        ]);
        assert_eq!(
            derive_cycle_phase("bug-fix", Some(&reports)),
            Some("awaiting_agents")
        );
        assert_eq!(
            survival_cycle_phase("bug-fix", Some(&reports), true),
            Some("awaiting_agents")
        );
    }

    #[test]
    fn derive_none_for_non_lifecycle() {
        let reports = json!([{"status": "simulated"}]);
        assert_eq!(derive_cycle_phase("task-queue-manager", Some(&reports)), None);
    }

    #[test]
    fn derive_ppr_simulated_is_initialized() {
        let reports = json!([{"status": "simulated"}]);
        assert_eq!(
            derive_cycle_phase("pull-request-review", Some(&reports)),
            Some("initialized")
        );
    }

    #[test]
    fn hollow_initialized_is_cycle_phase_not_lab_flag() {
        assert!(!is_lab_hollow_sample(
            "feature",
            Some("initialized"),
            true,
            false
        ));
        assert_eq!(
            survival_cycle_phase(
                "feature",
                Some(&json!([{"status": "simulated"}])),
                true
            ),
            Some("initialized")
        );
    }

    #[test]
    fn hollow_lab_skip_closure_on_success() {
        assert!(is_lab_hollow_sample("feature", Some("completed"), true, true));
    }

    #[test]
    fn fire_failed_is_not_hollow() {
        assert!(!is_lab_hollow_sample(
            "feature",
            Some("failed"),
            false,
            true
        ));
        assert_eq!(
            survival_cycle_phase("feature", None, false),
            Some("failed")
        );
    }

    #[test]
    fn completed_without_skip_is_not_hollow() {
        assert!(!is_lab_hollow_sample(
            "feature",
            Some("completed"),
            true,
            false
        ));
    }

    #[test]
    fn emit_initialized_pec_writes_orchestration() {
        use super::super::ports::{self, test_ports::TestAduanaPorts};
        use std::sync::Arc;
        let ports_impl = Arc::new(TestAduanaPorts::default());
        ports::install_ports_for_test(ports_impl.clone());
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_fractal":{"telemetry":"telemetry","orchestration":"orchestration","domain":"domain"}}"#,
        )
        .unwrap();
        let seal = emit_initialized_pec(repo, "feature", "11111111-1111-4111-8111-111111111111")
            .expect("pec");
        let orch_id = seal.get("event_id").and_then(|v| v.as_str()).unwrap();
        let ev = ports_impl
            .fractal_events
            .lock()
            .unwrap()
            .iter()
            .find(|e| e.get("event_id").and_then(|v| v.as_str()) == Some(orch_id))
            .cloned()
            .or_else(|| ports_impl.fractal_events.lock().unwrap().last().cloned())
            .expect("stored event");
        assert_eq!(ev["event_type"], "Process_Execution_Completed");
        assert_eq!(ev["payload"]["cycle_phase"], "awaiting_agents");
        assert_eq!(ev["payload"]["correlation_id"], "11111111-1111-4111-8111-111111111111");
    }

    #[test]
    fn adu_ca13_notice_priority_hygiene_over_orphan() {
        let state = json!({
            "hygiene_failure": {
                "survived_branch": "feat/x",
                "operations": [{"scope": "remote", "ok": false, "error": "auth fail"}]
            },
            "orphan_merge": true
        });
        let inputs = json!({"merge_already_done": true, "source_branch": "feat/x"});
        let notice = pec_notice_from_context(&state, &inputs).expect("notice");
        assert!(notice.starts_with("hygiene incompleta (feat/x)"));
        assert_eq!(
            pec_branch_from_context(&state, &inputs).as_deref(),
            Some("feat/x")
        );
    }

    #[test]
    fn feature_toll_attaches_execution_telemetry_block() {
        use super::super::ports::{self, test_ports::TestAduanaPorts};
        use std::sync::Arc;
        let ports_impl = Arc::new(TestAduanaPorts::default());
        ports::install_ports_for_test(ports_impl.clone());
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"version":"1.15.0","paths":{"telemetryRoot":".SddIA/telemetry/"},"eda_fractal":{"telemetry":"telemetry","orchestration":"orchestration","domain":"domain"}}"#,
        )
        .unwrap();
        let state = json!({
            "execution_id": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
            "phase_reports": [
                {"phase_name": "Ejecución", "status": "executed", "elapsed_ms": 10}
            ]
        });
        let inputs = json!({"tracker_ref": "AUT-163", "persist_ref": "docs/features/x"});
        let toll = run(repo, "feature", &state, &inputs, 0, 50, true);
        assert!(toll.get("telemetry").is_some());
        let tele_id = toll["telemetry"]["event_id"].as_str().unwrap();
        let ev = ports_impl.event_by_id(tele_id).expect("telemetry event");
        let et = ev.pointer("/payload/execution_telemetry");
        assert!(et.is_some(), "execution_telemetry present");
        assert_eq!(et.and_then(|v| v.get("tracker_ref")).and_then(|v| v.as_str()), Some("AUT-163"));
        assert_eq!(
            et.and_then(|v| v.get("llm_usage"))
                .and_then(|u| u.get("source"))
                .and_then(|s| s.as_str()),
            Some("unavailable")
        );
    }

    #[test]
    fn adu_ca13_notice_orphan_then_merge_done() {
        let state = json!({"orphan_merge": true});
        assert_eq!(
            pec_notice_from_context(&state, &json!({})).as_deref(),
            Some("merge_huérfano")
        );
        assert_eq!(
            pec_notice_from_context(&json!({}), &json!({"merge_already_done": true})).as_deref(),
            Some("merge ya materializado")
        );
        assert!(pec_notice_from_context(&json!({}), &json!({})).is_none());
    }
}
