//! Handlers nativos de `pull-request-review` (G1 Prep git-manager · G2 Triaje técnico formal).

use super::capsules::skill_git_invoke;
use super::cycle_persist::{self, GateEpochSnapshot, PersistKind, PprVerdictV2Status};
use super::invoke_orchestrator;
use super::qa_profile::{is_docs_only_profile, PROFILE_DOCS_ONLY};
use super::verify_process_integrity;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn env_truthy(key: &str) -> bool {
    std::env::var(key)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

/// `pr_branch` (genoma PPR) con fallback `branch_name` (alias runtime Kalma2).
fn resolve_pr_branch(inputs: &Value) -> Option<String> {
    str_field(inputs, "pr_branch").or_else(|| str_field(inputs, "branch_name"))
}

/// AUT-190: fail-closed si `validacion.md` no sella el `HEAD` auditado.
pub fn verify_diff_digest_ppr_from_inputs(repo: &Path, inputs: &Value) -> Result<(), String> {
    let persist = match str_field(inputs, "persist_ref").or_else(|| str_field(inputs, "document_context"))
    {
        Some(p) => p,
        None => return Ok(()),
    };
    let target_branch = str_field(inputs, "target_branch")
        .or_else(|| str_field(inputs, "base_ref"))
        .unwrap_or_else(|| "main".to_string());
    let head = super::diff_seal::resolve_audit_head_sha(
        repo,
        resolve_pr_branch(inputs).as_deref(),
    )?;
    cycle_persist::verify_diff_seal_epoch_aware(repo, &persist, &head, &target_branch)
        .map_err(|e| format!("verify_diff_digest: {e}"))
}

fn truthy_flag(v: &Value, key: &str) -> bool {
    match v.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => matches!(s.to_lowercase().as_str(), "true" | "1" | "yes" | "on"),
        _ => false,
    }
}

pub(crate) fn resolve_lab_skip_remote_pr_ci(inputs: &Value, state: &Value) -> bool {
    if truthy_flag(inputs, "lab_skip_remote_pr_ci_gate")
        || truthy_flag(state, "lab_skip_remote_pr_ci_gate")
    {
        return true;
    }
    env_truthy("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE")
}

/// Cascada al emitir `qa-attestation/1.0` (AUT-267). El sello `PullRequest_Merged`
/// usa `hydrate_merged_event_author` (inputs → atestación → `integration-operator`).
pub(crate) fn resolve_accept_pr_author(inputs: &Value, state: &Value) -> String {
    str_field(inputs, "author")
        .or_else(|| str_field(state, "author"))
        .or_else(|| str_field(inputs, "emitter_agent"))
        .or_else(|| str_field(state, "emitter_agent"))
        .unwrap_or_else(|| "integration-operator".to_string())
}

fn phase_report_name(r: &Value) -> &str {
    r.get("phase_name")
        .or_else(|| r.get("phase_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
}

pub(crate) fn ppr_prior_phases_clear(phase_reports: &[Value]) -> bool {
    for r in phase_reports {
        if phase_report_name(r) == "Veredicto y bloqueo" {
            break;
        }
        let st = r.get("status").and_then(|v| v.as_str()).unwrap_or("");
        let fail_soft = r.get("fail_soft").and_then(|v| v.as_bool()).unwrap_or(false);
        if (st == "failed" || st == "blocked") && !fail_soft {
            return false;
        }
    }
    true
}

fn veredicto_phase_indicates_approval(entry: &Value) -> bool {
    let status = entry.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if status == "blocked" || status == "failed" {
        return false;
    }
    if status != "executed" && status != "simulated" {
        return false;
    }
    if entry.get("argos_verdict").and_then(|v| v.as_str()) == Some("block") {
        return false;
    }
    let msg = entry
        .get("message")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_lowercase();
    !(msg.contains("rechaz")
        || msg.contains("no apto")
        || msg.contains("bloque")
        || msg.contains("fail_"))
}

/// AUT-136: alinear `state.verdict` tras Fase 5 executed y sin bloqueos previos, antes de F7.
pub fn promote_ppr_verdict_after_veredicto(
    repo: &Path,
    state: &mut Value,
    inputs: &Value,
    phase_reports: &[Value],
    veredicto_entry: &Value,
) -> bool {
    if state.get("argos_verdict") == Some(&json!("block")) {
        return false;
    }
    if truthy_flag(state, "documental_triage_blocked") {
        return false;
    }
    let veredicto_status = veredicto_entry
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if veredicto_status == "blocked" || veredicto_status == "failed" {
        return false;
    }
    if !ppr_prior_phases_clear(phase_reports) {
        return false;
    }
    let approved = match super::qa_attestation::ppr_v2_approval(repo, state, inputs) {
        Err(e) => {
            state["ppr_verdict_block_friction"] = json!(e.friction_id("ppr_verdict"));
            return false;
        }
        Ok(Some(ok)) => ok && veredicto_entry["argos_verdict"] != "block",
        Ok(None) if state["verdict"] == "aprobado" => return true,
        Ok(None) => super::qa_attestation::legacy_ppr_approval(repo, state, inputs)
            || veredicto_phase_indicates_approval(veredicto_entry),
    };
    if !approved {
        return false;
    }
    if let Some(obj) = state.as_object_mut() {
        obj.insert("verdict".into(), json!("aprobado"));
        obj.insert("argos_verdict".into(), json!("pass"));
    }
    true
}

/// AC-2 (AUT-134): atestación antes de Fase 7 Handoff materialización.
pub fn maybe_emit_qa_attestation_before_handoff(
    repo: &Path,
    state: &mut Value,
    inputs: &Value,
) -> Option<PathBuf> {
    if state
        .get("qa_attestation_written")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return state
            .get("attestation_path")
            .and_then(|v| v.as_str())
            .map(PathBuf::from);
    }
    match super::qa_attestation::try_write_from_ppr(repo, state, inputs) {
        Ok(path) => {
            if let Some(obj) = state.as_object_mut() {
                obj.insert("qa_attestation_written".into(), json!(true));
                obj.insert(
                    "attestation_path".into(),
                    json!(path.to_string_lossy().to_string()),
                );
            }
            Some(path)
        }
        Err(_) => None,
    }
}


fn veredicto_phase_report<'a>(phase_reports: &'a [Value]) -> Option<&'a Value> {
    phase_reports
        .iter()
        .find(|r| phase_report_name(r) == "Veredicto y bloqueo")
}

/// AUT-383 AC-1: promote + `try_write_from_ppr` fail-closed inmediatamente antes de Handoff.
pub fn ensure_ppr_attestation_before_handoff(
    repo: &Path,
    state: &mut Value,
    inputs: &Value,
    phase_reports: &[Value],
) -> Result<(), String> {
    let veredicto_entry = match veredicto_phase_report(phase_reports) {
        Some(e) => e,
        None => return Ok(()),
    };
    state["phase_reports"] = json!(phase_reports);
    let veredicto_status = veredicto_entry
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if veredicto_status != "blocked" && veredicto_status != "failed" {
        if let Some(persist) = super::qa_attestation::resolve_persist_ref(inputs, state) {
            restore_persist_ref_worktree(repo, &persist)?;
        }
    }
    let promoted = promote_ppr_verdict_after_veredicto(
        repo,
        state,
        inputs,
        phase_reports,
        veredicto_entry,
    );
    if !promoted {
        return Ok(());
    }
    if state
        .get("qa_attestation_written")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        if let Some(path) = state
            .get("attestation_path")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
        {
            if Path::new(path).is_file() {
                return Ok(());
            }
        }
    }
    let path = super::qa_attestation::try_write_from_ppr(repo, state, inputs)?;
    if let Some(obj) = state.as_object_mut() {
        obj.insert("qa_attestation_written".into(), json!(true));
        obj.insert(
            "attestation_path".into(),
            json!(path.to_string_lossy().to_string()),
        );
    }
    Ok(())
}

/// AUT-215 AC-2: sanea **solo** `<persist_ref>/_agent_handoff.md`.
/// Tracked dirty → `git restore --source=HEAD --worktree`; untracked/`!!` → `remove_file`.
/// No toca el resto de `persist_ref` (p. ej. `validacion.md`).
pub fn sanitize_persist_handoff(repo: &Path, persist_ref: &str) -> Result<Value, String> {
    let rel = persist_ref
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/');
    if rel.is_empty() {
        return Ok(json!({"skipped": true, "reason": "persist_ref_empty"}));
    }
    let handoff_rel = format!("{rel}/_agent_handoff.md");
    let handoff = repo.join(&handoff_rel);
    if !handoff.exists() {
        return Ok(json!({
            "status": "executed",
            "handler": "sanitize-persist-handoff",
            "persist_ref": rel,
            "action": "absent",
        }));
    }
    let porcelain = Command::new("git")
        .args(["status", "--porcelain", "--", &handoff_rel])
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git status handoff: {e}"))?;
    let line = String::from_utf8_lossy(&porcelain.stdout);
    let trimmed = line.trim_start();
    if trimmed.is_empty() {
        return Ok(json!({
            "status": "executed",
            "handler": "sanitize-persist-handoff",
            "persist_ref": rel,
            "action": "clean",
        }));
    }
    if trimmed.starts_with("??") || trimmed.starts_with("!!") {
        std::fs::remove_file(&handoff).map_err(|e| format!("remove handoff: {e}"))?;
        return Ok(json!({
            "status": "executed",
            "handler": "sanitize-persist-handoff",
            "persist_ref": rel,
            "action": "removed_untracked",
        }));
    }
    let restore = Command::new("git")
        .args([
            "restore",
            "--source=HEAD",
            "--worktree",
            "--",
            &handoff_rel,
        ])
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git restore handoff: {e}"))?;
    if !restore.status.success() {
        let stderr = String::from_utf8_lossy(&restore.stderr);
        return Err(format!("git restore handoff falló: {stderr}"));
    }
    Ok(json!({
        "status": "executed",
        "handler": "sanitize-persist-handoff",
        "persist_ref": rel,
        "action": "restored_tracked",
    }))
}

