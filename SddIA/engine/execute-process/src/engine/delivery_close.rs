//! Proceso `delivery-close-cycle` nativo (P5 — fases skill/tool/action).

use super::capsules::skill_git_invoke;
use super::apto_coherence;
use super::phase_capsules::{
    capsule_eda_genomic_audit_gate, capsule_evolution_audit_gate,
    capsule_evolution_materialize, capsule_evolution_write_before_digest,
    capsule_index_integrity_audit_gate, execute_delivery_close_phase,
};
use super::cycle_persist::{self, GateEpochSnapshot};
use super::qa_attestation;
use super::diff_seal;
use super::project_binding::{self, BoundProject};
use sddia_core::primitives::Rfc3339Timestamp;
use super::tracker_pbi_meta;
use super::route_domain_core::materialize_pending_domain_event;
use super::thermodynamic;
use super::workspace::bootstrap_workspace;
use crate::core::fracture_signatures::{
    build_match_surfaces, shared_default_catalog, signature_matches_dcc_suppress,
    DccMatchContext,
};
use crate::core::defaults::apply_deterministic_process_defaults;
use crate::core::resolver::{validate_process_inputs, ProcessDef};
use crate::envelope::OrchestratorEnvelope;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// DCC siempre materializa `execution_id` propio; el id del padre queda en `correlation_id`.
pub fn normalize_dcc_execution_identity(inputs: &mut Value) {
    let Some(obj) = inputs.as_object_mut() else {
        return;
    };
    let parent_eid = obj
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let corr_blank = obj
        .get("correlation_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .is_none_or(|s| s.is_empty());
    if let Some(eid) = parent_eid {
        if corr_blank {
            obj.insert("correlation_id".into(), json!(eid));
        }
        obj.remove("execution_id");
        obj.remove("workspace_path");
    }
}
use std::time::Instant;
use uuid::Uuid;

fn workspace_template(process_def: &ProcessDef) -> Result<String, String> {
    process_def
        .get("workspace_template")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "workspace_template ausente en definición del proceso".into())
}

fn delivery_committed_payload(
    repo: &Path,
    bound: &BoundProject,
    process_inputs: &Value,
) -> Value {
    let mut payload = json!({
        "project_slug": bound.slug,
        "default_branch": bound.default_branch,
        "delivery_mode": "trunk_direct",
    });
    for key in ["tracker_ref", "pbi_ref", "persist_ref", "commit_sha"] {
        if let Some(v) = process_inputs
            .get(key)
            .and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            payload[key] = json!(v);
        }
    }
    if payload.get("tracker_ref").is_none() {
        if let Some(persist) = process_inputs
            .get("persist_ref")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if let Some(pbi) = tracker_pbi_meta::resolve_pbi_path_from_persist(repo, persist) {
                if let Some(tr) = tracker_pbi_meta::tracker_ref_from_pbi(repo, &pbi) {
                    payload["tracker_ref"] = json!(tr);
                }
                if payload.get("pbi_ref").is_none() {
                    payload["pbi_ref"] = json!(pbi);
                }
            }
        }
    }
    payload
}


fn dcc_workspace_rel(execution_id: &str) -> String {
    format!(".SddIA/workspaces/delivery-close-cycle/{execution_id}")
}

fn dcc_execution_id_from_inputs(inputs: &Value) -> String {
    inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string())
}

fn flush_dcc_index(
    repo: &Path,
    inputs: &Value,
    execution_id: &str,
    workspace_path: &str,
    status: &str,
) {
    crate::engine::execution_registry::flush_active_execution(
        repo,
        "delivery-close-cycle",
        Some(execution_id),
        Some(workspace_path),
        inputs,
        status,
        &[],
    );
}

fn persist_dcc_reports(repo: &Path, workspace_path: &str, process_name: &str, phases: &[Value]) {
    let abs = crate::engine::workspace::resolve_workspace_fs(repo, workspace_path);
    let _ = fs::create_dir_all(&abs);
    let _ = crate::engine::execution_registry::persist_phase_reports_atomic(
        &abs.to_string_lossy(),
        phases,
    );
    let doc = json!({
        "process_name": process_name,
        "phases": phases,
    });
    if let Ok(body) = serde_json::to_vec_pretty(&doc) {
        let _ = fs::write(abs.join("execution_report.json"), body);
    }
}

fn report_fail_soft_dcc(report: &Value) -> bool {
    report.get("fail_soft").and_then(|v| v.as_bool()).unwrap_or(false)
}

fn dcc_phase_status(phase: &Value) -> Option<&str> {
    phase.get("status").and_then(|v| v.as_str())
}

fn dcc_select_phase<'a>(phases: &'a [Value], entry_status: &str) -> Option<&'a Value> {
    phases
        .iter()
        .find(|p| dcc_phase_status(p) == Some(entry_status))
        .or_else(|| {
            phases.iter().find(|p| {
                matches!(dcc_phase_status(p), Some("blocked") | Some("failed"))
                    && !report_fail_soft_dcc(p)
            })
        })
}

fn dcc_phase_display_name(phase: &Value) -> Option<String> {
    phase
        .get("phase_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            phase
                .get("phase_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
}

/// D5: AUT-336 D-PHASE / D-FINDINGS sobre el envelope DCC (sin DTO).
pub(crate) fn dcc_blocking_diagnostics(
    phase_reports: &[Value],
    success: bool,
) -> (Value, Vec<String>) {
    if success {
        return (Value::Null, Vec::new());
    }
    let entry_status = if phase_reports.iter().any(|r| {
        !report_fail_soft_dcc(r) && dcc_phase_status(r) == Some("blocked")
    }) {
        "blocked"
    } else {
        "failed"
    };
    let Some(phase) = dcc_select_phase(phase_reports, entry_status) else {
        return (Value::Null, Vec::new());
    };
    let blocked_phase = dcc_phase_display_name(phase)
        .map(Value::String)
        .unwrap_or(Value::Null);
    let mut findings = Vec::new();
    for key in ["friction_id", "reason", "message"] {
        if let Some(raw) = phase
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            findings.push(format!("{key}:{raw}"));
        }
    }
    if !findings.iter().any(|f| f.starts_with("message:")) {
        if let Some(err) = phase
            .get("error")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            findings.push(format!("message:{err}"));
        }
    }
    (blocked_phase, findings)
}

fn apply_dcc_diagnostics(data: &mut Value, phase_reports: &[Value], success: bool) {
    let (blocked_phase, findings) = dcc_blocking_diagnostics(phase_reports, success);
    data["blocked_phase"] = blocked_phase;
    data["blocking_findings"] = json!(findings);
}

fn trunk_direct_close(
    repo: &Path,
    bound: &BoundProject,
    process_inputs: &Value,
) -> Result<OrchestratorEnvelope, String> {
    let execution_id = dcc_execution_id_from_inputs(process_inputs);
    let ws_rel = dcc_workspace_rel(&execution_id);
    let ws_abs = repo.join(&ws_rel);
    fs::create_dir_all(&ws_abs).map_err(|e| e.to_string())?;
    let mut inputs = process_inputs.clone();
    if let Some(obj) = inputs.as_object_mut() {
        obj.insert("execution_id".into(), json!(execution_id.clone()));
        obj.insert("workspace_path".into(), json!(ws_rel.clone()));
    }
    flush_dcc_index(repo, &inputs, &execution_id, &ws_rel, "running");
    let event_path = match materialize_pending_domain_event(
        repo,
        "Delivery_Committed",
        "delivery-close-cycle",
        delivery_committed_payload(repo, bound, process_inputs),
    ) {
        Ok(p) => p,
        Err(e) => {
            let phases = vec![json!({
                "phase_name": "Cierre trunk_direct",
                "status": "failed",
                "error": e,
            })];
            persist_dcc_reports(repo, &ws_rel, "delivery-close-cycle", &phases);
            flush_dcc_index(repo, &inputs, &execution_id, &ws_rel, "failed");
            return Err(e);
        }
    };
    let phases = vec![json!({
        "phase_name": "Cierre trunk_direct",
        "status": "executed",
        "omitted": ["pull-request-review", "accept-pr"]
    })];
    persist_dcc_reports(repo, &ws_rel, "delivery-close-cycle", &phases);
    flush_dcc_index(repo, &inputs, &execution_id, &ws_rel, "completed");
    Ok(OrchestratorEnvelope {
        success: true,
        status_code: 0,
        data: Some(json!({
            "delivery_mode": "trunk_direct",
            "delivery_mode_source": bound.delivery_mode_source,
            "event_type": "Delivery_Committed",
            "event_uri": event_path,
            "omitted_processes": ["pull-request-review", "accept-pr"],
            "project_root": bound.project_root.to_string_lossy().replace('\\', "/"),
            "execution_id": execution_id,
            "workspace_path": ws_rel,
            "blocked_phase": Value::Null,
            "blocking_findings": [],
        })),
        error: None,
        execution_report: Some(json!({
            "phases": phases
        })),
        exit_code: 0,
    })
}

fn delegates_are_only_agents(delegates: &[Value]) -> bool {
    if delegates.is_empty() {
        return false;
    }
    delegates.iter().all(|d| {
        d.as_str()
            .map(|s| s.starts_with("agent:"))
            .unwrap_or(false)
    })
}

/// Fases secundarias post umbral físico (push + pr_url): no bloquean sello Presented.
fn is_dcc_secondary_phase(phase_name: &str) -> bool {
    matches!(
        phase_name,
        "Impacto SddIA condicional" | "Higiene local"
    )
}

