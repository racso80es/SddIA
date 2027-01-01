//! Motor genérico feature / bug-fix / refactorization (P1–P3).

use super::execution_workspace_report;
use super::thermodynamic;
use super::workspace::bootstrap_workspace;
use super::execution_registry::{
    design_artifacts_ready, hydrate_persist_ref_from_active_execution,
    hydrate_project_slug_from_active_execution, load_phase_reports, phase_id_of,
    persist_phase_reports_atomic, resume_exempt_required_keys, resume_requested,
    stop_after_from_inputs,
};
use super::workspace_init::{
    is_workspace_init_phase, maybe_cleanup_audit_after_peaje_if_init_failed,
    maybe_emit_validation_started_after_tekton_agent,
    maybe_emit_work_initiated_on_tekton_entry, merge_work_initiated_workspace_success,
    run as run_workspace_init, snapshot_audit_existed_for_inputs,
};
use crate::core::defaults::apply_deterministic_process_defaults;
use crate::core::resolver::{validate_process_inputs_ex, ProcessDef};
use crate::envelope::OrchestratorEnvelope;
use sddia_io::FractureKindDto;
use sddia_io::ProcessFracturedDto;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use uuid::Uuid;

const GENERIC_PROCESSES: &[&str] = &["feature", "bug-fix", "refactorization"];

pub fn handles(process_name: &str) -> bool {
    GENERIC_PROCESSES.contains(&process_name)
}

fn finalize_process_fracture_envelope(
    repo: &Path,
    process_name: &str,
    toll_start: Option<Instant>,
    inputs_mut: &Value,
    state: &mut Value,
    phase_reports: &[Value],
    fractured: &ProcessFracturedDto,
    correlation_id: Option<&str>,
) -> Result<OrchestratorEnvelope, String> {
    state["phase_reports"] = json!(phase_reports);
    state["process_fractured"] = serde_json::to_value(fractured).unwrap_or(json!({}));
    let duration_ms = toll_start
        .map(|t| t.elapsed().as_millis() as i64)
        .unwrap_or(0);
    let mut data = json!({
        "process_name": process_name,
        "friction_id": "process_fractured",
        "process_fractured": fractured,
        "checkpoint_ref": fractured.checkpoint_ref,
        "resumable": fractured.resumable,
    });
    if toll_start.is_some() {
        let toll = thermodynamic::run(
            repo,
            process_name,
            state,
            inputs_mut,
            1,
            duration_ms,
            false,
        );
        data["thermodynamic_toll"] = toll;
        maybe_cleanup_audit_after_peaje_if_init_failed(
            repo,
            inputs_mut,
            state,
            phase_reports,
        );
    }
    let workspace_path = state
        .get("workspace_path")
        .or_else(|| state.get("workspace").and_then(|w| w.get("workspace_path")))
        .and_then(|v| v.as_str());
    let execution_id = state.get("execution_id").and_then(|v| v.as_str());
    execution_workspace_report::try_persist_execution_report(
        repo,
        process_name,
        thermodynamic::is_exempt(process_name),
        workspace_path,
        execution_id,
        correlation_id,
        1,
        duration_ms,
        phase_reports,
    );
    Ok(OrchestratorEnvelope {
        success: false,
        status_code: 1,
        data: Some(data),
        error: Some("process_fractured".into()),
        execution_report: Some(json!({
            "process_name": process_name,
            "phases": phase_reports,
        })),
        exit_code: 1,
    })
}

fn execute_phase_with_live_watchdog(
    guard_session: &mut Option<super::execution_guard::ExecutionGuardSession>,
    repo: &Path,
    phase: &Value,
    process_name: &str,
    process_def: &ProcessDef,
    inputs: &Value,
    state: &mut Value,
    phase_name: &str,
) -> Value {
    let interval =
        Duration::from_secs(super::execution_guard::hooks::heartbeat_interval_secs().max(1));
    let (tx, rx) = mpsc::sync_channel::<Value>(1);
    thread::scope(|scope| {
        scope.spawn(|| {
            let entry = execute_phase(repo, phase, process_name, process_def, inputs, state);
            let _ = tx.send(entry);
        });
        loop {
            match rx.recv_timeout(interval) {
                Ok(entry) => return entry,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if let Some(session) = guard_session.as_mut() {
                        super::execution_guard::hooks::pulse_periodic(session, phase_name);
                        if let Ok(Some(hook)) =
                            super::execution_guard::hooks::check_fracture(session)
                        {
                            if matches!(
                                hook.fractured.fracture_kind,
                                FractureKindDto::ProcessStalled
                                    | FractureKindDto::HardCapExceeded
                            ) {
                                super::process_signals::request_cooperative_cancel();
                            }
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return json!({
                        "status": "failed",
                        "error": "execute_phase worker disconnected",
                    });
                }
            }
        }
    })
}

fn env_truthy(key: &str) -> bool {
    std::env::var(key)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

fn delegates_are_only_agents(delegates: &[Value]) -> bool {
    !delegates.is_empty()
        && delegates
            .iter()
            .all(|d| d.as_str().map(|s| s.starts_with("agent:")).unwrap_or(false))
}

fn phase_delegates(phase: &Value) -> Vec<Value> {
    phase
        .get("delegates_to")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default()
}

fn is_verify_or_close_phase(phase_name: &str) -> bool {
    matches!(
        phase_name,
        "Verificación" | "Cierre documental en rama" | "Cierre de entrega"
    )
}

fn verification_allowed_despite_barrier(
    phase_name: &str,
    process_name: &str,
    repo: &Path,
    inputs: &Value,
) -> bool {
    if phase_name != "Verificación" || !process_has_doc_cascade_delivery(process_name) {
        return false;
    }
    let forge_ready = super::lifecycle_phase_action::persist_forge_artifacts_ready(repo, inputs)
        && !super::lifecycle_phase_action::persist_execution_oracles_incomplete(repo, inputs);
    forge_ready || persist_validacion_exists(repo, inputs)
}

fn is_forge_agent_phase(phase_name: &str) -> bool {
    matches!(
        phase_name,
        "Estabilización de Requisitos"
            | "Estabilización de alcance"
            | "Diseño de Blueprint"
            | "Diseño del fix"
            | "Diseño de refactor"
            | "Ejecución"
    )
}

fn try_skip_forge_agent_phase(
    repo: &Path,
    process_name: &str,
    phase_name: &str,
    phase: &Value,
    inputs: &Value,
) -> Option<Value> {
    if !process_has_doc_cascade_delivery(process_name) || !is_forge_agent_phase(phase_name) {
        return None;
    }
    if !delegates_are_only_agents(&phase_delegates(phase)) {
        return None;
    }
    if !super::lifecycle_phase_action::persist_forge_artifacts_ready(repo, inputs) {
        return None;
    }
    // AUT-166: Ejecución with incomplete oracles must re-run Tekton (no existential skip).
    if phase_name == "Ejecución"
        && super::lifecycle_phase_action::persist_execution_oracles_incomplete(repo, inputs)
    {
        return None;
    }
    Some(json!({
        "phase_name": phase_name,
        "delegates_to": phase_delegates(phase),
        "status": "skipped",
        "skipped": true,
        "handler": "forge-reentry-skip",
        "reason": "forge_already_present",
    }))
}

fn attach_lifecycle_json(entry: &mut Value, key: &str, value: Value) {
    entry[key] = value;
}

fn agent_phase_blocks_downstream(status: &str) -> bool {
    matches!(
        status,
        "failed" | "blocked" | "awaiting_agents" | "awaiting" | "interrupted"
    )
}

fn entry_is_interrupted(entry: &Value) -> bool {
    entry.get("status").and_then(|v| v.as_str()) == Some("interrupted")
}

fn apply_interrupt_to_entry(entry: &mut Value, phase: &Value) {
    entry["status"] = json!("interrupted");
    entry["error_code"] = json!(super::agent_runtime::ERR_PROCESS_INTERRUPTED);
    if let Some(sig) = super::process_signals::take_interrupt_signum() {
        entry["error"] = json!(format!("process interrupted (signal {sig})"));
    } else {
        entry["error"] = json!("process interrupted");
    }
    attach_phase_id(entry, phase);
}

fn skip_remaining_on_interrupt(
    phase_reports: &mut [Value],
    phases: &[Value],
    from_idx: usize,
    causal_idx: usize,
) {
    for j in from_idx..phases.len() {
        if j == causal_idx {
            continue;
        }
        if phase_reports[j].get("status").and_then(|s| s.as_str()) == Some("executed") {
            continue;
        }
        let mut skipped =
            skipped_barrier_entry_reason(&phases[j], "interrupted", "process_interrupted");
        attach_phase_id(&mut skipped, &phases[j]);
        phase_reports[j] = skipped;
    }
}

fn process_has_doc_cascade_delivery(process_name: &str) -> bool {
    GENERIC_PROCESSES.contains(&process_name)
}

fn persist_validacion_exists(repo: &Path, inputs: &Value) -> bool {
    inputs
        .get("persist_ref")
        .and_then(|v| v.as_str())
        .map(|p| repo.join(p).join("validacion.md").is_file())
        .unwrap_or(false)
}

/// Relevo IDE (`simulated`) sin cascada documental completa: no encadenar DCC.
fn simulated_relay_blocks_close(
    process_name: &str,
    status: &str,
    repo: &Path,
    inputs: &Value,
) -> bool {
    status == "simulated"
        && process_has_doc_cascade_delivery(process_name)
        && !persist_validacion_exists(repo, inputs)
}

#[cfg(test)]
fn skipped_barrier_entry(phase: &Value, prior_status: &str) -> Value {
    skipped_barrier_entry_reason(phase, prior_status, "prior_agent_phase_not_executed")
}

fn skipped_barrier_entry_reason(phase: &Value, prior_status: &str, reason: &str) -> Value {
    let phase_name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    json!({
        "phase_name": phase_name,
        "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
        "status": "skipped",
        "skipped": true,
        "handler": "phase-barrier",
        "reason": reason,
        "prior_status": prior_status,
    })
}

fn blocked_validation_no_apto_delivery_entry(phase: &Value) -> Value {
    json!({
        "phase_name": phase.get("name").and_then(|v| v.as_str()).unwrap_or(""),
        "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
        "status": "blocked",
        "handler": "feature-delivery-close",
        "friction_id": "validacion_not_apto",
        "reason": "validation_no_apto",
        "skipped": false,
    })
}


/// AUT-359 D1–D2: tras `validation_no_apto`, degrada Verificación `executed` a `blocked`.
/// Solo reescribe `executed`. Conserva handler, lifecycle_validation, runtime_response,
/// message, agent_ids y el resto de campos.
fn degrade_verification_entry_on_validation_no_apto(entry: &mut Value) {
    let status = entry.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if status != "executed" {
        return;
    }
    entry["status"] = json!("blocked");
    entry["reason"] = json!("validation_no_apto");
    entry["friction_id"] = json!("validacion_not_apto");
    entry["skipped"] = json!(false);
}

fn phase_is_verification(phase: &Value) -> bool {
    let pid = phase_id_of(phase).unwrap_or("");
    let pname = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    pid == "verification" || pname == "Verificación"
}

fn phase_is_doc_closure(phase: &Value) -> bool {
    let pid = phase_id_of(phase).unwrap_or("");
    let pname = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    pid == "doc_closure" || pname == "Cierre documental en rama"
}

/// AUT-359 D5: skip de cierre documental cuyo `reason` es `global=` y el token ≠ APTO.
fn doc_closure_prior_is_non_apto_global_skip(prior: &Value) -> bool {
    let skipped = prior
        .get("skipped")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !skipped {
        return false;
    }
    let Some(reason) = prior.get("reason").and_then(|v| v.as_str()) else {
        return false;
    };
    let Some(token) = reason.strip_prefix("global=") else {
        return false;
    };
    token.trim().to_uppercase() != "APTO"
}

fn barrier_from_phase_entry(
    entry: &Value,
    agent_only: bool,
    phase: &Value,
    _phase_name: &str,
    process_name: &str,
    repo: &Path,
    inputs: &Value,
    stop_after: &[String],
) -> Option<(String, &'static str)> {
    let status = entry.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if entry.get("handler").and_then(|v| v.as_str()) == Some("workspace-init") && status == "failed"
    {
        return Some(("failed".to_string(), "workspace_init_failed"));
    }
    if !agent_only {
        return None;
    }
    if status == "skipped"
        && entry.get("reason").and_then(|v| v.as_str()) == Some("forge_already_present")
    {
        return None;
    }
    if agent_phase_blocks_downstream(status) {
        return Some((status.to_string(), "prior_agent_phase_not_executed"));
    }
    if status == "executed" {
        if let Some(pid) = phase_id_of(phase) {
            if stop_after.iter().any(|s| s == pid) {
                return Some(("executed".to_string(), "stop_after"));
            }
        }
    }
    if simulated_relay_blocks_close(process_name, status, repo, inputs) {
        return Some((
            "awaiting_agents".to_string(),
            "prior_agent_phase_not_executed",
        ));
    }
    None
}


/// AUT-269 / DA-2: cinturón — relativiza campos path en envelope `data` (y peaje).
pub(crate) fn relativize_cycle_paths_in_data(repo: &Path, data: &mut Value) {
    if let Some(obj) = data.as_object_mut() {
        for key in ["workspace_path", "project_root", "attestation_path"] {
            if let Some(raw) = obj.get(key).and_then(|v| v.as_str()).map(str::to_string) {
                match crate::engine::diff_seal::path_str_for_json(repo, &raw) {
                    Some(rel) => {
                        obj.insert(key.to_string(), Value::String(rel));
                    }
                    None => {
                        obj.remove(key);
                    }
                }
            }
        }
    }
    if let Some(path_v) = data.pointer_mut("/thermodynamic_toll/llm_process_peaje/path") {
        if let Some(raw) = path_v.as_str().map(str::to_string) {
            match crate::engine::diff_seal::path_str_for_json(repo, &raw) {
                Some(rel) => *path_v = Value::String(rel),
                None => *path_v = Value::Null,
            }
        }
    }
}

fn flush_reports(repo: &Path, workspace_path: Option<&str>, reports: &[Value]) {
    let Some(ws) = workspace_path.map(str::trim).filter(|s| !s.is_empty()) else {
        return;
    };
    let abs = crate::engine::workspace::resolve_workspace_fs(repo, ws);
    if let Err(e) = persist_phase_reports_atomic(&abs.to_string_lossy(), reports) {
        eprintln!("phase_reports.json: {e}");
    }
}

fn flush_active(
    repo: &Path,
    process_name: &str,
    execution_id: Option<&str>,
    workspace_path: Option<&str>,
    inputs: &Value,
    status: &str,
    stop_after: &[String],
) {
    super::execution_registry::flush_active_execution(
        repo,
        process_name,
        execution_id,
        workspace_path,
        inputs,
        status,
        stop_after,
    );
}

/// AUT-232: ledger `active-executions.json` durante el bucle de fases.
pub(crate) fn idx_active_status_from_barrier(barrier_prior: bool, barrier_reason: &str) -> &'static str {
    if barrier_prior && barrier_reason == "validation_no_apto" {
        "blocked"
    } else if barrier_prior
        && (barrier_reason == "stop_after" || barrier_reason == "prior_agent_phase_not_executed")
    {
        "awaiting_agents"
    } else {
        "running"
    }
}

fn report_fail_soft(report: &Value) -> bool {
    report
        .get("fail_soft")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// AUT-251: fase en espera de relevo (sin `fail_soft`).
fn report_awaits_relay(report: &Value) -> bool {
    if report_fail_soft(report) {
        return false;
    }
    matches!(
        report.get("status").and_then(|v| v.as_str()),
        Some("simulated") | Some("awaiting_agents") | Some("awaiting")
    )
}

/// AUT-232 / AUT-251 / AUT-268: estado terminal persistido en `active-executions.json`.
/// Precedencia: interrupted > failed > blocked > awaiting_agents > completed.
pub(crate) fn final_active_status_from_reports(
    phase_reports: &[Value],
    cut_for_interrupt: bool,
) -> &'static str {
    if cut_for_interrupt
        || phase_reports
            .iter()
            .any(|r| {
                !report_fail_soft(r) && r.get("status").and_then(|v| v.as_str()) == Some("interrupted")
            })
        || phase_reports.iter().any(|r| {
            r.get("reason").and_then(|v| v.as_str()) == Some("process_interrupted")
        })
    {
        "interrupted"
    } else if phase_reports.iter().any(|r| {
        !report_fail_soft(r) && r.get("status").and_then(|v| v.as_str()) == Some("failed")
    }) {
        "failed"
    } else if phase_reports.iter().any(|r| {
        !report_fail_soft(r) && r.get("status").and_then(|v| v.as_str()) == Some("blocked")
    }) {
        "blocked"
    } else if phase_reports.iter().any(|r| {
        matches!(
            r.get("reason").and_then(|v| v.as_str()),
            Some("stop_after") | Some("prior_agent_phase_not_executed")
        )
    }) || phase_reports.iter().any(report_awaits_relay)
    {
        "awaiting_agents"
    } else {
        "completed"
    }
}

fn execution_status_label(status: sddia_io::ProcessExecutionStatusDto) -> &'static str {
    match status {
        sddia_io::ProcessExecutionStatusDto::Completed => "completed",
        sddia_io::ProcessExecutionStatusDto::StoppedAfter => "stopped_after",
        sddia_io::ProcessExecutionStatusDto::AwaitingAgents => "awaiting_agents",
        sddia_io::ProcessExecutionStatusDto::Blocked => "blocked",
        sddia_io::ProcessExecutionStatusDto::Failed => "failed",
    }
}