/// AC-3 (AUT-134): PPR es auditoría de solo lectura sobre PR sellado — revertir mutaciones locales.
pub fn restore_persist_ref_worktree(repo: &Path, persist_ref: &str) -> Result<Value, String> {
    let rel = persist_ref
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/');
    if rel.is_empty() {
        return Ok(json!({"skipped": true, "reason": "persist_ref_empty"}));
    }
    let restore = Command::new("git")
        .args([
            "restore",
            "--source=HEAD",
            "--worktree",
            "--",
            rel,
        ])
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git restore persist_ref: {e}"))?;
    if !restore.status.success() {
        let stderr = String::from_utf8_lossy(&restore.stderr);
        return Err(format!("git restore persist_ref falló: {stderr}"));
    }
    let handoff_hygiene = sanitize_persist_handoff(repo, rel)?;
    let removed_handoff = handoff_hygiene.get("action").and_then(|v| v.as_str())
        == Some("removed_untracked");
    Ok(json!({
        "status": "executed",
        "handler": "ppr-restore-persist-worktree",
        "persist_ref": rel,
        "removed_untracked_handoff": removed_handoff,
        "handoff_hygiene": handoff_hygiene,
    }))
}

/// AUT-141 AC-3 / AUT-188: allowlist de restore desde HEAD post-PPR.
/// Vacía: `dlq-kaizen-alerts.json` es estado de instancia (gitignore + untrack); no restaurar.
pub const PPR_EPHEMERAL_STATE_PATHS: &[&str] = &[];

pub fn restore_ppr_ephemeral_state(repo: &Path) -> Result<Value, String> {
    let mut restored = Vec::new();
    let mut skipped = Vec::new();
    for rel in PPR_EPHEMERAL_STATE_PATHS {
        let path = repo.join(rel);
        if !path.exists() {
            skipped.push(json!({"path": rel, "reason": "absent"}));
            continue;
        }
        // Only restore if tracked in HEAD
        let ls = Command::new("git")
            .args(["ls-files", "--", rel])
            .current_dir(repo)
            .output()
            .map_err(|e| format!("git ls-files ephemeral: {e}"))?;
        if !ls.status.success() || String::from_utf8_lossy(&ls.stdout).trim().is_empty() {
            skipped.push(json!({"path": rel, "reason": "untracked"}));
            continue;
        }
        let restore = Command::new("git")
            .args(["restore", "--source=HEAD", "--worktree", "--", rel])
            .current_dir(repo)
            .output()
            .map_err(|e| format!("git restore ephemeral: {e}"))?;
        if !restore.status.success() {
            let stderr = String::from_utf8_lossy(&restore.stderr);
            return Err(format!("git restore ephemeral {rel} falló: {stderr}"));
        }
        restored.push(rel.to_string());
    }
    Ok(json!({
        "status": "executed",
        "handler": "ppr-restore-ephemeral-state",
        "restored": restored,
        "skipped": skipped,
    }))
}

/// Fricción no causal de sub-fase PPR (API externa, timeout, bridge git soft).
///
/// AUT-203: deny-first ante drift causal de `runtime_binary_parity`; el token
/// genérico `bridge` queda sustituido por patrones acotados de fricción transitoria.
pub(crate) fn is_ppr_fail_soft_friction(err: &str) -> bool {
    let e = err.to_lowercase();
    // L1 — Nunca fail-soft ante parity causal (incluye kalma2-bridge:*_drift).
    if e.contains("runtime_binary_parity")
        || e.contains("source_drift")
        || e.contains("elf_drift")
        || e.contains("live_drift")
    {
        return false;
    }
    e.contains("timeout")
        || e.contains("timed out")
        || e.contains("rate limit")
        || e.contains("api")
        || e.contains("soft")
        || e.contains("lectura")
        || e.contains("evidence")
        || e.contains("network")
        || e.contains("temporarily")
        // L2 — Bridge solo con anclas de fricción transitoria (prohibido contains("bridge")).
        || e.contains("soft bridge")
        || e.contains("bridge evidence")
        || e.contains("bridge timeout")
        || e.contains("bridge timed out")
        || e.contains("bridge network")
}

/// Ejecuta fase nativa de PPR. `None` = fase no cubierta (seguir residual).
pub fn execute_pull_request_review_phase(
    repo: &Path,
    phase_name: &str,
    inputs: &Value,
    state: &mut Value,
) -> Option<Result<Value, String>> {
    if truthy_flag(inputs, "merge_already_done") || truthy_flag(state, "merge_already_done") {
        return Some(Ok(json!({
            "status": "skipped",
            "handler": "ppr-merge-already-done-noop",
            "phase": phase_name,
            "note": "merge_already_done: no-op sin mutar worktree",
        })));
    }
    match phase_name {
        "Preparación de rama" => Some(prep_branch(repo, inputs, state)),
        "Triaje documental" if is_docs_only_profile(inputs) => {
            Some(documental_triage_deterministic(repo, inputs, state))
        }
        "Triaje técnico" => Some(tech_triage(repo, inputs, state)),
        "Handoff materialización" => Some(handoff_accept_pr(repo, inputs, state)),
        _ => None,
    }
}

fn documental_triage_deterministic(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    let persist = str_field(inputs, "persist_ref")
        .or_else(|| str_field(inputs, "document_context"))
        .unwrap_or_else(|| PersistKind::Feature.canonical_root().into());
    let base = if Path::new(&persist).is_absolute() {
        Path::new(&persist).to_path_buf()
    } else {
        repo.join(&persist)
    };
    let check_v2 = || -> Result<bool, (String, String)> {
        let integrity = |e: cycle_persist::V2SlotError| (e.friction_id("ppr_triage"), e.to_string());
        let epoch = cycle_persist::inspect_repo_epoch(repo, &persist).map_err(integrity)?;
        let GateEpochSnapshot::V2Strict(snap) = epoch else {
            return Ok(false);
        };
        let verdict = cycle_persist::evaluate_ppr_verdict_v2(&snap).map_err(integrity)?;
        if snap.plan.is_none() || !base.join("spec.md").is_file() || !base.join("implementation.md").is_file() {
            return Err(("ppr_triage_v2_not_found".into(), "faltan plan, spec o implementation".into()));
        }
        if verdict != PprVerdictV2Status::Approved || state["argos_verdict"] == "block" {
            return Err(("ppr_triage_v2_not_apto".into(), format!("veredicto: {verdict:?}")));
        }
        verify_diff_digest_ppr_from_inputs(repo, inputs).map_err(|e| {
            let code = e.trim_start_matches("verify_diff_digest: ").split(':').next()
                .filter(|code| code.starts_with("diff_seal_v2_")).unwrap_or("diff_seal_v2_git_error");
            (code.to_owned(), e)
        })?;
        Ok(true)
    };
    let v2 = check_v2().map_err(|(code, reason)| {
        state["qa_profile"] = json!(PROFILE_DOCS_ONLY);
        state["documental_triage_blocked"] = json!(true);
        state["friction_id"] = json!(code);
        format!("{code}: Triaje documental docs-only: {reason}")
    })?;
    let required = ["objectives.md", "spec.md", "plan.md", "implementation.md"];
    let missing: Vec<_> = required.into_iter().filter(|name| !v2 && !base.join(name).is_file()).collect();
    let ok = missing.is_empty();
    if let Some(obj) = state.as_object_mut() {
        obj.insert("qa_profile".into(), json!(PROFILE_DOCS_ONLY));
        if ok {
            obj.insert("verdict".into(), json!("aprobado"));
            obj.insert("argos_verdict".into(), json!("pass"));
        }
    }
    if !ok {
        return Err(format!(
            "Triaje documental docs-only: faltan artefactos en {}: {}",
            base.display(),
            missing.join(", ")
        ));
    }
    if !v2 {
        verify_diff_digest_ppr_from_inputs(repo, inputs)
            .map_err(|e| format!("Triaje documental docs-only: {e}"))?;
    }
    Ok(json!({
        "status": "executed",
        "handler": "ppr-documental-deterministic",
        "qa_profile": PROFILE_DOCS_ONLY,
        "note": "deterministic-doc-triage",
        "persist_ref": persist,
    }))
}

