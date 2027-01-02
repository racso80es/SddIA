//! Motor residual nativo — reemplaza `delegate_python` / capsules bridge.

use super::accept_pr::execute_accept_pr_phase;
use super::handlers;
use super::pull_request_review::{execute_pull_request_review_phase, is_ppr_fail_soft_friction};
use super::invoke_orchestrator::invoke_process_full;
use super::phase_capsules::{
    capsule_eda_genomic_audit_gate, capsule_evolution_audit_gate,
    capsule_index_integrity_audit_gate, execute_delivery_close_phase, execute_feature_phase,
    try_invoke_delegates,
};
use super::route_fractal_core::{
    invoke_radamanto_batch, invoke_route_fractal, invoke_telemetry_compliance,
};
use super::telemetry_batch_stub::run_telemetry_batch_stub;
use super::execution_workspace_report;
use super::thermodynamic;
use super::execution_registry::{
    flush_active_execution, hydrate_persist_ref_from_active_execution,
    hydrate_project_slug_from_active_execution, load_phase_reports, persist_phase_reports_atomic,
    phase_id_of, resume_exempt_required_keys, resume_requested, stop_after_from_inputs,
};
use super::workspace::resolve_workspace_fs;
use super::executor::final_active_status_from_reports;
use super::workspace::bootstrap_workspace;
use super::workspace_init::{
    is_workspace_init_phase, maybe_emit_validation_started_after_tekton_agent,
    maybe_emit_work_initiated_on_tekton_entry, merge_work_initiated_workspace_success,
    run as run_workspace_init,
};
use crate::core::defaults::apply_deterministic_process_defaults;
use crate::core::resolver::{validate_process_inputs_ex, ProcessDef};
use crate::envelope::OrchestratorEnvelope;
use crate::forges::materialize_by_inputs;
use serde_json::{json, Value};
use std::path::Path;
use std::time::Instant;
use uuid::Uuid;

const CHAOS_AUDIT: &[&str] = &[
    "audit-thermodynamic-toll-failsoft",
    "audit-telemetry-compliance-breach",
    "audit-sandbox-isolation-rbac",
];

/// ADU-CA1/CA2: evidencia de Triaje documental `blocked` (flag o phase_reports).
pub(crate) fn ppr_documental_triage_blocked(state: &Value) -> bool {
    if state
        .get("documental_triage_blocked")
        .and_then(|v| v.as_bool())
        == Some(true)
    {
        return true;
    }
    if let Some(arr) = state.get("phase_reports").and_then(|v| v.as_array()) {
        return arr.iter().any(|p| {
            p.get("phase_name").and_then(|v| v.as_str()) == Some("Triaje documental")
                && p.get("status").and_then(|v| v.as_str()) == Some("blocked")
        });
    }
    false
}

/// AUT-178: reason del skip Imprenta post-Veredicto (`None` ⇒ materializar).
pub(crate) fn ppr_imprenta_skip_reason(
    process_name: &str,
    phase_name: &str,
    state: &Value,
    inputs: &Value,
) -> Option<&'static str> {
    if process_name != "pull-request-review" || phase_name != "Veredicto y bloqueo" {
        return None;
    }
    if ppr_verdict_skip_llm(process_name, phase_name, state) {
        return Some("documental_triage_blocked");
    }
    if super::qa_profile::is_docs_only_profile(inputs) {
        return Some("qa_profile_docs_only");
    }
    None
}

/// Solo fase «Veredicto y bloqueo» de PPR cuando el triaje documental ya bloqueó.
pub(crate) fn ppr_verdict_skip_llm(process_name: &str, phase_name: &str, state: &Value) -> bool {
    process_name == "pull-request-review"
        && phase_name == "Veredicto y bloqueo"
        && ppr_documental_triage_blocked(state)
}


/// AUT-150: hard-fail de fase en `accept-pr` (failed/blocked sin fail_soft contractual).
pub(crate) fn accept_pr_should_short_circuit(process_name: &str, phase_report: &Value) -> bool {
    if process_name != "accept-pr" {
        return false;
    }
    if phase_report
        .get("fail_soft")
        .and_then(|v| v.as_bool())
        == Some(true)
    {
        return false;
    }
    matches!(
        phase_report.get("status").and_then(|v| v.as_str()),
        Some("failed") | Some("blocked")
    )
}

/// Materializa cola de fases no invocadas tras hard-fail (`reason: prior_phase_failed`).
pub(crate) fn materialize_skipped_tail(remaining_phases: &[Value], prior_phase: &str) -> Vec<Value> {
    remaining_phases
        .iter()
        .map(|phase| {
            let name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
            json!({
                "phase_name": name,
                "status": "skipped",
                "skipped": true,
                "reason": "prior_phase_failed",
                "prior_phase": prior_phase,
                "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
            })
        })
        .collect()
}

/// Si el último report dispara cortocircuito, empuja skipped para el resto y retorna true.
pub(crate) fn accept_pr_apply_hard_fail_short_circuit(
    process_name: &str,
    phases: &[Value],
    current_idx: usize,
    phase_reports: &mut Vec<Value>,
) -> bool {
    let Some(last) = phase_reports.last() else {
        return false;
    };
    if !accept_pr_should_short_circuit(process_name, last) {
        return false;
    }
    let prior = last
        .get("phase_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let start = current_idx.saturating_add(1);
    let tail = if start < phases.len() {
        materialize_skipped_tail(&phases[start..], &prior)
    } else {
        Vec::new()
    };
    phase_reports.extend(tail);
    true
}


/// Halt PPR-específico tras pre-check CI blocked: cola restante skipped.
pub(crate) fn ppr_apply_remote_ci_precheck_halt(remaining_phases: &[Value]) -> Vec<Value> {
    remaining_phases
        .iter()
        .map(|phase| {
            let name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
            json!({
                "phase_name": name,
                "status": "skipped",
                "skipped": true,
                "reason": "remote_ci_precheck_blocked",
                "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
            })
        })
        .collect()
}

fn route_fractal_fn(process_name: &str) -> Option<&'static str> {
    match process_name {
        "route-telemetry" => Some("route_telemetry_event"),
        "route-orchestration" => Some("route_orchestration_event"),
        "route-domain" => Some("route_domain_fractal_event"),
        _ => None,
    }
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn workspace_template(process_def: &ProcessDef) -> Result<String, String> {
    process_def
        .get("workspace_template")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "workspace_template ausente en definición del proceso".into())
}

fn delegates_are_only_agents(delegates: &[Value]) -> bool {
    delegates.iter().all(|d| {
        d.as_str()
            .map(|s| s.starts_with("agent:"))
            .unwrap_or(false)
    })
}

fn is_creator(process_name: &str) -> bool {
    process_name.ends_with("-creator")
}

fn route_handler_result(canonical: &str, out: &Value, handler: &str) -> OrchestratorEnvelope {
    let ok = out.get("success").and_then(|v| v.as_bool()).unwrap_or(false)
        && out.get("exitCode").and_then(|v| v.as_i64()).unwrap_or(1) == 0;
    let status_code = out
        .get("exitCode")
        .and_then(|v| v.as_i64())
        .unwrap_or(if ok { 0 } else { 1 }) as i32;
    OrchestratorEnvelope {
        success: ok,
        status_code,
        data: out.get("data").cloned(),
        error: out
            .get("error")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        execution_report: Some(json!({
            "process_name": canonical,
            "phases": [{
                "phase_name": format!("Orquestación {canonical}"),
                "status": if ok { "executed" } else { "failed" },
                "handler": handler,
            }],
        })),
        exit_code: status_code,
    }
}

fn run_route_fractal_process(
    repo: &Path,
    canonical: &str,
    inputs: &Value,
) -> Result<OrchestratorEnvelope, String> {
    let rel = str_field(inputs, "event_uri").ok_or("event_uri requerido")?;
    let fn_name = route_fractal_fn(canonical).ok_or("route fractal desconocido")?;
    let out = invoke_route_fractal(repo, fn_name, &rel)?;
    Ok(route_handler_result(canonical, &out, &format!("{canonical}-core")))
}