/// AUT-251: proyecta `execution_status` y `awaiting_agents` en el sobre.
/// Pausa voluntaria (`simulated` / `awaiting`) sigue siendo `success: true` / `exit_code: 0`
/// vía `aggregate_execution_terminal`.
fn project_execution_status_fields(
    data: &mut Value,
    phase_reports: &[Value],
    state: &Value,
    final_status: &str,
) {
    let derived = sddia_io::derive_process_execution_status(phase_reports, state);
    let label = if final_status == "interrupted" {
        "interrupted"
    } else if final_status == "awaiting_agents"
        || derived == sddia_io::ProcessExecutionStatusDto::AwaitingAgents
    {
        "awaiting_agents"
    } else {
        execution_status_label(derived)
    };
    data["execution_status"] = json!(label);
    data["awaiting_agents"] = json!(label == "awaiting_agents");
}

fn prior_report_for_phase<'a>(prior: &'a [Value], phase: &Value) -> Option<&'a Value> {
    let pid = phase_id_of(phase);
    let pname = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    prior.iter().find(|r| {
        if let Some(id) = pid {
            if r.get("phase_id").and_then(|v| v.as_str()) == Some(id) {
                return true;
            }
        }
        r.get("phase_name").and_then(|v| v.as_str()) == Some(pname)
    })
}

fn stop_after_frontier_consumed(prior: &[Value], stop_after: &[String]) -> bool {
    if stop_after.is_empty() {
        return false;
    }
    prior.iter().any(|r| {
        let status = r.get("status").and_then(|v| v.as_str()).unwrap_or("");
        let reason = r.get("reason").and_then(|v| v.as_str()).unwrap_or("");
        if status == "skipped" && reason == "stop_after" {
            return true;
        }
        if status == "executed" {
            if let Some(pid) = r.get("phase_id").and_then(|v| v.as_str()) {
                if stop_after.iter().any(|s| s == pid) {
                    return true;
                }
            }
        }
        false
    })
}

fn attach_phase_id(entry: &mut Value, phase: &Value) {
    if let Some(id) = phase_id_of(phase) {
        entry["phase_id"] = json!(id);
    }
}

fn skeleton_report(phase: &Value) -> Value {
    let phase_name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let mut entry = json!({
        "phase_name": phase_name,
        "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
        "status": "pending",
    });
    attach_phase_id(&mut entry, phase);
    entry
}

fn require_plan_for_process(process_name: &str) -> bool {
    matches!(process_name, "feature" | "refactorization")
}

fn phase_is_design(phase: &Value) -> bool {
    let pid = phase_id_of(phase).unwrap_or("");
    let pname = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    pid == "design"
        || matches!(
            pname,
            "Diseño de Blueprint" | "Diseño del fix" | "Diseño de refactor"
        )
}

fn project_resume_design_artifacts(repo: &Path, inputs: &Value) {
    let execution_id = inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let persist_ref = inputs
        .get("persist_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let (Some(execution_id), Some(persist_ref)) = (execution_id, persist_ref) {
        let _ = super::agent_runtime::project_mcp_design_artifacts_to_persist(
            repo,
            execution_id,
            persist_ref,
            false,
        );
    }
}

fn resume_skip_or_block(
    repo: &Path,
    process_name: &str,
    phase: &Value,
    prior: &Value,
    inputs: &Value,
) -> Result<Option<Value>, Value> {
    let status = prior.get("status").and_then(|v| v.as_str()).unwrap_or("");
    // AUT-359 D4: Verificación histórica executed + validacion.md ≠ APTO relanza Argos.
    if phase_is_verification(phase)
        && super::lifecycle_phase_action::validacion_blocks_delivery_close(repo, inputs)
    {
        return Ok(None);
    }
    // AUT-359 D5: cierre documental skip global=≠APTO se relanza tras re-verificar.
    if phase_is_doc_closure(phase) && doc_closure_prior_is_non_apto_global_skip(prior) {
        return Ok(None);
    }
    if status == "executed" {
        if phase_is_design(phase) {
            project_resume_design_artifacts(repo, inputs);
        }
        let mut skipped = prior.clone();
        skipped["status"] = json!("executed");
        skipped["skipped"] = json!(true);
        skipped["reason"] = json!("resume_already_executed");
        skipped["handler"] = json!("execution-resume");
        attach_phase_id(&mut skipped, phase);
        return Ok(Some(skipped));
    }
    if matches!(status, "skipped") {
        let reason = prior.get("reason").and_then(|v| v.as_str()).unwrap_or("");
        if reason == "stop_after"
            || reason == "prior_agent_phase_not_executed"
            || reason == "process_interrupted"
        {
            // Barrera consumida, petrificación phase-barrier o cola post-SIGINT (AUT-312).
            return Ok(None);
        }
        // AUT-166: prior forge skip is invalid if Ejecución oracles are still incomplete.
        if reason == "forge_already_present" {
            let pname = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let pid = phase_id_of(phase).unwrap_or("");
            if (pname == "Ejecución" || pid == "execution")
                && super::lifecycle_phase_action::persist_execution_oracles_incomplete(repo, inputs)
            {
                return Ok(None);
            }
        }
        let mut kept = prior.clone();
        attach_phase_id(&mut kept, phase);
        return Ok(Some(kept));
    }
    if matches!(status, "in_progress" | "failed" | "blocked" | "awaiting_agents" | "simulated" | "interrupted") {
        let pid = phase_id_of(phase).unwrap_or("");
        let pname = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let is_design_phase = phase_is_design(phase);
        if matches!(status, "awaiting_agents" | "simulated" | "blocked") && is_design_phase {
            project_resume_design_artifacts(repo, inputs);
            if design_artifacts_ready(repo, inputs, require_plan_for_process(process_name)) {
                if let (Some(live_id), Some(persist)) = (
                    inputs
                        .get("execution_id")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty()),
                    inputs
                        .get("persist_ref")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty()),
                ) {
                    super::agent_runtime::reconcile_persist_execution_id_for_reentry(
                        repo, persist, live_id,
                    );
                }
                let mut completed = prior.clone();
                completed["status"] = json!("executed");
                completed["skipped"] = json!(true);
                completed["reason"] = json!("interactive_relay_artifacts_ready");
                completed["handler"] = json!("execution-resume");
                attach_phase_id(&mut completed, phase);
                return Ok(Some(completed));
            }
        }
        if pid == "execution" || pname == "Ejecución" {
            project_resume_design_artifacts(repo, inputs);
            if !design_artifacts_ready(repo, inputs, require_plan_for_process(process_name)) {
                return Err(json!({
                    "status": "blocked",
                    "friction_id": "resume_design_artifacts_missing",
                    "message": "resume tras design sin spec.md (y plan.md si aplica)",
                    "operator_hint": "Materializar artefactos de diseño bajo persist_ref o no usar resume",
                }));
            }
        }
        return Ok(None); // relaunch
    }
    Ok(None)
}