fn prep_branch(repo: &Path, inputs: &Value, state: &mut Value) -> Result<Value, String> {
    if truthy_flag(inputs, "merge_already_done") || truthy_flag(state, "merge_already_done") {
        return Ok(json!({
            "status": "skipped",
            "handler": "ppr-prep-branch",
            "note": "merge_already_done: skip fetch/checkout",
        }));
    }
    let branch = resolve_pr_branch(inputs)
        .ok_or_else(|| "pr_branch (o branch_name) obligatorio para Preparación de rama".to_string())?;

    let mut steps = Vec::new();

    let fetch = skill_git_invoke(repo, "fetch", &json!({"remote": "origin", "prune": false}))?;
    steps.push(json!({"op": "fetch", "result": fetch}));

    let checkout = skill_git_invoke(
        repo,
        "checkout",
        &json!({"branch_name": branch, "create_if_not_exists": false}),
    )?;
    steps.push(json!({"op": "checkout", "branch": branch, "result": checkout}));

    // L-FAILSOFT-OLA1: lectura puntual post-checkout no colapsa la fase lineal.
    let (status, status_fail_soft) = match skill_git_invoke(repo, "status", &json!({})) {
        Ok(s) => (s, false),
        Err(e) => (
            json!({
                "ok": false,
                "error": e,
                "note": "git status soft; checkout OK",
            }),
            true,
        ),
    };
    steps.push(json!({"op": "status", "result": status.clone(), "fail_soft": status_fail_soft}));

    if let Some(obj) = state.as_object_mut() {
        obj.insert("pr_branch".into(), json!(branch));
        obj.insert("branch_name".into(), json!(branch));
        obj.insert("git_manager_invoked".into(), json!(true));
        obj.insert("git_prep_status".into(), status.clone());
    }

    let mut out = json!({
        "status": if status_fail_soft { "failed" } else { "executed" },
        "handler": "ppr-prep-branch",
        "git_manager_invoked": true,
        "pr_branch": branch,
        "branch_name": branch,
        "git_steps": steps,
        "git_status": status,
    });
    if status_fail_soft {
        out["fail_soft"] = json!(true);
        out["error"] = json!("git status soft friction post-checkout (ola1)");
    }
    Ok(out)
}

fn tech_triage(repo: &Path, inputs: &Value, state: &mut Value) -> Result<Value, String> {
    // Formal F3: verify-process-integrity in-process (paridad sddia-qa; sin proxy documental).
    let integrity = verify_process_integrity::verify(repo);
    let (integrity_ok, integrity_detail) = match &integrity {
        Ok(()) => (true, json!({"ok": true})),
        Err(errs) => (false, json!({"ok": false, "errors": errs})),
    };

    let base_ref = str_field(inputs, "base_ref")
        .unwrap_or_else(|| super::entity_no_anemia::default_base_ref(repo));
    let (anemia_ok, anemia_detail) = anemia_triage(repo, &base_ref);

    let mut checks = json!({
        "TECH_FORMAL_EXECUTE_PROCESS": if integrity_ok { "APTO" } else { "NO_APTO" },
        "verify_process_integrity": if integrity_ok { "APTO" } else { "NO_APTO" },
        "gate_entity_no_anemia": if anemia_ok { "APTO" } else { "NO_APTO" },
    });

    // Sensor DIA: script Python podado → SKIPPED_ABSENT (no bloquea peaje).
    let dia_script = repo.join("SddIA/scripts/qa/audit-doc-parity.py");
    if dia_script.is_file() {
        checks["DIA_SENSOR"] = json!("PRESENT_UNWIRED");
    } else {
        checks["DIA_SENSOR"] = json!("SKIPPED_ABSENT");
    }

    if let Some(obj) = state.as_object_mut() {
        obj.insert("tech_triage_formal".into(), json!(true));
        obj.insert("tech_checks".into(), checks.clone());
    }

    if !integrity_ok {
        return Err(format!(
            "Triaje técnico formal: verify-process-integrity falló: {integrity_detail}"
        ));
    }
    if !anemia_ok {
        return Err(format!(
            "Triaje técnico formal: gate-entity-no-anemia falló: {anemia_detail}"
        ));
    }

    if let Some(persist) = str_field(inputs, "persist_ref") {
        if super::validacion_runtime_parity::persist_requires_runtime_parity_smoke(repo, &persist) {
            match super::validacion_runtime_parity::check_runtime_binary_parity_gate(repo) {
                Ok(parity) if parity.get("ok").and_then(|v| v.as_bool()) == Some(true) => {
                    checks["runtime_binary_parity"] = json!("APTO");
                    if let Some(obj) = state.as_object_mut() {
                        obj.insert("runtime_binary_parity".into(), parity);
                    }
                }
                Ok(parity) => {
                    checks["runtime_binary_parity"] = json!("NO_APTO");
                    if let Some(obj) = state.as_object_mut() {
                        obj.insert("tech_checks".into(), checks.clone());
                        obj.insert("runtime_binary_parity".into(), parity.clone());
                    }
                    return Err(format!(
                        "Triaje técnico: runtime_binary_parity no ok: {}",
                        parity.get("stale").cloned().unwrap_or(json!([]))
                    ));
                }
                Err(e) => {
                    checks["runtime_binary_parity"] = json!("NO_APTO");
                    if let Some(obj) = state.as_object_mut() {
                        obj.insert("tech_checks".into(), checks.clone());
                    }
                    return Err(format!("Triaje técnico: runtime_binary_parity: {e}"));
                }
            }
        } else {
            checks["runtime_binary_parity"] = json!("SKIPPED");
        }
    }

    if str_field(inputs, "persist_ref").is_some() {
        match verify_diff_digest_ppr_from_inputs(repo, inputs) {
            Ok(()) => {
                checks["verify_diff_digest"] = json!("APTO");
            }
            Err(e) => {
                checks["verify_diff_digest"] = json!("NO_APTO");
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("tech_checks".into(), checks.clone());
                }
                return Err(format!("Triaje técnico: {e}"));
            }
        }
    } else {
        checks["verify_diff_digest"] = json!("SKIPPED");
    }
    if let Some(obj) = state.as_object_mut() {
        obj.insert("tech_checks".into(), checks.clone());
    }

    Ok(json!({
        "status": "executed",
        "handler": "ppr-tech-triage",
        "formal_execute_process": true,
        "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
        "checks": checks,
        "verify_process_integrity": integrity_detail,
        "gate_entity_no_anemia": anemia_detail,
        "persist_ref": str_field(inputs, "persist_ref"),
    }))
}

/// Peaje anti-anemia sobre las entidades de genoma tocadas en `base_ref...HEAD`.
fn anemia_triage(repo: &Path, base_ref: &str) -> (bool, Value) {
    match super::entity_no_anemia::scan_changed(repo, base_ref) {
        Ok(rep) if rep.ok => (true, json!({"ok": true, "base_ref": base_ref, "scanned": rep.scanned})),
        Ok(rep) => (
            false,
            json!({
                "ok": false,
                "base_ref": base_ref,
                "scanned": rep.scanned,
                "violation_count": rep.violation_count,
                "violations": rep.violations.iter().take(20).collect::<Vec<_>>(),
            }),
        ),
        Err(e) => (false, json!({"ok": false, "base_ref": base_ref, "error": e})),
    }
}

/// True si el error de invoke accept-pr es bloqueo Cerbero/revoked/forbidden (L-HANDOFF-RUNTIME).
pub(crate) fn is_accept_pr_block_err(err: &str) -> bool {
    let e = err.to_lowercase();
    e.contains("revoked")
        || e.contains("forbidden")
        || e.contains("cerbero")
        || e.contains("permanently revoked")
        || e.contains("entity revoked")
}