fn run_radamanto_batch(
    repo: &Path,
    canonical: &str,
    phases: &[Value],
    inputs: &Value,
) -> Result<OrchestratorEnvelope, String> {
    let rel = str_field(inputs, "event_uri").ok_or("event_uri requerido")?;
    let mut phase_reports = Vec::new();
    let mut ok = true;
    for phase in phases {
        let name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name == "Consumo batch Radamanto" {
            match invoke_radamanto_batch(repo, &rel) {
                Ok(result) if result.get("ok").and_then(|v| v.as_bool()) == Some(true) => {
                    phase_reports.push(json!({
                        "phase_name": name,
                        "status": "executed",
                        "handler": "radamanto-batch",
                        "entity_id": result.get("entity_id"),
                        "actions": result.get("actions"),
                        "purged": result.get("purged"),
                    }));
                }
                Ok(result) => {
                    ok = false;
                    phase_reports.push(json!({
                        "phase_name": name,
                        "status": "failed",
                        "handler": "radamanto-batch",
                        "error": result.get("error"),
                    }));
                }
                Err(e) => {
                    ok = false;
                    phase_reports.push(json!({
                        "phase_name": name,
                        "status": "failed",
                        "handler": "radamanto-batch",
                        "error": e,
                    }));
                }
            }
        } else {
            phase_reports.push(json!({
                "phase_name": name,
                "status": "simulated",
                "delegates_to": phase.get("delegates_to"),
            }));
        }
    }
    let status_code = if ok { 0 } else { 1 };
    Ok(OrchestratorEnvelope {
        success: ok,
        status_code,
        data: Some(json!({"process_name": canonical})),
        error: if ok { None } else { Some("radamanto-batch falló".into()) },
        execution_report: Some(json!({
            "process_name": canonical,
            "phases": phase_reports,
        })),
        exit_code: status_code,
    })
}

fn run_telemetry_compliance_audit(
    repo: &Path,
    canonical: &str,
    phases: &[Value],
    inputs: &Value,
) -> Result<OrchestratorEnvelope, String> {
    let rel = str_field(inputs, "event_uri").ok_or("event_uri requerido")?;
    let mut phase_reports = Vec::new();
    let mut ok = true;
    for phase in phases {
        let name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name == "Auditoría cumplimiento termodinámico" {
            match invoke_telemetry_compliance(repo, &rel) {
                Ok(result) if result.get("ok").and_then(|v| v.as_bool()) == Some(true) => {
                    phase_reports.push(json!({
                        "phase_name": name,
                        "status": "executed",
                        "handler": "telemetry-compliance-audit",
                        "audit_status": result.get("status"),
                        "breach": result.get("breach"),
                    }));
                }
                Ok(result) => {
                    ok = false;
                    phase_reports.push(json!({
                        "phase_name": name,
                        "status": "failed",
                        "handler": "telemetry-compliance-audit",
                        "error": result.get("error"),
                    }));
                }
                Err(e) => {
                    ok = false;
                    phase_reports.push(json!({
                        "phase_name": name,
                        "status": "failed",
                        "error": e,
                    }));
                }
            }
        } else {
            phase_reports.push(json!({
                "phase_name": name,
                "status": "simulated",
                "delegates_to": phase.get("delegates_to"),
            }));
        }
    }
    let status_code = if ok { 0 } else { 1 };
    Ok(OrchestratorEnvelope {
        success: ok,
        status_code,
        data: Some(json!({"process_name": canonical})),
        error: if ok {
            None
        } else {
            Some("telemetry-compliance-audit falló".into())
        },
        execution_report: Some(json!({
            "process_name": canonical,
            "phases": phase_reports,
        })),
        exit_code: status_code,
    })
}

fn run_telemetry_batch_stub_process(
    repo: &Path,
    canonical: &str,
    phases: &[Value],
    inputs: &Value,
) -> Result<OrchestratorEnvelope, String> {
    let rel = str_field(inputs, "event_uri").ok_or("event_uri requerido")?;
    let mut phase_reports = Vec::new();
    let mut ok = true;
    for phase in phases {
        let name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name == "Consumo batch stub" {
            match run_telemetry_batch_stub(repo, &rel) {
                Ok(result) => {
                    phase_reports.push(json!({
                        "phase_name": name,
                        "status": "executed",
                        "handler": "telemetry-batch-stub",
                        "event_id": result.get("event_id"),
                        "event_type": result.get("event_type"),
                        "purged": result.get("purged"),
                    }));
                }
                Err(e) => {
                    ok = false;
                    phase_reports.push(json!({
                        "phase_name": name,
                        "status": "failed",
                        "error": e,
                    }));
                }
            }
        } else {
            phase_reports.push(json!({
                "phase_name": name,
                "status": "simulated",
                "delegates_to": phase.get("delegates_to"),
            }));
        }
    }
    let status_code = if ok { 0 } else { 1 };
    Ok(OrchestratorEnvelope {
        success: ok,
        status_code,
        data: Some(json!({"process_name": canonical, "telemetry_consumed": ok})),
        error: None,
        execution_report: Some(json!({
            "process_name": canonical,
            "phases": phase_reports,
        })),
        exit_code: status_code,
    })
}

fn suite_child_workspace(
    repo: &Path,
    orchestrator_ws: &str,
    index: usize,
    process_name: &str,
) -> (std::path::PathBuf, Option<String>) {
    let child_ws = crate::engine::workspace::resolve_workspace_fs(repo, orchestrator_ws)
        .join(format!("node-{index}-{process_name}"));
    let rel = crate::engine::diff_seal::path_for_json(repo, &child_ws)
        .filter(|s| !s.starts_with('/'));
    (child_ws, rel)
}