fn workspace_template(process_def: &ProcessDef) -> Result<String, String> {
    process_def
        .get("workspace_template")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "workspace_template ausente en definición del proceso".into())
}

fn execute_phase(
    repo: &Path,
    phase: &Value,
    process_name: &str,
    process_def: &ProcessDef,
    inputs: &Value,
    state: &mut Value,
) -> Value {
    let phase_name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");

    if is_workspace_init_phase(phase, inputs, process_name) {
        let mut entry = json!({
            "phase_name": phase_name,
            "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
        });
        let audit_existed_before = snapshot_audit_existed_for_inputs(repo, inputs);
        match run_workspace_init(repo, inputs, process_name) {
            Ok(result) => {
                entry["status"] = json!("executed");
                entry["handler"] = json!("workspace-init");
                if let Some(steps) = result.get("git_steps") {
                    entry["git_steps"] = steps.clone();
                }
                if let Some(op) = result.get("objectives_path") {
                    entry["objectives_path"] = op.clone();
                }
                if let Some(bn) = result.get("branch_name") {
                    entry["branch_name"] = bn.clone();
                }
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("workspace".into(), result.clone());
                }
                merge_work_initiated_workspace_success(&result, state, &mut entry);
                return entry;
            }
            Err(e) => {
                entry["status"] = json!("failed");
                entry["handler"] = json!("workspace-init");
                entry["error"] = json!(e);
                if let Some(obj) = state.as_object_mut() {
                    obj.insert(
                        "workspace_init_audit_existed_before".into(),
                        json!(audit_existed_before),
                    );
                }
                return entry;
            }
        }
    }

    // R6: piloto EDA — emitir evento y omitir cadena sync DI (sin await del reactor).
    if super::capability_di_reactor::is_eda_pilot_phase(phase) {
        let mut entry = json!({
            "phase_name": phase_name,
            "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
            "di_composition": "eda_pilot",
        });
        match super::capability_di_reactor::emit_di_requested(repo, phase, process_name, inputs) {
            Ok(event_id) => {
                entry["capability_di_event_id"] = json!(event_id);
                entry["handler"] = json!("capability-di-reactor-emit");
                super::capability_di_reactor::spawn_reactor_background(
                    repo.to_path_buf(),
                    process_def.clone(),
                );
            }
            Err(e) => {
                entry["status"] = json!("failed");
                entry["handler"] = json!("capability-di-reactor-emit");
                entry["error"] = json!(e);
                return entry;
            }
        }
        // Continuar ejecución de fase sin di_binding (path piloto).
        return execute_phase_body(
            repo,
            phase,
            process_name,
            process_def,
            inputs,
            state,
            entry,
            &[],
        );
    }

    // PBI-042 Hito 2/3: resolve ciego → fase efectiva → Aduana Temprana → Cerbero RBAC.
    let resolved_bindings = match super::capability_di_resolver::resolve_phase_bindings(repo, phase)
    {
        Ok(b) => b,
        Err(di_err) => {
            super::capability_di_resolver::write_resolve_dead_letter(
                repo,
                &di_err,
                phase_name,
                process_name,
            );
            return json!({
                "phase_name": phase_name,
                "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
                "status": "failed",
                "handler": "capability-di-resolver",
                "error": di_err.message,
                "di_resolve_code": di_err.code.as_str(),
            });
        }
    };
    let effective_phase =
        super::capability_di_resolver::phase_with_effective_delegates(phase, &resolved_bindings);
    let delegates = effective_phase
        .get("delegates_to")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut entry = json!({
        "phase_name": phase_name,
        "delegates_to": delegates.clone(),
    });
    if let Some(b) = resolved_bindings.first() {
        entry["di_binding"] = super::capability_di_resolver::di_binding_object(b);
        entry["resolved_provider"] = json!(b.provider);
    }

    if let Err(di_err) = super::capability_di_gate::validate_phase_capability_di(
        repo,
        &effective_phase,
        process_name,
    ) {
        super::capability_di_gate::write_di_dead_letter(repo, &di_err, phase_name, process_name);
        entry["status"] = json!("failed");
        entry["handler"] = json!("capability-di-gate");
        entry["error"] = json!(di_err.message);
        entry["di_gate_code"] = json!(di_err.code.as_str());
        return entry;
    }

    let requester_policies =
        super::cerbero_di_rbac::resolve_requester_policies(process_def, inputs);
    if let Err(cerbero_err) = super::cerbero_di_rbac::validate_di_rbac(
        repo,
        process_name,
        phase_name,
        &requester_policies,
        &resolved_bindings,
    ) {
        super::cerbero_di_rbac::write_cerbero_di_dead_letter(
            repo,
            &cerbero_err,
            phase_name,
            process_name,
        );
        entry["status"] = json!("failed");
        entry["handler"] = json!("cerbero-di-rbac");
        entry["error"] = json!(cerbero_err.message);
        entry["cerbero_di_code"] = json!(cerbero_err.code.as_str());
        return entry;
    }

    let packaged_for_check: Vec<Value> = if let Some(di) = entry.get("di_binding") {
        if di.is_array() {
            di.as_array().cloned().unwrap_or_default()
        } else {
            vec![di.clone()]
        }
    } else {
        resolved_bindings
            .iter()
            .map(super::capability_di_resolver::di_binding_object)
            .collect()
    };
    if let Err(envelope_err) = super::cerbero_di_envelope::validate_packaged_bindings(
        repo,
        &resolved_bindings,
        &packaged_for_check,
    ) {
        super::cerbero_di_envelope::write_cerbero_envelope_dead_letter(
            repo,
            &envelope_err,
            phase_name,
            process_name,
        );
        entry["status"] = json!("failed");
        entry["handler"] = json!("cerbero-di-envelope");
        entry["error"] = json!(envelope_err.message);
        entry["cerbero_envelope_di_code"] = json!(envelope_err.code.as_str());
        return entry;
    }

    execute_phase_body(
        repo,
        &effective_phase,
        process_name,
        process_def,
        inputs,
        state,
        entry,
        &resolved_bindings,
    )
}

fn execute_phase_body(
    repo: &Path,
    phase: &Value,
    process_name: &str,
    _process_def: &ProcessDef,
    inputs: &Value,
    state: &mut Value,
    mut entry: Value,
    resolved_bindings: &[super::capability_di_resolver::ResolvedBinding],
) -> Value {
    let phase_name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let delegates = phase
        .get("delegates_to")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    if is_workspace_init_phase(phase, inputs, process_name) {
        let audit_existed_before = snapshot_audit_existed_for_inputs(repo, inputs);
        match run_workspace_init(repo, inputs, process_name) {
            Ok(result) => {
                entry["status"] = json!("executed");
                entry["handler"] = json!("workspace-init");
                if let Some(steps) = result.get("git_steps") {
                    entry["git_steps"] = steps.clone();
                }
                if let Some(op) = result.get("objectives_path") {
                    entry["objectives_path"] = op.clone();
                }
                if let Some(bn) = result.get("branch_name") {
                    entry["branch_name"] = bn.clone();
                }
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("workspace".into(), result.clone());
                }
                merge_work_initiated_workspace_success(&result, state, &mut entry);
                return entry;
            }
            Err(e) => {
                entry["status"] = json!("failed");
                entry["handler"] = json!("workspace-init");
                entry["error"] = json!(e);
                if let Some(obj) = state.as_object_mut() {
                    obj.insert(
                        "workspace_init_audit_existed_before".into(),
                        json!(audit_existed_before),
                    );
                }
                return entry;
            }
        }
    }

    if (process_name == "feature" || process_name == "bug-fix" || process_name == "refactorization")
        && matches!(
            phase_name,
            "Cierre documental en rama" | "Cierre de entrega"
        ) {
            if phase_name == "Cierre de entrega" && env_truthy("SDDIA_LAB_SKIP_DELIVERY_CLOSE") {
                entry["status"] = json!("skipped");
                entry["handler"] = json!("feature-delivery-close");
                entry["skipped"] = json!(true);
                entry["reason"] = json!("SDDIA_LAB_SKIP_DELIVERY_CLOSE");
                return entry;
            }
            if let Some(phase_result) =
                super::phase_capsules::execute_feature_phase(
                    repo,
                    process_name,
                    phase_name,
                    inputs,
                    state,
                )
            {
                match phase_result {
                    Ok(phase_entry) => {
                        if let Some(obj) = phase_entry.as_object() {
                            for (k, v) in obj {
                                entry[k.clone()] = v.clone();
                            }
                        }
                        if entry.get("status").is_none() {
                            entry["status"] = json!("executed");
                        }
                    }
                    Err(e) => {
                        entry["status"] = json!("failed");
                        entry["error"] = json!(e);
                    }
                }
                return entry;
            }
        }

    if delegates_are_only_agents(&delegates) {
        if let Some(skipped) =
            try_skip_forge_agent_phase(repo, process_name, phase_name, phase, inputs)
        {
            return skipped;
        }
        if let Some(skipped) =
            super::qa_profile::skip_agent_phase_entry(process_name, phase_name, inputs)
        {
            return skipped;
        }
        if phase_name == "Verificación" && process_has_doc_cascade_delivery(process_name) {
            if let Some(lc) = super::lifecycle_phase_action::maybe_apply_forge_closed(
                repo,
                inputs,
                "argos-preflight",
            ) {
                attach_lifecycle_json(&mut entry, "lifecycle_forge_closed", lc);
            }
        }
        if phase_name == "Cierre documental en rama" && process_has_doc_cascade_delivery(process_name)
        {
            if let Some(lc) =
                super::lifecycle_phase_action::maybe_apply_validation_from_validacion(repo, inputs, "argos")
            {
                attach_lifecycle_json(&mut entry, "lifecycle_validation", lc);
            }
        }
        maybe_emit_work_initiated_on_tekton_entry(
            repo,
            process_name,
            &delegates,
            state,
            &mut entry,
        );
        if super::agent_runtime::is_configured_for(repo, inputs) {
            let mut agent_inputs = inputs.clone();
            if let Err(msg) = super::read_only_phase_guard::prepare_read_only_phase(
                repo,
                phase,
                state,
                &mut agent_inputs,
            ) {
                return json!({
                    "phase_name": phase_name,
                    "status": "failed",
                    "error": msg,
                    "error_code": "READ_ONLY_BASELINE_CAPTURE",
                });
            }
            let mut agent_entry = super::agent_runtime::invoke_agent_phase(
                repo,
                process_name,
                phase_name,
                &delegates,
                &agent_inputs,
                state,
                resolved_bindings
                    .first()
                    .map(super::capability_di_resolver::di_binding_object),
            );
            if process_name == "pull-request-review"
                && agent_entry.get("status").and_then(|v| v.as_str()) == Some("blocked")
            {
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("argos_verdict".into(), json!("block"));
                }
            }
            if let Some(b) = resolved_bindings.first() {
                agent_entry["di_binding"] = super::capability_di_resolver::di_binding_object(b);
                agent_entry["resolved_provider"] = json!(b.provider);
            }
            let agent_status = agent_entry
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            maybe_emit_validation_started_after_tekton_agent(
                repo,
                process_name,
                &delegates,
                &agent_status,
                inputs,
                state,
                &mut agent_entry,
            );
            if phase_name == "Verificación" && process_has_doc_cascade_delivery(process_name) {
                if let Some(lc) =
                    super::lifecycle_phase_action::maybe_apply_validation_from_validacion(
                        repo,
                        inputs,
                        "argos",
                    )
                {
                    agent_entry["lifecycle_validation"] = lc;
                }
            }
            super::llm_interaction_audit::maybe_record_agent_phase_execution(
                repo,
                process_name,
                phase_id_of(phase).unwrap_or(phase_name),
                inputs,
                &agent_entry,
            );
            super::read_only_phase_guard::fail_entry_on_read_only_violation(
                repo,
                phase,
                inputs,
                state,
                &mut agent_entry,
            );
            return agent_entry;
        }
        entry["status"] = json!("simulated");
        entry["note"] = json!("agentes IDE; sin SDDIA_AGENT_RUNTIME_COMMAND");
        super::agent_runtime::enrich_simulated_agent_entry(repo, &delegates, &mut entry);
        if phase_name == "Verificación" && process_has_doc_cascade_delivery(process_name) {
            if let Some(lc) =
                super::lifecycle_phase_action::maybe_apply_validation_from_validacion(repo, inputs, "argos")
            {
                entry["lifecycle_validation"] = lc;
            }
        }
        super::llm_interaction_audit::maybe_record_agent_phase_execution(
            repo,
            process_name,
            phase_id_of(phase).unwrap_or(phase_name),
            inputs,
            &entry,
        );
        let mut ro_inputs = inputs.clone();
        if let Err(msg) = super::read_only_phase_guard::prepare_read_only_phase(
            repo,
            phase,
            state,
            &mut ro_inputs,
        ) {
            entry["status"] = json!("failed");
            entry["error"] = json!(msg);
            entry["error_code"] = json!("READ_ONLY_BASELINE_CAPTURE");
            return entry;
        }
        super::read_only_phase_guard::fail_entry_on_read_only_violation(
            repo, phase, inputs, state, &mut entry,
        );
        return entry;
    }

    if let Some(capsule_entry) = super::phase_capsules::try_invoke_delegates(
        repo,
        &delegates,
        inputs,
        resolved_bindings,
        process_name,
        phase_name,
        state,
    ) {
        if let Some(obj) = capsule_entry.as_object() {
            for (k, v) in obj {
                entry[k.clone()] = v.clone();
            }
        }
        return entry;
    }

    if delegates.iter().any(|d| {
        d.as_str()
            .map(|s| s.starts_with("skill:") || s.starts_with("tool:"))
            .unwrap_or(false)
    }) {
        entry["status"] = json!("simulated");
        entry["note"] = json!("cápsula ausente en compiled_capsules (SSOT SddIA/target)");
        return entry;
    }

    if delegates.iter().any(|d| {
        d.as_str()
            .map(|s| s.starts_with("action:"))
            .unwrap_or(false)
    }) {
        entry["status"] = json!("simulated");
        entry["note"] = json!("acción sin handler nativo ni bridge resuelto");
        return entry;
    }

    entry["status"] = json!("simulated");
    entry
}