fn handoff_accept_pr(repo: &Path, inputs: &Value, state: &mut Value) -> Result<Value, String> {
    if is_docs_only_profile(inputs) {
        if let Some(obj) = state.as_object_mut() {
            obj.insert("accept_pr_handoff".into(), json!(false));
            obj.insert("accept_pr_handoff_status".into(), json!("skipped"));
        }
        return Ok(json!({
            "status": "executed",
            "handler": "ppr-handoff-accept-pr",
            "skipped": true,
            "reason": "qa_profile_docs_only",
            "note": "skipped-by-profile",
            "qa_profile": PROFILE_DOCS_ONLY,
            "accept_pr_handoff": false,
            "accept_pr_handoff_status": "skipped",
        }));
    }
    if env_truthy("SDDIA_LAB_SKIP_ACCEPT_PR_HANDOFF") {
        if let Some(obj) = state.as_object_mut() {
            obj.insert("accept_pr_handoff".into(), json!(false));
            obj.insert("accept_pr_handoff_status".into(), json!("skipped"));
        }
        return Ok(json!({
            "status": "executed",
            "handler": "ppr-handoff-accept-pr",
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_ACCEPT_PR_HANDOFF",
            "accept_pr_handoff": false,
            "accept_pr_handoff_status": "skipped",
        }));
    }

    if let Some(persist) = super::qa_attestation::resolve_persist_ref(inputs, state) {
        let gate = super::apto_coherence::validate_apto_coherence(repo, &persist).and_then(|()| {
            let (friction_id, message) = match super::qa_attestation::ppr_v2_approval(repo, state, inputs) {
                Ok(Some(false)) => ("ppr_handoff_v2_not_apto".into(), "sin aprobación v2".into()),
                Err(e) => (e.friction_id("ppr_handoff"), e.to_string()),
                _ => return Ok(()),
            };
            Err(super::apto_coherence::CoherenceFault { friction_id, message, reasons: vec![] })
        });
        if let Err(fault) = gate {
            if let Some(obj) = state.as_object_mut() {
                obj.insert("friction_id".into(), json!(fault.friction_id));
                obj.insert("verdict".into(), json!("rechazado"));
                obj.insert("accept_pr_handoff".into(), json!(false));
                obj.insert("accept_pr_handoff_status".into(), json!("blocked"));
                obj.insert("accept_pr_block_reason".into(), json!(fault.to_error_string()));
            }
            return Ok(json!({
                "status": "executed",
                "handler": "ppr-handoff-accept-pr",
                "accept_pr_handoff": false,
                "accept_pr_handoff_status": "blocked",
                "friction_id": fault.friction_id,
                "block_reason": fault.to_error_string(),
            }));
        }
    }

    let verdict_ok = state
        .get("verdict")
        .and_then(|v| v.as_str())
        .map(|s| s == "aprobado")
        .unwrap_or(false)
        || truthy_flag(state, "accept_pr_handoff")
        || truthy_flag(inputs, "accept_pr_handoff");

    if !verdict_ok {
        if let Some(obj) = state.as_object_mut() {
            obj.insert("accept_pr_handoff".into(), json!(false));
            obj.insert("accept_pr_handoff_status".into(), json!("skipped"));
        }
        let lifecycle_ci = super::lifecycle_phase_action::apply_review_ci_fail_soft(
            repo,
            inputs,
            false,
            "pull-request-review",
        );
        return Ok(json!({
            "status": "executed",
            "handler": "ppr-handoff-accept-pr",
            "skipped": true,
            "reason": "verdict_not_aprobado",
            "accept_pr_handoff": false,
            "accept_pr_handoff_status": "skipped",
            "lifecycle_review_ci": lifecycle_ci,
        }));
    }

    let branch = resolve_pr_branch(inputs)
        .or_else(|| {
            state
                .get("pr_branch")
                .or_else(|| state.get("branch_name"))
                .and_then(|v| v.as_str())
                .map(str::to_string)
        })
        .ok_or_else(|| "pr_branch obligatorio para Handoff materialización".to_string())?;

    let mut child = json!({
        "source_branch": branch,
        "correlation_id": inputs.get("correlation_id").cloned().unwrap_or(json!("")),
        "author": resolve_accept_pr_author(inputs, state),
    });
    if let Some(url) = str_field(inputs, "pr_url") {
        child["pr_url"] = json!(url);
    }
    let resolved_persist = str_field(inputs, "persist_ref")
        .or_else(|| str_field(state, "persist_ref"))
        .or_else(|| super::eda_bus_topology::infer_persist_ref_from_branch(repo, &branch));
    let Some(persist) = resolved_persist else {
        if let Some(obj) = state.as_object_mut() {
            obj.insert("accept_pr_handoff".into(), json!(false));
            obj.insert("accept_pr_handoff_status".into(), json!("blocked"));
            obj.insert("friction_id".into(), json!("persist_ref_unresolved"));
        }
        return Ok(json!({
            "status": "blocked",
            "handler": "ppr-handoff-accept-pr",
            "friction_id": "persist_ref_unresolved",
            "accept_pr_handoff": false,
            "accept_pr_handoff_status": "blocked",
            "message": "persist_ref no resoluble desde inputs, state ni infer_persist_ref_from_branch; diff_seal no barre el árbol",
        }));
    };
    child["persist_ref"] = json!(persist.clone());
    if truthy_flag(inputs, "merge_already_done") || truthy_flag(state, "merge_already_done") {
        child["merge_already_done"] = json!(true);
    }
    if let Some(url) = str_field(inputs, "pr_url").or_else(|| str_field(state, "pr_url")) {
        child["pr_url"] = json!(url);
    }
    let skip_lab = resolve_lab_skip_remote_pr_ci(&child, state);
    match super::accept_pr_remote_ci::assess_for_accept_merge(
        repo,
        &child,
        state,
        &branch,
        skip_lab,
    ) {
        Ok(assessment) if assessment.blocked => {
            if let Some(obj) = state.as_object_mut() {
                obj.insert("accept_pr_handoff".into(), json!(false));
                obj.insert("accept_pr_handoff_status".into(), json!("blocked"));
                if let Some(fid) = assessment.friction_id.clone() {
                    obj.insert("friction_id".into(), json!(fid));
                }
            }
            return Ok(json!({
                "status": "executed",
                "handler": "ppr-handoff-accept-pr",
                "accept_pr_handoff": false,
                "accept_pr_handoff_status": "blocked",
                "friction_id": assessment.friction_id,
                "remote_ci_checks": assessment.checks,
                "remote_pr_url": assessment.pr_url,
                "persist_ref": persist,
            }));
        }
        Ok(assessment) => {
            if let Some(obj) = state.as_object_mut() {
                obj.insert("remote_ci_green".into(), json!(assessment.ci_green));
            }
        }
        Err(e) => {
            if let Some(obj) = state.as_object_mut() {
                obj.insert("accept_pr_handoff".into(), json!(false));
                obj.insert("accept_pr_handoff_status".into(), json!("blocked"));
                obj.insert("accept_pr_block_reason".into(), json!(e.clone()));
            }
            return Ok(json!({
                "status": "executed",
                "handler": "ppr-handoff-accept-pr",
                "accept_pr_handoff": false,
                "accept_pr_handoff_status": "blocked",
                "block_reason": e,
                "persist_ref": persist,
            }));
        }
    }

    // AC-3 (AUT-134) + AUT-147: limpiar mutaciones locales del persist_ref resuelto
    // antes de invocar accept-pr. El sobre de Fase 7 siempre lleva el restore.
    let pre_handoff_restore = {
        let rep = restore_persist_ref_worktree(repo, &persist)?;
        if let Some(obj) = state.as_object_mut() {
            obj.insert("pre_handoff_worktree_restore".into(), rep.clone());
        }
        rep
    };

    match invoke_orchestrator::invoke_process(repo, "accept-pr", &child) {
        Ok(data) => {
            // L-HANDOFF-STATUS: true solo si status == consumed.
            if let Some(obj) = state.as_object_mut() {
                obj.insert("accept_pr_handoff".into(), json!(true));
                obj.insert("accept_pr_handoff_status".into(), json!("consumed"));
                obj.insert("accept_pr".into(), data.clone());
            }
            Ok(json!({
                "status": "executed",
                "handler": "ppr-handoff-accept-pr",
                "accept_pr_handoff": true,
                "accept_pr_handoff_status": "consumed",
                "accept_pr": data,
                "persist_ref": persist,
                "pre_handoff_worktree_restore": pre_handoff_restore,
            }))
        }
        Err(e) if is_accept_pr_block_err(&e) => {
            if let Some(obj) = state.as_object_mut() {
                obj.insert("accept_pr_handoff".into(), json!(false));
                obj.insert("accept_pr_handoff_status".into(), json!("blocked"));
                obj.insert("accept_pr_block_reason".into(), json!(e.clone()));
            }
            Ok(json!({
                "status": "executed",
                "handler": "ppr-handoff-accept-pr",
                "accept_pr_handoff": false,
                "accept_pr_handoff_status": "blocked",
                "block_reason": e,
                "persist_ref": persist,
                "pre_handoff_worktree_restore": pre_handoff_restore,
            }))
        }
        Err(e) => {
            // Otros Err: señal blocked explícita sin inventar merge (L-HANDOFF-RUNTIME c).
            if let Some(obj) = state.as_object_mut() {
                obj.insert("accept_pr_handoff".into(), json!(false));
                obj.insert("accept_pr_handoff_status".into(), json!("blocked"));
                obj.insert("accept_pr_block_reason".into(), json!(e.clone()));
            }
            Ok(json!({
                "status": "executed",
                "handler": "ppr-handoff-accept-pr",
                "accept_pr_handoff": false,
                "accept_pr_handoff_status": "blocked",
                "block_reason": e,
                "persist_ref": persist,
                "pre_handoff_worktree_restore": pre_handoff_restore,
            }))
        }
    }
}


fn ppr_resolve_precheck_branch(inputs: &Value, state: &Value) -> String {
    resolve_pr_branch(inputs)
        .or_else(|| str_field(state, "pr_branch"))
        .or_else(|| str_field(state, "branch_name"))
        .unwrap_or_default()
}