fn run_execute_suite(
    repo: &Path,
    canonical: &str,
    process_def: &ProcessDef,
    inputs: &Value,
) -> Result<OrchestratorEnvelope, String> {
    let suite_id = str_field(inputs, "suite_id").ok_or("suite_id requerido")?;
    let mut state = json!({"handoff": {}, "inputs": inputs});
    let template = workspace_template(process_def)?;
    let mut inputs_mut = inputs.clone();
    bootstrap_workspace(repo, canonical, &template, &mut inputs_mut, &mut state)?;

    let stop_after = stop_after_from_inputs(&inputs_mut).unwrap_or_default();
    let suite_ws = state
        .get("workspace_path")
        .or_else(|| state.get("workspace").and_then(|w| w.get("workspace_path")))
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let suite_eid = state
        .get("execution_id")
        .or_else(|| inputs_mut.get("execution_id"))
        .and_then(|v| v.as_str())
        .map(str::to_string);
    flush_active_execution(
        repo,
        canonical,
        suite_eid.as_deref(),
        suite_ws.as_deref(),
        &inputs_mut,
        "running",
        &stop_after,
    );

    let suite_path = repo.join("SddIA/suites").join(format!("{suite_id}.md"));
    if !suite_path.is_file() {
        flush_active_execution(
            repo,
            canonical,
            suite_eid.as_deref(),
            suite_ws.as_deref(),
            &inputs_mut,
            "failed",
            &stop_after,
        );
        return Err(format!("Suite no encontrada: {suite_id}"));
    }
    let fm = match crate::core::parser::parse_frontmatter(&suite_path) {
        Ok(v) => v,
        Err(e) => {
            flush_active_execution(
                repo,
                canonical,
                suite_eid.as_deref(),
                suite_ws.as_deref(),
                &inputs_mut,
                "failed",
                &stop_after,
            );
            return Err(e);
        }
    };
    let atomic_nodes = fm
        .get("atomic_nodes")
        .and_then(|v| serde_json::to_value(v).ok())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();
    let strategy = str_field(inputs, "execution_strategy")
        .or_else(|| fm.get("execution_strategy").and_then(|v| v.as_str()).map(str::to_string))
        .unwrap_or_else(|| "run_all".into());

    let mut phase_reports = vec![json!({
        "phase_name": "Resolución Suite",
        "status": "executed",
        "handler": "load-suite-spec",
        "suite_id": suite_id,
        "node_count": atomic_nodes.len(),
    })];

    let orchestrator_ws = state
        .get("workspace_path")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut node_reports = Vec::new();
    let mut abort = false;
    for (index, node) in atomic_nodes.iter().enumerate() {
        if abort {
            break;
        }
        let process_name = node
            .get("process_name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty());
        let Some(process_name) = process_name else {
            continue;
        };
        let expected_exit = node
            .get("expected_exit_code")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32;
        let child_execution_id = Uuid::new_v4().to_string();
        let (child_ws, child_ws_json) =
            suite_child_workspace(repo, &orchestrator_ws, index, process_name);
        std::fs::create_dir_all(&child_ws).ok();
        let mut child_inputs = json!({
            "execution_id": child_execution_id,
            "parent_execution_id": state.get("execution_id"),
            "parent_suite_id": suite_id,
        });
        if let Some(rel) = &child_ws_json {
            child_inputs["workspace_path"] = json!(rel);
        }
        let started = Instant::now();
        let body = invoke_process_full(repo, process_name, &child_inputs);
        let (actual_exit, child_error) = match body {
            Ok(b) => {
                let code = b.get("status_code").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let err = if b.get("success").and_then(|v| v.as_bool()) != Some(true) {
                    b.get("error")
                        .and_then(|v| v.as_str())
                        .map(str::to_string)
                } else {
                    None
                };
                (code, err)
            }
            Err(e) => (1, Some(e)),
        };
        let duration_ms = started.elapsed().as_millis() as i64;
        let verdict = if actual_exit == expected_exit { "pass" } else { "fail" };
        let mut report = json!({
            "index": index,
            "process_name": process_name,
            "execution_id": child_execution_id,
            "expected_exit_code": expected_exit,
            "actual_exit_code": actual_exit,
            "duration_ms": duration_ms,
            "verdict": verdict,
        });
        if let Some(rel) = &child_ws_json {
            report["workspace_path"] = json!(rel);
        }
        if let Some(e) = child_error {
            report["error"] = json!(e);
        }
        node_reports.push(report);
        if strategy == "fail_fast" && verdict != "pass" {
            abort = true;
        }
    }
    phase_reports.push(json!({
        "phase_name": "Ejecución nodos",
        "status": "executed",
        "handler": "execute-suite-nodes",
        "nodes": node_reports,
    }));
    let all_pass = node_reports.iter().all(|n| n.get("verdict") == Some(&json!("pass")));
    let status_code = if all_pass { 0 } else { 1 };
    let terminal = if all_pass { "completed" } else { "failed" };
    flush_active_execution(
        repo,
        canonical,
        suite_eid.as_deref(),
        suite_ws.as_deref(),
        &inputs_mut,
        terminal,
        &stop_after,
    );
    Ok(OrchestratorEnvelope {
        success: all_pass,
        status_code,
        data: Some(json!({
            "process_name": canonical,
            "suite_id": suite_id,
            "node_reports": node_reports,
        })),
        error: if all_pass {
            None
        } else {
            Some("execute-suite: nodo falló".into())
        },
        execution_report: Some(json!({
            "process_name": canonical,
            "phases": phase_reports,
            "nodes": node_reports,
        })),
        exit_code: status_code,
    })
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
                return entry;
            }
        }
    }

    if crate::engine::capability_di_reactor::is_eda_pilot_phase(phase) {
        let mut entry = json!({
            "phase_name": phase_name,
            "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
            "di_composition": "eda_pilot",
        });
        match crate::engine::capability_di_reactor::emit_di_requested(
            repo, phase, process_name, inputs,
        ) {
            Ok(event_id) => {
                entry["capability_di_event_id"] = json!(event_id);
                entry["handler"] = json!("capability-di-reactor-emit");
                crate::engine::capability_di_reactor::spawn_reactor_background(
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
        return execute_phase_body_residual(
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

    let resolved_bindings = match crate::engine::capability_di_resolver::resolve_phase_bindings(repo, phase)
    {
        Ok(b) => b,
        Err(di_err) => {
            crate::engine::capability_di_resolver::write_resolve_dead_letter(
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
    let effective_phase = crate::engine::capability_di_resolver::phase_with_effective_delegates(
        phase,
        &resolved_bindings,
    );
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
        entry["di_binding"] = crate::engine::capability_di_resolver::di_binding_object(b);
        entry["resolved_provider"] = json!(b.provider);
    }

    if let Err(di_err) = crate::engine::capability_di_gate::validate_phase_capability_di(
        repo,
        &effective_phase,
        process_name,
    ) {
        crate::engine::capability_di_gate::write_di_dead_letter(
            repo,
            &di_err,
            phase_name,
            process_name,
        );
        entry["status"] = json!("failed");
        entry["handler"] = json!("capability-di-gate");
        entry["error"] = json!(di_err.message);
        entry["di_gate_code"] = json!(di_err.code.as_str());
        return entry;
    }

    let requester_policies =
        crate::engine::cerbero_di_rbac::resolve_requester_policies(process_def, inputs);
    if let Err(cerbero_err) = crate::engine::cerbero_di_rbac::validate_di_rbac(
        repo,
        process_name,
        phase_name,
        &requester_policies,
        &resolved_bindings,
    ) {
        crate::engine::cerbero_di_rbac::write_cerbero_di_dead_letter(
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
            .map(crate::engine::capability_di_resolver::di_binding_object)
            .collect()
    };
    if let Err(envelope_err) = crate::engine::cerbero_di_envelope::validate_packaged_bindings(
        repo,
        &resolved_bindings,
        &packaged_for_check,
    ) {
        crate::engine::cerbero_di_envelope::write_cerbero_envelope_dead_letter(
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

    execute_phase_body_residual(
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

fn execute_phase_body_residual(
    repo: &Path,
    phase: &Value,
    process_name: &str,
    _process_def: &ProcessDef,
    inputs: &Value,
    state: &mut Value,
    mut entry: Value,
    resolved_bindings: &[crate::engine::capability_di_resolver::ResolvedBinding],
) -> Value {
    let phase_name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let delegates = phase
        .get("delegates_to")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    if process_name == "llm-interaction-audit" && phase_name == "Registro" {
        match handlers::llm_interaction_audit::run(repo, inputs) {
            Ok(env) => {
                entry["status"] = json!(if env.success { "executed" } else { "failed" });
                entry["handler"] = json!("llm-interaction-audit-native");
                if let Some(d) = env.data {
                    entry["result"] = d;
                }
                if let Some(e) = env.error {
                    entry["error"] = json!(e);
                }
                return entry;
            }
            Err(e) => {
                entry["status"] = json!("failed");
                entry["handler"] = json!("llm-interaction-audit-native");
                entry["error"] = json!(e);
                return entry;
            }
        }
    }

    if is_workspace_init_phase(phase, inputs, process_name) {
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
                return entry;
            }
        }
    }

    if phase_name == "Aduana EDA genómica" {
        match capsule_eda_genomic_audit_gate(repo, inputs, state) {
            Ok(gate) => {
                if let Some(obj) = gate.as_object() {
                    for (k, v) in obj {
                        entry[k.clone()] = v.clone();
                    }
                }
                return entry;
            }
            Err(e) => {
                entry["status"] = json!("failed");
                entry["error"] = json!(e);
                return entry;
            }
        }
    }

    if phase_name == "Aduana evolution" {
        match capsule_evolution_audit_gate(repo, inputs, state) {
            Ok(gate) => {
                if let Some(obj) = gate.as_object() {
                    for (k, v) in obj {
                        entry[k.clone()] = v.clone();
                    }
                }
                return entry;
            }
            Err(e) => {
                entry["status"] = json!("failed");
                entry["error"] = json!(e);
                return entry;
            }
        }
    }

    if phase_name == "Aduana integridad índices" {
        match capsule_index_integrity_audit_gate(repo, inputs, state) {
            Ok(gate) => {
                if let Some(obj) = gate.as_object() {
                    for (k, v) in obj {
                        entry[k.clone()] = v.clone();
                    }
                }
                return entry;
            }
            Err(e) => {
                entry["status"] = json!("failed");
                entry["error"] = json!(e);
                return entry;
            }
        }
    }

    if process_name == "delivery-close-cycle" {
        if let Some(result) = execute_delivery_close_phase(repo, phase_name, inputs, state) {
            return match result {
                Ok(phase_entry) => {
                    if let Some(obj) = phase_entry.as_object() {
                        for (k, v) in obj {
                            entry[k.clone()] = v.clone();
                        }
                    }
                    entry
                }
                Err(e) => {
                    entry["status"] = json!("failed");
                    entry["error"] = json!(e);
                    super::delivery_close::mark_fail_soft_if_secondary(
                        &mut entry,
                        phase_name,
                        state,
                    );
                    entry
                }
            };
        }
    }

    if process_name == "accept-pr" {
        if let Some(result) = execute_accept_pr_phase(repo, phase_name, inputs, state) {
            return match result {
                Ok(phase_entry) => {
                    if let Some(obj) = phase_entry.as_object() {
                        for (k, v) in obj {
                            entry[k.clone()] = v.clone();
                        }
                    }
                    entry
                }
                Err(e) => {
                    entry["status"] = json!("failed");
                    entry["error"] = json!(e);
                    super::accept_pr::mark_fail_soft_if_seal_post_merge(
                        &mut entry,
                        phase_name,
                        state,
                    );
                    super::accept_pr::mark_fail_soft_if_sync_post_merge(
                        &mut entry,
                        phase_name,
                        state,
                    );
                    entry
                }
            };
        }
    }

    if process_name == "pull-request-review" {
        if let Some(result) = execute_pull_request_review_phase(repo, phase_name, inputs, state) {
            return match result {
                Ok(phase_entry) => {
                    if let Some(obj) = phase_entry.as_object() {
                        for (k, v) in obj {
                            entry[k.clone()] = v.clone();
                        }
                    }
                    entry
                }
                Err(e) => {
                    entry["status"] = json!("failed");
                    entry["error"] = json!(e);
                    // L-FAILSOFT-OLA1: fricción no causal no colapsa agregación terminal.
                    if is_ppr_fail_soft_friction(&e) {
                        entry["fail_soft"] = json!(true);
                    }
                    entry
                }
            };
        }
    }

    if process_name == "feature" || process_name == "bug-fix" {
        if let Some(result) =
            execute_feature_phase(repo, process_name, phase_name, inputs, state)
        {
            return match result {
                Ok(phase_entry) => {
                    if let Some(obj) = phase_entry.as_object() {
                        for (k, v) in obj {
                            entry[k.clone()] = v.clone();
                        }
                    }
                    entry
                }
                Err(e) => {
                    entry["status"] = json!("failed");
                    entry["error"] = json!(e);
                    entry
                }
            };
        }
    }

    if is_creator(process_name)
        && (phase_name.contains("Forja") || phase_name.contains("forja") || delegates.iter().any(|d| {
            d.as_str()
                .map(|s| s.contains("crypto-broker") || s.contains("filesystem-manager"))
                .unwrap_or(false)
        }))
    {
        match materialize_by_inputs(repo, inputs) {
            Ok(forge) => {
                if let Some(obj) = state.as_object_mut() {
                    let handoff = obj.entry("handoff".to_string()).or_insert(json!({}));
                    if let Some(h) = handoff.as_object_mut() {
                        if let Some(f) = forge.as_object() {
                            for (k, v) in f {
                                h.insert(k.clone(), v.clone());
                            }
                        }
                    }
                }
                entry["status"] = json!("executed");
                entry["handler"] = json!("native-forge");
                entry["forge"] = json!(true);
                return entry;
            }
            Err(e) => {
                entry["status"] = json!("failed");
                entry["error"] = json!(e);
                return entry;
            }
        }
    }

    if delegates_are_only_agents(&delegates) {
        if let Some(skipped) =
            super::qa_profile::skip_agent_phase_entry(process_name, phase_name, inputs)
        {
            return skipped;
        }
        // ADU-CA1: Veredicto determinista tras Triaje documental blocked (sin 2ª sesión LLM).
        if ppr_verdict_skip_llm(process_name, phase_name, state) {
            entry["status"] = json!("blocked");
            entry["handler"] = json!("ppr-verdict-barrier");
            entry["reason"] = json!("documental_triage_blocked");
            entry["note"] = json!("Veredicto determinista: Triaje documental blocked; sin invoke Argos");
            if let Some(obj) = state.as_object_mut() {
                obj.insert("argos_verdict".into(), json!("block"));
            }
            return entry;
        }
        maybe_emit_work_initiated_on_tekton_entry(
            repo,
            process_name,
            &delegates,
            state,
            &mut entry,
        );
        let mut agent_inputs = inputs.clone();
        if let Err(msg) = super::read_only_phase_guard::prepare_read_only_phase(
            repo,
            phase,
            state,
            &mut agent_inputs,
        ) {
            entry["status"] = json!("failed");
            entry["error"] = json!(msg);
            entry["error_code"] = json!("READ_ONLY_BASELINE_CAPTURE");
            return entry;
        }
        if super::agent_runtime::is_configured() {
            let mut agent_entry = super::agent_runtime::invoke_agent_phase(
                repo,
                process_name,
                phase_name,
                &delegates,
                &agent_inputs,
                state,
                resolved_bindings.first().map(|b| {
                    crate::engine::capability_di_resolver::di_binding_object(b)
                }),
            );
            if process_name == "pull-request-review"
                && agent_entry.get("status").and_then(|v| v.as_str()) == Some("blocked")
            {
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("argos_verdict".into(), json!("block"));
                    if phase_name == "Triaje documental" {
                        obj.insert("documental_triage_blocked".into(), json!(true));
                    }
                }
            }
            if let Some(wi) = entry.get("work_initiated") {
                agent_entry["work_initiated"] = wi.clone();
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
            super::read_only_phase_guard::fail_entry_on_read_only_violation(
                repo, phase, inputs, state, &mut agent_entry,
            );
            return agent_entry;
        }
        entry["status"] = json!("simulated");
        entry["note"] = json!("agentes IDE; sin SDDIA_AGENT_RUNTIME_COMMAND");
        super::read_only_phase_guard::fail_entry_on_read_only_violation(
            repo, phase, inputs, state, &mut entry,
        );
        return entry;
    }

    if super::read_only_phase_guard::phase_read_only(phase) {
        if let Err(msg) = super::read_only_phase_guard::begin_read_only_snapshot(repo, state) {
            entry["status"] = json!("failed");
            entry["error"] = json!(msg);
            entry["error_code"] = json!("READ_ONLY_BASELINE_CAPTURE");
            return entry;
        }
    }

    if let Some(capsule_entry) =
        try_invoke_delegates(repo, &delegates, inputs, resolved_bindings, process_name, phase_name, state)
    {
        if let Some(obj) = capsule_entry.as_object() {
            for (k, v) in obj {
                entry[k.clone()] = v.clone();
            }
        }
        super::read_only_phase_guard::fail_entry_on_read_only_violation(
            repo, phase, inputs, state, &mut entry,
        );
        return entry;
    }

    entry["status"] = json!("simulated");
    entry
}

pub fn run(
    repo: &Path,
    process_name: &str,
    process_def: &ProcessDef,
    phases: &[Value],
    process_inputs: &Value,
) -> Result<OrchestratorEnvelope, String> {
    if process_name == "llm-interaction-audit" {
        return handlers::llm_interaction_audit::run(repo, process_inputs);
    }
    if route_fractal_fn(process_name).is_some() {
        return run_route_fractal_process(repo, process_name, process_inputs);
    }
    if process_name == "radamanto-batch" {
        return run_radamanto_batch(repo, process_name, phases, process_inputs);
    }
    if process_name == "telemetry-compliance-audit" {
        return run_telemetry_compliance_audit(repo, process_name, phases, process_inputs);
    }
    if process_name == "telemetry-batch-stub" {
        return run_telemetry_batch_stub_process(repo, process_name, phases, process_inputs);
    }
    if process_name == "execute-suite" {
        return run_execute_suite(repo, process_name, process_def, process_inputs);
    }
    if CHAOS_AUDIT.contains(&process_name) {
        return run_generic(repo, process_name, process_def, phases, process_inputs);
    }

    run_generic(repo, process_name, process_def, phases, process_inputs)
}

fn prior_report_for_phase<'a>(prior: &'a [Value], phase: &Value) -> Option<&'a Value> {
    let name = phase.get("name").and_then(|v| v.as_str());
    if let Some(pid) = phase_id_of(phase) {
        if let Some(found) = prior
            .iter()
            .find(|r| r.get("phase_id").and_then(|v| v.as_str()) == Some(pid))
        {
            return Some(found);
        }
    }
    prior
        .iter()
        .find(|r| r.get("phase_name").and_then(|v| v.as_str()) == name)
}

fn skipped_stop_after_report(phase: &Value) -> Value {
    let phase_name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let mut entry = json!({
        "phase_name": phase_name,
        "status": "skipped",
        "reason": "stop_after",
        "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
    });
    if let Some(pid) = phase_id_of(phase) {
        entry["phase_id"] = json!(pid);
    }
    entry
}

fn stop_after_satisfied(phase: &Value, stop_after: &[String], entry: &Value) -> bool {
    if stop_after.is_empty() {
        return false;
    }
    if entry.get("status").and_then(|v| v.as_str()) != Some("executed") {
        return false;
    }
    phase_id_of(phase)
        .map(|id| stop_after.iter().any(|s| s == id))
        .unwrap_or(false)
}

fn flush_phase_reports_residual(repo: &Path, workspace_path: Option<&str>, reports: &[Value]) {
    let Some(ws) = workspace_path.filter(|s| !s.trim().is_empty()) else {
        return;
    };
    let abs = resolve_workspace_fs(repo, ws);
    let _ = persist_phase_reports_atomic(&abs.to_string_lossy(), reports);
}

fn run_generic(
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

    let stop_after = stop_after_from_inputs(&inputs_mut).unwrap_or_default();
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
    flush_active_execution(
        repo,
        process_name,
        execution_id_str.as_deref(),
        workspace_path_str.as_deref(),
        &inputs_mut,
        "running",
        &stop_after,
    );

    let prior_reports: Vec<Value> = if do_resume {
        workspace_path_str
            .as_deref()
            .map(|ws| resolve_workspace_fs(repo, ws))
            .and_then(|abs| load_phase_reports(&abs.to_string_lossy()).ok().flatten())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let correlation_id = inputs_mut
        .get("correlation_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let mut phase_reports = Vec::new();
    for (phase_idx, phase) in phases.iter().enumerate() {
        if do_resume {
            if let Some(prev) = prior_report_for_phase(&prior_reports, phase) {
                if prev.get("status").and_then(|v| v.as_str()) == Some("executed") {
                    phase_reports.push(prev.clone());
                    flush_phase_reports_residual(
                        repo,
                        workspace_path_str.as_deref(),
                        &phase_reports,
                    );
                    continue;
                }
            }
        }
        let phase_name = phase
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let phase_t0 = Instant::now();
        if process_name == "pull-request-review" && phase_name == "Handoff materialización" {
            state["phase_reports"] = json!(phase_reports);
            if let Err(block_reason) =
                super::pull_request_review::ensure_ppr_attestation_before_handoff(
                    repo,
                    &mut state,
                    &inputs_mut,
                    &phase_reports,
                )
            {
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("accept_pr_handoff".into(), json!(false));
                    obj.insert("accept_pr_handoff_status".into(), json!("blocked"));
                    obj.insert("accept_pr_block_reason".into(), json!(block_reason.clone()));
                }
                let blocked_entry = execution_workspace_report::inject_elapsed_ms(
                    json!({
                        "phase_name": phase_name,
                        "name": phase_name,
                        "status": "blocked",
                        "handler": "ppr-handoff-accept-pr",
                        "accept_pr_handoff": false,
                        "accept_pr_handoff_status": "blocked",
                        "block_reason": block_reason,
                    }),
                    phase_t0.elapsed().as_millis() as i64,
                );
                phase_reports.push(blocked_entry);
                flush_phase_reports_residual(
                    repo,
                    workspace_path_str.as_deref(),
                    &phase_reports,
                );
                state["phase_reports"] = json!(phase_reports);
                continue;
            }
        }
        let entry = execution_workspace_report::inject_elapsed_ms(
            execute_phase(
                repo,
                phase,
                process_name,
                process_def,
                &inputs_mut,
                &mut state,
            ),
            phase_t0.elapsed().as_millis() as i64,
        );
        phase_reports.push(entry.clone());
        flush_phase_reports_residual(
            repo,
            workspace_path_str.as_deref(),
            &phase_reports,
        );
        if stop_after_satisfied(phase, &stop_after, &entry) {
            for rest in phases.iter().skip(phase_idx + 1) {
                phase_reports.push(skipped_stop_after_report(rest));
            }
            state["phase_reports"] = json!(phase_reports);
            flush_phase_reports_residual(
                repo,
                workspace_path_str.as_deref(),
                &phase_reports,
            );
            break;
        }
        if process_name == "pull-request-review" && phase_name == "Preparación de rama" {
            if let Some(precheck) = super::pull_request_review::ppr_remote_ci_pre_llm_precheck(
                repo,
                &inputs_mut,
                &mut state,
            ) {
                let blocked = precheck.get("status").and_then(|v| v.as_str()) == Some("blocked");
                phase_reports.push(execution_workspace_report::inject_elapsed_ms(precheck, 0));
                if blocked {
                    let start = phase_idx.saturating_add(1);
                    if start < phases.len() {
                        phase_reports.extend(ppr_apply_remote_ci_precheck_halt(&phases[start..]));
                    }
                    state["phase_reports"] = json!(phase_reports);
                    break;
                }
            }
        }
        if process_name == "pull-request-review" && phase_name == "Veredicto y bloqueo" {
            // AUT-141/AUT-178: triaje blocked o docs-only no exigen verdict.json / Imprenta.
            if let Some(reason) =
                ppr_imprenta_skip_reason(process_name, phase_name, &state, &inputs_mut)
            {
                if let Some(obj) = state.as_object_mut() {
                    obj.insert(
                        "validacion_imprenta".into(),
                        json!({
                            "skipped": true,
                            "reason": reason,
                        }),
                    );
                }
            } else {
                match super::ppr_review_verdict::materialize_validacion_after_veredicto(
                    repo,
                    &mut state,
                    &inputs_mut,
                ) {
                    Ok(_rep) => {
                        // materialize_validacion_after_veredicto ya inserta validacion_imprenta.
                    }
                    Err(err) => {
                        super::ppr_review_verdict::mark_veredicto_blocked(&mut phase_reports, &err);
                        if let Some(obj) = state.as_object_mut() {
                            obj.insert("argos_verdict".into(), json!("block"));
                            obj.insert(
                                "friction_id".into(),
                                json!(super::ppr_review_verdict::FRICTION_REVIEW_VERDICT_CONTRACT),
                            );
                            obj.insert("validacion_imprenta_error".into(), json!(err));
                        }
                    }
                }
            }
            let veredicto_entry = phase_reports
                .last()
                .cloned()
                .unwrap_or_else(|| json!({}));
            // AUT-182: exponer reports antes del emit para fail-closed del emisor.
            state["phase_reports"] = json!(phase_reports);
            let promoted = super::pull_request_review::promote_ppr_verdict_after_veredicto(
                repo,
                &mut state,
                &inputs_mut,
                &phase_reports,
                &veredicto_entry,
            );
            // AUT-182 AC-1: solo emitir atestación aprobado si promote honró prior phases clear.
            if promoted {
                super::pull_request_review::maybe_emit_qa_attestation_before_handoff(
                    repo,
                    &mut state,
                    &inputs_mut,
                );
            }
        }
        // Exponer reports acumulados para barrier Veredicto (ADU-CA1).
        state["phase_reports"] = json!(phase_reports);
        // AUT-150: fail-closed — hard-fail en accept-pr corta F restantes como skipped.
        if accept_pr_apply_hard_fail_short_circuit(
            process_name,
            phases,
            phase_idx,
            &mut phase_reports,
        ) {
            state["phase_reports"] = json!(phase_reports);
            break;
        }
    }
    // L-RESIDUAL-SYM / PPR #187: misma adjudicación retroactiva EDA que delivery_close::run.
    if process_name == "delivery-close-cycle" {
        super::delivery_close::adjudicate_eda_fail_soft_post_physical(
            &mut phase_reports,
            &state,
        );
    }
    if process_name == "accept-pr" {
        super::accept_pr::adjudicate_seal_fail_soft_post_merge(&mut phase_reports, &state);
        super::accept_pr::adjudicate_sync_fail_soft_post_merge(&mut phase_reports, &state);
    }
    state["phase_reports"] = json!(phase_reports);

    let mut verdict =
        crate::engine::phase_terminal::aggregate_execution_terminal(&phase_reports, &state);
    let mut status_code = verdict.status_code;
    let duration_ms = toll_start
        .map(|t| t.elapsed().as_millis() as i64)
        .unwrap_or(0);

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
        "merge_commit_hash",
        "closed_branch",
        "pbi_archived_path",
    ] {
        if let Some(v) = state.get(key) {
            data[key] = v.clone();
        }
    }
    crate::engine::phase_terminal::apply_failed_phase_fields(&mut data, &verdict);

    data["memory_atom_projection"] = crate::engine::memory_atom_project::run_close_projections_fail_soft(
        repo,
        &state,
        &inputs_mut,
        &phase_reports,
    );

    if toll_start.is_some() {
        data["thermodynamic_toll"] = thermodynamic::run(
            repo,
            process_name,
            &state,
            &inputs_mut,
            status_code,
            duration_ms,
            verdict.success,
        );
    }

    let workspace_path = state
        .get("workspace_path")
        .or_else(|| state.get("workspace").and_then(|w| w.get("workspace_path")))
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let execution_id = state
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    // AUT-141 AC-2/3/4: gates + restore siempre (PPR) → attest si success → persist FINAL.
    if process_name == "pull-request-review" && verdict.success {
        if let Some(persist) = inputs_mut
            .get("persist_ref")
            .or_else(|| state.get("persist_ref"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if let Err(fault) = super::apto_coherence::validate_apto_coherence(repo, persist) {
                if ppr_local_qa_bootstrap_apto_coherence_exempt(
                    repo, &inputs_mut, &state, &fault,
                ) {
                    if let Some(obj) = data.as_object_mut() {
                        obj.insert("local_qa_bootstrap_coherence_exempt".into(), json!(true));
                        obj.insert("friction_id".into(), json!(fault.friction_id));
                        obj.insert("reasons".into(), json!(fault.reasons));
                        obj.insert(
                            "apto_coherence_note".into(),
                            json!("execution_missing ignorado en local_qa bootstrap sin ciclo"),
                        );
                    }
                    if let Some(obj) = state.as_object_mut() {
                        obj.insert("local_qa_bootstrap_coherence_exempt".into(), json!(true));
                    }
                } else {
                    verdict.success = false;
                    verdict.error = Some(fault.to_error_string());
                    status_code = 1;
                    if let Some(obj) = data.as_object_mut() {
                        obj.insert("verdict".into(), json!("rechazado"));
                        obj.insert("friction_id".into(), json!(fault.friction_id));
                        obj.insert("reasons".into(), json!(fault.reasons));
                    }
                }
            }
        }
    }

    if process_name == "pull-request-review" {
        if let Some(persist) = resolve_ppr_persist_ref(&inputs_mut, &state) {
            match super::pull_request_review::restore_persist_ref_worktree(repo, &persist) {
                Ok(rep) => {
                    if let Some(obj) = data.as_object_mut() {
                        obj.insert("persist_worktree_restore".into(), rep);
                    }
                }
                Err(e) => {
                    verdict.success = false;
                    verdict.error = Some(e.clone());
                    status_code = 1;
                    if let Some(obj) = data.as_object_mut() {
                        obj.insert("persist_worktree_restore_error".into(), json!(e));
                    }
                }
            }
        }

        match super::pull_request_review::restore_ppr_ephemeral_state(repo) {
            Ok(rep) => {
                if let Some(obj) = data.as_object_mut() {
                    obj.insert("ppr_ephemeral_state_restore".into(), rep);
                }
            }
            Err(e) => {
                if let Some(obj) = data.as_object_mut() {
                    obj.insert("ppr_ephemeral_state_restore_error".into(), json!(e));
                }
            }
        }
    }

    if process_name == "pull-request-review" && verdict.success {
        let bootstrap_exempt = state
            .get("local_qa_bootstrap_coherence_exempt")
            .and_then(|v| v.as_bool())
            == Some(true);
        if bootstrap_exempt {
            if let Some(obj) = data.as_object_mut() {
                obj.insert(
                    "qa_attestation_skipped".into(),
                    json!("local_qa_bootstrap_coherence_exempt"),
                );
            }
        } else {
            if let Some(obj) = state.as_object_mut() {
                if obj.get("verdict").and_then(|v| v.as_str()) != Some("aprobado") {
                    obj.insert("verdict".into(), json!("aprobado"));
                }
            }
            let attestation_written = state
                .get("qa_attestation_written")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if !attestation_written {
                if let Ok(path) =
                    super::qa_attestation::try_write_from_ppr(repo, &state, &inputs_mut)
                {
                    if let Some(obj) = data.as_object_mut() {
                        if let Some(rel) = crate::engine::diff_seal::path_for_json(repo, &path)
                            .filter(|s| !s.starts_with('/'))
                        {
                            obj.insert("attestation_path".into(), json!(rel));
                        }
                    }
                }
            } else if let Some(obj) = data.as_object_mut() {
                if let Some(p) = state.get("attestation_path") {
                    obj.insert("attestation_path".into(), p.clone());
                }
            }
        }
    }

    execution_workspace_report::try_persist_execution_report(
        repo,
        process_name,
        thermodynamic::is_exempt(process_name),
        workspace_path.as_deref(),
        execution_id.as_deref(),
        correlation_id,
        status_code,
        duration_ms,
        &phase_reports,
    );

    let cut_for_interrupt = phase_reports.iter().any(|r| {
        let interrupted = r.get("status").and_then(|v| v.as_str()) == Some("interrupted");
        let fail_soft = r.get("fail_soft").and_then(|v| v.as_bool()) == Some(true);
        (interrupted && !fail_soft)
            || r.get("reason").and_then(|v| v.as_str()) == Some("process_interrupted")
    });
    let final_status = final_active_status_from_reports(&phase_reports, cut_for_interrupt);
    flush_active_execution(
        repo,
        process_name,
        execution_id.as_deref(),
        workspace_path.as_deref(),
        &inputs_mut,
        final_status,
        &stop_after,
    );

    crate::engine::executor::relativize_cycle_paths_in_data(repo, &mut data);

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

/// AUT-176 H3: resuelve `persist_ref` para limpieza post-PPR con precedencia
/// `inputs.persist_ref` → `state.persist_ref` → `state.workspace.persist_ref`.
pub(crate) fn resolve_ppr_persist_ref(inputs: &Value, state: &Value) -> Option<String> {
    let pick = |v: Option<&Value>| {
        v.and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    pick(inputs.get("persist_ref"))
        .or_else(|| pick(state.get("persist_ref")))
        .or_else(|| pick(state.get("workspace").and_then(|w| w.get("persist_ref"))))
}

fn json_truthy_flag(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => {
            matches!(
                s.trim().to_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        }
        Some(Value::Number(n)) => n.as_i64().map(|i| i != 0).unwrap_or(false),
        _ => false,
    }
}

fn local_qa_active(inputs: &Value, state: &Value) -> bool {
    json_truthy_flag(inputs.get("local_qa")) || json_truthy_flag(state.get("local_qa"))
}

fn pr_url_absent(inputs: &Value, state: &Value) -> bool {
    let nonempty = |v: Option<&Value>| {
        v.and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_some()
    };
    !nonempty(inputs.get("pr_url")) && !nonempty(state.get("pr_url"))
}

fn persist_rel_join(repo: &Path, persist_ref: &str, file: &str) -> std::path::PathBuf {
    let base = persist_ref
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/');
    repo.join(base).join(file)
}

fn persist_cycle_bootstrap_absent(repo: &Path, persist_ref: &str) -> bool {
    !persist_rel_join(repo, persist_ref, "plan.md").is_file()
        && !persist_rel_join(repo, persist_ref, "execution.md").is_file()
}

fn is_execution_missing_coherence_fault(fault: &super::apto_coherence::CoherenceFault) -> bool {
    fault.friction_id == super::apto_coherence::FRICTION_EXECUTION_BLOCKED
        && fault.reasons.len() == 1
        && fault.reasons[0] == "execution_missing"
}

/// AUT-295: no convertir `execution_missing` en fallo de PPR en pre-push `local_qa` sin ciclo.
pub(crate) fn ppr_local_qa_bootstrap_apto_coherence_exempt(
    repo: &Path,
    inputs: &Value,
    state: &Value,
    fault: &super::apto_coherence::CoherenceFault,
) -> bool {
    if !local_qa_active(inputs, state)
        || !pr_url_absent(inputs, state)
        || !is_execution_missing_coherence_fault(fault)
    {
        return false;
    }
    let Some(persist) = resolve_ppr_persist_ref(inputs, state) else {
        return false;
    };
    persist_cycle_bootstrap_absent(repo, &persist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adu_ca1_verdict_skips_when_documental_blocked() {
        let state = json!({
            "documental_triage_blocked": true,
            "phase_reports": [
                {"phase_name": "Triaje documental", "status": "blocked"}
            ]
        });
        assert!(ppr_verdict_skip_llm(
            "pull-request-review",
            "Veredicto y bloqueo",
            &state
        ));
    }

    #[test]
    fn adu_ca2_verdict_invokes_when_documental_ok() {
        let state = json!({
            "phase_reports": [
                {"phase_name": "Triaje documental", "status": "executed"}
            ]
        });
        assert!(!ppr_verdict_skip_llm(
            "pull-request-review",
            "Veredicto y bloqueo",
            &state
        ));
        assert!(!ppr_verdict_skip_llm(
            "pull-request-review",
            "Triaje documental",
            &json!({"documental_triage_blocked": true})
        ));
        assert!(!ppr_verdict_skip_llm(
            "feature",
            "Veredicto y bloqueo",
            &json!({"documental_triage_blocked": true})
        ));
    }

    #[test]
    fn adu_ca1_phase_reports_alone_suffice() {
        let state = json!({
            "phase_reports": [
                {"phase_name": "Triaje documental", "status": "blocked"}
            ]
        });
        assert!(ppr_documental_triage_blocked(&state));
        assert!(ppr_verdict_skip_llm(
            "pull-request-review",
            "Veredicto y bloqueo",
            &state
        ));
    }

    #[test]
    fn aut150_should_short_circuit_failed_without_fail_soft() {
        assert!(accept_pr_should_short_circuit(
            "accept-pr",
            &json!({"status": "failed", "error": "qa_attestation_required: x"})
        ));
        assert!(accept_pr_should_short_circuit(
            "accept-pr",
            &json!({"status": "blocked", "friction_id": "remote_ci"})
        ));
        assert!(!accept_pr_should_short_circuit(
            "accept-pr",
            &json!({"status": "failed", "fail_soft": true})
        ));
        assert!(!accept_pr_should_short_circuit(
            "feature",
            &json!({"status": "failed"})
        ));
    }

    #[test]
    fn aut178_docs_only_skips_imprenta_without_verdict_json() {
        let state = json!({
            "phase_reports": [
                {"phase_name": "Triaje documental", "status": "executed"}
            ]
        });
        let inputs = json!({"qa_profile": "docs-only"});
        assert_eq!(
            ppr_imprenta_skip_reason(
                "pull-request-review",
                "Veredicto y bloqueo",
                &state,
                &inputs
            ),
            Some("qa_profile_docs_only")
        );
        assert!(!ppr_verdict_skip_llm(
            "pull-request-review",
            "Veredicto y bloqueo",
            &state
        ));
    }

    #[test]
    fn aut178_full_profile_does_not_skip_imprenta_gate() {
        let state = json!({
            "phase_reports": [
                {"phase_name": "Triaje documental", "status": "executed"}
            ]
        });
        let inputs = json!({"qa_profile": "full"});
        assert_eq!(
            ppr_imprenta_skip_reason(
                "pull-request-review",
                "Veredicto y bloqueo",
                &state,
                &inputs
            ),
            None
        );
    }

    #[test]
    fn aut150_accept_pr_phase1_fail_skips_tail_without_invoking_later_phases() {
        let phases = vec![
            json!({"name": "Auditoría Genómica", "delegates_to": ["agent:argos"]}),
            json!({"name": "Fusión Soberana", "delegates_to": ["skill:git-manager"]}),
            json!({"name": "Sello Criptográfico de Fusión", "delegates_to": ["action:emit-pr-merged-event"]}),
            json!({"name": "Sincronización y Limpieza", "delegates_to": ["skill:git-manager"]}),
        ];
        let mut phase_reports = Vec::new();
        let mut invoked: Vec<String> = Vec::new();
        for (idx, phase) in phases.iter().enumerate() {
            let name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
            invoked.push(name.to_string());
            if name == "Auditoría Genómica" {
                phase_reports.push(json!({
                    "phase_name": name,
                    "status": "failed",
                    "error": "qa_attestation_required: accept-pr exige qa-attestation/1.0 (missing_or_unapproved_attestation)",
                    "delegates_to": phase.get("delegates_to").cloned().unwrap_or(json!([])),
                }));
            } else {
                panic!("AUT-150: no debe invocarse fase posterior {name}");
            }
            if accept_pr_apply_hard_fail_short_circuit("accept-pr", &phases, idx, &mut phase_reports)
            {
                break;
            }
        }
        assert_eq!(invoked, vec!["Auditoría Genómica".to_string()]);
        assert_eq!(phase_reports.len(), 4);
        assert_eq!(phase_reports[0]["status"], "failed");
        for report in &phase_reports[1..] {
            assert_eq!(report["status"], "skipped");
            assert_eq!(report["skipped"], true);
            assert_eq!(report["reason"], "prior_phase_failed");
            assert_eq!(report["prior_phase"], "Auditoría Genómica");
        }
        assert!(phase_reports[1]["delegates_to"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d.as_str() == Some("skill:git-manager")));
        let terminal =
            crate::engine::phase_terminal::aggregate_execution_terminal(&phase_reports, &json!({}));
        assert!(!terminal.success);
        assert_ne!(terminal.status_code, 0);
    }

    #[test]
    fn aut176_resolve_ppr_persist_ref_falls_back_to_state_workspace() {
        assert_eq!(
            resolve_ppr_persist_ref(
                &json!({"persist_ref": "docs/fixes/from-inputs"}),
                &json!({"persist_ref": "docs/fixes/from-state", "workspace": {"persist_ref": "docs/fixes/from-ws"}}),
            )
            .as_deref(),
            Some("docs/fixes/from-inputs")
        );
        assert_eq!(
            resolve_ppr_persist_ref(
                &json!({}),
                &json!({"persist_ref": "docs/fixes/from-state", "workspace": {"persist_ref": "docs/fixes/from-ws"}}),
            )
            .as_deref(),
            Some("docs/fixes/from-state")
        );
        assert_eq!(
            resolve_ppr_persist_ref(
                &json!({"persist_ref": "   "}),
                &json!({"workspace": {"persist_ref": "docs/fixes/from-ws"}}),
            )
            .as_deref(),
            Some("docs/fixes/from-ws")
        );
        assert_eq!(resolve_ppr_persist_ref(&json!({}), &json!({})), None);
    }

    #[test]
    fn aut176_post_ppr_leaves_zero_dirty_handoff_and_audits() {
        use std::process::Command;

        let dir = std::env::temp_dir().join(format!("sddia-aut176-ppr-{}", uuid::Uuid::new_v4()));
        let persist_rel = "docs/fixes/aut-176-ppr";
        let persist = dir.join(persist_rel);
        let audits = dir.join("docs/audits");
        std::fs::create_dir_all(&persist).unwrap();
        std::fs::create_dir_all(&audits).unwrap();
        std::fs::create_dir_all(dir.join("SddIA/core")).unwrap();
        std::fs::write(
            dir.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        let run_git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(&dir)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(persist.join("validacion.md"), "---\nglobal: APTO\n---\n").unwrap();
        std::fs::write(audits.join("AUT-176.md"), "# Audit\n").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);

        // Simular mutaciones locales durante PPR (handoff untracked + validacion dirty)
        std::fs::write(persist.join("_agent_handoff.md"), "ppr handoff\n").unwrap();
        std::fs::write(persist.join("validacion.md"), "mutated during ppr\n").unwrap();

        // PPR no debe escribir en docs/audits
        crate::engine::llm_interaction_audit::maybe_record_agent_phase_execution(
            &dir,
            "pull-request-review",
            "review",
            &json!({"tracker_ref": "AUT-176"}),
            &json!({"agent_ids": ["argos"]}),
        );

        let inputs = json!({});
        let state = json!({"workspace": {"persist_ref": persist_rel}});
        let resolved = resolve_ppr_persist_ref(&inputs, &state).expect("workspace fallback");
        crate::engine::pull_request_review::restore_persist_ref_worktree(&dir, &resolved)
            .expect("restore");

        let porcelain = String::from_utf8_lossy(
            &Command::new("git")
                .args(["status", "--porcelain"])
                .current_dir(&dir)
                .output()
                .unwrap()
                .stdout,
        )
        .to_string();
        assert!(
            !porcelain.lines().any(|l| l.contains("_agent_handoff.md")),
            "handoff no debe quedar dirty post-PPR: {porcelain}"
        );
        assert!(
            !porcelain.lines().any(|l| l.contains("docs/audits/")),
            "docs/audits no debe quedar dirty post-PPR: {porcelain}"
        );
        assert!(porcelain.trim().is_empty(), "worktree limpio post-PPR: {porcelain}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn aut275_suite_child_workspace_path_relative() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let rel_orch = ".SddIA/workspaces/bug-fix/aut275-suite";
        let (child, json_rel) = suite_child_workspace(repo, rel_orch, 0, "noop");
        std::fs::create_dir_all(&child).unwrap();
        let rel = json_rel.expect("relativo");
        assert!(!rel.starts_with('/'));
        assert!(rel.ends_with("node-0-noop"));
        assert!(child.is_dir());
        assert!(child.file_name().map(|n| n.len()).unwrap_or(999) <= 128);
        let abs_orch = repo.join(rel_orch);
        let abs_s = abs_orch.to_string_lossy().replace('\\', "/");
        let (child_abs, json_abs) = suite_child_workspace(repo, &abs_s, 1, "noop");
        let rel_abs = json_abs.expect("desde abs");
        assert!(!rel_abs.starts_with('/'));
        assert!(rel_abs.ends_with("node-1-noop"));
        assert!(child_abs.starts_with(repo));
    }

    fn aut295_execution_missing_fault() -> crate::engine::apto_coherence::CoherenceFault {
        crate::engine::apto_coherence::CoherenceFault {
            friction_id: crate::engine::apto_coherence::FRICTION_EXECUTION_BLOCKED.into(),
            message: "global APTO sin execution.md (no hay evidencia de cierre)".into(),
            reasons: vec!["execution_missing".into()],
        }
    }

    #[test]
    fn aut295_local_qa_bootstrap_exempt_when_no_cycle() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist = "docs/fixtures/aut295-bootstrap";
        std::fs::create_dir_all(repo.join(persist)).unwrap();
        let fault = aut295_execution_missing_fault();
        let inputs = json!({"local_qa": true, "persist_ref": persist});
        let state = json!({});
        assert!(ppr_local_qa_bootstrap_apto_coherence_exempt(
            repo, &inputs, &state, &fault
        ));
    }

    #[test]
    fn aut295_local_qa_bootstrap_no_exempt_without_local_qa() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist = "docs/fixtures/aut295-no-lq";
        std::fs::create_dir_all(repo.join(persist)).unwrap();
        let inputs = json!({"persist_ref": persist});
        assert!(!ppr_local_qa_bootstrap_apto_coherence_exempt(
            repo,
            &inputs,
            &json!({}),
            &aut295_execution_missing_fault(),
        ));
    }

    #[test]
    fn aut295_local_qa_bootstrap_no_exempt_with_pr_url() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist = "docs/fixtures/aut295-prurl";
        std::fs::create_dir_all(repo.join(persist)).unwrap();
        let inputs = json!({
            "local_qa": true,
            "persist_ref": persist,
            "pr_url": "https://github.com/org/repo/pull/1",
        });
        assert!(!ppr_local_qa_bootstrap_apto_coherence_exempt(
            repo,
            &inputs,
            &json!({}),
            &aut295_execution_missing_fault(),
        ));
    }

    #[test]
    fn aut295_local_qa_bootstrap_no_exempt_plan_without_execution() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist = "docs/fixtures/aut295-plan";
        let dir = repo.join(persist);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("plan.md"), "# plan\n").unwrap();
        let inputs = json!({"local_qa": true, "persist_ref": persist});
        assert!(!ppr_local_qa_bootstrap_apto_coherence_exempt(
            repo,
            &inputs,
            &json!({}),
            &aut295_execution_missing_fault(),
        ));
    }

    #[test]
    fn aut295_local_qa_bootstrap_no_exempt_other_coherence_fault() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let persist = "docs/fixtures/aut295-open";
        std::fs::create_dir_all(repo.join(persist)).unwrap();
        let fault = crate::engine::apto_coherence::CoherenceFault {
            friction_id: crate::engine::apto_coherence::FRICTION_OPEN_PHASES.into(),
            message: "fases abiertas".into(),
            reasons: vec!["open_phases".into()],
        };
        let inputs = json!({"local_qa": true, "persist_ref": persist});
        assert!(!ppr_local_qa_bootstrap_apto_coherence_exempt(
            repo, &inputs, &json!({}), &fault,
        ));
    }

    #[test]
    fn aut331_precheck_peaje_after_prep_before_documental() {
        let src = include_str!("residual_runner.rs");
        let prep = src
            .find("phase_name == \"Preparación de rama\"")
            .expect("peaje anclado a Preparación de rama");
        let precheck = src
            .find("ppr_remote_ci_pre_llm_precheck")
            .expect("pre-check pre-LLM en residual_runner");
        assert!(
            prep < precheck,
            "pre-check debe ir tras Preparación de rama"
        );
        assert!(
            src.contains("ppr_apply_remote_ci_precheck_halt"),
            "halt PPR-específico presente"
        );
        assert!(
            src.contains("process_name == \"pull-request-review\""),
            "peaje acotado a PPR"
        );
    }

    #[test]
    fn aut331_halt_skips_review_llm_queue() {
        let remaining = vec![
            json!({"name": "Triaje documental", "delegates_to": ["agent:argos"]}),
            json!({"name": "Triaje técnico", "delegates_to": ["action:execute-process"]}),
            json!({"name": "Certificación RBAC", "delegates_to": ["agent:cerbero"]}),
            json!({"name": "Veredicto y bloqueo", "delegates_to": ["agent:argos"]}),
            json!({"name": "Cosecha Kaizen", "delegates_to": ["agent:cumulo"]}),
            json!({"name": "Handoff materialización", "delegates_to": ["action:execute-process"]}),
        ];
        let tail = ppr_apply_remote_ci_precheck_halt(&remaining);
        assert_eq!(tail.len(), remaining.len());
        for (phase, skipped) in remaining.iter().zip(tail.iter()) {
            assert_eq!(skipped["phase_name"], phase["name"]);
            assert_eq!(skipped["status"], "skipped");
            assert_eq!(skipped["skipped"], true);
            assert_eq!(skipped["reason"], "remote_ci_precheck_blocked");
        }
        assert!(!accept_pr_should_short_circuit(
            "pull-request-review",
            &json!({"status": "blocked"})
        ));
    }

    fn aut335_lab_def() -> ProcessDef {
        serde_yaml::from_str(
            "workspace_template: \".SddIA/workspaces/{process_name}/{execution_id}/\"\n",
        )
        .unwrap()
    }

    fn aut335_lab_repo() -> tempfile::TempDir {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_fractal":{"telemetry":"telemetry","orchestration":"orchestration","domain":"domain"}}"#,
        )
        .unwrap();
        tmp
    }

    fn aut335_run_lab(repo: &std::path::Path, eid: &str) -> crate::envelope::OrchestratorEnvelope {
        let def = aut335_lab_def();
        let phases = vec![json!({"name": "Lab", "delegates_to": []})];
        let inputs = json!({
            "execution_id": eid,
            "persist_ref": "docs/fixes/aut-335-lab",
        });
        run(repo, "aut335-lab", &def, &phases, &inputs).expect("residual run")
    }

    #[test]
    fn aut335_residual_run_generic_indexes_execution() {
        let tmp = aut335_lab_repo();
        let repo = tmp.path();
        let eid = "aut335-residual-run";
        let _env = aut335_run_lab(repo, eid);
        let got = crate::engine::execution_registry::lookup_active_execution(repo, eid)
            .unwrap()
            .expect("lookup hit");
        assert_eq!(got["process_name"], "aut335-lab");
        let ws = got["workspace_path"].as_str().unwrap_or("");
        assert!(!ws.is_empty());
        assert!(!ws.starts_with('/'), "workspace_path relativo");
        assert!(ws.contains(eid));
    }

    #[test]
    fn aut335_residual_flush_preserves_pid_pgid() {
        let tmp = aut335_lab_repo();
        let repo = tmp.path();
        let eid = "aut335-residual-pid";
        crate::engine::execution_registry::upsert_active_execution(
            repo,
            eid,
            crate::engine::execution_registry::active_execution_entry_extended(
                "aut335-lab",
                ".SddIA/workspaces/aut335-lab/aut335-residual-pid/",
                Some("docs/fixes/aut-335-lab"),
                "running",
                &[],
                Some(4242),
                Some(4242),
                false,
                None,
            ),
        )
        .unwrap();
        let _env = aut335_run_lab(repo, eid);
        let got = crate::engine::execution_registry::lookup_active_execution(repo, eid)
            .unwrap()
            .expect("lookup");
        assert_eq!(got["pid"], 4242);
        assert_eq!(got["pgid"], 4242);

        let cancelled = "aut335-residual-can";
        crate::engine::execution_registry::upsert_active_execution(
            repo,
            cancelled,
            crate::engine::execution_registry::active_execution_entry_extended(
                "aut335-lab",
                ".SddIA/workspaces/aut335-lab/aut335-residual-can/",
                None,
                "cancelled",
                &[],
                Some(7),
                Some(7),
                false,
                Some("1"),
            ),
        )
        .unwrap();
        let _ = aut335_run_lab(repo, cancelled);
        let kept = crate::engine::execution_registry::lookup_active_execution(repo, cancelled)
            .unwrap()
            .expect("cancelled entry");
        assert_eq!(kept["status"], "cancelled");
        assert_eq!(kept["pid"], 7);
    }

    #[test]
    fn aut335_execution_status_lookup_after_residual() {
        let tmp = aut335_lab_repo();
        let repo = tmp.path();
        let eid = "aut335-f1-residual";
        let _env = aut335_run_lab(repo, eid);
        assert!(
            crate::engine::execution_registry::lookup_active_execution(repo, eid)
                .unwrap()
                .is_some(),
            "F1 lookup post-run"
        );
    }

}