pub fn run_generic(
    repo: &Path,
    process_name: &str,
    process_def: &ProcessDef,
    phases: &[Value],
    process_inputs: &Value,
) -> Result<OrchestratorEnvelope, String> {
    let mut inputs = process_inputs.clone();
    if process_name == "pull-request-review" {
        super::qa_profile::upgrade_ppr_docs_only_if_branch_active(repo, &mut inputs);
    }
    hydrate_persist_ref_from_active_execution(repo, &mut inputs)?;
    hydrate_project_slug_from_active_execution(repo, &mut inputs)?;
    apply_deterministic_process_defaults(repo, process_name, process_def, &mut inputs)?;
    let template = workspace_template(process_def)?;
    let optional = resume_exempt_required_keys(repo, process_name, &template, &inputs);
    validate_process_inputs_ex(process_def, &inputs, process_name, &optional)?;

    let toll_start = if thermodynamic::is_exempt(process_name) {
        None
    } else {
        Some(Instant::now())
    };

    let mut state = json!({
        "handoff": {},
        "inputs": inputs,
    });
    if !thermodynamic::is_exempt(process_name) {
        state["asset_id"] = json!(Uuid::new_v4().to_string());
    }

    let mut inputs_mut = inputs.clone();
    bootstrap_workspace(repo, process_name, &template, &mut inputs_mut, &mut state)?;

    let stop_after = stop_after_from_inputs(&inputs_mut)?;
    let do_resume = resume_requested(&inputs_mut);
    let workspace_path_str = state
        .get("workspace_path")
        .or_else(|| state.get("workspace").and_then(|w| w.get("workspace_path")))
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let execution_id_str = state
        .get("execution_id")
        .or_else(|| inputs_mut.get("execution_id"))
        .and_then(|v| v.as_str())
        .map(str::to_string);

    let prior_reports: Vec<Value> = if do_resume {
        match workspace_path_str.as_deref() {
            Some(ws) => {
                let abs = crate::engine::workspace::resolve_workspace_fs(repo, ws);
                load_phase_reports(&abs.to_string_lossy())?.unwrap_or_default()
            }
            None => Vec::new(),
        }
    } else {
        Vec::new()
    };
    let frontier_consumed = do_resume && stop_after_frontier_consumed(&prior_reports, &stop_after);

    let mut phase_reports: Vec<Value> = phases.iter().map(skeleton_report).collect();
    flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
    flush_active(
        repo,
        process_name,
        execution_id_str.as_deref(),
        workspace_path_str.as_deref(),
        &inputs_mut,
        "running",
        &stop_after,
    );

    let ws_fs = workspace_path_str
        .as_deref()
        .map(|ws| crate::engine::workspace::resolve_workspace_fs(repo, ws));
    let mut guard_session = ws_fs.as_deref().and_then(|ws| {
        super::execution_guard::hooks::maybe_start_session(
            repo,
            Some(ws),
            execution_id_str.as_deref(),
            process_name,
        )
    });

    let mut barrier_prior: Option<String> = None;
    let mut barrier_reason: &'static str = "prior_agent_phase_not_executed";
    let correlation_id = inputs_mut
        .get("correlation_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let mut cut_for_interrupt = false;
    for (idx, phase) in phases.iter().enumerate() {
        let phase_name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let agent_only = delegates_are_only_agents(&phase_delegates(phase));
        if super::process_signals::process_interrupted() && !cut_for_interrupt {
            let mut pending = phase_reports[idx].clone();
            apply_interrupt_to_entry(&mut pending, phase);
            phase_reports[idx] = pending;
            skip_remaining_on_interrupt(&mut phase_reports, phases, idx + 1, idx);
            flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
            flush_active(
                repo,
                process_name,
                execution_id_str.as_deref(),
                workspace_path_str.as_deref(),
                &inputs_mut,
                "interrupted",
                &stop_after,
            );
            cut_for_interrupt = true;
            break;
        }
        if let Some(prior) = barrier_prior.as_deref() {
            if barrier_reason == "validation_no_apto" {
                if phase_name == "Cierre de entrega" {
                    let mut blocked = blocked_validation_no_apto_delivery_entry(phase);
                    attach_phase_id(&mut blocked, phase);
                    phase_reports[idx] = blocked;
                    flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
                    continue;
                }
                if phase_name != "Cierre documental en rama" {
                    let skip = agent_only || is_verify_or_close_phase(phase_name);
                    if skip {
                        let mut skipped =
                            skipped_barrier_entry_reason(phase, prior, barrier_reason);
                        attach_phase_id(&mut skipped, phase);
                        phase_reports[idx] = skipped;
                        flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
                        continue;
                    }
                }
            } else {
                let skip = if agent_only {
                    true
                } else if verification_allowed_despite_barrier(
                    phase_name,
                    process_name,
                    repo,
                    &inputs_mut,
                ) {
                    false
                } else {
                    is_verify_or_close_phase(phase_name)
                };
                if skip {
                    let mut skipped = skipped_barrier_entry_reason(phase, prior, barrier_reason);
                    attach_phase_id(&mut skipped, phase);
                    phase_reports[idx] = skipped;
                    flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
                    continue;
                }
            }
        }

        if do_resume {
            if let Some(prev) = prior_report_for_phase(&prior_reports, phase) {
                match resume_skip_or_block(repo, process_name, phase, prev, &inputs_mut) {
                    Ok(Some(skipped)) => {
                        phase_reports[idx] = skipped;
                        flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
                        continue;
                    }
                    Ok(None) => {}
                    Err(block) => {
                        phase_reports[idx] = block.clone();
                        flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
                        flush_active(
                            repo,
                            process_name,
                            execution_id_str.as_deref(),
                            workspace_path_str.as_deref(),
                            &inputs_mut,
                            "failed",
                            &stop_after,
                        );
                        state["phase_reports"] = json!(phase_reports);
                        return Ok(OrchestratorEnvelope {
                            success: false,
                            status_code: 1,
                            data: Some(json!({
                                "process_name": process_name,
                                "friction_id": "resume_design_artifacts_missing",
                                "blocked": block,
                            })),
                            error: Some("resume_design_artifacts_missing".into()),
                            execution_report: Some(json!({
                                "process_name": process_name,
                                "phases": phase_reports,
                            })),
                            exit_code: 1,
                        });
                    }
                }
            }
        }

        // pre-fase write-ahead
        {
            let mut pending = phase_reports[idx].clone();
            pending["status"] = json!("in_progress");
            attach_phase_id(&mut pending, phase);
            phase_reports[idx] = pending;
            flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
        }

        let delegates = phase_delegates(phase);
        if let Some(cid) = correlation_id {
            super::progress_trace::emit_progress_trace(
                repo,
                cid,
                phase_name,
                &delegates,
                "start",
                None,
                Some(process_name),
                None,
            );
        }
        if let Some(session) = guard_session.as_mut() {
            super::execution_guard::hooks::pulse_phase_changed(session, phase_name, None);
        }

        let phase_t0 = Instant::now();
        let raw_entry = if guard_session.is_some() {
            execute_phase_with_live_watchdog(
                &mut guard_session,
                repo,
                phase,
                process_name,
                process_def,
                &inputs_mut,
                &mut state,
                phase_name,
            )
        } else {
            execute_phase(
                repo,
                phase,
                process_name,
                process_def,
                &inputs_mut,
                &mut state,
            )
        };
        let mut entry =
            execution_workspace_report::inject_elapsed_ms(raw_entry, phase_t0.elapsed().as_millis() as i64);

        if let Some(session) = guard_session.as_mut() {
            let status_str = entry.get("status").and_then(|v| v.as_str()).unwrap_or("");
            if matches!(
                status_str,
                "executed" | "ok" | "success" | "skipped" | "awaiting_agents"
            ) {
                super::execution_guard::hooks::renew_after_phase_success(session, phase_name);
            }
            super::execution_guard::hooks::pulse_periodic(session, phase_name);
            let status_str = entry.get("status").and_then(|v| v.as_str()).unwrap_or("");
            let exit_code = if matches!(
                status_str,
                "executed" | "ok" | "success" | "skipped" | "awaiting_agents"
            ) {
                0
            } else {
                1
            };
            let err_fp = entry
                .get("error")
                .and_then(|v| v.as_str())
                .or_else(|| entry.get("message").and_then(|v| v.as_str()))
                .unwrap_or("")
                .to_string();
            let action_id = phase
                .get("id")
                .and_then(|v| v.as_str())
                .or_else(|| phase.get("phase_id").and_then(|v| v.as_str()))
                .unwrap_or(phase_name)
                .to_string();
            let _ = super::execution_guard::hooks::record_step(
                session,
                sddia_process_guard::StepInput {
                    phase: phase_name.to_string(),
                    action_id,
                    exit_code,
                    error_fingerprint: err_fp,
                    tail_hint: None,
                    injected_workspace_digest: None,
                },
            );
            if let Some(hook) = super::execution_guard::hooks::check_fracture(session)
                .map_err(|e| format!("execution_guard: {e}"))?
            {
                let fractured = hook.fractured;
                // AUT-154: preservar write-ahead / phase_reports; no borrar workspace.
                phase_reports[idx] = entry.clone();
                flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
                flush_active(
                    repo,
                    process_name,
                    execution_id_str.as_deref(),
                    workspace_path_str.as_deref(),
                    &inputs_mut,
                    "failed",
                    &stop_after,
                );
                return finalize_process_fracture_envelope(
                    repo,
                    process_name,
                    toll_start,
                    &inputs_mut,
                    &mut state,
                    &phase_reports,
                    &fractured,
                    correlation_id,
                );
            }
        }
        attach_phase_id(&mut entry, phase);
        if let Some(cid) = correlation_id {
            let status = entry.get("status").and_then(|v| v.as_str());
            let verdict =
                super::progress_trace::short_verdict(&entry, state.get("handoff"));
            super::progress_trace::emit_progress_trace(
                repo,
                cid,
                phase_name,
                &delegates,
                "end",
                status,
                Some(process_name),
                verdict.as_deref(),
            );
        }
        let apply_stop = !(frontier_consumed
            && phase_id_of(phase).map(|id| stop_after.iter().any(|s| s == id)).unwrap_or(false));
        if apply_stop {
            if let Some((prior, reason)) = barrier_from_phase_entry(
                &entry,
                agent_only,
                phase,
                phase_name,
                process_name,
                repo,
                &inputs_mut,
                &stop_after,
            ) {
                barrier_prior = Some(prior);
                barrier_reason = reason;
            }
        }
        if phase_name == "Verificación"
            && process_has_doc_cascade_delivery(process_name)
            && super::lifecycle_phase_action::validacion_blocks_delivery_close(repo, &inputs_mut)
        {
            barrier_prior = Some(
                entry
                    .get("status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("executed")
                    .to_string(),
            );
            barrier_reason = "validation_no_apto";
            // D1: degradar DESPUÉS de armar la barrera y ANTES de persistir.
            degrade_verification_entry_on_validation_no_apto(&mut entry);
        }
        if entry_is_interrupted(&entry) || super::process_signals::process_interrupted() {
            let mut fixed = entry;
            if !entry_is_interrupted(&fixed) {
                apply_interrupt_to_entry(&mut fixed, phase);
            }
            phase_reports[idx] = fixed;
            skip_remaining_on_interrupt(&mut phase_reports, phases, idx + 1, idx);
            flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
            flush_active(
                repo,
                process_name,
                execution_id_str.as_deref(),
                workspace_path_str.as_deref(),
                &inputs_mut,
                "interrupted",
                &stop_after,
            );
            cut_for_interrupt = true;
            break;
        }
        phase_reports[idx] = entry;
        flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
        let idx_status =
            idx_active_status_from_barrier(barrier_prior.is_some(), barrier_reason);
        flush_active(
            repo,
            process_name,
            execution_id_str.as_deref(),
            workspace_path_str.as_deref(),
            &inputs_mut,
            idx_status,
            &stop_after,
        );
    }
    state["phase_reports"] = json!(phase_reports);

    let final_status = final_active_status_from_reports(&phase_reports, cut_for_interrupt);
    flush_reports(repo, workspace_path_str.as_deref(), &phase_reports);
    flush_active(
        repo,
        process_name,
        execution_id_str.as_deref(),
        workspace_path_str.as_deref(),
        &inputs_mut,
        final_status,
        &stop_after,
    );

    let mut data = json!({
        "process_name": process_name,
        "handoff": state.get("handoff").cloned().unwrap_or(json!({})),
    });
    for key in [
        "workspace_path",
        "execution_id",
        "pr_url",
        "event_id",
        "event_uri",
        "pbi_archived_path",
        "delivery_close",
    ] {
        if let Some(v) = state.get(key) {
            data[key] = v.clone();
        }
    }
    if let Some(ws) = state.get("workspace") {
        if let Some(obj) = ws.as_object() {
            for (k, v) in obj {
                if data.get(k).is_none() {
                    data[k] = v.clone();
                }
            }
        }
    }

    let verdict = super::phase_terminal::aggregate_execution_terminal(&phase_reports, &state);
    let status_code = verdict.status_code;
    let duration_ms = toll_start
        .map(|t| t.elapsed().as_millis() as i64)
        .unwrap_or(0);

    super::phase_terminal::apply_failed_phase_fields(&mut data, &verdict);
    project_execution_status_fields(&mut data, &phase_reports, &state, final_status);
    if let Some(phase) = phase_reports.iter().find(|p| {
        p.get("phase_name").and_then(|v| v.as_str()) == Some("Cierre de entrega")
    }) {
        let st = phase.get("status").and_then(|v| v.as_str()).unwrap_or("");
        let soft = phase.get("fail_soft").and_then(|v| v.as_bool()) == Some(true);
        if !soft && (st == "blocked" || st == "failed") {
            if let Some(v) = phase.get("blocking_findings") {
                data["blocking_findings"] = v.clone();
            }
            if let Some(v) = phase.get("blocked_phase") {
                data["blocked_phase"] = v.clone();
            }
            if let Some(v) = phase.get("child_execution_id") {
                data["child_execution_id"] = v.clone();
            }
        }
    }

    data["memory_atom_projection"] = super::memory_atom_project::run_close_projections_fail_soft(
        repo,
        &state,
        &inputs_mut,
        &phase_reports,
    );

    if toll_start.is_some() {
        let toll = thermodynamic::run(
            repo,
            process_name,
            &state,
            &inputs_mut,
            status_code,
            duration_ms,
            verdict.success,
        );
        data["thermodynamic_toll"] = toll;
        maybe_cleanup_audit_after_peaje_if_init_failed(
            repo,
            &inputs_mut,
            &state,
            &phase_reports,
        );
    }
    relativize_cycle_paths_in_data(repo, &mut data);

    let workspace_path = state
        .get("workspace_path")
        .or_else(|| state.get("workspace").and_then(|w| w.get("workspace_path")))
        .and_then(|v| v.as_str());
    let execution_id = state.get("execution_id").and_then(|v| v.as_str());
    execution_workspace_report::try_persist_execution_report(
        repo,
        process_name,
        thermodynamic::is_exempt(process_name),
        workspace_path,
        execution_id,
        correlation_id,
        status_code,
        duration_ms,
        &phase_reports,
    );

    Ok(OrchestratorEnvelope {
        success: verdict.success,
        status_code,
        data: Some(data),
        error: verdict.error.clone(),
        execution_report: Some(json!({
            "process_name": process_name,
            "phases": phase_reports,
        })),
        exit_code: status_code,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::agent_runtime;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use std::fs;
    use std::path::Path;

    fn feat(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Feature, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn fix(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Fix, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn agent_phase(name: &str, agent: &str) -> Value {
        json!({
            "name": name,
            "delegates_to": [format!("agent:{agent}")]
        })
    }

    #[test]
    fn aut233_tel_1_fracture_envelope_runs_thermodynamic_and_report() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        std::fs::create_dir_all(repo.join("docs/fixes/aut-233/ws")).unwrap();
        let fractured = ProcessFracturedDto {
            fracture_kind: FractureKindDto::ProcessStalled,
            execution_id: "e-tel".into(),
            process_name: "bug-fix".into(),
            phase: "Ejecución".into(),
            last_heartbeat_at: "2026-12-12T12:00:00Z".into(),
            resumable: true,
            checkpoint_ref: "docs/fixes/aut-233/ws".into(),
            tail_output: String::new(),
            repeated_fingerprints: None,
        };
        let mut state = json!({
            "execution_id": "e-tel",
            "workspace_path": "docs/fixes/aut-233/ws",
        });
        let inputs = json!({"tracker_ref": "AUT-233"});
        let phase_reports = vec![json!({"status": "failed", "phase_name": "Ejecución"})];
        let env = finalize_process_fracture_envelope(
            repo,
            "bug-fix",
            Some(Instant::now()),
            &inputs,
            &mut state,
            &phase_reports,
            &fractured,
            None,
        )
        .expect("envelope");
        assert!(!env.success);
        assert_eq!(env.error.as_deref(), Some("process_fractured"));
        assert!(env
            .data
            .as_ref()
            .and_then(|d| d.get("thermodynamic_toll"))
            .is_some());
        let report = repo.join("docs/fixes/aut-233/ws/execution_report.json");
        assert!(
            report.is_file(),
            "execution_report bajo TempDir/repo, no CWD del crate"
        );
        let cwd_leak = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/fixes/aut-233/ws/execution_report.json");
        assert!(!cwd_leak.is_file(), "no leak bajo CARGO_MANIFEST_DIR");
    }

    #[test]
    fn aut229_relay_active_is_configured_for_enables_agent_runtime_path() {
        let _guard = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        std::env::set_var("SDDIA_AGENT_RELAY_IDE", "1");
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repo root");
        assert!(agent_runtime::is_configured_for(&repo, &json!({})));
        std::env::remove_var("SDDIA_AGENT_RELAY_IDE");
    }

    #[test]
    fn aut232_prior_barrier_persists_awaiting_agents_not_completed() {
        assert_eq!(
            super::idx_active_status_from_barrier(true, "prior_agent_phase_not_executed"),
            "awaiting_agents"
        );
        let reports = vec![
            json!({"phase_name": "Diseño", "status": "simulated"}),
            json!({
                "phase_name": "Ejecución",
                "status": "skipped",
                "reason": "prior_agent_phase_not_executed"
            }),
        ];
        assert_eq!(
            super::final_active_status_from_reports(&reports, false),
            "awaiting_agents"
        );
        assert_ne!(
            super::final_active_status_from_reports(&reports, false),
            "completed"
        );
    }

    #[test]
    fn aut251_simulated_verification_without_prior_reason_is_awaiting_agents() {
        let reports = vec![
            json!({"phase_name": "Diseño del fix", "status": "executed"}),
            json!({"phase_name": "Ejecución", "status": "executed"}),
            json!({
                "phase_name": "Verificación",
                "status": "simulated",
                "handler": "agent-runtime",
                "note": "SDDIA_AGENT_RELAY_IDE=1; relevo IDE"
            }),
            json!({"phase_name": "Cierre de entrega", "status": "executed"}),
        ];
        assert_eq!(
            super::final_active_status_from_reports(&reports, false),
            "awaiting_agents"
        );
        let soft = vec![json!({
            "phase_name": "Verificación",
            "status": "simulated",
            "fail_soft": true
        })];
        assert_eq!(
            super::final_active_status_from_reports(&soft, false),
            "completed"
        );
    }

    #[test]
    fn aut251_run_generic_projects_awaiting_agents_under_relay() {
        let reports = vec![json!({
            "phase_name": "Verificación",
            "status": "simulated",
            "handler": "agent-runtime",
            "note": "SDDIA_AGENT_RELAY_IDE=1; relevo IDE"
        })];
        let final_status = super::final_active_status_from_reports(&reports, false);
        let mut data = json!({"process_name": "bug-fix"});
        super::project_execution_status_fields(&mut data, &reports, &json!({}), final_status);
        assert_eq!(data["execution_status"], "awaiting_agents");
        assert_eq!(data["awaiting_agents"], true);
        assert_eq!(
            sddia_io::derive_process_execution_status(&reports, &json!({})),
            sddia_io::ProcessExecutionStatusDto::AwaitingAgents
        );
    }

    #[test]
    fn barrier_helpers_classify_statuses() {
        assert!(agent_phase_blocks_downstream("failed"));
        assert!(agent_phase_blocks_downstream("awaiting_agents"));
        assert!(agent_phase_blocks_downstream("blocked"));
        assert!(!agent_phase_blocks_downstream("executed"));
        assert!(!agent_phase_blocks_downstream("simulated"));
        assert!(!agent_phase_blocks_downstream("skipped"));
        assert!(is_verify_or_close_phase("Verificación"));
        assert!(is_verify_or_close_phase("Cierre de entrega"));
        assert!(!is_verify_or_close_phase("Ejecución"));
    }

    #[test]
    fn skipped_barrier_entry_marks_verification() {
        let phase = agent_phase("Verificación", "argos");
        let entry = skipped_barrier_entry(&phase, "failed");
        assert_eq!(entry["status"], "skipped");
        assert_eq!(entry["handler"], "phase-barrier");
        assert_eq!(entry["reason"], "prior_agent_phase_not_executed");
        assert_eq!(entry["prior_status"], "failed");
        assert_eq!(entry["phase_name"], "Verificación");
    }

    #[test]
    fn work_initiated_hooks_tekton_delegate_only() {
        use crate::engine::workspace_init::phase_delegates_to_tekton;
        assert!(phase_delegates_to_tekton(&[json!("agent:tekton")]));
        assert!(!phase_delegates_to_tekton(&[json!("agent:dedalo")]));
    }

    #[test]
    fn empty_delegates_are_not_agent_only() {
        assert!(!delegates_are_only_agents(&[]));
        assert!(delegates_are_only_agents(&[json!("agent:tekton")]));
        assert!(!delegates_are_only_agents(&[
            json!("agent:tekton"),
            json!("skill:git-manager")
        ]));
    }

    #[test]
    fn barrier_sequence_skips_verification_after_failed_execution() {
        struct Fake {
            name: &'static str,
            agent: bool,
            voc: bool,
            status: &'static str,
        }
        let phases = [
            Fake {
                name: "Inicialización",
                agent: false,
                voc: false,
                status: "executed",
            },
            Fake {
                name: "Ejecución",
                agent: true,
                voc: false,
                status: "failed",
            },
            Fake {
                name: "Verificación",
                agent: true,
                voc: true,
                status: "would-invoke-argos",
            },
            Fake {
                name: "Cierre de entrega",
                agent: false,
                voc: true,
                status: "would-close",
            },
        ];
        let mut barrier: Option<&str> = None;
        let mut out: Vec<(&str, &str)> = Vec::new();
        for p in &phases {
            if barrier.is_some() && (p.agent || p.voc) {
                out.push((p.name, "skipped"));
                continue;
            }
            out.push((p.name, p.status));
            if p.agent && agent_phase_blocks_downstream(p.status) {
                barrier = Some(p.status);
            }
        }
        assert_eq!(
            out,
            vec![
                ("Inicialización", "executed"),
                ("Ejecución", "failed"),
                ("Verificación", "skipped"),
                ("Cierre de entrega", "skipped"),
            ]
        );
        assert!(barrier.is_some());
    }

    #[test]
    fn simulated_relay_blocks_close_without_validacion() {
        assert!(simulated_relay_blocks_close(
            "bug-fix",
            "simulated",
            Path::new("/tmp"),
            &json!({"persist_ref": fix("missing")})
        ));
        assert!(!simulated_relay_blocks_close(
            "evolution-audit",
            "simulated",
            Path::new("/tmp"),
            &json!({"persist_ref": fix("missing")})
        ));
    }

    #[test]
    fn barrier_sequence_skips_close_after_simulated_relay_without_validacion() {
        struct Fake {
            name: &'static str,
            agent: bool,
            close: bool,
            status: &'static str,
        }
        let phases = [
            Fake {
                name: "Diseño",
                agent: true,
                close: false,
                status: "simulated",
            },
            Fake {
                name: "Ejecución",
                agent: true,
                close: false,
                status: "simulated",
            },
            Fake {
                name: "Verificación",
                agent: true,
                close: true,
                status: "simulated",
            },
            Fake {
                name: "Cierre documental en rama",
                agent: false,
                close: true,
                status: "would-archive",
            },
            Fake {
                name: "Cierre de entrega",
                agent: false,
                close: true,
                status: "would-close",
            },
        ];
        let process_name = "bug-fix";
        let inputs = json!({"persist_ref": fix("missing-validacion")});
        let repo = Path::new("/tmp");
        let mut barrier: Option<String> = None;
        let mut out: Vec<(&str, &str)> = Vec::new();
        for p in &phases {
            if barrier.is_some() && (p.agent || p.close) {
                out.push((p.name, "skipped"));
                continue;
            }
            out.push((p.name, p.status));
            if p.agent {
                if agent_phase_blocks_downstream(p.status) {
                    barrier = Some(p.status.to_string());
                } else if simulated_relay_blocks_close(process_name, p.status, repo, &inputs) {
                    barrier = Some("awaiting_agents".to_string());
                }
            }
        }
        assert_eq!(
            out,
            vec![
                ("Diseño", "simulated"),
                ("Ejecución", "skipped"),
                ("Verificación", "skipped"),
                ("Cierre documental en rama", "skipped"),
                ("Cierre de entrega", "skipped"),
            ]
        );
        assert_eq!(barrier.as_deref(), Some("awaiting_agents"));
    }

    #[test]
    fn workspace_init_failed_skips_design_execution_and_verification() {
        struct Phase {
            name: &'static str,
            agent: bool,
            entry: Value,
        }
        let phases = [
            Phase {
                name: "Inicialización de Espacio de Trabajo",
                agent: false,
                entry: json!({"handler": "workspace-init", "status": "failed", "error": "dirty-worktree"}),
            },
            Phase {
                name: "Diseño del fix",
                agent: true,
                entry: json!({"status": "would-run"}),
            },
            Phase {
                name: "Ejecución",
                agent: true,
                entry: json!({"status": "would-run"}),
            },
            Phase {
                name: "Verificación",
                agent: true,
                entry: json!({"status": "would-run"}),
            },
        ];
        let mut barrier: Option<String> = None;
        let mut out: Vec<(&str, &str)> = Vec::new();
        for phase in &phases {
            if barrier.is_some() && (phase.agent || is_verify_or_close_phase(phase.name)) {
                out.push((phase.name, "skipped"));
                continue;
            }
            let status = phase
                .entry
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            out.push((phase.name, status));
            let phase_val = json!({"name": phase.name, "id": "x"});
            if let Some((prior, reason)) = barrier_from_phase_entry(
                &phase.entry,
                phase.agent,
                &phase_val,
                phase.name,
                "bug-fix",
                Path::new("/tmp"),
                &json!({}),
                &[],
            ) {
                assert_eq!(reason, "workspace_init_failed");
                barrier = Some(prior);
            }
        }
        assert_eq!(
            out,
            vec![
                ("Inicialización de Espacio de Trabajo", "failed"),
                ("Diseño del fix", "skipped"),
                ("Ejecución", "skipped"),
                ("Verificación", "skipped"),
            ]
        );
        assert_eq!(barrier.as_deref(), Some("failed"));
    }

    #[test]
    fn forge_already_present_skips_barrier() {
        let entry = json!({
            "status": "skipped",
            "reason": "forge_already_present",
            "handler": "forge-reentry-skip",
        });
        assert!(barrier_from_phase_entry(
            &entry,
            true,
            &json!({"name": "Ejecución", "id": "execution"}),
            "Ejecución",
            "feature",
            Path::new("/tmp"),
            &json!({}),
            &[],
        )
        .is_none());
    }

    #[test]
    fn stop_after_by_phase_id_triggers_barrier() {
        let phase = json!({"name": "Diseño de Blueprint", "id": "design", "delegates_to": ["agent:dedalo"]});
        let entry = json!({"status": "executed"});
        let stop = vec!["design".to_string()];
        let hit = barrier_from_phase_entry(
            &entry,
            true,
            &phase,
            "Diseño de Blueprint",
            "feature",
            Path::new("/tmp"),
            &json!({}),
            &stop,
        );
        assert_eq!(hit.unwrap().1, "stop_after");
    }

    #[test]
    fn barrier_sequence_stop_after_phase_id_skips_tekton() {
        struct Fake {
            name: &'static str,
            id: &'static str,
            agent: bool,
            voc: bool,
            status: &'static str,
        }
        let phases = [
            Fake { name: "Inicialización", id: "workspace_init", agent: false, voc: false, status: "executed" },
            Fake { name: "Diseño del fix", id: "design", agent: true, voc: false, status: "executed" },
            Fake { name: "Ejecución", id: "execution", agent: true, voc: false, status: "would-tekton" },
            Fake { name: "Verificación", id: "verification", agent: true, voc: true, status: "would-argos" },
        ];
        let stop_after = ["design"];
        let mut barrier: Option<&str> = None;
        let mut reason = "prior_agent_phase_not_executed";
        let mut out: Vec<(&str, &str, &str)> = Vec::new();
        for p in &phases {
            if barrier.is_some() && (p.agent || p.voc) {
                out.push((p.name, "skipped", reason));
                continue;
            }
            out.push((p.name, p.status, ""));
            if p.agent {
                if agent_phase_blocks_downstream(p.status) {
                    barrier = Some(p.status);
                    reason = "prior_agent_phase_not_executed";
                } else if stop_after.contains(&p.id) && p.status == "executed" {
                    barrier = Some("executed");
                    reason = "stop_after";
                }
            }
        }
        assert_eq!(
            out,
            vec![
                ("Inicialización", "executed", ""),
                ("Diseño del fix", "executed", ""),
                ("Ejecución", "skipped", "stop_after"),
                ("Verificación", "skipped", "stop_after"),
            ]
        );
    }

    #[test]
    fn persist_phase_reports_atomic_writes_file() {
        let dir = std::env::temp_dir().join(format!("sddia-pr-{}", Uuid::new_v4()));
        let reports = vec![json!({"phase_name": "Diseño del fix", "phase_id": "design", "status": "executed"})];
        persist_phase_reports_atomic(dir.to_str().unwrap(), &reports).expect("write");
        let raw = fs::read_to_string(dir.join("phase_reports.json")).expect("read");
        assert!(raw.contains("design"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn normalize_stop_after_legacy_string_via_registry() {
        use super::super::execution_registry::normalize_stop_after;
        assert_eq!(normalize_stop_after(&json!("design")).unwrap(), vec!["design".to_string()]);
        assert_eq!(
            normalize_stop_after(&json!(["design", "execution"])).unwrap(),
            vec!["design".to_string(), "execution".to_string()]
        );
    }

    #[test]
    fn resume_after_provider_switch_from_awaiting_agents_advances_when_design_ready() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist_rel = feat("switch-demo");
        let persist = repo.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(
            persist.join("spec.md"),
            "---\nexecution_id: \"old-id\"\n---\n# spec\n",
        )
        .unwrap();
        fs::write(
            persist.join("plan.md"),
            "---\nexecution_id: \"old-id\"\n---\n# plan\n",
        )
        .unwrap();
        let design_phase = json!({
            "id": "design",
            "name": "Diseño de Blueprint",
            "delegates_to": ["agent:dedalo"]
        });
        let prior = json!({
            "phase_id": "design",
            "phase_name": "Diseño de Blueprint",
            "status": "awaiting_agents",
            "llm_provider": "cursor",
            "thinking_profile": "reasoning"
        });
        let inputs = json!({
            "persist_ref": persist_rel,
            "execution_id": "live-switch-id",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "feature", &design_phase, &prior, &inputs)
            .expect("design ready should not block");
        let completed = res.expect("design phase should be marked completed on resume");
        assert_eq!(completed["status"], "executed");
        assert_eq!(completed["reason"], "interactive_relay_artifacts_ready");
        assert_eq!(completed["llm_provider"], "cursor");
        let updated_spec = fs::read_to_string(persist.join("spec.md")).unwrap();
        assert!(updated_spec.contains("live-switch-id"));
    }

    #[test]
    fn resume_skip_relanza_prior_agent_phase_not_executed() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let phase = json!({
            "id": "verification",
            "name": "Verificación",
            "delegates_to": ["agent:argos"]
        });
        let prior = json!({
            "phase_id": "verification",
            "phase_name": "Verificación",
            "status": "skipped",
            "skipped": true,
            "handler": "phase-barrier",
            "reason": "prior_agent_phase_not_executed",
            "prior_status": "failed"
        });
        let inputs = json!({
            "persist_ref": feat("man-57"),
            "execution_id": "resume-barrier",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "feature", &phase, &prior, &inputs)
            .expect("prior_agent_phase_not_executed should relaunch");
        assert!(res.is_none(), "expected Ok(None) relaunch, got {res:?}");
    }

    #[test]
    fn resume_skip_keeps_forge_already_present() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist_rel = feat("man-57");
        let persist = repo.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(persist.join("implementation.md"), "# impl\nveredicto ok\n").unwrap();
        fs::write(
            persist.join("execution.md"),
            "# exec\n\nOráculos: git_status OK; cargo test OK.\n",
        )
        .unwrap();
        let phase = json!({
            "id": "execution",
            "name": "Ejecución",
            "delegates_to": ["agent:tekton"]
        });
        let prior = json!({
            "phase_id": "execution",
            "phase_name": "Ejecución",
            "status": "skipped",
            "skipped": true,
            "handler": "forge-reentry-skip",
            "reason": "forge_already_present"
        });
        let inputs = json!({
            "persist_ref": persist_rel,
            "execution_id": "forge-keep",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "feature", &phase, &prior, &inputs)
            .expect("forge_already_present should keep");
        let kept = res.expect("should keep skipped forge entry");
        assert_eq!(kept["reason"], "forge_already_present");
        assert_eq!(kept["status"], "skipped");
    }

    #[test]
    fn aut166_try_skip_forge_none_when_execution_oracles_incomplete() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist_rel = fix("aut-166-skip");
        let persist = repo.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(persist.join("implementation.md"), "# impl\n").unwrap();
        fs::write(
            persist.join("execution.md"),
            "# exec\n\nNO EJECUTADO (Shell Rejected)\n",
        )
        .unwrap();
        let phase = json!({
            "id": "execution",
            "name": "Ejecución",
            "delegates_to": ["agent:tekton"]
        });
        let inputs = json!({ "persist_ref": persist_rel });
        assert!(try_skip_forge_agent_phase(repo, "bug-fix", "Ejecución", &phase, &inputs).is_none());
    }

    #[test]
    fn aut166_try_skip_forge_keeps_when_execution_oracles_complete() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist_rel = fix("aut-166-skip-ok");
        let persist = repo.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(persist.join("implementation.md"), "# impl\n").unwrap();
        fs::write(
            persist.join("execution.md"),
            "# exec\n\nOráculos: git_status OK; sddia-qa run-cargo-test OK.\n",
        )
        .unwrap();
        let phase = json!({
            "id": "execution",
            "name": "Ejecución",
            "delegates_to": ["agent:tekton"]
        });
        let inputs = json!({ "persist_ref": persist_rel });
        let skipped = try_skip_forge_agent_phase(repo, "bug-fix", "Ejecución", &phase, &inputs)
            .expect("complete oracles should skip");
        assert_eq!(skipped["reason"], "forge_already_present");
    }

    #[test]
    fn aut166_resume_relaunch_forge_when_oracles_incomplete() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist_rel = feat("aut-166-resume");
        let persist = repo.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(persist.join("implementation.md"), "# impl\n").unwrap();
        fs::write(
            persist.join("execution.md"),
            "# exec\n\nShell Rejected\n",
        )
        .unwrap();
        let phase = json!({
            "id": "execution",
            "name": "Ejecución",
            "delegates_to": ["agent:tekton"]
        });
        let prior = json!({
            "phase_id": "execution",
            "phase_name": "Ejecución",
            "status": "skipped",
            "skipped": true,
            "handler": "forge-reentry-skip",
            "reason": "forge_already_present"
        });
        let inputs = json!({
            "persist_ref": persist_rel,
            "execution_id": "forge-relaunch",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "feature", &phase, &prior, &inputs)
            .expect("incomplete oracles should not block");
        assert!(res.is_none(), "expected Ok(None) relaunch, got {res:?}");
    }

    #[test]
    fn aut166_incomplete_oracles_do_not_allow_verification_shortcut() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist_rel = fix("aut-166-verify");
        let persist = repo.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(persist.join("implementation.md"), "# impl\n").unwrap();
        fs::write(
            persist.join("execution.md"),
            "# exec\n\nNO EJECUTADO\n",
        )
        .unwrap();
        let inputs = json!({ "persist_ref": persist_rel });
        assert!(!verification_allowed_despite_barrier(
            "Verificación",
            "bug-fix",
            repo,
            &inputs
        ));
    }

    #[test]
    fn resume_skip_relanza_stop_after() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let phase = json!({
            "id": "execution",
            "name": "Ejecución",
            "delegates_to": ["agent:tekton"]
        });
        let prior = json!({
            "phase_id": "execution",
            "phase_name": "Ejecución",
            "status": "skipped",
            "skipped": true,
            "handler": "phase-barrier",
            "reason": "stop_after",
            "prior_status": "executed"
        });
        let inputs = json!({
            "persist_ref": feat("x"),
            "execution_id": "stop-after-relaunch",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "feature", &phase, &prior, &inputs)
            .expect("stop_after should relaunch");
        assert!(res.is_none(), "expected Ok(None) for stop_after, got {res:?}");
    }

    #[test]
    fn aut312_resume_skip_relanza_process_interrupted() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let phase = json!({
            "id": "verification",
            "name": "Verificación",
            "delegates_to": ["agent:argos"]
        });
        let prior = json!({
            "phase_id": "verification",
            "phase_name": "Verificación",
            "status": "skipped",
            "skipped": true,
            "handler": "phase-barrier",
            "reason": "process_interrupted",
            "prior_status": "interrupted"
        });
        let inputs = json!({
            "persist_ref": fix("aut-312"),
            "execution_id": "aut312-relaunch-skip",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "bug-fix", &phase, &prior, &inputs)
            .expect("process_interrupted should relaunch");
        assert!(res.is_none(), "expected Ok(None) relaunch, got {res:?}");
    }

    #[test]
    fn aut312_resume_relanza_interrupted_status() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let phase = json!({
            "id": "execution",
            "name": "Ejecución",
            "delegates_to": ["agent:tekton"]
        });
        let prior = json!({
            "phase_id": "execution",
            "phase_name": "Ejecución",
            "status": "interrupted",
            "error_code": "PROCESS_INTERRUPTED"
        });
        let persist_rel = fix("aut-312-interrupted");
        let persist = repo.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(persist.join("spec.md"), "# spec\n").unwrap();
        let inputs = json!({
            "persist_ref": persist_rel,
            "execution_id": "aut312-relaunch-interrupted",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "bug-fix", &phase, &prior, &inputs)
            .expect("interrupted should relaunch");
        assert!(res.is_none(), "expected Ok(None) explicit relaunch, got {res:?}");
    }

    // AUT-268: ledger preserves blocked/failed (not collapsed to completed).
    #[test]
    fn aut268_blocked_phase_persists_blocked_not_completed() {
        let reports = vec![
            json!({"phase_name": "Diseño", "status": "executed"}),
            json!({
                "phase_name": "Verificación",
                "status": "blocked",
                "handler": "agent-runtime"
            }),
        ];
        assert_eq!(
            super::final_active_status_from_reports(&reports, false),
            "blocked"
        );
        assert_ne!(
            super::final_active_status_from_reports(&reports, false),
            "completed"
        );
    }

    #[test]
    fn aut268_failed_phase_persists_failed_not_completed() {
        let reports = vec![
            json!({"phase_name": "Diseño", "status": "executed"}),
            json!({
                "phase_name": "Ejecución",
                "status": "failed",
                "error_code": "HANDLER_FAILED",
                "error": "boom"
            }),
        ];
        assert_eq!(
            super::final_active_status_from_reports(&reports, false),
            "failed"
        );
        assert_ne!(
            super::final_active_status_from_reports(&reports, false),
            "completed"
        );
    }

    #[test]
    fn aut268_failed_beats_simulated_awaiting() {
        let reports = vec![
            json!({"phase_name": "Diseño", "status": "failed", "error_code": "X"}),
            json!({"phase_name": "Verificación", "status": "simulated"}),
        ];
        assert_eq!(
            super::final_active_status_from_reports(&reports, false),
            "failed"
        );
    }

    #[test]
    fn aut268_blocked_beats_prior_agent_awaiting() {
        let reports = vec![
            json!({
                "phase_name": "Verificación",
                "status": "blocked",
                "handler": "agent-runtime"
            }),
            json!({
                "phase_name": "Cierre",
                "status": "skipped",
                "reason": "prior_agent_phase_not_executed"
            }),
        ];
        assert_eq!(
            super::final_active_status_from_reports(&reports, false),
            "blocked"
        );
    }

    #[test]
    fn aut268_fail_soft_failed_does_not_promote() {
        let soft = vec![json!({
            "phase_name": "Toll IO",
            "status": "failed",
            "fail_soft": true,
            "error": "io soft"
        })];
        assert_eq!(
            super::final_active_status_from_reports(&soft, false),
            "completed"
        );
    }

    #[test]
    fn aut352_ppr_fail_soft_timeout_does_not_promote_ledger() {
        let soft = vec![json!({
            "phase_name": "Triaje documental",
            "status": "interrupted",
            "fail_soft": true,
            "error_code": "PROVIDER_TIMEOUT",
            "error": "agent-runtime-timeout"
        })];
        assert_eq!(
            super::final_active_status_from_reports(&soft, false),
            "completed"
        );
    }

    #[test]
    fn aut268_project_fields_blocked_and_failed() {
        let blocked = vec![json!({
            "phase_name": "Verificación",
            "status": "blocked",
            "handler": "agent-runtime"
        })];
        let final_blocked = super::final_active_status_from_reports(&blocked, false);
        let mut data_b = json!({"process_name": "bug-fix"});
        super::project_execution_status_fields(&mut data_b, &blocked, &json!({}), final_blocked);
        assert_eq!(data_b["execution_status"], "blocked");
        assert_eq!(data_b["awaiting_agents"], false);

        let failed = vec![json!({
            "phase_name": "Ejecución",
            "status": "failed",
            "error_code": "HANDLER_FAILED"
        })];
        let final_failed = super::final_active_status_from_reports(&failed, false);
        let mut data_f = json!({"process_name": "bug-fix"});
        super::project_execution_status_fields(&mut data_f, &failed, &json!({}), final_failed);
        assert_eq!(data_f["execution_status"], "failed");
        assert_eq!(data_f["awaiting_agents"], false);
    }

    #[test]
    fn aut312_final_status_process_interrupted_not_completed() {
        let reports = vec![
            json!({"phase_name": "Diseño del fix", "status": "executed"}),
            json!({"phase_name": "Ejecución", "status": "executed"}),
            json!({
                "phase_name": "Verificación",
                "status": "skipped",
                "skipped": true,
                "handler": "phase-barrier",
                "reason": "process_interrupted",
                "prior_status": "interrupted"
            }),
            json!({
                "phase_name": "Cierre de entrega",
                "status": "skipped",
                "reason": "process_interrupted"
            }),
        ];
        assert_eq!(
            super::final_active_status_from_reports(&reports, false),
            "interrupted"
        );
        assert_ne!(
            super::final_active_status_from_reports(&reports, false),
            "completed"
        );
    }

    #[test]
    fn aut312_final_status_stop_after_still_awaiting_agents() {
        let reports = vec![
            json!({"phase_name": "Diseño", "status": "executed"}),
            json!({
                "phase_name": "Ejecución",
                "status": "skipped",
                "reason": "stop_after"
            }),
        ];
        assert_eq!(
            super::final_active_status_from_reports(&reports, false),
            "awaiting_agents"
        );
        let prior = vec![json!({
            "phase_name": "Ejecución",
            "status": "skipped",
            "reason": "prior_agent_phase_not_executed"
        })];
        assert_eq!(
            super::final_active_status_from_reports(&prior, false),
            "awaiting_agents"
        );
    }

    #[test]
    fn aut230_ex1_interrupt_marks_tail_skipped_and_fails_terminal() {
        let phases = vec![
            json!({"id": "execution", "name": "Ejecución"}),
            json!({"id": "verification", "name": "Verificación"}),
        ];
        let mut reports = vec![
            json!({"phase_name": "Ejecución", "status": "executed"}),
            json!({"phase_name": "Verificación", "status": "in_progress"}),
        ];
        let mut causal = reports[1].clone();
        apply_interrupt_to_entry(&mut causal, &phases[1]);
        reports[1] = causal;
        skip_remaining_on_interrupt(&mut reports, &phases, 2, 1);
        assert_eq!(reports[1]["status"], "interrupted");
        assert_eq!(
            reports[1]["error_code"],
            crate::engine::agent_runtime::ERR_PROCESS_INTERRUPTED
        );
        let v = crate::engine::phase_terminal::aggregate_execution_terminal(&reports, &json!({}));
        assert!(!v.success);
        assert_eq!(v.status_code, 1);
    }

    #[test]
    fn aut269_relativize_cycle_paths_in_data_belt() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let abs_ws = repo
            .join(".SddIA/workspaces/bug-fix/eid-aut269")
            .to_string_lossy()
            .replace('\\', "/");
        let abs_audit = repo
            .join("docs/audits/AUT-269.md")
            .to_string_lossy()
            .replace('\\', "/");
        let mut data = json!({
            "workspace_path": abs_ws,
            "project_root": repo.to_string_lossy().replace('\\', "/"),
            "thermodynamic_toll": {
                "llm_process_peaje": { "path": abs_audit, "written": true }
            }
        });
        relativize_cycle_paths_in_data(repo, &mut data);
        assert_eq!(
            data["workspace_path"].as_str(),
            Some(".SddIA/workspaces/bug-fix/eid-aut269")
        );
        assert_eq!(data["project_root"].as_str(), Some("."));
        assert_eq!(
            data["thermodynamic_toll"]["llm_process_peaje"]["path"].as_str(),
            Some("docs/audits/AUT-269.md")
        );
        assert!(!data["workspace_path"].as_str().unwrap().starts_with('/'));
    }

    #[test]
    fn aut275_relativize_attestation_path_belt() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        let abs_att = repo
            .join("docs/qa/aut275.json")
            .to_string_lossy()
            .replace('\\', "/");
        let outside = td
            .path()
            .join("outside-aut275.json")
            .to_string_lossy()
            .replace('\\', "/");
        let mut data = json!({
            "attestation_path": abs_att,
            "workspace_path": repo
                .join(".SddIA/workspaces/bug-fix/aut275")
                .to_string_lossy()
                .replace('\\', "/"),
        });
        relativize_cycle_paths_in_data(&repo, &mut data);
        assert_eq!(
            data["attestation_path"].as_str(),
            Some("docs/qa/aut275.json")
        );
        assert!(!data["attestation_path"].as_str().unwrap_or("/").starts_with('/'));
        let mut escaped = json!({"attestation_path": outside});
        relativize_cycle_paths_in_data(&repo, &mut escaped);
        assert!(escaped.get("attestation_path").is_none());
    }

    #[test]
    fn aut278_blocked_ready() {
        let repo_td = tempfile::tempdir().unwrap();
        let cache_td = tempfile::tempdir().unwrap();
        let repo = repo_td.path();
        let persist = fix("aut278-blk");
        let eid = "eid-aut278-blk";
        let origin = cache_td.path().join(eid).join(&persist);
        fs::create_dir_all(&origin).unwrap();
        fs::write(origin.join("spec.md"), "# spec blocked\n").unwrap();
        let _guard = agent_runtime::McpCacheRootGuard::set(cache_td.path());
        let phase = json!({"id": "design", "name": "Diseño del fix"});
        let prior = json!({"phase_id": "design", "status": "blocked"});
        let inputs = json!({
            "persist_ref": persist,
            "execution_id": eid,
            "resume": true
        });
        let completed = resume_skip_or_block(repo, "bug-fix", &phase, &prior, &inputs)
            .expect("blocked+ready")
            .expect("promoted");
        assert_eq!(completed["status"], "executed");
        assert_eq!(completed["reason"], "interactive_relay_artifacts_ready");
        assert!(design_artifacts_ready(repo, &inputs, false));
    }

    #[test]
    fn aut278_blocked_not_ready() {
        let repo_td = tempfile::tempdir().unwrap();
        let repo = repo_td.path();
        let persist = fix("aut278-miss");
        let phase = json!({"id": "design", "name": "Diseño del fix"});
        let prior = json!({"phase_id": "design", "status": "blocked"});
        let inputs = json!({
            "persist_ref": persist,
            "execution_id": "eid-aut278-miss",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "bug-fix", &phase, &prior, &inputs)
            .expect("fail-closed");
        assert!(res.is_none());
        assert!(!design_artifacts_ready(repo, &inputs, false));
    }

    #[test]
    fn aut278_executed_design_projects() {
        let repo_td = tempfile::tempdir().unwrap();
        let cache_td = tempfile::tempdir().unwrap();
        let repo = repo_td.path();
        let persist = fix("aut278-ex");
        let eid = "eid-aut278-ex";
        let origin = cache_td.path().join(eid).join(&persist);
        fs::create_dir_all(&origin).unwrap();
        fs::write(origin.join("spec.md"), "# spec executed\n").unwrap();
        let _guard = agent_runtime::McpCacheRootGuard::set(cache_td.path());
        let design = json!({"id": "design", "name": "Diseño del fix"});
        let prior = json!({"phase_id": "design", "status": "executed"});
        let inputs = json!({
            "persist_ref": persist,
            "execution_id": eid,
            "resume": true
        });
        let skipped = resume_skip_or_block(repo, "bug-fix", &design, &prior, &inputs)
            .expect("executed design")
            .expect("skip");
        assert_eq!(skipped["reason"], "resume_already_executed");
        assert!(design_artifacts_ready(repo, &inputs, false));
        let execution = json!({"id": "execution", "name": "Ejecución"});
        let exec_prior = json!({"phase_id": "execution", "status": "blocked"});
        let gate = resume_skip_or_block(repo, "bug-fix", &execution, &exec_prior, &inputs);
        assert!(gate.is_ok());
    }

    #[test]
    fn aut344_validation_no_apto_barrier_blocks_delivery_close_phase() {
        let phase = json!({
            "name": "Cierre de entrega",
            "delegates_to": ["action:delivery-close-cycle"]
        });
        let blocked = blocked_validation_no_apto_delivery_entry(&phase);
        assert_eq!(blocked["status"], "blocked");
        assert_eq!(blocked["friction_id"], "validacion_not_apto");
        assert_eq!(blocked["reason"], "validation_no_apto");
        let reports = vec![
            json!({"phase_name": "Verificación", "status": "executed"}),
            json!({"phase_name": "Cierre documental en rama", "status": "executed", "skipped": true}),
            blocked,
        ];
        assert_eq!(final_active_status_from_reports(&reports, false), "blocked");
        assert_eq!(
            idx_active_status_from_barrier(true, "validation_no_apto"),
            "blocked"
        );
        let src = include_str!("executor.rs");
        assert!(src.contains("validacion_blocks_delivery_close"));
        assert!(src.contains("validation_no_apto"));
    }

    fn aut359_executed_verification_entry() -> Value {
        json!({
            "phase_id": "verification",
            "phase_name": "Verificación",
            "status": "executed",
            "handler": "agent-runtime",
            "message": "Veredicto: **fail** (`NO_APTO`)",
            "agent_ids": ["argos"],
            "lifecycle_validation": {"milestone": "ValidationNoApto", "success": true},
            "runtime_response": {"success": true, "data": {"status": "executed"}}
        })
    }

    fn aut359_write_validacion(repo: &Path, persist_rel: &str, global: &str) {
        let persist = repo.join(persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(
            persist.join("validacion.md"),
            format!("---\nglobal: {global}\n---\n\n# v\n"),
        )
        .unwrap();
    }

    fn aut359_verification_phase() -> Value {
        json!({
            "id": "verification",
            "name": "Verificación",
            "delegates_to": ["agent:argos"]
        })
    }

    fn aut359_doc_closure_phase() -> Value {
        json!({
            "id": "doc_closure",
            "name": "Cierre documental en rama",
            "delegates_to": ["skill:filesystem-manager"]
        })
    }

    #[test]
    fn aut359_no_apto_degrades_executed_verification() {
        let mut entry = aut359_executed_verification_entry();
        degrade_verification_entry_on_validation_no_apto(&mut entry);
        assert_eq!(entry["status"], "blocked");
        assert_eq!(entry["reason"], "validation_no_apto");
        assert_eq!(entry["friction_id"], "validacion_not_apto");
        assert_eq!(entry["skipped"], false);
        assert_eq!(entry["handler"], "agent-runtime");
        assert_eq!(entry["lifecycle_validation"]["milestone"], "ValidationNoApto");
        assert_eq!(entry["runtime_response"]["success"], true);
        assert_eq!(entry["message"], "Veredicto: **fail** (`NO_APTO`)");
        assert_eq!(entry["agent_ids"][0], "argos");
        let src = include_str!("executor.rs");
        let barrier = src
            .find("barrier_reason = \"validation_no_apto\";")
            .expect("barrier");
        let degrade = src
            .find("degrade_verification_entry_on_validation_no_apto(&mut entry);")
            .expect("degrade call");
        let persist = src
            .find("        phase_reports[idx] = entry;\n        flush_reports")
            .expect("persist");
        assert!(barrier < degrade, "degrade must follow validation_no_apto barrier");
        assert!(degrade < persist, "degrade must precede persist");
    }

    #[test]
    fn aut359_apto_does_not_degrade_verification() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist_rel = fix("aut359-apto");
        aut359_write_validacion(repo, &persist_rel, "APTO");
        let inputs = json!({ "persist_ref": persist_rel });
        assert!(!crate::engine::lifecycle_phase_action::validacion_blocks_delivery_close(
            repo, &inputs
        ));
        let mut entry = aut359_executed_verification_entry();
        if crate::engine::lifecycle_phase_action::validacion_blocks_delivery_close(repo, &inputs) {
            degrade_verification_entry_on_validation_no_apto(&mut entry);
        }
        assert_eq!(entry["status"], "executed");
        assert!(entry.get("reason").is_none());
    }

    #[test]
    fn aut359_resume_blocked_verification_relaunches() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let phase = aut359_verification_phase();
        let prior = json!({
            "phase_id": "verification",
            "phase_name": "Verificación",
            "status": "blocked",
            "reason": "validation_no_apto",
            "friction_id": "validacion_not_apto",
            "skipped": false
        });
        let inputs = json!({
            "persist_ref": fix("aut359-resume-blocked"),
            "execution_id": "aut359-resume-blocked",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "bug-fix", &phase, &prior, &inputs)
            .expect("blocked verification should relaunch");
        assert!(res.is_none(), "expected Ok(None), got {res:?}");
    }

    #[test]
    fn aut359_resume_executed_verification_no_apto_relaunches() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist_rel = fix("aut359-resume-noapto");
        aut359_write_validacion(repo, &persist_rel, "NO_APTO");
        let phase = aut359_verification_phase();
        let prior = json!({
            "phase_id": "verification",
            "phase_name": "Verificación",
            "status": "executed",
            "handler": "agent-runtime"
        });
        let inputs = json!({
            "persist_ref": persist_rel,
            "execution_id": "aut359-resume-noapto",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "bug-fix", &phase, &prior, &inputs)
            .expect("historical executed + NO_APTO should relaunch");
        assert!(res.is_none(), "expected Ok(None), got {res:?}");
    }

    #[test]
    fn aut359_resume_executed_verification_apto_skips() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist_rel = fix("aut359-resume-apto");
        aut359_write_validacion(repo, &persist_rel, "APTO");
        let phase = aut359_verification_phase();
        let prior = json!({
            "phase_id": "verification",
            "phase_name": "Verificación",
            "status": "executed",
            "handler": "agent-runtime"
        });
        let inputs = json!({
            "persist_ref": persist_rel,
            "execution_id": "aut359-resume-apto",
            "resume": true
        });
        let skipped = resume_skip_or_block(repo, "bug-fix", &phase, &prior, &inputs)
            .expect("APTO executed verification")
            .expect("skip");
        assert_eq!(skipped["reason"], "resume_already_executed");
        assert_eq!(skipped["status"], "executed");
    }

    #[test]
    fn aut359_resume_doc_closure_global_no_apto_relaunches() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let phase = aut359_doc_closure_phase();
        let prior = json!({
            "phase_id": "doc_closure",
            "phase_name": "Cierre documental en rama",
            "status": "executed",
            "skipped": true,
            "reason": "global=NO_APTO",
            "handler": "feature-pbi-archive"
        });
        let inputs = json!({
            "persist_ref": fix("aut359-doc-noapto"),
            "execution_id": "aut359-doc-noapto",
            "resume": true
        });
        let res = resume_skip_or_block(repo, "bug-fix", &phase, &prior, &inputs)
            .expect("doc_closure global=NO_APTO should relaunch");
        assert!(res.is_none(), "expected Ok(None), got {res:?}");
    }

    #[test]
    fn aut359_resume_doc_closure_lab_skip_kept() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let phase = aut359_doc_closure_phase();
        let prior = json!({
            "phase_id": "doc_closure",
            "phase_name": "Cierre documental en rama",
            "status": "executed",
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_PBI_ARCHIVE",
            "handler": "feature-pbi-archive"
        });
        let inputs = json!({
            "persist_ref": fix("aut359-doc-lab"),
            "execution_id": "aut359-doc-lab",
            "resume": true
        });
        let skipped = resume_skip_or_block(repo, "bug-fix", &phase, &prior, &inputs)
            .expect("lab skip")
            .expect("kept");
        assert_eq!(skipped["reason"], "resume_already_executed");
        assert_eq!(skipped["status"], "executed");
    }

    #[test]
    fn aut359_failed_verification_not_rewritten() {
        let mut entry = json!({
            "phase_id": "verification",
            "phase_name": "Verificación",
            "status": "failed",
            "handler": "agent-runtime",
            "message": "runtime failed"
        });
        degrade_verification_entry_on_validation_no_apto(&mut entry);
        assert_eq!(entry["status"], "failed");
        assert_eq!(entry["handler"], "agent-runtime");
        assert_eq!(entry["message"], "runtime failed");
        assert!(entry.get("reason").is_none());
        assert!(entry.get("friction_id").is_none());
    }
}