/// Aplica el resultado del assessment al estado PPR y construye el report del peaje.
pub(crate) fn ppr_apply_precheck_assessment(
    state: &mut Value,
    result: Result<super::accept_pr_remote_ci::RemoteCiAssessment, String>,
) -> Value {
    match result {
        Ok(assessment) if assessment.blocked => {
            if let Some(obj) = state.as_object_mut() {
                obj.insert("ppr_remote_ci_precheck_blocked".into(), json!(true));
                if let Some(fid) = assessment.friction_id.clone() {
                    obj.insert("friction_id".into(), json!(fid));
                }
                obj.insert("remote_ci_checks".into(), json!(assessment.checks.clone()));
                if let Some(url) = assessment.pr_url.clone() {
                    obj.insert("remote_pr_url".into(), json!(url));
                }
                obj.insert("accept_pr_handoff".into(), json!(false));
                obj.insert("accept_pr_handoff_status".into(), json!("blocked"));
                obj.insert("verdict".into(), json!("rechazado"));
                obj.insert("delivery_state".into(), json!("failed"));
            }
            json!({
                "phase_name": "Pre-check CI remoto",
                "status": "blocked",
                "handler": "ppr-remote-ci-pre-llm",
                "friction_id": assessment.friction_id,
                "remote_ci_checks": assessment.checks,
                "remote_pr_url": assessment.pr_url,
                "llm_invoked": false,
                "accept_pr_handoff": false,
                "accept_pr_handoff_status": "blocked",
            })
        }
        Ok(assessment) => json!({
            "phase_name": "Pre-check CI remoto",
            "status": "executed",
            "handler": "ppr-remote-ci-pre-llm",
            "llm_invoked": false,
            "blocked": false,
            "ci_green": assessment.ci_green,
            "remote_ci_checks": assessment.checks,
            "remote_pr_url": assessment.pr_url,
        }),
        Err(e) => {
            if let Some(obj) = state.as_object_mut() {
                obj.insert("ppr_remote_ci_precheck_blocked".into(), json!(true));
                obj.insert("accept_pr_handoff".into(), json!(false));
                obj.insert("accept_pr_handoff_status".into(), json!("blocked"));
                obj.insert("accept_pr_block_reason".into(), json!(e.clone()));
                obj.insert("verdict".into(), json!("rechazado"));
                obj.insert("delivery_state".into(), json!("failed"));
            }
            json!({
                "phase_name": "Pre-check CI remoto",
                "status": "blocked",
                "handler": "ppr-remote-ci-pre-llm",
                "block_reason": e,
                "llm_invoked": false,
                "accept_pr_handoff": false,
                "accept_pr_handoff_status": "blocked",
            })
        }
    }
}