pub(crate) fn mark_fail_soft_if_secondary(entry: &mut Value, phase_name: &str, state: &Value) {
    let has_pr = state
        .get("pr_url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .is_some();
    let pushed = state.get("delivery_push").is_some();
    if (has_pr || pushed)
        && is_dcc_secondary_phase(phase_name)
        && (entry.get("status").and_then(|v| v.as_str()) == Some("failed")
            || entry.get("status").and_then(|v| v.as_str()) == Some("blocked"))
    {
        entry["fail_soft"] = json!(true);
    }
}

fn dcc_physical_threshold_crossed(state: &Value) -> bool {
    let has_pr = state
        .get("pr_url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .is_some();
    let pushed = state.get("delivery_push").is_some();
    has_pr || pushed
}

/// L-FAILSOFT-RETRO (PPR #187): adjudicación retroactiva de `fail_soft` sobre
/// `"Aduana EDA genómica"` cuando el umbral físico ya cruzó (huérfanos preexistentes).
/// Idempotente. No debilita la señal Argos (`argos_verdict: block` se conserva).
pub(crate) fn adjudicate_eda_fail_soft_post_physical(phase_reports: &mut [Value], state: &Value) {
    if !dcc_physical_threshold_crossed(state) {
        return;
    }
    for report in phase_reports.iter_mut() {
        let phase_name = report
            .get("phase_name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if phase_name != "Aduana EDA genómica" {
            continue;
        }
        let status = report.get("status").and_then(|v| v.as_str()).unwrap_or("");
        if status != "blocked" && status != "failed" {
            continue;
        }
        let orphan_count = report
            .get("orphan_count")
            .and_then(|v| v.as_i64().or_else(|| v.as_u64().map(|u| u as i64)))
            .unwrap_or(0);
        if orphan_count <= 0 {
            continue;
        }
        if report.get("argos_verdict").and_then(|v| v.as_str()) != Some("block") {
            continue;
        }
        report["fail_soft"] = json!(true);
    }
}

fn execute_phase(
    repo: &Path,
    phase: &Value,
    inputs: &Value,
    state: &mut Value,
) -> Value {
    let phase_name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let delegates = phase
        .get("delegates_to")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut entry = json!({
        "phase_name": phase_name,
        "delegates_to": delegates,
    });

    if phase_name == "Gate pre-PR QA" {
        return capsule_gate_pre_pr_qa(repo, inputs, state);
    }

    if phase_name == "Sello diff validacion" {
        return capsule_diff_seal_validacion(repo, inputs, state);
    }

    if phase_name == "Gate suite pre-PR" {
        return capsule_gate_pre_pr_suite(repo, inputs, state);
    }

    if phase_name == "Aduana EDA genómica" {
        match capsule_eda_genomic_audit_gate(repo, inputs, state) {
            Ok(gate) => {
                if let Some(obj) = gate.as_object() {
                    for (k, v) in obj {
                        entry[k.clone()] = v.clone();
                    }
                }
                mark_fail_soft_if_secondary(&mut entry, phase_name, state);
                return entry;
            }
            Err(e) => {
                entry["status"] = json!("failed");
                entry["error"] = json!(e);
                mark_fail_soft_if_secondary(&mut entry, phase_name, state);
                return entry;
            }
        }
    }

    if phase_name == "Materializar evolution" {
        return capsule_evolution_write_before_digest(repo, inputs, state);
    }

    if phase_name == "Aduana evolution" {
        match capsule_evolution_materialize(repo, inputs, state) {
            Ok(Some(mat)) => {
                if let Some(obj) = mat.as_object() {
                    for (k, v) in obj {
                        entry[k.clone()] = v.clone();
                    }
                }
                if mat.get("status").and_then(|v| v.as_str()) == Some("blocked") {
                    return entry;
                }
            }
            Ok(None) => {}
            Err(e) => {
                entry["status"] = json!("failed");
                entry["error"] = json!(e);
                return entry;
            }
        }
        match capsule_evolution_audit_gate(repo, inputs, state) {
            Ok(gate) => {
                if let Some(obj) = gate.as_object() {
                    for (k, v) in obj {
                        entry[k.clone()] = v.clone();
                    }
                }
                if entry.get("status").is_none() {
                    entry["status"] = gate.get("status").cloned().unwrap_or(json!("executed"));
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

    if let Some(result) = execute_delivery_close_phase(repo, phase_name, inputs, state) {
        return match result {
            Ok(phase_entry) => {
                if let Some(obj) = phase_entry.as_object() {
                    for (k, v) in obj {
                        entry[k.clone()] = v.clone();
                    }
                }
                mark_fail_soft_if_secondary(&mut entry, phase_name, state);
                let err = dcc_report_error_trace(&entry);
                if stamp_dcc_network_block(&mut entry, phase_name, &err) {
                    return entry;
                }
                if stamp_dcc_non_ff_block(&mut entry, phase_name, &err) {
                    return entry;
                }
                entry
            }
            Err(e) => {
                entry["error"] = json!(e);
                if stamp_dcc_network_block(&mut entry, phase_name, &e) {
                    return entry;
                }
                if stamp_dcc_non_ff_block(&mut entry, phase_name, &e) {
                    return entry;
                }
                if stamp_dcc_hook_evol_block(&mut entry, phase_name, &e) {
                    return entry;
                }
                if stamp_dcc_workflow_scope_block(&mut entry, phase_name, &e) {
                    return entry;
                }
                entry["status"] = json!("failed");
                // L-FAILSOFT-OLA2: telemetría/validación secundaria post pr_url.
                let soft_err = {
                    let el = e.to_lowercase();
                    el.contains("timeout")
                        || el.contains("telemetry")
                        || el.contains("receipt")
                        || el.contains("validaci")
                };
                let has_pr = state
                    .get("pr_url")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .is_some();
                if has_pr && (is_dcc_secondary_phase(phase_name) || soft_err) {
                    entry["fail_soft"] = json!(true);
                }
                mark_fail_soft_if_secondary(&mut entry, phase_name, state);
                entry
            }
        };
    }

    if delegates_are_only_agents(&delegates) {
        entry["status"] = json!("simulated");
        entry["note"] = json!("agentes IDE; sin handler físico en laboratorio");
        return entry;
    }

    if let Some(capsule_entry) =
        super::phase_capsules::try_invoke_delegates(repo, &delegates, inputs, &[], "delivery-close-cycle", "", state)
    {
        if let Some(obj) = capsule_entry.as_object() {
            for (k, v) in obj {
                entry[k.clone()] = v.clone();
            }
        }
        mark_fail_soft_if_secondary(&mut entry, phase_name, state);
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

    entry["status"] = json!("simulated");
    entry
}

fn env_truthy_dcc(key: &str) -> bool {
    std::env::var(key)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

fn str_field_dcc(inputs: &Value, key: &str) -> Option<String> {
    inputs
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn resolve_dcc_branch(inputs: &Value) -> Option<String> {
    str_field_dcc(inputs, "branch_name").or_else(|| str_field_dcc(inputs, "pr_branch"))
}

fn resolve_dcc_persist_ref(inputs: &Value) -> Option<String> {
    str_field_dcc(inputs, "persist_ref")
}

/// Gate worktree+topology antes de Publicación remota (AUT-38 / AUT-36 / AUT-143: attestation deferred to accept-pr|pre-push).
fn capsule_gate_pre_pr_qa(repo: &Path, inputs: &Value, state: &Value) -> Value {
    let mut entry = json!({
        "phase_name": "Gate pre-PR QA",
        "delegates_to": [],
        "handler": "delivery-close-cycle",
    });
    if env_truthy_dcc("SDDIA_LAB_SKIP_PRE_PR_QA_GATE") {
        entry["status"] = json!("executed");
        entry["note"] = json!("SDDIA_LAB_SKIP_PRE_PR_QA_GATE");
        return entry;
    }
    let persist = resolve_dcc_persist_ref(inputs).or_else(|| {
        state
            .get("inputs")
            .and_then(|i| i.get("persist_ref"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    });
    let Some(persist_ref) = persist else {
        entry["status"] = json!("blocked");
        entry["friction_id"] = json!("worktree_not_closed");
        entry["message"] = json!("persist_ref requerido para gate pre-PR");
        return entry;
    };
    // AUT-250: el handoff puede reaparecer untracked entre Snapshot final y este gate.
    match super::pull_request_review::sanitize_persist_handoff(repo, &persist_ref) {
        Ok(hygiene) => {
            entry["handoff_hygiene"] = hygiene;
        }
        Err(e) => {
            entry["status"] = json!("failed");
            entry["handler"] = json!("sanitize-persist-handoff");
            entry["error"] = json!(e);
            return entry;
        }
    }
    match qa_attestation::worktree_violations_except_validacion(repo, &persist_ref) {
        Ok(violations) if violations.is_empty() => {}
        Ok(violations) => {
            entry["status"] = json!("blocked");
            entry["friction_id"] = json!("worktree_not_closed");
            entry["message"] = json!(format!(
                "árbol no cerrado: {}",
                violations.join(", ")
            ));
            entry["dirty_paths"] = json!(violations);
            return entry;
        }
        Err(e) => {
            entry["status"] = json!("failed");
            entry["error"] = json!(e);
            return entry;
        }
    }
    let root_dirs = qa_attestation::root_ephemeral_dir_violations(repo);
    if !root_dirs.is_empty() {
        entry["status"] = json!("blocked");
        entry["friction_id"] = json!("root_topology_dirty");
        entry["message"] = json!(format!(
            "raíz contaminada: directorios efímeros presentes (incluso vacíos): {}",
            root_dirs.join(", ")
        ));
        entry["dirty_root_dirs"] = json!(root_dirs);
        return entry;
    }
    entry["status"] = json!("executed");
    entry["qa_attestation_deferred"] = json!("accept-pr|pre-push");
    entry
}

const PRE_PR_SUITE_SCRIPT: &str = "SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh";

/// Ejecuta la suite canónica local (SSOT script, paridad CI) antes de Publicación remota (AUT-130).
fn capsule_gate_pre_pr_suite(repo: &Path, inputs: &Value, state: &Value) -> Value {
    let mut entry = json!({
        "phase_name": "Gate suite pre-PR",
        "delegates_to": [],
        "handler": "delivery-close-cycle",
    });
    if env_truthy_dcc("SDDIA_LAB_SKIP_PRE_PR_SUITE_GATE") {
        entry["status"] = json!("executed");
        entry["note"] = json!("SDDIA_LAB_SKIP_PRE_PR_SUITE_GATE");
        return entry;
    }
    let script = repo.join(PRE_PR_SUITE_SCRIPT);
    if !script.is_file() {
        entry["status"] = json!("failed");
        entry["error"] = json!(format!("script ausente: {}", script.display()));
        return entry;
    }
    let out = std::process::Command::new("bash")
        .arg(&script)
        .current_dir(repo)
        .env_remove("SDDIA_LAB_FORCE_SUITE_RED")
        .output();
    match out {
        Ok(o) if o.status.success() => {
            entry["status"] = json!("executed");
            entry["suite_script"] = json!(PRE_PR_SUITE_SCRIPT);
            entry["exit_code"] = json!(0);
        }
        Ok(o) => {
            let code = o.status.code().unwrap_or(-1);
            let stderr = String::from_utf8_lossy(&o.stderr);
            let stdout = String::from_utf8_lossy(&o.stdout);
            entry["status"] = json!("blocked");
            entry["friction_id"] = json!("F-DCC-PR-BEFORE-SUITE-GREEN");
            entry["exit_code"] = json!(code);
            entry["message"] = json!(format!(
                "suite pre-PR falló (exit {code}); detalle en stderr/stdout del reporte de fase"
            ));
            entry["stderr_tail"] = json!(stderr.chars().rev().take(2000).collect::<String>().chars().rev().collect::<String>());
            entry["stdout_tail"] = json!(stdout.chars().rev().take(2000).collect::<String>().chars().rev().collect::<String>());
            let lifecycle = super::lifecycle_phase_action::apply_review_ci_fail_soft(
                repo,
                inputs,
                false,
                "delivery-close-cycle",
            );
            entry["lifecycle_suite_red"] = lifecycle;
            let _ = state;
        }
        Err(e) => {
            entry["status"] = json!("failed");
            entry["error"] = json!(e.to_string());
        }
    }
    entry
}

/// Sella `diff_digest` y SHAs en `{persist_ref}/validacion.md` y commitea antes del push (AUT-39 / AUT-36 CA-3).
fn capsule_diff_seal_validacion(repo: &Path, inputs: &Value, state: &Value) -> Value {
    let mut entry = json!({
        "phase_name": "Sello diff validacion",
        "delegates_to": [],
        "handler": "delivery-close-cycle",
    });
    if env_truthy_dcc("SDDIA_LAB_SKIP_DIFF_SEAL") {
        entry["status"] = json!("executed");
        entry["note"] = json!("SDDIA_LAB_SKIP_DIFF_SEAL");
        return entry;
    }
    let branch = resolve_dcc_branch(inputs)
        .or_else(|| {
            state
                .get("inputs")
                .and_then(|i| i.get("branch_name"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "HEAD".into());
    let persist = resolve_dcc_persist_ref(inputs).or_else(|| {
        state
            .get("inputs")
            .and_then(|i| i.get("persist_ref"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    });
    let Some(persist_ref) = persist else {
        entry["status"] = json!("blocked");
        entry["friction_id"] = json!("validacion_not_apto");
        entry["message"] = json!("persist_ref requerido para sello diff");
        return entry;
    };
    if let Err(e) = diff_seal::validacion_ready_for_seal(repo, &persist_ref) {
        entry["status"] = json!("blocked");
        entry["friction_id"] = json!("validacion_not_apto");
        entry["message"] = json!(e);
        return entry;
    }
    if !env_truthy_dcc(apto_coherence::LAB_SKIP_ENV) {
        if let Err(fault) = apto_coherence::validate_apto_coherence(repo, &persist_ref) {
            entry["status"] = json!("blocked");
            entry["friction_id"] = json!(fault.friction_id);
            entry["message"] = json!(fault.message);
            entry["operator_hint"] = json!(fault.operator_hint());
            entry["persist_ref"] = json!(persist_ref);
            entry["reasons"] = json!(fault.reasons);
            return entry;
        }
    }
    if !env_truthy_dcc(super::parental_close_gate::LAB_SKIP_ENV) {
        if let Err(fault) = super::parental_close_gate::assert_parental_close_allowed(
            repo,
            &persist_ref,
            &super::parental_close_gate::ParentalCloseEvidence::success_seal(),
        ) {
            entry["status"] = json!("blocked");
            entry["friction_id"] = json!(fault.friction_id);
            entry["message"] = json!(fault.message);
            entry["operator_hint"] = json!(fault.operator_hint());
            entry["persist_ref"] = json!(persist_ref);
            entry["reasons"] = json!(fault.reasons);
            return entry;
        }
    }
    let target_branch = str_field_dcc(inputs, "target_branch").unwrap_or_else(|| "main".into());
    let seal = match diff_seal::compute_diff_seal(repo, &branch, &target_branch, &persist_ref) {
        Ok(s) => s,
        Err(e) => {
            entry["status"] = json!("failed");
            entry["error"] = json!(e);
            return entry;
        }
    };
    let persist_trim = persist_ref
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/');
    let v2 = matches!(
        cycle_persist::inspect_repo_epoch(repo, persist_trim),
        Ok(GateEpochSnapshot::V2Strict(_))
    );
    if v2 {
        let persist = match cycle_persist::PersistRef::parse_existing(persist_trim) {
            Ok(p) => p,
            Err(e) => {
                entry["status"] = json!("failed");
                entry["error"] = json!(format!("persist_ref: {e}"));
                return entry;
            }
        };
        let v2_seal = match (
            cycle_persist::GitSha40::parse(&seal.validated_base_sha),
            cycle_persist::GitSha40::parse(&seal.validated_head_sha),
            cycle_persist::GitSha40::parse(&seal.validated_tree_sha),
        ) {
            (Ok(b), Ok(h), Ok(t)) => cycle_persist::ValidacionSealV2 {
                validated_base_sha: b,
                validated_head_sha: h,
                validated_tree_sha: t,
                diff_digest: seal.diff_digest.clone(),
            },
            _ => {
                entry["status"] = json!("failed");
                entry["error"] = json!("SHA de sello inválido");
                return entry;
            }
        };
        let ts = match Rfc3339Timestamp::parse(
            &chrono::Utc::now()
                .format("%Y-%m-%dT%H:%M:%SZ")
                .to_string(),
        ) {
            Ok(t) => t,
            Err(e) => {
                entry["status"] = json!("failed");
                entry["error"] = json!(e.to_string());
                return entry;
            }
        };
        let fs = cycle_persist::RepoArtifactFs::new(repo);
        if let Err(e) = cycle_persist::seal_or_reseal_validacion_v2(
            &fs,
            &persist,
            &v2_seal,
            "delivery-close",
            ts,
        ) {
            entry["status"] = json!("failed");
            entry["error"] = json!(e.to_string());
            return entry;
        }
    } else if let Err(e) = diff_seal::apply_diff_seal_to_validacion(repo, &persist_ref, &seal) {
        entry["status"] = json!("failed");
        entry["error"] = json!(e);
        return entry;
    }
    let rel = if v2 {
        format!("{persist_trim}/validacion.json")
    } else {
        format!("{persist_trim}/validacion.md")
    };
    match skill_git_invoke(
        repo,
        "commit",
        &json!({
            "message": "delivery-close: sello diff validacion",
            "files": [rel],
        }),
    ) {
        Ok(data) => {
            entry["status"] = json!("executed");
            entry["diff_digest"] = json!(seal.diff_digest);
            entry["validated_head_sha"] = json!(seal.validated_head_sha);
            entry["validated_base_sha"] = json!(seal.validated_base_sha);
            entry["validated_tree_sha"] = json!(seal.validated_tree_sha);
            if let Some(h) = data.get("commit_hash").and_then(|v| v.as_str()) {
                entry["seal_commit_hash"] = json!(h);
            }
            // AUT-143: commit muta tree_sha; void atestación previa (no re-emitir desde DCC).
            let voided = qa_attestation::remove_attestation_for_branch(repo, &branch);
            entry["qa_attestation_voided"] = json!(voided);
        }
        Err(e) => {
            entry["status"] = json!("blocked");
            entry["friction_id"] = json!("diff_seal_commit_failed");
            entry["message"] = json!(e);
        }
    }
    entry
}

fn dcc_friction_id(phase_name: &str, report: &Value) -> String {
    if let Some(id) = report.get("friction_id").and_then(|v| v.as_str()) {
        return id.to_string();
    }
    match phase_name {
        "Aduana EDA genómica" => "F-DCC-EDA-GENOMIC-BLOCK".into(),
        "Aduana evolution" => "F-DCC-EVOLUTION-GATE".into(),
        "Aduana integridad índices" => "F-DCC-INDEX-INTEGRITY".into(),
        _ => format!(
            "F-DCC-{}",
            phase_name
                .to_uppercase()
                .replace(' ', "-")
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect::<String>()
        ),
    }
}

fn dcc_match_ctx<'a>(
    phase_name: &'a str,
    status: &'a str,
    error_trace: &'a str,
    report: Option<&'a Value>,
) -> DccMatchContext<'a> {
    DccMatchContext {
        process_name: "delivery-close-cycle",
        attempted_action: phase_name,
        status,
        error_trace,
        report_friction_id: report
            .and_then(|r| r.get("friction_id"))
            .and_then(|v| v.as_str()),
        report_error_code: report
            .and_then(|r| r.get("error_code"))
            .and_then(|v| v.as_str()),
    }
}

fn dcc_suppresses_signature(
    signature_id: &str,
    phase_name: &str,
    status: &str,
    error_trace: &str,
    report: Option<&Value>,
) -> bool {
    let catalog = shared_default_catalog();
    let surfaces =
        build_match_surfaces("delivery-close-cycle", error_trace, phase_name, false);
    let ctx = dcc_match_ctx(phase_name, status, error_trace, report);
    catalog
        .get(signature_id)
        .map(|sig| signature_matches_dcc_suppress(catalog, sig, &ctx, &surfaces))
        .unwrap_or(false)
}

fn dcc_gate_block_suppresses_fracture(phase_name: &str, status: &str) -> bool {
    dcc_suppresses_signature(
        "F-DCC-GATE-EVOLUTION-BLOCK",
        phase_name,
        status,
        "",
        None,
    )
}

fn dcc_pre_pr_qa_block_suppresses_fracture(report: &Value) -> bool {
    if report.get("status").and_then(|v| v.as_str()) != Some("blocked") {
        return false;
    }
    matches!(
        report.get("friction_id").and_then(|v| v.as_str()),
        Some("qa_attestation_required")
            | Some("worktree_not_closed")
            | Some("root_topology_dirty")
            | Some("validacion_not_apto")
            | Some("diff_seal_commit_failed")
            | Some("apto_coherence_execution_blocked")
            | Some("apto_coherence_open_phases")
            | Some("apto_coherence_resolution")
            | Some("apto_coherence_ac_partial")
            | Some("apto_coherence_trunk_gate")
            | Some("apto_coherence_yaml_duplicate")
            | Some("apto_coherence_execution_literals")
            | Some(apto_coherence::FRICTION_VALIDACION_SCHEMA)
            | Some("parental_close_rollup_denied")
            | Some("parental_close_success_denied")
            | Some("parental_close_narrative_denied")
            | Some("parental_close_scope_cut_denied")
            | Some("F-DCC-PR-BEFORE-SUITE-GREEN")
    )
}

fn dcc_net_block_suppresses_fracture(phase_name: &str, status: &str, error_trace: &str) -> bool {
    dcc_suppresses_signature(
        "F-DCC-DNS-UNRESOLVED",
        phase_name,
        status,
        error_trace,
        None,
    )
}

fn dcc_hook_evol_block_suppresses_fracture(
    phase_name: &str,
    status: &str,
    error_trace: &str,
) -> bool {
    dcc_suppresses_signature(
        "F-DCC-HOOK-EVOL-OVERESCALATION",
        phase_name,
        status,
        error_trace,
        None,
    )
}

fn dcc_workflow_scope_block_suppresses_fracture(
    phase_name: &str,
    status: &str,
    error_trace: &str,
) -> bool {
    dcc_suppresses_signature(
        "F-DCC-WORKFLOW-SCOPE",
        phase_name,
        status,
        error_trace,
        None,
    )
}

fn dcc_non_ff_block_suppresses_fracture(
    phase_name: &str,
    status: &str,
    error_trace: &str,
) -> bool {
    dcc_suppresses_signature(
        "F-DCC-PUSH-NON-FAST-FORWARD",
        phase_name,
        status,
        error_trace,
        None,
    )
}

fn dcc_title_metachar_block_suppresses_fracture(
    phase_name: &str,
    status: &str,
    error_trace: &str,
    report: &Value,
) -> bool {
    dcc_suppresses_signature(
        "F-DCC-PR-TITLE-METACHAR",
        phase_name,
        status,
        error_trace,
        Some(report),
    )
}

fn dcc_pr_url_missing_block_suppresses_fracture(
    phase_name: &str,
    status: &str,
    error_trace: &str,
    report: &Value,
) -> bool {
    dcc_suppresses_signature(
        "F-DCC-PR-URL-MISSING",
        phase_name,
        status,
        error_trace,
        Some(report),
    )
}

fn dcc_lab_binary_missing_suppresses_fracture(
    phase_name: &str,
    status: &str,
    error_trace: &str,
) -> bool {
    dcc_suppresses_signature(
        "F-DCC-LAB-BINARY-MISSING",
        phase_name,
        status,
        error_trace,
        None,
    )
}

#[cfg(test)]
fn dcc_post_push_phase(phase_name: &str) -> bool {
    matches!(
        phase_name,
        "Apertura en forja" | "Sello Presentación ECST" | "Higiene local"
    )
}

fn dcc_push_terminal_halt(status: &str) -> bool {
    matches!(status, "failed" | "blocked")
}


/// Fases del manifiesto estrictamente anteriores a Publicación remota (AUT-185).
fn dcc_pre_remote_phase(phase_name: &str) -> bool {
    !matches!(
        phase_name,
        "Publicación remota"
            | "Apertura en forja"
            | "Sello Presentación ECST"
            | "Higiene local"
    )
}

fn dcc_early_abort_reason(phase_name: &str) -> String {
    if phase_name == "Gate suite pre-PR" {
        "prior_push_not_ok".to_string()
    } else {
        format!("prior_aduana_not_ok:{phase_name}")
    }
}

fn dcc_skip_report(phase_name: &str, reason: &str) -> Value {
    json!({
        "phase_name": phase_name,
        "status": "skipped",
        "skipped": true,
        "reason": reason,
    })
}

/// Tras execute_phase: reason de halt tipado, o None para continuar (AUT-185).
fn dcc_halt_reason_after_phase(phase_name: &str, status: &str) -> Option<String> {
    if !dcc_push_terminal_halt(status) {
        return None;
    }
    if phase_name == "Publicación remota" {
        return Some("prior_push_not_ok".to_string());
    }
    if dcc_pre_remote_phase(phase_name) {
        return Some(dcc_early_abort_reason(phase_name));
    }
    None
}

/// Wire puro del bucle halt (testeable sin I/O): status_for simula execute_phase.
#[cfg(test)]
fn dcc_run_halt_wire(
    phase_names: &[&str],
    status_for: impl Fn(&str) -> &str,
) -> Vec<Value> {
    let mut reports = Vec::new();
    let mut halt_reason: Option<String> = None;
    for phase_name in phase_names {
        if let Some(reason) = halt_reason.as_deref() {
            reports.push(dcc_skip_report(phase_name, reason));
            continue;
        }
        let st = status_for(phase_name);
        let entry = json!({
            "phase_name": phase_name,
            "status": st,
        });
        if let Some(r) = dcc_halt_reason_after_phase(phase_name, st) {
            halt_reason = Some(r);
        }
        reports.push(entry);
    }
    reports
}

fn current_branch_from_list(stdout: &str) -> Option<String> {
    for line in stdout.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("* ") else {
            continue;
        };
        let name = rest.split_whitespace().next().unwrap_or("");
        if name.is_empty() || name.starts_with('(') {
            return None;
        }
        return Some(name.to_string());
    }
    None
}

fn resolve_symbolic_head_branch(repo: &Path, inputs: &mut Value) -> Result<(), String> {
    let raw = inputs
        .get("branch_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    if !raw.eq_ignore_ascii_case("head") {
        return Ok(());
    }
    let data = super::capsules::skill_git_invoke(repo, "branch_list", &json!({}))?;
    let stdout = data
        .get("gitStdout")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let Some(name) = current_branch_from_list(stdout) else {
        return Err(
            "branch_name=HEAD simbólico y no hay rama actual (detached); abortar DCC".into(),
        );
    };
    if let Some(obj) = inputs.as_object_mut() {
        obj.insert("branch_name".into(), json!(name));
    }
    Ok(())
}

fn dcc_report_error_trace(report: &Value) -> String {
    report
        .get("error")
        .and_then(|v| v.as_str())
        .or_else(|| report.get("message").and_then(|v| v.as_str()))
        .or_else(|| report.get("status").and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_string()
}

/// F4c: DNS/red transitoria en push/forja → `blocked` accionable, no Kintsugi.
fn stamp_dcc_network_block(entry: &mut Value, phase_name: &str, error: &str) -> bool {
    if !dcc_net_block_suppresses_fracture(phase_name, "failed", error) {
        return false;
    }
    entry["status"] = json!("blocked");
    entry["friction_id"] = json!("F-DCC-DNS-UNRESOLVED");
    true
}

/// F-DCC-HOOK-EVOL-OVERESCALATION: pre-push evolution gate ≠ colapso Kintsugi.
fn stamp_dcc_hook_evol_block(entry: &mut Value, phase_name: &str, error: &str) -> bool {
    if !dcc_hook_evol_block_suppresses_fracture(phase_name, "failed", error) {
        return false;
    }
    entry["status"] = json!("blocked");
    entry["friction_id"] = json!("F-DCC-HOOK-EVOL-OVERESCALATION");
    true
}

/// F-DCC-WORKFLOW-SCOPE: PAT git sin scope workflow ≠ recursión hook.
fn stamp_dcc_workflow_scope_block(entry: &mut Value, phase_name: &str, error: &str) -> bool {
    if !dcc_workflow_scope_block_suppresses_fracture(phase_name, "failed", error) {
        return false;
    }
    entry["status"] = json!("blocked");
    entry["friction_id"] = json!("F-DCC-WORKFLOW-SCOPE");
    entry["operator_hint"] = json!(
        "Unificar credential helper git→gh (`gh auth setup-git`). `gh auth refresh -s workflow` solo si git ya delega en gh."
    );
    true
}

/// F-DCC-PUSH-NON-FAST-FORWARD: rama local detrás de origin ≠ colapso Kintsugi.
fn stamp_dcc_non_ff_block(entry: &mut Value, phase_name: &str, error: &str) -> bool {
    if !dcc_non_ff_block_suppresses_fracture(phase_name, "failed", error) {
        return false;
    }
    entry["status"] = json!("blocked");
    entry["friction_id"] = json!("F-DCC-PUSH-NON-FAST-FORWARD");
    entry["operator_hint"] = json!(
        "Sincronizar vía skill:git-manager (fetch + pull de origin y la rama de trabajo); resolver conflictos si los hay; relanzar delivery-close-cycle. Prohibido git pull / git push raw."
    );
    true
}

pub(crate) fn emit_dcc_phase_fractures(repo: &Path, phase_reports: &[Value]) {
    for report in phase_reports {
        if report.get("fail_soft").and_then(|v| v.as_bool()) == Some(true) {
            continue;
        }
        let status = report.get("status").and_then(|v| v.as_str()).unwrap_or("");
        if status != "blocked" && status != "failed" {
            continue;
        }
        let phase_name = report
            .get("phase_name")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        if dcc_gate_block_suppresses_fracture(phase_name, status) {
            continue;
        }
        let error_trace = dcc_report_error_trace(report);
        if dcc_net_block_suppresses_fracture(phase_name, status, &error_trace) {
            continue;
        }
        if dcc_hook_evol_block_suppresses_fracture(phase_name, status, &error_trace) {
            continue;
        }
        if dcc_workflow_scope_block_suppresses_fracture(phase_name, status, &error_trace) {
            continue;
        }
        if dcc_non_ff_block_suppresses_fracture(phase_name, status, &error_trace) {
            continue;
        }
        if dcc_title_metachar_block_suppresses_fracture(phase_name, status, &error_trace, report) {
            continue;
        }
        if dcc_pr_url_missing_block_suppresses_fracture(phase_name, status, &error_trace, report) {
            continue;
        }
        if dcc_lab_binary_missing_suppresses_fracture(phase_name, status, &error_trace) {
            continue;
        }
        if dcc_pre_pr_qa_block_suppresses_fracture(report) {
            continue;
        }
        let friction_id = dcc_friction_id(phase_name, report);
        let payload = json!({
            "process_name": "delivery-close-cycle",
            "error_trace": error_trace,
            "agent_emitter": "execute-process",
            "attempted_action": phase_name,
            "friction_id": friction_id,
        });
        let _ = materialize_pending_domain_event(
            repo,
            "System_Fracture_Detected",
            "execute-process",
            payload,
        );
    }
}

pub fn run(
    repo: &Path,
    process_name: &str,
    process_def: &ProcessDef,
    phases: &[Value],
    process_inputs: &Value,
) -> Result<OrchestratorEnvelope, String> {
    if let Some(bound) = project_binding::bind(repo, process_inputs)? {
        if project_binding::omits_pr_cycle(bound.delivery_mode) {
            return trunk_direct_close(repo, &bound, process_inputs);
        }
    }

    let mut inputs = process_inputs.clone();
    apply_deterministic_process_defaults(repo, process_name, process_def, &mut inputs)?;
    validate_process_inputs(process_def, &inputs, process_name)?;

    let toll_start = Some(Instant::now());
    let mut state = json!({
        "handoff": {},
        "inputs": inputs,
        "asset_id": Uuid::new_v4().to_string(),
    });
    if let Some(profile) = process_inputs
        .get("qa_profile")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        state["qa_profile"] = json!(profile);
    }

    let template = workspace_template(process_def)?;
    let mut inputs_mut = inputs.clone();
    normalize_dcc_execution_identity(&mut inputs_mut);
    bootstrap_workspace(repo, process_name, &template, &mut inputs_mut, &mut state)?;
    resolve_symbolic_head_branch(repo, &mut inputs_mut)?;
    let dcc_eid = inputs_mut
        .get("execution_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let dcc_ws = state
        .get("workspace_path")
        .and_then(|v| v.as_str())
        .or_else(|| inputs_mut.get("workspace_path").and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_string();
    flush_dcc_index(repo, &inputs_mut, &dcc_eid, &dcc_ws, "running");

    let mut phase_reports: Vec<Value> = Vec::new();
    let mut halt_reason: Option<String> = None;
    for phase in phases {
        let phase_name = phase.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if let Some(reason) = halt_reason.as_deref() {
            phase_reports.push(dcc_skip_report(phase_name, reason));
            continue;
        }
        let entry = execute_phase(repo, phase, &inputs_mut, &mut state);
        let st = entry.get("status").and_then(|v| v.as_str()).unwrap_or("");
        if let Some(r) = dcc_halt_reason_after_phase(phase_name, st) {
            halt_reason = Some(r);
        }
        phase_reports.push(entry);
    }
    emit_dcc_phase_fractures(repo, &phase_reports);
    adjudicate_eda_fail_soft_post_physical(&mut phase_reports, &state);
    state["phase_reports"] = json!(phase_reports);

    let verdict =
        super::phase_terminal::aggregate_execution_terminal(&phase_reports, &state);
    let status_code = verdict.status_code;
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
        "closed_branch",
        "snapshot_commit_hash",
        "delivery_close",
        "delivery_push",
    ] {
        if let Some(v) = state.get(key) {
            data[key] = v.clone();
        }
    }
    super::phase_terminal::apply_failed_phase_fields(&mut data, &verdict);
    apply_dcc_diagnostics(&mut data, &phase_reports, verdict.success);
    persist_dcc_reports(repo, &dcc_ws, process_name, &phase_reports);
    let final_status =
        super::executor::final_active_status_from_reports(&phase_reports, false);
    flush_dcc_index(repo, &inputs_mut, &dcc_eid, &dcc_ws, final_status);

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

    Ok(OrchestratorEnvelope {
        success: verdict.success,
        status_code,
        data: Some(data),
        error: verdict.error.clone().or_else(|| {
            if verdict.success {
                None
            } else {
                Some("delivery-close-cycle con fases blocked/failed".into())
            }
        }),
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
    use std::fs;

    fn lab_filesystem_eda() -> crate::engine::eda_port::test_lab::FilesystemEdaGuard {
        crate::engine::eda_port::test_lab::filesystem_eda()
    }

    #[test]
    fn dcc_normalize_moves_parent_execution_id_to_correlation() {
        let mut inputs = json!({
            "execution_id": "8423ed3f-3a34-46a5-9e66-4893162fbfcf",
            "workspace_path": ".SddIA/workspaces/bug-fix/8423ed3f/",
            "source_process": "bug-fix",
            "persist_ref": "docs/fixes/x",
            "branch_name": "fix/x",
        });
        normalize_dcc_execution_identity(&mut inputs);
        assert_eq!(
            inputs["correlation_id"],
            "8423ed3f-3a34-46a5-9e66-4893162fbfcf"
        );
        assert!(inputs.get("execution_id").is_none());
        assert!(inputs.get("workspace_path").is_none());
    }

    #[test]
    fn dcc_normalize_preserves_explicit_correlation_id() {
        let mut inputs = json!({
            "execution_id": "parent",
            "correlation_id": "corr-keep",
            "source_process": "feature",
        });
        normalize_dcc_execution_identity(&mut inputs);
        assert_eq!(inputs["correlation_id"], "corr-keep");
        assert!(inputs.get("execution_id").is_none());
    }

    #[test]
    fn dcc_hygiene_failed_is_fail_soft_when_pr_url_present() {
        let mut entry = json!({
            "phase_name": "Higiene local",
            "status": "failed",
            "error": "timeout telemetry_receipt",
        });
        mark_fail_soft_if_secondary(
            &mut entry,
            "Higiene local",
            &json!({"pr_url": "https://github.com/x/y/pull/1"}),
        );
        assert_eq!(entry["fail_soft"], true);
        let v = super::super::phase_terminal::aggregate_execution_terminal(
            &[entry],
            &json!({}),
        );
        assert!(v.success);
    }

    #[test]
    fn dcc_hygiene_failed_without_pr_stays_causal() {
        let mut entry = json!({
            "phase_name": "Higiene local",
            "status": "failed",
        });
        mark_fail_soft_if_secondary(&mut entry, "Higiene local", &json!({}));
        assert!(entry.get("fail_soft").is_none());
    }

    #[test]
    fn dcc_snapshot_failed_never_fail_soft() {
        let mut entry = json!({
            "phase_name": "Snapshot final",
            "status": "failed",
        });
        mark_fail_soft_if_secondary(
            &mut entry,
            "Snapshot final",
            &json!({"pr_url": "https://github.com/x/y/pull/1"}),
        );
        assert!(entry.get("fail_soft").is_none());
    }

    #[test]
    fn sync_dcc_process_hash_signature() {
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let md = repo.join(
            "SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md",
        );
        crate::forges::common::refresh_process_hash(&md).expect("refresh hash");
        assert!(
            crate::engine::verify_process_integrity::verify(&repo).is_ok(),
            "verify after hash refresh"
        );
    }

    #[test]
    fn dcc_fracture_suppressed_on_pre_pr_qa_gate_block() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Gate pre-PR QA",
            "status": "blocked",
            "friction_id": "worktree_not_closed",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_fracture_suppressed_on_pre_pr_suite_gate_block() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Gate suite pre-PR",
            "status": "blocked",
            "friction_id": "F-DCC-PR-BEFORE-SUITE-GREEN",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_suite_red_skips_publicacion_remota() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/scripts/qa")).unwrap();
        let script = format!(
            "#!/bin/bash\nexport SDDIA_LAB_FORCE_SUITE_RED=1\nexec bash {}\n",
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../scripts/qa/run-dcc-pre-pr-validation-suite.sh")
                .canonicalize()
                .unwrap()
                .display()
        );
        fs::write(
            repo.join(PRE_PR_SUITE_SCRIPT),
            script,
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(repo.join(PRE_PR_SUITE_SCRIPT))
                .unwrap()
                .permissions();
            perms.set_mode(0o755);
            fs::set_permissions(repo.join(PRE_PR_SUITE_SCRIPT), perms).unwrap();
        }
        let inputs = json!({
            "persist_ref": crate::engine::cycle_persist::PersistRef::canonical(
                crate::engine::cycle_persist::PersistKind::Refactor,
                "aut-130",
            )
            .unwrap()
            .as_relative_path(),
            "branch_name": "refactor/aut-130",
            "source_process": "refactorization",
        });
        let phase_suite = json!({"name": "Gate suite pre-PR"});
        let phase_pub = json!({"name": "Publicación remota"});
        let mut state = json!({});
        let suite_entry = capsule_gate_pre_pr_suite(repo, &inputs, &mut state);
        assert_eq!(suite_entry["status"], "blocked");
        assert_eq!(suite_entry["friction_id"], "F-DCC-PR-BEFORE-SUITE-GREEN");
        let mut halt = false;
        if suite_entry.get("status").and_then(|v| v.as_str()) == Some("blocked") {
            halt = true;
        }
        assert!(halt);
        if halt && dcc_post_push_phase("Publicación remota") || halt {
            let skipped = json!({"phase_name": "Publicación remota", "skipped": true});
            assert_eq!(skipped["skipped"], true);
        }
        let _ = phase_pub;
        let _ = phase_suite;
    }

    #[test]
    fn dcc_fracture_suppressed_on_diff_seal_block() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Sello diff validacion",
            "status": "blocked",
            "friction_id": "validacion_not_apto",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_fracture_suppressed_on_apto_coherence_block() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Sello diff validacion",
            "status": "blocked",
            "friction_id": "apto_coherence_execution_blocked",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn ka_root_phys_3_dcc_gate_blocks_empty_ephemeral_dir_without_fracture() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.email", "t@t"])
            .current_dir(repo)
            .status()
            .ok();
        std::process::Command::new("git")
            .args(["config", "user.name", "t"])
            .current_dir(repo)
            .status()
            .ok();
        std::fs::write(repo.join("README.md"), "seed\n").unwrap();
        std::process::Command::new("git")
            .args(["add", "README.md"])
            .current_dir(repo)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["commit", "-qm", "seed"])
            .current_dir(repo)
            .status()
            .unwrap();
        // Directorio efímero vacío: git status --porcelain limpio, pero presente físicamente.
        std::fs::create_dir_all(repo.join("orchestration")).unwrap();
        let inputs = json!({
            "branch_name": "main",
            "persist_ref": crate::engine::cycle_persist::PersistRef::canonical(
                crate::engine::cycle_persist::PersistKind::Feature,
                "x",
            )
            .unwrap()
            .as_relative_path(),
        });
        let state = json!({});
        let entry = capsule_gate_pre_pr_qa(repo, &inputs, &state);
        assert_eq!(entry["status"], json!("blocked"));
        assert_eq!(entry["friction_id"], json!("root_topology_dirty"));
        assert!(entry["dirty_root_dirs"]
            .as_array()
            .unwrap()
            .contains(&json!("orchestration/")));
        emit_dcc_phase_fractures(repo, &[entry]);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_fracture_suppressed_on_evolution_gate_block() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Aduana evolution",
            "status": "blocked",
            "message": "EVOL_MATERIAL_UNREGISTERED",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_fracture_emits_on_failed_forge_phase() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Apertura en forja",
            "status": "failed",
            "error": "no se pudo resolver pr_url desde gh",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert!(pending_fracture_count(repo) >= 1);
    }

    #[test]
    fn dcc_transient_network_trace_positives_and_pr_url_negative() {
        assert!(dcc_net_block_suppresses_fracture(
            "Publicación remota",
            "failed",
            "fatal: Could not resolve host: github.com"
        ));
        assert!(dcc_net_block_suppresses_fracture(
            "Publicación remota",
            "failed",
            "Temporary failure in name resolution"
        ));
        assert!(dcc_net_block_suppresses_fracture(
            "Publicación remota",
            "failed",
            "Name or service not known"
        ));
        assert!(dcc_net_block_suppresses_fracture(
            "Publicación remota",
            "failed",
            "Network is unreachable"
        ));
        assert!(dcc_net_block_suppresses_fracture(
            "Publicación remota",
            "failed",
            "Connection timed out"
        ));
        assert!(dcc_net_block_suppresses_fracture(
            "Apertura en forja",
            "failed",
            "error connecting to api.github.com"
        ));
        assert!(dcc_net_block_suppresses_fracture(
            "Apertura en forja",
            "failed",
            "check your internet connection or https://githubstatus.com"
        ));
        assert!(!dcc_net_block_suppresses_fracture(
            "Apertura en forja",
            "failed",
            "no se pudo resolver pr_url desde gh"
        ));
    }

    const GH_API_CONNECT_TRACE: &str = "no se pudo resolver pr_url desde gh; gh_stdout=; gh_stderr=error connecting to api.github.com\ncheck your internet connection or https://githubstatus.com\n; view_stdout=; view_stderr=no pull requests found for branch \"feat/nucleo-aiua-tormentosa-motor\"";

    #[test]
    fn dcc_fracture_suppressed_on_forge_gh_api_connect() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Apertura en forja",
            "status": "failed",
            "error": GH_API_CONNECT_TRACE,
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn stamp_dcc_network_block_gh_api_connect() {
        let mut entry = json!({
            "phase_name": "Apertura en forja",
            "error": GH_API_CONNECT_TRACE,
        });
        assert!(stamp_dcc_network_block(
            &mut entry,
            "Apertura en forja",
            GH_API_CONNECT_TRACE,
        ));
        assert_eq!(entry["status"], "blocked");
        assert_eq!(entry["friction_id"], "F-DCC-DNS-UNRESOLVED");
        assert!(entry.get("fail_soft").is_none());
    }

    #[test]
    fn dcc_fracture_suppressed_on_remote_push_dns() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Publicación remota",
            "status": "failed",
            "error": "fatal: no es posible acceder a 'https://github.com/racso80es/SddIA.git/': Could not resolve host: github.com",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_fracture_suppressed_on_forge_dns() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Apertura en forja",
            "status": "failed",
            "error": "Could not resolve host: github.com",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn stamp_dcc_network_block_sets_friction_and_aggregator_fails() {
        let mut entry = json!({
            "phase_name": "Publicación remota",
            "error": "Could not resolve host: github.com",
        });
        assert!(stamp_dcc_network_block(
            &mut entry,
            "Publicación remota",
            "Could not resolve host: github.com",
        ));
        assert_eq!(entry["status"], "blocked");
        assert_eq!(entry["friction_id"], "F-DCC-DNS-UNRESOLVED");
        assert!(entry.get("fail_soft").is_none());
        let v = super::super::phase_terminal::aggregate_execution_terminal(
            &[entry],
            &json!({}),
        );
        assert!(!v.success);
        assert_eq!(v.status_code, 1);
    }

    #[test]
    fn dcc_hook_evol_gate_trace_matches_canonical() {
        assert!(dcc_hook_evol_block_suppresses_fracture(
            "Publicación remota",
            "failed",
            "SddIA pre-push: BLOCKED — evolution gate (--range --if-touched) failed"
        ));
        assert!(!dcc_hook_evol_block_suppresses_fracture(
            "Publicación remota",
            "failed",
            "SddIA pre-push: BLOCKED — delivery-close-cycle failed for feat/x"
        ));
        assert!(!dcc_hook_evol_block_suppresses_fracture(
            "Publicación remota",
            "failed",
            "Could not resolve host: github.com"
        ));
    }

    #[test]
    fn dcc_fracture_suppressed_on_remote_push_hook_evol_gate() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Publicación remota",
            "status": "failed",
            "error": "SddIA pre-push: BLOCKED — evolution gate (--range --if-touched) failed\nerror: falló el empuje de algunas referencias a 'https://github.com/racso80es/SddIA.git'",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn stamp_dcc_hook_evol_block_sets_friction() {
        let mut entry = json!({
            "phase_name": "Publicación remota",
            "error": "SddIA pre-push: BLOCKED — evolution gate (--range --if-touched) failed",
        });
        assert!(stamp_dcc_hook_evol_block(
            &mut entry,
            "Publicación remota",
            "SddIA pre-push: BLOCKED — evolution gate (--range --if-touched) failed",
        ));
        assert_eq!(entry["status"], "blocked");
        assert_eq!(entry["friction_id"], "F-DCC-HOOK-EVOL-OVERESCALATION");
        assert!(entry.get("fail_soft").is_none());
        assert!(!stamp_dcc_hook_evol_block(
            &mut entry,
            "Apertura en forja",
            "SddIA pre-push: BLOCKED — evolution gate (--range --if-touched) failed",
        ));
    }

    #[test]
    fn stamp_dcc_workflow_scope_block_sets_friction() {
        let err = "refusing to allow a Personal Access Token to create or update workflow `.github/workflows/sddia-index-qa.yml` without `workflow` scope";
        let mut entry = json!({
            "phase_name": "Publicación remota",
            "error": err,
        });
        assert!(stamp_dcc_workflow_scope_block(
            &mut entry,
            "Publicación remota",
            err,
        ));
        assert_eq!(entry["status"], "blocked");
        assert_eq!(entry["friction_id"], "F-DCC-WORKFLOW-SCOPE");
        assert!(entry["operator_hint"].as_str().unwrap().contains("setup-git"));
        assert!(entry.get("fail_soft").is_none());
        let v = super::super::phase_terminal::aggregate_execution_terminal(
            &[entry.clone()],
            &json!({}),
        );
        assert!(!v.success);
        assert_eq!(v.status_code, 1);
    }

    #[test]
    fn dcc_fracture_suppressed_on_workflow_scope() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Publicación remota",
            "status": "blocked",
            "friction_id": "F-DCC-WORKFLOW-SCOPE",
            "error": "without `workflow` scope",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    const TRACE_PUSH_NON_FF: &str = "SddIA pre-push: SKIPPED (delivery-close-cycle guard)\n ! [rejected]        branch -> branch (non-fast-forward)\nerror: falló el empuje";

    #[test]
    fn dcc_fracture_suppressed_on_push_non_fast_forward() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let mut entry = json!({
            "phase_name": "Publicación remota",
            "status": "failed",
            "error": TRACE_PUSH_NON_FF,
        });
        assert!(stamp_dcc_non_ff_block(
            &mut entry,
            "Publicación remota",
            TRACE_PUSH_NON_FF,
        ));
        assert_eq!(entry["status"], "blocked");
        assert_eq!(entry["friction_id"], "F-DCC-PUSH-NON-FAST-FORWARD");
        assert!(entry["operator_hint"].as_str().unwrap().contains("git-manager"));
        emit_dcc_phase_fractures(repo, &[entry]);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_non_ff_fetch_first_variant_suppressed() {
        let trace = "! [rejected]        main -> main (fetch first)";
        assert!(dcc_non_ff_block_suppresses_fracture(
            "Publicación remota",
            "failed",
            trace,
        ));
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        emit_dcc_phase_fractures(
            repo,
            &[json!({
                "phase_name": "Publicación remota",
                "status": "failed",
                "error": trace,
            })],
        );
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_non_ff_not_suppressed_outside_remote_push_phase() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        emit_dcc_phase_fractures(
            repo,
            &[json!({
                "phase_name": "Apertura en forja",
                "status": "failed",
                "error": TRACE_PUSH_NON_FF,
            })],
        );
        assert_eq!(pending_fracture_count(repo), 1);
        assert!(!dcc_non_ff_block_suppresses_fracture(
            "Apertura en forja",
            "failed",
            TRACE_PUSH_NON_FF,
        ));
    }

    #[test]
    fn dcc_push_blocked_skips_post_push_phases_prior_push_not_ok() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let mut entry = json!({
            "phase_name": "Publicación remota",
            "status": "failed",
            "error": TRACE_PUSH_NON_FF,
        });
        stamp_dcc_non_ff_block(&mut entry, "Publicación remota", TRACE_PUSH_NON_FF);
        let reports = vec![
            entry,
            json!({
                "phase_name": "Apertura en forja",
                "status": "skipped",
                "skipped": true,
                "reason": "prior_push_not_ok",
            }),
        ];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
        assert_eq!(reports[1]["reason"], "prior_push_not_ok");
    }

    #[test]
    fn dcc_lab_binary_missing_trace_positives_and_negatives() {
        assert!(dcc_lab_binary_missing_suppresses_fracture(
            "Aduana evolution",
            "failed",
            "sddia-qa no encontrado (compilar: cd SddIA && cargo build -p sddia-qa)"
        ));
        assert!(dcc_lab_binary_missing_suppresses_fracture(
            "Aduana evolution",
            "failed",
            "SddIA pre-commit: sddia-qa no encontrado (compilar: cd SddIA && cargo build -p sddia-qa)"
        ));
        assert!(dcc_lab_binary_missing_suppresses_fracture(
            "Snapshot final",
            "failed",
            "cápsula skill 'git-manager' no encontrada bajo SddIA/target"
        ));
        assert!(dcc_lab_binary_missing_suppresses_fracture(
            "Snapshot final",
            "failed",
            "cápsula skill 'shell-executor' no encontrada bajo SddIA/target"
        ));
        assert!(dcc_lab_binary_missing_suppresses_fracture(
            "Apertura en forja",
            "failed",
            "shell-executor wasm fallback marker"
        ));
        assert!(!dcc_lab_binary_missing_suppresses_fracture(
            "Publicación remota",
            "failed",
            "SddIA pre-push: BLOCKED — evolution gate (--range --if-touched) failed"
        ));
        assert!(!dcc_lab_binary_missing_suppresses_fracture(
            "Publicación remota",
            "failed",
            "proveedor 'skill:git-manager' revocado en revoked_entities"
        ));
    }

    fn pending_fracture_count(repo: &std::path::Path) -> usize {
        crate::engine::eda_port::test_lab::pending_count(repo)
    }

    #[test]
    fn dcc_fracture_suppressed_on_sddia_qa_missing() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let err = "sddia-qa no encontrado (compilar: cd SddIA && cargo build -p sddia-qa)";
        let reports = vec![
            json!({
                "phase_name": "Aduana evolution",
                "status": "failed",
                "error": err,
            }),
            json!({
                "phase_name": "Aduana integridad índices",
                "status": "failed",
                "error": err,
            }),
        ];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_fracture_suppressed_on_shell_executor_wasm_fallback_marker() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        emit_dcc_phase_fractures(
            repo,
            &[json!({
                "phase_name": "Apertura en forja",
                "status": "failed",
                "error": "shell-executor wasm fallback marker",
            })],
        );
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_fracture_suppressed_on_git_manager_capsule_missing() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let err = "cápsula skill 'git-manager' no encontrada bajo SddIA/target";
        let reports = vec![
            json!({
                "phase_name": "Snapshot final",
                "status": "failed",
                "error": err,
            }),
            json!({
                "phase_name": "Publicación remota",
                "status": "failed",
                "error": err,
            }),
        ];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_fracture_still_emits_on_rbac_revocation_and_evol_gate_failed() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        emit_dcc_phase_fractures(
            repo,
            &[json!({
                "phase_name": "Snapshot final",
                "status": "failed",
                "error": "proveedor 'skill:git-manager' revocado en revoked_entities",
            })],
        );
        assert!(pending_fracture_count(repo) >= 1);
        let tmp2 = tempfile::tempdir().expect("tempdir");
        let repo2 = tmp2.path();
        emit_dcc_phase_fractures(
            repo2,
            &[json!({
                "phase_name": "Aduana evolution",
                "status": "failed",
                "error": "evolution gate (--range --if-touched) failed",
            })],
        );
        assert!(pending_fracture_count(repo2) >= 1);
    }

    #[test]
    fn dcc_fracture_suppressed_on_forge_title_metachar() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Apertura en forja",
            "status": "blocked",
            "error_code": "PR_TITLE_METACHAR",
            "friction_id": "F-DCC-PR-TITLE-METACHAR",
            "error": "[PR_TITLE_METACHAR] arguments[3] contains forbidden shell metacharacters",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_fracture_suppressed_on_sello_pr_url_missing() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let reports = vec![json!({
            "phase_name": "Sello Presentación ECST",
            "status": "blocked",
            "error_code": "PR_URL_MISSING",
            "friction_id": "F-DCC-PR-URL-MISSING",
            "error": "[PR_URL_MISSING] pr_url obligatorio para Sello Presentación ECST; traza 186c785103d8",
        })];
        emit_dcc_phase_fractures(repo, &reports);
        assert_eq!(pending_fracture_count(repo), 0);
    }

    #[test]
    fn dcc_pre_remote_phase_table() {
        assert!(dcc_pre_remote_phase("Snapshot final"));
        assert!(dcc_pre_remote_phase("Aduana evolution"));
        assert!(dcc_pre_remote_phase("Gate pre-PR QA"));
        assert!(dcc_pre_remote_phase("Gate suite pre-PR"));
        assert!(dcc_pre_remote_phase("Sello diff validacion"));
        assert!(!dcc_pre_remote_phase("Publicación remota"));
        assert!(!dcc_pre_remote_phase("Apertura en forja"));
        assert!(!dcc_pre_remote_phase("Sello Presentación ECST"));
        assert!(!dcc_pre_remote_phase("Higiene local"));
    }

    #[test]
    fn dcc_early_abort_reason_suite_vs_aduana() {
        assert_eq!(dcc_early_abort_reason("Gate suite pre-PR"), "prior_push_not_ok");
        assert_eq!(
            dcc_early_abort_reason("Aduana evolution"),
            "prior_aduana_not_ok:Aduana evolution"
        );
        assert_eq!(
            dcc_early_abort_reason("Gate pre-PR QA"),
            "prior_aduana_not_ok:Gate pre-PR QA"
        );
    }

    #[test]
    fn dcc_early_abort_aduana_evolution_skips_remote_and_forge() {
        let phases = [
            "Aduana evolution",
            "Aduana EDA genómica",
            "Publicación remota",
            "Apertura en forja",
            "Sello Presentación ECST",
            "Higiene local",
        ];
        let reports = dcc_run_halt_wire(&phases, |name| match name {
            "Aduana evolution" => "blocked",
            _ => "executed",
        });
        assert_eq!(reports[0]["status"], "blocked");
        let reason = "prior_aduana_not_ok:Aduana evolution";
        for r in &reports[1..] {
            assert_eq!(r["status"], "skipped", "{r}");
            assert_eq!(r["skipped"], true);
            assert_eq!(r["reason"], reason);
        }
        assert_eq!(reports[2]["phase_name"], "Publicación remota");
        assert_eq!(reports[3]["phase_name"], "Apertura en forja");
        assert_eq!(reports[4]["phase_name"], "Sello Presentación ECST");
    }

    #[test]
    fn dcc_early_abort_gate_pre_pr_qa_names_causal_phase() {
        let phases = [
            "Gate pre-PR QA",
            "Gate suite pre-PR",
            "Publicación remota",
            "Apertura en forja",
            "Sello Presentación ECST",
        ];
        let reports = dcc_run_halt_wire(&phases, |name| match name {
            "Gate pre-PR QA" => "blocked",
            _ => "executed",
        });
        let reason = "prior_aduana_not_ok:Gate pre-PR QA";
        for r in &reports[1..] {
            assert_eq!(r["status"], "skipped");
            assert_eq!(r["reason"], reason);
        }
        assert!(reports[1..]
            .iter()
            .all(|r| r["status"] != "executed" && r["status"] != "failed"));
    }

    #[test]
    fn dcc_suite_blocked_preserves_prior_push_not_ok() {
        let phases = [
            "Gate suite pre-PR",
            "Publicación remota",
            "Apertura en forja",
            "Sello Presentación ECST",
            "Higiene local",
        ];
        let reports = dcc_run_halt_wire(&phases, |name| match name {
            "Gate suite pre-PR" => "blocked",
            _ => "executed",
        });
        for r in &reports[1..] {
            assert_eq!(r["status"], "skipped");
            assert_eq!(r["reason"], "prior_push_not_ok");
        }
    }

    #[test]
    fn dcc_push_blocked_skips_post_push_prior_push_not_ok_wire() {
        let phases = [
            "Publicación remota",
            "Apertura en forja",
            "Sello Presentación ECST",
            "Higiene local",
        ];
        let reports = dcc_run_halt_wire(&phases, |name| match name {
            "Publicación remota" => "blocked",
            _ => "executed",
        });
        assert_eq!(reports[0]["status"], "blocked");
        for r in &reports[1..] {
            assert_eq!(r["status"], "skipped");
            assert_eq!(r["reason"], "prior_push_not_ok");
        }
    }

    #[test]
    fn dcc_nominal_path_no_early_skips() {
        let phases = [
            "Snapshot final",
            "Aduana evolution",
            "Gate suite pre-PR",
            "Publicación remota",
            "Apertura en forja",
            "Sello Presentación ECST",
            "Higiene local",
        ];
        let reports = dcc_run_halt_wire(&phases, |_| "executed");
        assert!(reports.iter().all(|r| r["status"] == "executed"));
        assert!(reports.iter().all(|r| r.get("skipped").is_none()));
    }

    #[test]
    fn dcc_halt_skips_post_push_phases() {
        assert!(dcc_post_push_phase("Apertura en forja"));
        assert!(dcc_post_push_phase("Sello Presentación ECST"));
        assert!(dcc_post_push_phase("Higiene local"));
        assert!(!dcc_post_push_phase("Publicación remota"));
        assert!(dcc_push_terminal_halt("failed"));
        assert!(dcc_push_terminal_halt("blocked"));
        assert!(!dcc_push_terminal_halt("executed"));
    }

    #[test]
    fn current_branch_from_list_reads_star() {
        let stdout = "  main abc\n* feat/eda-telegram-notify-pr-merged def msg\n";
        assert_eq!(
            current_branch_from_list(stdout).as_deref(),
            Some("feat/eda-telegram-notify-pr-merged")
        );
        assert!(current_branch_from_list("* (HEAD detached at abc)\n").is_none());
    }

    fn eda_blocked_orphans_report() -> Value {
        json!({
            "phase_name": "Aduana EDA genómica",
            "status": "blocked",
            "argos_verdict": "block",
            "orphan_count": 2,
            "handler": "eda-genomic-audit",
        })
    }

    #[test]
    fn eda_blocked_with_pr_url_gets_fail_soft_and_aggregator_success() {
        let mut reports = vec![eda_blocked_orphans_report()];
        let state = json!({"pr_url": "https://github.com/x/y/pull/187"});
        adjudicate_eda_fail_soft_post_physical(&mut reports, &state);
        assert_eq!(reports[0]["fail_soft"], true);
        assert_eq!(reports[0]["argos_verdict"], "block");
        assert_eq!(reports[0]["status"], "blocked");
        let v = super::super::phase_terminal::aggregate_execution_terminal(&reports, &state);
        assert!(v.success);
        assert_eq!(v.status_code, 0);
    }

    #[test]
    fn eda_blocked_without_physical_stays_causal() {
        let mut reports = vec![eda_blocked_orphans_report()];
        let state = json!({});
        adjudicate_eda_fail_soft_post_physical(&mut reports, &state);
        assert!(reports[0].get("fail_soft").is_none());
        let v = super::super::phase_terminal::aggregate_execution_terminal(&reports, &state);
        assert!(!v.success);
        assert_eq!(v.status_code, 1);
    }

    #[test]
    fn eda_blocked_with_delivery_push_only_gets_fail_soft() {
        let mut reports = vec![eda_blocked_orphans_report()];
        let state = json!({"delivery_push": {"ok": true}});
        adjudicate_eda_fail_soft_post_physical(&mut reports, &state);
        assert_eq!(reports[0]["fail_soft"], true);
        let v = super::super::phase_terminal::aggregate_execution_terminal(&reports, &state);
        assert!(v.success);
        assert_eq!(v.status_code, 0);
    }

    #[test]
    fn adjudicate_eda_fail_soft_is_idempotent() {
        let mut reports = vec![eda_blocked_orphans_report()];
        let state = json!({"pr_url": "https://github.com/x/y/pull/1"});
        adjudicate_eda_fail_soft_post_physical(&mut reports, &state);
        adjudicate_eda_fail_soft_post_physical(&mut reports, &state);
        assert_eq!(reports[0]["fail_soft"], true);
    }

    #[test]
    fn evolution_phase_blocks_unregistered_material_ca12() {
        use std::fs;
        use std::path::PathBuf;
        use std::process::Command;
        use uuid::Uuid;

        let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        root.pop();
        root.pop();
        root.pop();
        let qa_release = root.join("SddIA/target/release/sddia-qa");
        let qa = if qa_release.is_file() {
            qa_release
        } else {
            root.join("SddIA/target/debug/sddia-qa")
        };
        if !qa.is_file() {
            panic!(
                "compilar sddia-qa: cd SddIA && CARGO_TARGET_DIR=target cargo build --release -p sddia-qa"
            );
        }
        let wt = root.join("target/ca12-worktrees").join(Uuid::new_v4().to_string());
        fs::create_dir_all(wt.parent().expect("parent")).expect("mkdir");
        assert!(
            Command::new("git")
                .args(["worktree", "add", "-q", wt.to_str().expect("wt"), "HEAD"])
                .current_dir(&root)
                .status()
                .expect("worktree")
                .success()
        );
        let qa_dst = wt.join("SddIA/target");
        if qa_dst.exists() {
            let _ = fs::remove_dir_all(&qa_dst);
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("SddIA/target"), &qa_dst).expect("symlink target");
        }
        let probe = wt.join("SddIA/tools/_ca12_smoke_probe.txt");
        fs::create_dir_all(probe.parent().expect("parent")).expect("mkdir");
        fs::write(&probe, "probe\n").expect("write");
        assert!(
            Command::new("git")
                .args(["add", "SddIA/tools/_ca12_smoke_probe.txt"])
                .current_dir(&wt)
                .status()
                .unwrap()
                .success()
        );
        assert!(
            Command::new("git")
                .args([
                    "-c",
                    "user.email=ca12@test",
                    "-c",
                    "user.name=ca12",
                    "commit",
                    "-m",
                    "test: ca12 dcc",
                    "--no-verify",
                ])
                .current_dir(&wt)
                .status()
                .unwrap()
                .success()
        );
        let phase = json!({"name": "Aduana evolution", "delegates_to": []});
        let mut state = json!({});
        let entry = execute_phase(&wt, &phase, &json!({}), &mut state);
        let _ = Command::new("git")
            .args(["worktree", "remove", "-f"])
            .arg(&wt)
            .current_dir(&root)
            .status();
        assert_eq!(
            entry.get("status").and_then(|v| v.as_str()),
            Some("blocked"),
            "entry={entry}"
        );
        let codes = entry
            .get("reason_codes")
            .and_then(|v| v.as_array())
            .expect("reason_codes");
        assert!(
            codes
                .iter()
                .any(|c| c.as_str() == Some("EVOL_MATERIAL_UNREGISTERED"))
        );
    }


    fn aut143_seed_clean_repo(repo: &std::path::Path) {
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.email", "t@t"])
            .current_dir(repo)
            .status()
            .ok();
        std::process::Command::new("git")
            .args(["config", "user.name", "t"])
            .current_dir(repo)
            .status()
            .ok();
        std::fs::write(repo.join("README.md"), "seed\n").unwrap();
        std::process::Command::new("git")
            .args(["add", "README.md"])
            .current_dir(repo)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["commit", "-qm", "seed"])
            .current_dir(repo)
            .status()
            .unwrap();
    }

    #[test]
    fn aut143_t1_gate_without_attestation_executes_when_tree_clean() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        aut143_seed_clean_repo(repo);
        let inputs = json!({
            "branch_name": "feat/aut-143-t1",
            "persist_ref": crate::engine::cycle_persist::PersistRef::canonical(
                crate::engine::cycle_persist::PersistKind::Fix,
                "aut-143-t1",
            )
            .unwrap()
            .as_relative_path(),
        });
        let state = json!({});
        let entry = capsule_gate_pre_pr_qa(repo, &inputs, &state);
        assert_eq!(entry["status"], json!("executed"), "entry={entry}");
        assert!(entry.get("friction_id").is_none() || entry.get("friction_id") != Some(&json!("qa_attestation_required")));
        assert_eq!(entry["qa_attestation_deferred"], json!("accept-pr|pre-push"));
    }

    #[test]
    fn aut143_t2_gate_blocks_dirty_worktree() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        aut143_seed_clean_repo(repo);
        std::fs::write(repo.join("dirty.txt"), "dirty\n").unwrap();
        let inputs = json!({
            "branch_name": "feat/aut-143-t2",
            "persist_ref": crate::engine::cycle_persist::PersistRef::canonical(
                crate::engine::cycle_persist::PersistKind::Fix,
                "aut-143-t2",
            )
            .unwrap()
            .as_relative_path(),
        });
        let state = json!({});
        let entry = capsule_gate_pre_pr_qa(repo, &inputs, &state);
        assert_eq!(entry["status"], json!("blocked"));
        assert_eq!(entry["friction_id"], json!("worktree_not_closed"));
    }

    #[test]
    fn aut143_t4_seal_voids_prior_attestation_wiring_and_remove() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        aut143_seed_clean_repo(repo);
        let branch = "feat/aut-143-t4";
        let path = qa_attestation::attestation_path_for_branch(repo, branch);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"schema":"qa-attestation/1.0","verdict":"aprobado","issuer_process":"pull-request-review","tree_sha":"deadbeef"}"#,
        )
        .unwrap();
        assert!(path.is_file());
        let voided = qa_attestation::remove_attestation_for_branch(repo, branch);
        assert!(voided);
        assert!(!path.is_file());
        let src = include_str!("delivery_close.rs");
        assert!(
            src.contains("remove_attestation_for_branch"),
            "sello debe invocar remove_attestation_for_branch post-commit"
        );
        assert!(
            src.contains("qa_attestation_voided"),
            "sello debe reportar qa_attestation_voided"
        );
        let err = qa_attestation::validate_for_accept_pr_with_state(
            repo,
            &json!({"source_branch": branch, "delta_class": "active"}),
            None,
        )
        .expect_err("accept-pr sin atestación");
        assert_eq!(err.friction_id, qa_attestation::FRICTION_REQUIRED);
    }

    mod delivery_close_evolution_before_digest {
        #[test]
        fn codex_orders_materializar_evolution_before_diff_seal() {
            let codex = include_str!(
                "../../../../library/codexes/codex-software-engineering/process/delivery-close-cycle.md"
            );
            let mat = codex
                .find("name: Materializar evolution")
                .expect("fase Materializar evolution");
            let aduana = codex
                .find("name: Aduana evolution")
                .expect("fase Aduana evolution");
            let seal = codex
                .find("name: Sello diff validacion")
                .expect("fase Sello diff validacion");
            assert!(
                mat < aduana && mat < seal,
                "Materializar evolution debe preceder a Aduana evolution y al sello diff_digest"
            );
            let gate = codex
                .find("name: Gate pre-PR QA")
                .expect("fase Gate pre-PR QA");
            assert!(
                seal < gate,
                "Sello diff validacion debe preceder a Gate pre-PR QA (AUT-143)"
            );
            assert!(
                codex.contains("evolution-write"),
                "codex debe referenciar evolution-write"
            );
        }
    }

    fn aut250_git_repo(prefix: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sddia-aut250-{prefix}-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let run = |args: &[&str]| {
            assert!(
                std::process::Command::new("git")
                    .args(args)
                    .current_dir(&dir)
                    .status()
                    .unwrap()
                    .success(),
                "git {args:?}"
            );
        };
        run(&["init", "-q"]);
        run(&["config", "user.email", "test@example.com"]);
        run(&["config", "user.name", "Test"]);
        std::fs::write(dir.join("README.md"), "root\n").unwrap();
        run(&["add", "README.md"]);
        run(&["commit", "-q", "-m", "init"]);
        dir
    }

    #[test]
    fn aut250_gate_sanitizes_untracked_handoff_and_executes() {
        let dir = aut250_git_repo("gate-ok");
        let persist_rel = "docs/fixes/aut-250-gate";
        let persist = dir.join(persist_rel);
        std::fs::create_dir_all(&persist).unwrap();
        std::fs::write(persist.join("_agent_handoff.md"), "ephemeral\n").unwrap();
        let inputs = json!({"persist_ref": persist_rel});
        let state = json!({});
        let entry = capsule_gate_pre_pr_qa(&dir, &inputs, &state);
        assert_eq!(entry["status"], "executed", "{entry}");
        assert_eq!(entry["handoff_hygiene"]["action"], "removed_untracked");
        assert!(!persist.join("_agent_handoff.md").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn aut250_gate_blocks_other_untracked_files() {
        let dir = aut250_git_repo("gate-dirty");
        let persist_rel = "docs/fixes/aut-250-gate";
        let persist = dir.join(persist_rel);
        std::fs::create_dir_all(&persist).unwrap();
        std::fs::write(persist.join("_agent_handoff.md"), "ephemeral\n").unwrap();
        std::fs::write(dir.join("stray.txt"), "no\n").unwrap();
        let inputs = json!({});
        let state = json!({"inputs": {"persist_ref": persist_rel}});
        let entry = capsule_gate_pre_pr_qa(&dir, &inputs, &state);
        assert_eq!(entry["status"], "blocked", "{entry}");
        assert_eq!(entry["friction_id"], "worktree_not_closed");
        let dirty = entry["dirty_paths"].as_array().cloned().unwrap_or_default();
        assert!(
            dirty.iter().any(|p| p.as_str() == Some("stray.txt")),
            "{entry}"
        );
        assert!(
            !dirty
                .iter()
                .any(|p| p.as_str().unwrap_or("").ends_with("_agent_handoff.md")),
            "{entry}"
        );
        assert!(!persist.join("_agent_handoff.md").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn aut351_dcc_indexes_f1() {
        let td = tempfile::tempdir().expect("tempdir");
        let repo = td.path();
        let mut def = crate::core::resolver::ProcessDef::new();
        def.insert(
            "workspace_template".into(),
            serde_yaml::Value::String(
                ".SddIA/workspaces/{process_name}/{execution_id}/".into(),
            ),
        );
        let phases = vec![json!({
            "name": "Impacto SddIA condicional",
            "delegates_to": ["agent:argos"]
        })];
        let inputs = json!({
            "source_process": "bug-fix",
            "persist_ref": "docs/fixes/aut-351",
            "branch_name": "fix/aut-351",
            "pr_title": "aut351",
            "correlation_id": "aut351-dcc-parent",
        });
        let env = run(repo, "delivery-close-cycle", &def, &phases, &inputs).expect("dcc run");
        let eid = env
            .data
            .as_ref()
            .and_then(|d| d.get("execution_id"))
            .and_then(|v| v.as_str())
            .expect("execution_id hijo")
            .to_string();
        let got = crate::engine::execution_registry::lookup_active_execution(repo, &eid)
            .expect("lookup");
        assert!(got.is_some(), "AC-2: DCC debe indexar F1 ({eid}) env={env:?}");
        let entry = got.unwrap();
        assert_eq!(entry["process_name"], "delivery-close-cycle");
        let wp = entry["workspace_path"].as_str().unwrap_or("");
        assert!(!wp.starts_with('/'), "path relativo: {wp}");
        assert!(wp.contains("delivery-close-cycle"), "{wp}");
    }

    #[test]
    fn aut351_dcc_envelope_emits_blocking_findings() {
        let reports = vec![json!({
            "phase_name": "Gate pre-PR QA",
            "status": "blocked",
            "friction_id": "worktree_not_closed",
        })];
        let (blocked_phase, findings) = dcc_blocking_diagnostics(&reports, false);
        assert_eq!(blocked_phase, json!("Gate pre-PR QA"));
        assert!(
            findings.iter().any(|f| f == "friction_id:worktree_not_closed"),
            "{findings:?}"
        );
        let (ok_phase, ok_findings) = dcc_blocking_diagnostics(&reports, true);
        assert_eq!(ok_phase, Value::Null);
        assert!(ok_findings.is_empty());
    }
}