/// Peaje CI remoto pre-LLM. `None` = no-op (`docs-only` / `merge_already_done` / `local_qa`).
pub(crate) fn ppr_remote_ci_pre_llm_precheck(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Option<Value> {
    if truthy_flag(inputs, "merge_already_done") || truthy_flag(state, "merge_already_done") {
        return None;
    }
    if is_docs_only_profile(inputs) {
        return None;
    }
    if truthy_flag(inputs, "local_qa") || truthy_flag(state, "local_qa") {
        return None;
    }
    let skip_lab = resolve_lab_skip_remote_pr_ci(inputs, state);
    let branch = ppr_resolve_precheck_branch(inputs, state);
    let result = super::accept_pr_remote_ci::assess_for_accept_merge(
        repo,
        inputs,
        state,
        &branch,
        skip_lab,
    );
    let blocked = match &result {
        Ok(assessment) => assessment.blocked,
        Err(_) => true,
    };
    let mut report = ppr_apply_precheck_assessment(state, result);
    if skip_lab {
        report["skip_lab"] = json!(true);
    }
    if blocked {
        let lifecycle = super::lifecycle_phase_action::apply_review_ci_fail_soft(
            repo,
            inputs,
            false,
            "pull-request-review",
        );
        report["lifecycle_review_ci"] = lifecycle;
    }
    Some(report)
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::PersistRef;

    fn cycle_ref(kind: PersistKind, slug: &str) -> String {
        PersistRef::canonical(kind, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn feat(slug: &str) -> String {
        cycle_ref(PersistKind::Feature, slug)
    }

    fn fix(slug: &str) -> String {
        cycle_ref(PersistKind::Fix, slug)
    }

    fn refac(slug: &str) -> String {
        cycle_ref(PersistKind::Refactor, slug)
    }

    #[test]
    fn tech_triage_blocks_when_anemia_base_unresolvable() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let mut state = json!({});
        let inputs = json!({"base_ref": "refs/heads/aut125-no-existe"});
        let err = tech_triage(&repo, &inputs, &mut state).unwrap_err();
        assert!(err.contains("gate-entity-no-anemia"), "{err}");
        assert_eq!(state["tech_checks"]["gate_entity_no_anemia"], "NO_APTO");
    }

    #[test]
    fn tech_triage_reports_anemia_detail_on_success() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let mut state = json!({});
        let inputs = json!({"base_ref": "HEAD"});
        let out = tech_triage(&repo, &inputs, &mut state).expect("triage");
        assert_eq!(out["checks"]["gate_entity_no_anemia"], "APTO");
        assert_eq!(out["gate_entity_no_anemia"]["ok"], true);
        assert_eq!(out["gate_entity_no_anemia"]["base_ref"], "HEAD");
        assert_eq!(out["gate_entity_no_anemia"]["scanned"], 0);
    }

    #[test]
    fn resolve_pr_branch_prefers_pr_branch() {
        let v = json!({"pr_branch": "feat/a", "branch_name": "feat/b"});
        assert_eq!(resolve_pr_branch(&v).as_deref(), Some("feat/a"));
    }

    #[test]
    fn resolve_pr_branch_falls_back_to_branch_name() {
        let v = json!({"branch_name": "fix/x"});
        assert_eq!(resolve_pr_branch(&v).as_deref(), Some("fix/x"));
    }

    #[test]
    fn aut147_handoff_blocks_when_persist_ref_unresolved() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = json!({"verdict": "aprobado"});
        let inputs = json!({"pr_branch": "refactor/no-such-slug", "author": "test"});
        let out = handoff_accept_pr(tmp.path(), &inputs, &mut state).unwrap();
        assert_eq!(out["friction_id"], "persist_ref_unresolved");
        assert_eq!(out["status"], "blocked");
        assert!(out.get("accept_pr").is_none());
        assert!(out.get("pre_handoff_worktree_restore").is_none());
    }

    #[test]
    fn aut147_handoff_infers_refactor_persist_and_records_restore() {
        // Sin PR remoto el gate CI remoto bloquearía antes de restore; AC-4 AUT-147 exige restore.
        std::env::set_var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE", "1");
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            json!({
                "directories": {"documentation": "docs"},
                "paths": {
                    "refactorPath": PersistKind::Refactor.canonical_root(),
                    "featurePath": PersistKind::Feature.canonical_root(),
                    "fixPath": PersistKind::Fix.canonical_root(),
                }
            })
            .to_string(),
        )
        .unwrap();
        std::fs::create_dir_all(repo.join(refac("x"))).unwrap();
        std::fs::write(repo.join(refac("x")).join("spec.md"), "# x\n").unwrap();
        let run = |args: &[&str]| {
            let st = std::process::Command::new("git")
                .args(args)
                .current_dir(repo)
                .status()
                .unwrap();
            assert!(st.success(), "{args:?}");
        };
        run(&["init", "-q"]);
        run(&["config", "user.email", "t@t"]);
        run(&["config", "user.name", "t"]);
        run(&["add", "."]);
        run(&["commit", "-qm", "init"]);
        run(&["checkout", "-qb", "refactor/x"]);
        let mut state = json!({"verdict": "aprobado"});
        let inputs = json!({"pr_branch": "refactor/x", "author": "test"});
        let out = handoff_accept_pr(repo, &inputs, &mut state).unwrap();
        assert_eq!(out["persist_ref"], refac("x"));
        assert_eq!(
            out["pre_handoff_worktree_restore"]["persist_ref"],
            refac("x")
        );
        assert_eq!(out["pre_handoff_worktree_restore"]["status"], "executed");
    }

    #[test]
    fn resolve_accept_pr_author_prefers_inputs_then_default() {
        let inputs = json!({"author": "racso"});
        let state = json!({});
        assert_eq!(resolve_accept_pr_author(&inputs, &state), "racso");
        let inputs = json!({});
        let state = json!({"emitter_agent": "pull-request-review"});
        assert_eq!(resolve_accept_pr_author(&inputs, &state), "pull-request-review");
        assert_eq!(
            resolve_accept_pr_author(&json!({}), &json!({})),
            "integration-operator"
        );
    }

    #[test]
    fn promote_verdict_after_veredicto_enables_pre_handoff_attestation() {
        let dir = std::env::temp_dir().join(format!("sddia-ppr-prom-{}", uuid::Uuid::new_v4()));
        let persist = dir.join(fix("f-promote"));
        std::fs::create_dir_all(&persist).unwrap();
        let run_git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(&dir)
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?} failed");
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(persist.join("README.md"), "x").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);
        run_git(&["branch", "-m", "fix/promote"]);
        std::fs::write(
            persist.join("validacion.md"),
            "---\nglobal: APTO\n---\n\n# v\n",
        )
        .unwrap();
        std::fs::write(
            persist.join("execution.md"),
            "---\nverdict: ok\nstatus: complete\n---\n\n# e\n",
        )
        .unwrap();

        let mut state = json!({});
        let inputs = json!({
            "pr_branch": "fix/promote",
            "persist_ref": fix("f-promote")
        });
        let reports = vec![
            json!({"phase_name": "Preparación de rama", "status": "executed"}),
            json!({"phase_name": "Veredicto y bloqueo", "status": "executed", "message": "Veredicto fase: ok"}),
        ];
        let veredicto = reports.last().cloned().unwrap();
        assert!(promote_ppr_verdict_after_veredicto(
            &dir, &mut state, &inputs, &reports, &veredicto
        ));
        assert_eq!(state["verdict"], "aprobado");
        let path = maybe_emit_qa_attestation_before_handoff(&dir, &mut state, &inputs);
        assert!(path.is_some(), "attestation expected after promote");
        let out = handoff_accept_pr(&dir, &inputs, &mut state).unwrap();
        assert_ne!(out.get("reason"), Some(&json!("verdict_not_aprobado")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn promote_skips_when_veredicto_blocked() {
        let repo = std::env::temp_dir().join(format!("sddia-ppr-noprom-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&repo).unwrap();
        let mut state = json!({ "argos_verdict": "block" });
        let inputs = json!({"pr_branch": "fix/x"});
        let reports = vec![json!({
            "phase_name": "Veredicto y bloqueo",
            "status": "executed",
            "message": "ok"
        })];
        let veredicto = reports[0].clone();
        assert!(!promote_ppr_verdict_after_veredicto(
            &repo, &mut state, &inputs, &reports, &veredicto
        ));
        assert!(state.get("verdict").is_none());
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn promote_skips_when_documental_triage_blocked() {
        let repo = std::env::temp_dir().join(format!("sddia-ppr-docblock-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&repo).unwrap();
        let mut state = json!({ "documental_triage_blocked": true });
        let inputs = json!({"pr_branch": "fix/x"});
        let reports = vec![
            json!({"phase_name": "Triaje documental", "status": "blocked"}),
            json!({
                "phase_name": "Veredicto y bloqueo",
                "status": "executed",
                "message": "barrier"
            }),
        ];
        let veredicto = reports[1].clone();
        assert!(!promote_ppr_verdict_after_veredicto(
            &repo, &mut state, &inputs, &reports, &veredicto
        ));
        assert!(state.get("verdict").is_none());
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn promote_skips_when_veredicto_status_blocked() {
        let repo = std::env::temp_dir().join(format!("sddia-ppr-f5block-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&repo).unwrap();
        let mut state = json!({});
        let inputs = json!({"pr_branch": "fix/x"});
        let reports = vec![json!({
            "phase_name": "Veredicto y bloqueo",
            "status": "blocked",
            "message": "blocked"
        })];
        let veredicto = reports[0].clone();
        assert!(!promote_ppr_verdict_after_veredicto(
            &repo, &mut state, &inputs, &reports, &veredicto
        ));
        assert!(state.get("verdict").is_none());
        let _ = std::fs::remove_dir_all(&repo);
    }

    /// AUT-182 T1: Triaje técnico failed ⇒ promote false.
    #[test]
    fn promote_skips_when_tech_triage_failed() {
        let repo = std::env::temp_dir().join(format!("sddia-ppr-t1-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&repo).unwrap();
        let mut state = json!({});
        let inputs = json!({"pr_branch": "fix/aut-182-t1"});
        let reports = vec![
            json!({
                "phase_name": "Triaje técnico",
                "status": "failed",
                "message": "runtime_binary_parity: NO_APTO"
            }),
            json!({
                "phase_name": "Veredicto y bloqueo",
                "status": "executed",
                "message": "Veredicto fase: ok"
            }),
        ];
        let veredicto = reports[1].clone();
        assert!(!promote_ppr_verdict_after_veredicto(
            &repo, &mut state, &inputs, &reports, &veredicto
        ));
        assert!(state.get("verdict").is_none());
        let _ = std::fs::remove_dir_all(&repo);
    }

    /// AUT-182 T2: promote false + validacion.md stale APTO ⇒ maybe_emit no escribe.
    #[test]
    fn maybe_emit_skips_when_promote_false_despite_stale_validacion() {
        let dir = std::env::temp_dir().join(format!("sddia-ppr-t2-{}", uuid::Uuid::new_v4()));
        let persist = dir.join("docs/fixes/aut-182-t2");
        std::fs::create_dir_all(&persist).unwrap();
        std::fs::write(
            persist.join("validacion.md"),
            "---\nglobal: APTO\nppr_verdict: aprobado\n---\n\n# v\n",
        )
        .unwrap();
        let run_git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(&dir)
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?} failed");
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(dir.join("seed.txt"), "x").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);
        run_git(&["branch", "-m", "fix/aut-182-t2"]);

        let mut state = json!({
            "phase_reports": [
                {
                    "phase_name": "Triaje técnico",
                    "status": "failed",
                    "message": "runtime_binary_parity: NO_APTO"
                },
                {
                    "phase_name": "Veredicto y bloqueo",
                    "status": "executed",
                    "message": "Veredicto fase: ok"
                }
            ]
        });
        let inputs = json!({
            "pr_branch": "fix/aut-182-t2",
            "persist_ref": "docs/fixes/aut-182-t2"
        });
        let reports = state["phase_reports"].as_array().cloned().unwrap();
        let veredicto = reports.last().cloned().unwrap();
        assert!(!promote_ppr_verdict_after_veredicto(
            &dir, &mut state, &inputs, &reports, &veredicto
        ));
        // Caller honra bool (H1); además emisor fail-closed (H2) si se invocara.
        let path = maybe_emit_qa_attestation_before_handoff(&dir, &mut state, &inputs);
        assert!(path.is_none(), "no attestation when prior Triaje failed");
        assert_ne!(state.get("qa_attestation_written"), Some(&json!(true)));
        let attest_dir = dir.join(".SddIA/proofs/qa-attestations");
        if attest_dir.is_dir() {
            let n = std::fs::read_dir(&attest_dir).unwrap().count();
            assert_eq!(n, 0, "zero aprobado attestations on disk");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn handoff_skips_without_verdict() {
        let dir = std::env::temp_dir().join(format!("sddia-ppr-ho-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut state = json!({});
        let inputs = json!({"pr_branch": "feat/x"});
        let out = handoff_accept_pr(&dir, &inputs, &mut state).unwrap();
        assert_eq!(out["skipped"], true);
        assert_eq!(out["reason"], "verdict_not_aprobado");
        assert_eq!(out["accept_pr_handoff"], false);
        assert_eq!(out["accept_pr_handoff_status"], "skipped");
        assert_eq!(state["accept_pr_handoff"], false);
        assert_eq!(state["accept_pr_handoff_status"], "skipped");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn t_a3_skip_verdict() {
        let dir = std::env::temp_dir().join(format!("sddia-ppr-ho-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut state = json!({"verdict": "requiere_cambios"});
        let inputs = json!({"pr_branch": "feat/x"});
        let out = handoff_accept_pr(&dir, &inputs, &mut state).unwrap();
        assert_eq!(out["accept_pr_handoff"], false);
        assert_eq!(out["accept_pr_handoff_status"], "skipped");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn t_a3_blocked_err_classifier() {
        assert!(is_accept_pr_block_err("process accept-pr is revoked in Cerbero"));
        assert!(is_accept_pr_block_err("FORBIDDEN: entity revoked"));
        assert!(is_accept_pr_block_err("cerbero gate denied"));
        assert!(!is_accept_pr_block_err("merge conflict on main"));
    }

    #[test]
    fn t_a3_no_true_pending_f5_convention() {
        let dir = std::env::temp_dir().join(format!("sddia-ppr-f5-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let prev = std::env::var("SDDIA_LAB_SKIP_ACCEPT_PR_HANDOFF").ok();
        std::env::remove_var("SDDIA_LAB_SKIP_ACCEPT_PR_HANDOFF");
        let mut state = json!({ "verdict": "aprobado" });
        let inputs = json!({ "pr_branch": "fix/kaizen-rust-compile-audit" });
        let out = handoff_accept_pr(&dir, &inputs, &mut state).unwrap();
        assert_ne!(out["accept_pr_handoff"], json!(true));
        assert_ne!(state["accept_pr_handoff"], json!(true));
        if let Some(v) = prev {
            std::env::set_var("SDDIA_LAB_SKIP_ACCEPT_PR_HANDOFF", v);
        } else {
            std::env::remove_var("SDDIA_LAB_SKIP_ACCEPT_PR_HANDOFF");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// T1 — Drift causal parity (incl. órgano kalma2-bridge) nunca es fail-soft.
    #[test]
    fn ppr_fail_soft_friction_t1_parity_drift_never_soft() {
        let base = "Triaje técnico: runtime_binary_parity no ok: ";
        for reason in [
            "kalma2-bridge:source_drift",
            "kalma2-bridge:elf_drift",
            "kalma2-bridge:live_drift",
            "sddia-qa:systemd_live_drift",
        ] {
            let msg = format!("{base}[\"{reason}\"]");
            assert!(
                !is_ppr_fail_soft_friction(&msg),
                "expected hard fail for {reason}: {msg}"
            );
        }
        assert!(!is_ppr_fail_soft_friction(
            "runtime_binary_parity: source_drift detected"
        ));
    }

    /// T2 — Fricción transitoria bridge/API sigue soft.
    #[test]
    fn ppr_fail_soft_friction_t2_transient_bridge_network() {
        assert!(is_ppr_fail_soft_friction("GitHub API timeout"));
        assert!(is_ppr_fail_soft_friction("soft bridge evidence"));
        assert!(is_ppr_fail_soft_friction("bridge network unreachable"));
        assert!(is_ppr_fail_soft_friction("bridge timeout after 30s"));
    }

    /// T3 — Integrity formal y organ-bridge sin patrón acotado no son soft.
    #[test]
    fn ppr_fail_soft_friction_t3_integrity_and_bare_organ() {
        assert!(!is_ppr_fail_soft_friction(
            "Triaje técnico formal: verify-process-integrity falló"
        ));
        // Solo nombre de órgano: sin deny L1 ni ancla L2 → no fail-soft por "bridge".
        assert!(!is_ppr_fail_soft_friction(
            "handler kalma2-bridge returned unexpected status"
        ));
    }

    #[test]
    fn ka_gate_trunk_2_handoff_blocks_on_f3_no_apto() {
        let dir = std::env::temp_dir().join(format!("sddia-ppr-trunk-{}", uuid::Uuid::new_v4()));
        let persist = dir.join(feat("f-trunk"));
        std::fs::create_dir_all(&persist).unwrap();
        std::fs::write(
            persist.join("validacion.md"),
            "---\nglobal: APTO\nchecks:\n  F3_TECH_GATE: NO_APTO\n---\n\n# v\n",
        )
        .unwrap();
        std::fs::write(
            persist.join("execution.md"),
            "---\nverdict: ok\nstatus: complete\n---\n\n# e\n",
        )
        .unwrap();
        let mut state = json!({ "verdict": "aprobado" });
        let inputs = json!({
            "pr_branch": "feat/f-trunk",
            "persist_ref": feat("f-trunk")
        });
        let out = handoff_accept_pr(&dir, &inputs, &mut state).unwrap();
        assert_eq!(out["accept_pr_handoff"], false);
        assert_eq!(out["accept_pr_handoff_status"], "blocked");
        assert_eq!(out["friction_id"], "apto_coherence_trunk_gate");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// T-HYG-1: handoff tracked dirty → restore HEAD.
    #[test]
    fn t_hyg_1_sanitize_restores_tracked_dirty_handoff() {
        let dir = std::env::temp_dir().join(format!("sddia-hyg1-{}", uuid::Uuid::new_v4()));
        let persist = dir.join("docs/fixes/aut-215-hyg");
        std::fs::create_dir_all(&persist).unwrap();
        let run_git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(&dir)
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?} failed");
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(persist.join("_agent_handoff.md"), "handoff-v1\n").unwrap();
        std::fs::write(persist.join("validacion.md"), "sealed\n").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);
        std::fs::write(persist.join("_agent_handoff.md"), "dirty-handoff\n").unwrap();
        std::fs::write(persist.join("validacion.md"), "dirty-validacion\n").unwrap();

        let rep = sanitize_persist_handoff(&dir, "docs/fixes/aut-215-hyg").expect("sanitize");
        assert_eq!(rep["action"], "restored_tracked");
        assert_eq!(
            std::fs::read_to_string(persist.join("_agent_handoff.md")).unwrap(),
            "handoff-v1\n"
        );
        // Solo handoff: validacion dirty intacta.
        assert_eq!(
            std::fs::read_to_string(persist.join("validacion.md")).unwrap(),
            "dirty-validacion\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// T-HYG-2: handoff untracked → remove_file; porcelain limpio en ese path.
    #[test]
    fn t_hyg_2_sanitize_removes_untracked_handoff() {
        let dir = std::env::temp_dir().join(format!("sddia-hyg2-{}", uuid::Uuid::new_v4()));
        let persist = dir.join("docs/fixes/aut-215-hyg2");
        std::fs::create_dir_all(&persist).unwrap();
        let run_git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(&dir)
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?} failed");
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(persist.join("validacion.md"), "sealed\n").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);
        let handoff = persist.join("_agent_handoff.md");
        std::fs::write(&handoff, "ephemeral\n").unwrap();

        let rep = sanitize_persist_handoff(&dir, "docs/fixes/aut-215-hyg2").expect("sanitize");
        assert_eq!(rep["action"], "removed_untracked");
        assert!(!handoff.exists());
        let porcelain = Command::new("git")
            .args([
                "status",
                "--porcelain",
                "--",
                "docs/fixes/aut-215-hyg2/_agent_handoff.md",
            ])
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&porcelain.stdout).trim().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// T-INT-1 (AC-3): freeze peaje + higiene handoff → porcelain limpio en audits/handoff.
    #[test]
    fn t_int_1_post_dcc_porcelain_clean_audits_and_handoff() {
        use super::super::llm_interaction_audit::{
            append_interaction, lifecycle_audit_fs_frozen, maybe_record_process_peaje,
            InteractionRow,
        };
        let dir = std::env::temp_dir().join(format!("sddia-int1-{}", uuid::Uuid::new_v4()));
        let persist = dir.join("docs/fixes/aut-215-int");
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
            let status = Command::new("git")
                .args(args)
                .current_dir(&dir)
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?} failed");
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        // Snapshot ya incluyó audit + handoff.
        let row = InteractionRow {
            entity_type: "process".into(),
            entity_id: "bug-fix".into(),
            invoked_by: "execute-process".into(),
            timestamp: "2026-12-10T12:00:00Z".into(),
        };
        append_interaction(&dir, "AUT-215", &row, false).unwrap();
        std::fs::write(persist.join("_agent_handoff.md"), "committed-evidence\n").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "snapshot"]);

        // Post-push: handoff dirty + peaje padre intentarían mutar audits.
        std::fs::write(persist.join("_agent_handoff.md"), "post-push-dirty\n").unwrap();
        let state = json!({"delivery_push": {"ok": true}});
        assert!(lifecycle_audit_fs_frozen(&state));
        let peaje = maybe_record_process_peaje(
            &dir,
            "bug-fix",
            &json!({"tracker_ref": "AUT-215"}),
            &state,
            true,
            0,
        );
        assert_eq!(peaje["reason"], "post_remote_publication_audit_freeze");
        sanitize_persist_handoff(&dir, "docs/fixes/aut-215-int").unwrap();

        let porcelain = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&dir)
            .output()
            .unwrap();
        let status = String::from_utf8_lossy(&porcelain.stdout);
        assert!(
            !status.lines().any(|l| l.contains("docs/audits/")),
            "audits dirty: {status}"
        );
        assert!(
            !status
                .lines()
                .any(|l| l.contains("_agent_handoff.md")),
            "handoff dirty: {status}"
        );
        assert_eq!(
            std::fs::read_to_string(persist.join("_agent_handoff.md")).unwrap(),
            "committed-evidence\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_persist_ref_worktree_cleans_dirty_tracked_files_before_handoff() {
        let dir = std::env::temp_dir().join(format!("sddia-ppr-restore-{}", uuid::Uuid::new_v4()));
        let persist = dir.join(fix("f-restore"));
        std::fs::create_dir_all(&persist).unwrap();
        let run_git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(&dir)
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?} failed");
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(persist.join("validacion.md"), "sealed-v1\n").unwrap();
        std::fs::write(persist.join("_agent_handoff.md"), "handoff-v1\n").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);

        // Simular mutaciones locales de Argos antes de Fase 7
        std::fs::write(persist.join("validacion.md"), "dirty-argos\n").unwrap();
        std::fs::write(persist.join("_agent_handoff.md"), "dirty-handoff\n").unwrap();

        let rep = restore_persist_ref_worktree(&dir, &fix("f-restore")).expect("restore");
        assert_eq!(rep["status"], "executed");
        assert_eq!(
            std::fs::read_to_string(persist.join("validacion.md")).unwrap(),
            "sealed-v1\n"
        );
        assert_eq!(
            std::fs::read_to_string(persist.join("_agent_handoff.md")).unwrap(),
            "handoff-v1\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_ppr_ephemeral_state_skips_unlisted_or_empty_allowlist() {
        // AUT-188 AC-3 (opción A): allowlist vacía → dirty intact; restored vacío.
        assert!(
            !PPR_EPHEMERAL_STATE_PATHS.contains(&".SddIA/state/dlq-kaizen-alerts.json"),
            "dlq-kaizen-alerts.json must not be in PPR_EPHEMERAL_STATE_PATHS"
        );
        assert!(
            PPR_EPHEMERAL_STATE_PATHS.is_empty(),
            "PPR_EPHEMERAL_STATE_PATHS must be empty after AUT-188"
        );

        let dir = std::env::temp_dir().join(format!("sddia-ppr-eph-{}", uuid::Uuid::new_v4()));
        let alerts = dir.join(".SddIA/state");
        std::fs::create_dir_all(&alerts).unwrap();
        let run_git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(&dir)
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?} failed");
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(alerts.join("dlq-kaizen-alerts.json"), "{\"sealed\":true}\n").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);

        let dirty = "{\"dirty\":true}\n";
        std::fs::write(alerts.join("dlq-kaizen-alerts.json"), dirty).unwrap();

        let rep = restore_ppr_ephemeral_state(&dir).expect("restore ephemeral");
        assert_eq!(rep["status"], "executed");
        assert_eq!(
            std::fs::read_to_string(alerts.join("dlq-kaizen-alerts.json")).unwrap(),
            dirty,
            "empty allowlist must leave dirty alerts intact"
        );
        let restored = rep["restored"].as_array().expect("restored arr");
        assert!(
            restored.is_empty(),
            "empty allowlist must restore nothing: {rep}"
        );
        assert!(
            !restored
                .iter()
                .any(|v| v.as_str() == Some(".SddIA/state/dlq-kaizen-alerts.json")),
            "{rep}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn aut151_prep_branch_noop_when_merge_already_done() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let persist = repo.join(fix("aut-151"));
        std::fs::create_dir_all(&persist).unwrap();
        let validacion = persist.join("validacion.md");
        let handoff = persist.join("_agent_handoff.md");
        std::fs::write(&validacion, "sealed\n").unwrap();
        std::fs::write(&handoff, "handoff\n").unwrap();
        let inputs = json!({
            "pr_branch": "fix/aut-151",
            "merge_already_done": true,
            "persist_ref": fix("aut-151"),
        });
        let mut state = json!({});
        let out = execute_pull_request_review_phase(
            repo,
            "Preparación de rama",
            &inputs,
            &mut state,
        )
        .unwrap()
        .unwrap();
        assert_eq!(out["status"], "skipped");
        assert_eq!(std::fs::read_to_string(&validacion).unwrap(), "sealed\n");
        assert_eq!(std::fs::read_to_string(&handoff).unwrap(), "handoff\n");
    }

    #[test]
    fn aut190_documental_triage_blocks_diff_digest_mismatch() {
        use std::process::Command;
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let persist = feat("aut190-doc-triage");
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo)
            .status()
            .unwrap();
        for key in [("user.email", "t@t"), ("user.name", "t")] {
            Command::new("git")
                .args(["config", key.0, key.1])
                .current_dir(repo)
                .status()
                .ok();
        }
        let base = repo.join(&persist);
        std::fs::create_dir_all(&base).unwrap();
        for name in ["objectives.md", "spec.md", "plan.md", "implementation.md"] {
            std::fs::write(base.join(name), "# x\n").unwrap();
        }
        std::fs::write(
            base.join("validacion.md"),
            "---\nglobal: APTO\n---\n\n# ok\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", "."])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "docs"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["checkout", "-qb", "feat/aut190-doc-triage"])
            .current_dir(repo)
            .status()
            .unwrap();
        let mut state = json!({});
        let inputs = json!({
            "qa_profile": PROFILE_DOCS_ONLY,
            "persist_ref": persist,
            "pr_branch": "feat/aut190-doc-triage",
            "target_branch": "main"
        });
        let err =
            documental_triage_deterministic(repo, &inputs, &mut state).unwrap_err();
        assert!(err.contains("verify_diff_digest"), "err={err}");
    }


    #[test]
    fn aut331_precheck_respects_lab_skip() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let mut state = json!({ "pr_branch": "feat/aut331" });
        let inputs = json!({
            "pr_branch": "feat/aut331",
            "lab_skip_remote_pr_ci_gate": true,
            "qa_profile": "full"
        });
        let report = ppr_remote_ci_pre_llm_precheck(repo, &inputs, &mut state)
            .expect("peaje registrado con skip_lab");
        assert_ne!(report["status"], "blocked");
        assert_eq!(report["handler"], "ppr-remote-ci-pre-llm");
        assert_ne!(
            state.get("ppr_remote_ci_precheck_blocked"),
            Some(&json!(true))
        );
        assert!(resolve_lab_skip_remote_pr_ci(&inputs, &state));
    }

    #[test]
    fn aut331_precheck_docs_only_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let mut state = json!({});
        let inputs = json!({
            "pr_branch": "feat/aut331",
            "qa_profile": PROFILE_DOCS_ONLY
        });
        assert!(ppr_remote_ci_pre_llm_precheck(repo, &inputs, &mut state).is_none());
        assert!(state.get("ppr_remote_ci_precheck_blocked").is_none());
        let mut state_merge = json!({ "merge_already_done": true });
        let inputs_merge = json!({ "pr_branch": "feat/aut331" });
        assert!(ppr_remote_ci_pre_llm_precheck(repo, &inputs_merge, &mut state_merge).is_none());
    }

    #[test]
    fn aut331_pre_llm_zero_invocations_on_failed() {
        let assessment = crate::engine::accept_pr_remote_ci::RemoteCiAssessment {
            ci_green: false,
            pr_url: Some("https://github.com/org/repo/pull/9".into()),
            friction_id: Some("remote_ci_checks_failed".into()),
            checks: vec![json!({
                "name": "lint",
                "status": "COMPLETED",
                "conclusion": "FAILURE",
                "details_url": "https://github.com/org/repo/actions/runs/2"
            })],
            blocked: true,
            pr_state: Some("OPEN".into()),
            head_ref_oid: Some("abc".into()),
            merge_commit_oid: None,
        };
        let mut state = json!({});
        let report = ppr_apply_precheck_assessment(&mut state, Ok(assessment));
        assert_eq!(report["status"], "blocked");
        assert_eq!(report["llm_invoked"], false);
        assert_eq!(report["friction_id"], "remote_ci_checks_failed");
        assert_eq!(report["handler"], "ppr-remote-ci-pre-llm");
        assert_eq!(state["ppr_remote_ci_precheck_blocked"], true);
        assert_eq!(state["verdict"], "rechazado");
        assert_eq!(state["delivery_state"], "failed");
        let phases = vec![
            json!({"name": "Preparación de rama"}),
            json!({"name": "Triaje documental", "delegates_to": ["agent:argos"]}),
            json!({"name": "Certificación RBAC", "delegates_to": ["agent:cerbero"]}),
        ];
        let tail = crate::engine::residual_runner::ppr_apply_remote_ci_precheck_halt(&phases[1..]);
        assert_eq!(tail.len(), 2);
        for skipped in &tail {
            assert_eq!(skipped["status"], "skipped");
            assert_eq!(skipped["reason"], "remote_ci_precheck_blocked");
        }
    }

    #[test]
    fn aut331_pre_llm_zero_invocations_on_pending() {
        let assessment = crate::engine::accept_pr_remote_ci::RemoteCiAssessment {
            ci_green: false,
            pr_url: Some("https://github.com/org/repo/pull/9".into()),
            friction_id: Some("remote_ci_checks_pending".into()),
            checks: vec![json!({
                "name": "smoke",
                "status": "IN_PROGRESS",
                "conclusion": ""
            })],
            blocked: true,
            pr_state: Some("OPEN".into()),
            head_ref_oid: Some("abc".into()),
            merge_commit_oid: None,
        };
        let mut state = json!({});
        let report = ppr_apply_precheck_assessment(&mut state, Ok(assessment));
        assert_eq!(report["status"], "blocked");
        assert_eq!(report["llm_invoked"], false);
        assert_eq!(report["friction_id"], "remote_ci_checks_pending");
        assert_eq!(state["ppr_remote_ci_precheck_blocked"], true);
        assert_eq!(state["accept_pr_handoff"], false);
        assert_eq!(state["accept_pr_handoff_status"], "blocked");
    }

    #[test]
    fn aut331_handoff_still_calls_assess_for_accept_merge() {
        let src = include_str!("pull_request_review.rs");
        let start = src
            .find("fn handoff_accept_pr")
            .expect("handoff_accept_pr presente");
        let body = &src[start..];
        let end = body
            .find("\nfn ppr_resolve_precheck_branch")
            .or_else(|| body.find("\n#[cfg(test)]"))
            .unwrap_or(body.len());
        let handoff = &body[..end];
        assert!(
            handoff.contains("assess_for_accept_merge"),
            "handoff debe conservar el call-site de assess_for_accept_merge"
        );
        assert!(
            handoff.contains("resolve_lab_skip_remote_pr_ci"),
            "handoff debe conservar resolve_lab_skip_remote_pr_ci"
        );
        assert!(handoff.contains("if !verdict_ok"));
    }

    #[test]
    fn aut350_precheck_skips_when_local_qa_true() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let mut state = json!({ "pr_branch": "fix/aut350" });
        let inputs = json!({
            "pr_branch": "fix/aut350",
            "qa_profile": "full",
            "local_qa": true
        });
        assert!(ppr_remote_ci_pre_llm_precheck(repo, &inputs, &mut state).is_none());
        assert!(state.get("ppr_remote_ci_precheck_blocked").is_none());
    }

    #[test]
    fn aut350_precheck_skips_when_state_local_qa_true() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let mut state = json!({ "pr_branch": "fix/aut350", "local_qa": true });
        let inputs = json!({
            "pr_branch": "fix/aut350",
            "qa_profile": "full"
        });
        assert!(ppr_remote_ci_pre_llm_precheck(repo, &inputs, &mut state).is_none());
        assert!(state.get("ppr_remote_ci_precheck_blocked").is_none());
    }

    #[test]
    fn aut350_precheck_blocks_when_local_qa_false() {
        let prev_lab = std::env::var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE").ok();
        std::env::remove_var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE");
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let mut state = json!({ "pr_branch": "fix/aut350" });
        let inputs = json!({
            "pr_branch": "fix/aut350",
            "qa_profile": "full",
            "local_qa": false
        });
        let report = ppr_remote_ci_pre_llm_precheck(repo, &inputs, &mut state)
            .expect("gate remoto activo si local_qa false");
        assert_eq!(report["status"], "blocked");
        assert_eq!(report["friction_id"], "remote_pr_unresolvable");
        assert_eq!(state["ppr_remote_ci_precheck_blocked"], true);
        match prev_lab {
            Some(v) => std::env::set_var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE", v),
            None => std::env::remove_var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE"),
        }
    }

    #[test]
    fn aut350_precheck_blocks_when_local_qa_absent() {
        let prev_lab = std::env::var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE").ok();
        std::env::remove_var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE");
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let mut state = json!({ "pr_branch": "fix/aut350" });
        let inputs = json!({
            "pr_branch": "fix/aut350",
            "qa_profile": "full"
        });
        let report = ppr_remote_ci_pre_llm_precheck(repo, &inputs, &mut state)
            .expect("gate remoto activo si local_qa ausente");
        assert_eq!(report["status"], "blocked");
        assert_eq!(report["friction_id"], "remote_pr_unresolvable");
        assert_eq!(state["ppr_remote_ci_precheck_blocked"], true);
        match prev_lab {
            Some(v) => std::env::set_var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE", v),
            None => std::env::remove_var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE"),
        }
    }

}
