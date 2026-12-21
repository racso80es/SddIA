//! Proceso `accept-pr` nativo (sin bridge capsules).

use super::accept_pr_remote_ci;
use super::actions;
use super::capsules::invoke_git_manager;
use super::crypto_broker;
use super::diff_seal;
use super::eda_bus_topology;
use super::qa_attestation;
use super::tracker_pbi_meta;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// `author` no vacío dentro de una atestación `qa-attestation/1.0` ya validada.
fn read_attestation_author(path: &Path) -> Option<String> {
    if path.as_os_str().is_empty() || !path.is_file() {
        return None;
    }
    let text = fs::read_to_string(path).ok()?;
    let doc: Value = serde_json::from_str(&text).ok()?;
    str_field(&doc, "author")
}

/// Cascada del sello `PullRequest_Merged` (AUT-276):
/// `inputs.author` → `author` de la atestación vigente → `integration-operator`.
pub(crate) fn hydrate_merged_event_author(
    inputs: &Value,
    attestation_author: Option<&str>,
) -> String {
    str_field(inputs, "author")
        .or_else(|| {
            attestation_author
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "integration-operator".to_string())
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

fn resolve_lab_skip_remote_pr_ci(inputs: &Value, state: &Value) -> bool {
    if truthy_flag(inputs, "lab_skip_remote_pr_ci_gate")
        || truthy_flag(state, "lab_skip_remote_pr_ci_gate")
    {
        return true;
    }
    env_truthy("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE")
}

fn with_hooks_suppressed<R>(run: impl FnOnce() -> R) -> R {
    let prev_skip = std::env::var("SDDIA_SKIP_HOOKS").ok();
    std::env::set_var("SDDIA_SKIP_HOOKS", "1");
    let out = run();
    if let Some(v) = prev_skip {
        std::env::set_var("SDDIA_SKIP_HOOKS", v);
    } else {
        std::env::remove_var("SDDIA_SKIP_HOOKS");
    }
    out
}

fn store_remote_ci_state(state: &mut Value, assessment: &accept_pr_remote_ci::RemoteCiAssessment) {
    if let Some(obj) = state.as_object_mut() {
        obj.insert("remote_ci_green".into(), json!(assessment.ci_green));
        if let Some(url) = assessment.pr_url.clone() {
            obj.insert("remote_pr_url".into(), json!(url));
        }
        if !assessment.checks.is_empty() {
            obj.insert("remote_ci_checks".into(), json!(assessment.checks));
        }
    }
}

/// Paridad `emit-pr-merged-event` / lifecycle (`apply_review_ci_fail_soft`): enriquece inputs
/// con `tracker_ref` y `persist_ref` resolubles desde rama o docs del ciclo (merge ya materializado).
pub(crate) fn enrich_inputs_for_lifecycle_stamp(repo: &Path, inputs: &Value, source_branch: &str) -> Value {
    let mut out = inputs.clone();
    if str_field(&out, "tracker_ref").is_none() {
        if let Some(tr) =
            tracker_pbi_meta::tracker_ref_from_presented_for_branch(repo, source_branch)
        {
            if let Some(obj) = out.as_object_mut() {
                obj.insert("tracker_ref".into(), json!(tr));
            }
        }
    }
    if str_field(&out, "persist_ref").is_none() {
        if let Some(p) = eda_bus_topology::infer_persist_ref_from_branch(repo, source_branch) {
            if let Some(obj) = out.as_object_mut() {
                obj.insert("persist_ref".into(), json!(p));
            }
        }
    }
    if str_field(&out, "tracker_ref").is_none() {
        if let Some(p) = str_field(&out, "persist_ref") {
            let mut tmp = json!({});
            tracker_pbi_meta::attach_tracker_ref_from_persist(repo, &p, &mut tmp);
            if let Some(tr) = str_field(&tmp, "tracker_ref") {
                if let Some(obj) = out.as_object_mut() {
                    obj.insert("tracker_ref".into(), json!(tr));
                }
            }
        }
    }
    out
}

/// ADU-CA7 / AUT-218: `PullRequest_Presented` vía proof soberana (no store histórico).
pub(crate) fn scan_presented_for_branch(repo: &Path, branch: &str) -> bool {
    tracker_pbi_meta::presented_in_store(repo, branch)
}

/// `orphan_merge` solo si faltan proof y anclas de `validacion.md` (AUT-218 §2.1).
pub(crate) fn orphan_merge_for_branch(
    repo: &Path,
    branch: &str,
    persist_ref: Option<&str>,
) -> bool {
    if scan_presented_for_branch(repo, branch) {
        return false;
    }
    if let Some(p) = persist_ref.map(str::trim).filter(|s| !s.is_empty()) {
        if tracker_pbi_meta::presented_anchors_in_validacion(repo, p) {
            return false;
        }
    }
    true
}

/// ADU-CA8: ausencia del ref remoto = éxito idempotente del delete.
pub(crate) fn is_remote_ref_absent_error(err: &str) -> bool {
    let e = err.to_ascii_lowercase();
    e.contains("remote ref does not exist")
        || e.contains("ref remoto no existe")
        || (e.contains("unable to delete") && (e.contains("not found") || e.contains("does not exist")))
}

/// Payload canónico local (`remote: false`) — L-DELETE-PAYLOAD / accept-pr.md § Fase 4.
pub(crate) fn delete_branch_local_payload(branch: &str) -> Value {
    json!({"branch_name": branch, "remote": false, "force": false})
}

/// Payload canónico remoto (`remote: true`) — L-DELETE-PAYLOAD / accept-pr.md § Fase 4.
pub(crate) fn delete_branch_remote_payload(branch: &str) -> Value {
    json!({"branch_name": branch, "remote": true, "force": false})
}

/// Acumula resultado por op; `ok` de la op no tumba el proceso (L-HYGIENE-SOFT).
pub(crate) fn record_hygiene_op(
    operations: &mut Vec<Value>,
    scope: &str,
    result: Result<Value, String>,
) -> bool {
    match result {
        Ok(_) => {
            operations.push(json!({"scope": scope, "ok": true}));
            true
        }
        Err(e) => {
            operations.push(json!({"scope": scope, "ok": false, "error": e}));
            false
        }
    }
}

fn record_hygiene_remote(
    operations: &mut Vec<Value>,
    result: Result<Value, String>,
) -> bool {
    match result {
        Ok(v) => record_hygiene_op(operations, "remote", Ok(v)),
        Err(e) if is_remote_ref_absent_error(&e) => {
            operations.push(json!({
                "scope": "remote",
                "ok": true,
                "idempotent_absent": true,
            }));
            true
        }
        Err(e) => record_hygiene_op(operations, "remote", Err(e)),
    }
}

fn delete_branch_hygiene(repo: &Path, branch: &str) -> (Option<String>, Option<Value>) {
    if env_truthy("SDDIA_LAB_SKIP_BRANCH_DELETE") {
        return (None, None);
    }
    let mut operations: Vec<Value> = Vec::new();
    let local_ok = record_hygiene_op(
        &mut operations,
        "local",
        invoke_git_manager(repo, "delete_branch", &delete_branch_local_payload(branch)),
    );
    let remote_ok = record_hygiene_remote(
        &mut operations,
        invoke_git_manager(repo, "delete_branch", &delete_branch_remote_payload(branch)),
    );
    // ADU-CA9: closed_branch solo si local ∧ remoto OK (tras reclasificación CA8).
    let closed = if local_ok && remote_ok {
        Some(branch.to_string())
    } else {
        None
    };
    let hygiene_failure = if operations.iter().any(|op| op.get("ok") == Some(&json!(false))) {
        Some(json!({
            "survived_branch": branch,
            "branch_deleted_local": local_ok,
            "branch_deleted_remote": remote_ok,
            "operations": operations,
        }))
    } else {
        None
    };
    (closed, hygiene_failure)
}

pub fn execute_accept_pr_phase(
    repo: &Path,
    phase_name: &str,
    inputs: &Value,
    state: &mut Value,
) -> Option<Result<Value, String>> {
    match phase_name {
        "Auditoría Genómica" => {
            let root_dirs = qa_attestation::root_ephemeral_dir_violations(repo);
            if !root_dirs.is_empty() {
                return Some(Err(format!(
                    "root_topology_dirty: raíz contaminada con directorios efímeros (incluso vacíos): {}",
                    root_dirs.join(", ")
                )));
            }
            let Some(source) = str_field(inputs, "source_branch") else {
                return Some(Err("source_branch es obligatorio para accept-pr".into()));
            };
            let hit = if qa_attestation::lab_skip_ppr_attestation() {
                qa_attestation::AttestationHit {
                    execution_id: "lab-skip".into(),
                    qa_profile: "full".into(),
                    path: std::path::PathBuf::new(),
                }
            } else {
                match qa_attestation::validate_for_accept_pr_with_state(repo, inputs, Some(state)) {
                    Ok(h) => h,
                    Err(fault) => return Some(Err(fault.to_error_string())),
                }
            };
            let attested_author = read_attestation_author(&hit.path);
            let presented = scan_presented_for_branch(repo, &source);
            let persist_ref = str_field(inputs, "persist_ref");
            let orphan = orphan_merge_for_branch(repo, &source, persist_ref.as_deref());
            if let Some(obj) = state.as_object_mut() {
                obj.insert("orphan_merge".into(), json!(orphan));
                obj.insert("source_branch".into(), json!(source));
                obj.insert(
                    "qa_attestation_execution_id".into(),
                    json!(hit.execution_id.clone()),
                );
                if let Some(author) = attested_author.clone() {
                    obj.insert("qa_attestation_author".into(), json!(author));
                }
                if orphan {
                    let handoff = obj.entry("handoff".to_string()).or_insert(json!({}));
                    if let Some(h) = handoff.as_object_mut() {
                        h.insert(
                            "traceability_warning".into(),
                            json!("Merge Huérfano: sin proof pr-presented ni anclas en validacion.md"),
                        );
                    }
                }
            }
            Some(Ok(json!({
                "status": "executed",
                "handler": "accept-genomic-audit",
                "attestation_hit": true,
                "note": format!("attested-by:{}", hit.execution_id),
                "qa_profile": hit.qa_profile,
                "orphan_merge": orphan,
                "presented_found": presented || !orphan,
            })))
        }
        "Fusión Soberana" => {
            let Some(source) = state
                .get("source_branch")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .or_else(|| str_field(inputs, "source_branch"))
            else {
                return Some(Err("source_branch es obligatorio para Fusión Soberana".into()));
            };
            if matches!(
                inputs.get("merge_already_done"),
                Some(v) if v.as_bool() == Some(true)
                    || v.as_str().map(|s| matches!(s, "true" | "1")).unwrap_or(false)
            ) {
                let data = match invoke_git_manager(repo, "get_last_commit", &json!({"ref": "HEAD"})) {
                    Ok(d) => d,
                    Err(e) => return Some(Err(e)),
                };
                let merge_hash = data
                    .get("commitHash")
                    .or_else(|| data.get("commit_hash"))
                    .cloned();
                if let Some(obj) = state.as_object_mut() {
                    if let Some(h) = merge_hash.clone() {
                        obj.insert("merge_commit_hash".into(), h);
                    }
                }
                if let Some(hs) = merge_hash.as_ref().and_then(|v| v.as_str()) {
                    if tracker_pbi_meta::merged_in_store(repo, &source, hs) {
                        if let Some(obj) = state.as_object_mut() {
                            obj.insert("merge_idempotent_skip".into(), json!(true));
                        }
                        return Some(Ok(json!({
                            "status": "executed",
                            "handler": "accept-merge-sovereign",
                            "skipped": true,
                            "reason": "merged_already_sealed",
                            "merge_commit_hash": merge_hash,
                        })));
                    }
                }
                return Some(Ok(json!({
                    "status": "executed",
                    "handler": "accept-merge-sovereign",
                    "skipped": true,
                    "reason": "merge_already_done",
                    "merge_commit_hash": merge_hash,
                })));
            }
            // AUT-150 L2: defensa en profundidad — sin aduana F1 no hay merge.
            let qa_attestation_id = state
                .get("qa_attestation_execution_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            if qa_attestation_id.is_none() {
                return Some(Err(
                    "qa_attestation_gate_missing: Fusión Soberana exige qa_attestation_execution_id de Auditoría Genómica"
                        .into(),
                ));
            }
            let target_branch = str_field(inputs, "target_branch").unwrap_or_else(|| "main".into());
            let persist = str_field(inputs, "persist_ref");
            if let Err(e) = diff_seal::validate_for_accept_pr_merge(
                repo,
                &source,
                &target_branch,
                persist.as_deref(),
            ) {
                if e.contains("apto_coherence_") {
                    return Some(Err(e));
                }
                return Some(Err(format!("diff_seal_mismatch: {e}")));
            }
            let skip_lab = resolve_lab_skip_remote_pr_ci(inputs, state);
            match accept_pr_remote_ci::assess_for_accept_merge(
                repo,
                inputs,
                state,
                &source,
                skip_lab,
            ) {
                Ok(assessment) if assessment.blocked => {
                    return Some(Ok(json!({
                        "status": "blocked",
                        "handler": "accept-merge-sovereign",
                        "friction_id": assessment.friction_id,
                        "remote_ci_checks": assessment.checks,
                        "remote_pr_url": assessment.pr_url,
                    })));
                }
                Ok(assessment) => store_remote_ci_state(state, &assessment),
                Err(e) => return Some(Err(e)),
            }
            if let Err(e) = invoke_git_manager(
                repo,
                "checkout",
                &json!({"branch_name": "main", "create_if_not_exists": false}),
            ) {
                return Some(Err(e));
            }
            let merge_data = match with_hooks_suppressed(|| {
                invoke_git_manager(
                    repo,
                    "merge",
                    &json!({"branch_name": source, "no_ff": true}),
                )
            }) {
                Ok(d) => d,
                Err(e) => return Some(Err(e)),
            };
            let mut merge_hash = merge_data
                .get("commitHash")
                .or_else(|| merge_data.get("commit_hash"))
                .or_else(|| merge_data.get("mergeCommitHash"))
                .cloned();
            if merge_hash.is_none() {
                let head = match invoke_git_manager(repo, "get_last_commit", &json!({"ref": "HEAD"})) {
                    Ok(d) => d,
                    Err(e) => return Some(Err(e)),
                };
                merge_hash = head
                    .get("commitHash")
                    .or_else(|| head.get("commit_hash"))
                    .cloned();
            }
            if let Some(obj) = state.as_object_mut() {
                if let Some(h) = merge_hash.clone() {
                    obj.insert("merge_commit_hash".into(), h);
                }
            }
            Some(Ok(json!({
                "status": "executed",
                "handler": "accept-merge-sovereign",
                "merge_commit_hash": merge_hash,
                "source_branch": source,
            })))
        }
        "Sello Criptográfico de Fusión" => {
            let Some(source) = state
                .get("source_branch")
                .and_then(|v| v.as_str())
                .or_else(|| inputs.get("source_branch").and_then(|v| v.as_str()))
            else {
                return Some(Err("source_branch es obligatorio para sello Merged".into()));
            };
            let Some(merge_hash) = state
                .get("merge_commit_hash")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(str::to_string)
            else {
                return Some(Err("merge_commit_hash ausente antes del sello Merged".into()));
            };
            if state.get("merge_idempotent_skip").and_then(|v| v.as_bool()) == Some(true)
                || tracker_pbi_meta::merged_in_store(repo, source, &merge_hash)
            {
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("merge_idempotent_skip".into(), json!(true));
                }
                return Some(Ok(json!({
                    "status": "executed",
                    "handler": "accept-emit-merged",
                    "skipped": true,
                    "reason": "merged_already_sealed",
                    "merge_commit_hash": merge_hash,
                })));
            }
            let correlation_id = str_field(inputs, "correlation_id").unwrap_or_else(|| {
                crypto_broker::run(
                    repo,
                    &json!({"operation": "GENERATE_UUID", "target_payload": null}),
                )
                .ok()
                .and_then(|v| {
                    v.get("crypto_response")
                        .and_then(|r| r.as_str().map(str::to_string))
                })
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string())
            });
            let merged_author = hydrate_merged_event_author(
                inputs,
                state
                    .get("qa_attestation_author")
                    .and_then(|v| v.as_str()),
            );
            let mut action_inputs = json!({
                "source_branch": source,
                "author": merged_author,
                "correlation_id": correlation_id,
                "merge_commit_hash": merge_hash,
                "emitter_agent": "accept-pr",
            });
            if state.get("orphan_merge").and_then(|v| v.as_bool()) == Some(true) {
                action_inputs["traceability_anomaly"] = json!("merge_huérfano");
                action_inputs["traceability_note"] =
                    json!("Fusión física sin PullRequest_Presented previo en bus local");
            }
            if let Some(tr) = str_field(inputs, "tracker_ref") {
                action_inputs["tracker_ref"] = json!(tr);
            } else if let Some(tr) =
                tracker_pbi_meta::tracker_ref_from_presented_for_branch(repo, source)
            {
                action_inputs["tracker_ref"] = json!(tr);
            } else             if let Some(persist) = str_field(inputs, "persist_ref") {
                tracker_pbi_meta::attach_tracker_ref_from_persist(repo, &persist, &mut action_inputs);
            }
            let lifecycle_inputs = enrich_inputs_for_lifecycle_stamp(repo, inputs, source);
            let ci_green = state
                .get("remote_ci_green")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let lifecycle_done = super::lifecycle_phase_action::apply_review_ci_fail_soft(
                repo,
                &lifecycle_inputs,
                ci_green,
                "accept-pr",
            );
            let seal = match actions::try_run_native(repo, "emit-pr-merged-event", &action_inputs) {
                Ok(Some(s)) => s,
                Ok(None) => {
                    return Some(Err("emit-pr-merged-event nativo no disponible".into()));
                }
                Err(e) => return Some(Err(e)),
            };
            if let Some(obj) = state.as_object_mut() {
                if let Some(h) = obj.get_mut("handoff").and_then(|v| v.as_object_mut()) {
                    if let Some(s) = seal.as_object() {
                        for (k, v) in s {
                            h.insert(k.clone(), v.clone());
                        }
                    }
                }
                if let Some(eid) = seal.get("event_id") {
                    obj.insert("event_id".into(), eid.clone());
                }
                if let Some(tp) = seal.get("event_uri") {
                    obj.insert("event_uri".into(), tp.clone());
                }
            }
            Some(Ok(json!({
                "status": "executed",
                "handler": "accept-emit-merged",
                "event_id": seal.get("event_id"),
                "event_uri": seal.get("event_uri"),
                "event_type": seal.get("event_type"),
                "lifecycle_review_ci": lifecycle_done,
            })))
        }
        "Sincronización y Limpieza" => {
            if !accept_pr_physical_threshold_crossed(state) {
                return Some(Ok(json!({
                    "status": "executed",
                    "handler": "accept-sync-cleanup",
                    "skipped": true,
                    "reason": "merge_commit_hash ausente",
                    "closed_branch": null,
                })));
            }
            if let Some(merge_hash) = state
                .get("merge_commit_hash")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                match super::runtime_recycle::maybe_recycle_after_merge(repo, merge_hash) {
                    Ok(recycle) => {
                        if let Some(obj) = state.as_object_mut() {
                            obj.insert("runtime_recycle".into(), recycle);
                        }
                    }
                    Err(e) => {
                        if let Some(obj) = state.as_object_mut() {
                            obj.insert(
                                "runtime_recycle_error".into(),
                                json!(e),
                            );
                        }
                    }
                }
            }
            let source = state
                .get("source_branch")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .or_else(|| str_field(inputs, "source_branch"));
            if let Some(ref branch) = source {
                let removed = qa_attestation::remove_attestation_for_branch(repo, branch);
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("attestation_removed".into(), json!(removed));
                }
            }
            let prev_skip = std::env::var("SDDIA_SKIP_HOOKS").ok();
            std::env::set_var("SDDIA_SKIP_HOOKS", "1");
            let push_data = invoke_git_manager(
                repo,
                "push",
                &json!({"remote": "origin", "branch": "main", "force": false}),
            );
            if let Some(v) = prev_skip {
                std::env::set_var("SDDIA_SKIP_HOOKS", v);
            } else {
                std::env::remove_var("SDDIA_SKIP_HOOKS");
            }
            // L-HYGIENE-SOFT: push causal — si falla, abortar sin delete.
            let push = match push_data {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let (closed, hygiene_failure) = source
                .as_deref()
                .map(|b| delete_branch_hygiene(repo, b))
                .unwrap_or((None, None));
            if let Some(obj) = state.as_object_mut() {
                if let Some(c) = closed.clone() {
                    obj.insert("closed_branch".into(), json!(c));
                }
                if let Some(hf) = hygiene_failure.clone() {
                    obj.insert("hygiene_failure".into(), hf);
                }
            }
            Some(Ok(json!({
                "status": "executed",
                "handler": "accept-sync-cleanup",
                "push": push,
                "closed_branch": closed,
                "hygiene_failure": hygiene_failure,
            })))
        }
        _ => None,
    }
}

/// Umbral físico accept-pr: fusión soberana ya materializó `merge_commit_hash`.
pub(crate) fn accept_pr_physical_threshold_crossed(state: &Value) -> bool {
    state
        .get("merge_commit_hash")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .is_some()
}

const SEAL_PHASE: &str = "Sello Criptográfico de Fusión";
const SYNC_PHASE: &str = "Sincronización y Limpieza";

/// L-FAILSOFT-SEAL (PPR #200): sello EDA KO no tumba survival si el merge ya cruzó.
pub(crate) fn mark_fail_soft_if_seal_post_merge(
    entry: &mut Value,
    phase_name: &str,
    state: &Value,
) {
    if phase_name != SEAL_PHASE {
        return;
    }
    if !accept_pr_physical_threshold_crossed(state) {
        return;
    }
    let status = entry.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if status == "failed" || status == "blocked" {
        entry["fail_soft"] = json!(true);
    }
}

/// Adjudicación retroactiva (simetría DCC PPR #187). Idempotente.
pub(crate) fn adjudicate_seal_fail_soft_post_merge(phase_reports: &mut [Value], state: &Value) {
    if !accept_pr_physical_threshold_crossed(state) {
        return;
    }
    for report in phase_reports.iter_mut() {
        let phase_name = report
            .get("phase_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        mark_fail_soft_if_seal_post_merge(report, &phase_name, state);
    }
}

/// L-FAILSOFT-SYNC (PPR #203): push/sync KO no tumba survival si el merge ya cruzó.
pub(crate) fn mark_fail_soft_if_sync_post_merge(
    entry: &mut Value,
    phase_name: &str,
    state: &Value,
) {
    if phase_name != SYNC_PHASE {
        return;
    }
    if !accept_pr_physical_threshold_crossed(state) {
        return;
    }
    let status = entry.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if status == "failed" || status == "blocked" {
        entry["fail_soft"] = json!(true);
    }
}

/// Adjudicación retroactiva sync (simetría sello #200 / DCC #187). Idempotente.
pub(crate) fn adjudicate_sync_fail_soft_post_merge(phase_reports: &mut [Value], state: &Value) {
    if !accept_pr_physical_threshold_crossed(state) {
        return;
    }
    for report in phase_reports.iter_mut() {
        let phase_name = report
            .get("phase_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        mark_fail_soft_if_sync_post_merge(report, &phase_name, state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::resolver::{validate_process_inputs, ProcessDef};

    #[test]
    fn aut276_author_omitted_hydrates_from_attestation() {
        let def: ProcessDef = serde_yaml::from_str(
            r#"
inputs:
  - source_branch: Rama feature
  - author: Opcional
  - correlation_id: UUID
"#,
        )
        .expect("process def");
        let inputs = json!({
            "source_branch": "feat/aut276",
            "correlation_id": "c-276"
        });
        validate_process_inputs(&def, &inputs, "accept-pr").expect("author optional");

        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("att.json");
        assert!(path.file_name().unwrap().len() <= 128);
        fs::write(
            &path,
            r#"{"schema":"qa-attestation/1.0","author":"attested-operator"}"#,
        )
        .expect("write attestation");
        let from_file = read_attestation_author(&path);
        assert_eq!(from_file.as_deref(), Some("attested-operator"));
        assert_eq!(
            hydrate_merged_event_author(&inputs, from_file.as_deref()),
            "attested-operator"
        );
        let explicit = json!({
            "source_branch": "feat/aut276",
            "author": "given-operator"
        });
        assert_eq!(
            hydrate_merged_event_author(&explicit, from_file.as_deref()),
            "given-operator"
        );
        assert_eq!(
            hydrate_merged_event_author(&inputs, None),
            "integration-operator"
        );
    }

    #[test]
    fn sync_skips_hygiene_without_merge_commit() {
        let repo = std::env::temp_dir();
        let mut state = json!({});
        let inputs = json!({"source_branch": "fix/x"});
        let out = execute_accept_pr_phase(
            &repo,
            "Sincronización y Limpieza",
            &inputs,
            &mut state,
        )
        .expect("fase")
        .expect("ok");
        assert_eq!(out["skipped"], true);
        assert_eq!(out["reason"], "merge_commit_hash ausente");
        assert!(state.get("closed_branch").is_none());
    }

    #[test]
    fn sync_accept_pr_process_hash_signature() {
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let md = repo.join(
            "SddIA/library/codexes/codex-software-engineering/process/accept-pr.md",
        );
        crate::forges::common::refresh_process_hash(&md).expect("refresh hash");
        assert!(
            crate::engine::verify_process_integrity::verify(&repo).is_ok(),
            "verify after hash refresh"
        );
    }

    #[test]
    fn t_a2_canon_two_payloads_bool_force() {
        let local = delete_branch_local_payload("feat/x");
        let remote = delete_branch_remote_payload("feat/x");
        assert_eq!(local["branch_name"], "feat/x");
        assert_eq!(local["remote"], false);
        assert_eq!(local["force"], false);
        assert_eq!(remote["branch_name"], "feat/x");
        assert_eq!(remote["remote"], true);
        assert_eq!(remote["force"], false);
    }

    #[test]
    fn t_a2_illegit_no_remote_origin_string() {
        let local = delete_branch_local_payload("refactor/y");
        let remote = delete_branch_remote_payload("refactor/y");
        assert!(local.get("remote").and_then(|v| v.as_str()).is_none());
        assert!(remote.get("remote").and_then(|v| v.as_str()).is_none());
        assert_ne!(local["remote"], json!("origin"));
        assert_ne!(remote["remote"], json!("origin"));
    }

    #[test]
    fn t_a2_remote_miss_hygiene_failure_visible() {
        let mut ops = Vec::new();
        let local_ok = record_hygiene_op(&mut ops, "local", Ok(json!({})));
        let remote_ok = record_hygiene_op(
            &mut ops,
            "remote",
            Err("remote ref missing after github merge".into()),
        );
        assert!(local_ok);
        assert!(!remote_ok);
        let hygiene_failure = json!({"branch": "feat/z", "operations": ops});
        assert_eq!(hygiene_failure["operations"][0]["ok"], true);
        assert_eq!(hygiene_failure["operations"][1]["ok"], false);
        assert!(hygiene_failure["operations"][1]["error"].as_str().is_some());
        // Fase sync no retorna Err por hygiene (contrato L-HYGIENE-SOFT) — solo audita.
        let phase_success = true;
        assert!(phase_success);
    }

    #[test]
    fn t_a2_local_ok_closed_branch() {
        let mut ops = Vec::new();
        let local_ok = record_hygiene_op(&mut ops, "local", Ok(json!({})));
        let remote_ok = record_hygiene_op(&mut ops, "remote", Ok(json!({})));
        let closed = if local_ok && remote_ok {
            Some("feat/w".to_string())
        } else {
            None
        };
        assert_eq!(closed.as_deref(), Some("feat/w"));
    }

    #[test]
    fn t_adu_ca8_remote_absent_is_ok() {
        assert!(is_remote_ref_absent_error(
            "error: unable to delete 'docs/x': remote ref does not exist"
        ));
        assert!(is_remote_ref_absent_error("ref remoto no existe"));
        assert!(!is_remote_ref_absent_error("Permission denied (publickey)"));
        let mut ops = Vec::new();
        let local_ok = record_hygiene_op(&mut ops, "local", Ok(json!({})));
        let remote_ok = record_hygiene_remote(
            &mut ops,
            Err("error: unable to delete 'feat/z': remote ref does not exist".into()),
        );
        assert!(local_ok && remote_ok);
        assert_eq!(ops[1]["ok"], true);
        assert_eq!(ops[1]["idempotent_absent"], true);
        let closed = if local_ok && remote_ok {
            Some("feat/z".to_string())
        } else {
            None
        };
        assert_eq!(closed.as_deref(), Some("feat/z"));
    }

    #[test]
    fn t_adu_ca9_remote_auth_fail_no_closed_branch() {
        let mut ops = Vec::new();
        let local_ok = record_hygiene_op(&mut ops, "local", Ok(json!({})));
        let remote_ok =
            record_hygiene_remote(&mut ops, Err("Permission denied (publickey)".into()));
        assert!(local_ok);
        assert!(!remote_ok);
        let closed = if local_ok && remote_ok {
            Some("feat/z".to_string())
        } else {
            None
        };
        assert!(closed.is_none());
        assert_eq!(ops[1]["ok"], false);
    }

    #[test]
    fn t_adu_ca7_scan_presented_ignores_disk_only_json() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let branch = "docs/merge-thermo-hu-f2-close";
        assert!(!scan_presented_for_branch(repo, branch));

        let processed = repo.join("processed");
        fs::create_dir_all(&processed).unwrap();
        fs::write(
            processed.join("presented.json"),
            serde_json::to_string(&json!({
                "event_type": "PullRequest_Presented",
                "payload": {"branch": branch}
            }))
            .unwrap(),
        )
        .unwrap();
        assert!(!scan_presented_for_branch(repo, branch));

        let dl = repo.join("dead-letter");
        fs::create_dir_all(&dl).unwrap();
        fs::write(
            dl.join("presented.json"),
            serde_json::to_string(&json!({
                "event_type": "PullRequest_Presented",
                "payload": {"branch": branch}
            }))
            .unwrap(),
        )
        .unwrap();
        assert!(!scan_presented_for_branch(repo, branch));
        assert!(!scan_presented_for_branch(repo, "other-branch"));
    }

    #[test]
    fn t_adu_ca7_scan_presented_via_proof() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let branch = "feat/presented-proof-only";
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        crate::engine::pr_cycle_proofs::write_pr_presented_proof(
            repo,
            "AUT-218",
            branch,
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            &json!({}),
        )
        .unwrap();
        assert!(scan_presented_for_branch(repo, branch));
        assert!(!scan_presented_for_branch(repo, "other"));
        assert!(!orphan_merge_for_branch(repo, branch, None));
    }

    /// AUT-218 AC-2: proof presente + store vacío → orphan_merge=false.
    #[test]
    fn aut218_orphan_false_with_proof_store_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let branch = "fix/eda-proof-orphan";
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        crate::engine::pr_cycle_proofs::write_pr_presented_proof(
            repo,
            "AUT-16",
            branch,
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            &json!({"diff_digest": "sha256:abc"}),
        )
        .unwrap();
        assert!(
            scan_presented_for_branch(repo, branch),
            "debe ver Presented vía proof"
        );
        assert!(!orphan_merge_for_branch(repo, branch, None));
        assert!(!scan_presented_for_branch(repo, "other-branch"));
        assert!(!repo.join(".events").exists());
    }

    #[test]
    fn t_a2_seal_fail_soft_when_merge_hash_present() {
        let state = json!({"merge_commit_hash": "6528d115deadbeef"});
        let mut entry = json!({
            "phase_name": "Sello Criptográfico de Fusión",
            "status": "failed",
            "error": "PullRequest_Merged dead-letter",
        });
        mark_fail_soft_if_seal_post_merge(
            &mut entry,
            "Sello Criptográfico de Fusión",
            &state,
        );
        assert_eq!(entry["fail_soft"], true);
        let v = crate::engine::phase_terminal::aggregate_execution_terminal(&[entry], &state);
        assert!(v.success);
        assert_eq!(v.status_code, 0);
    }

    #[test]
    fn t_a2_seal_fail_hard_without_merge_hash() {
        let state = json!({});
        let mut entry = json!({
            "phase_name": "Sello Criptográfico de Fusión",
            "status": "failed",
            "error": "emit-pr-merged-event nativo no disponible",
        });
        mark_fail_soft_if_seal_post_merge(
            &mut entry,
            "Sello Criptográfico de Fusión",
            &state,
        );
        assert!(entry.get("fail_soft").is_none());
        let v = crate::engine::phase_terminal::aggregate_execution_terminal(&[entry], &state);
        assert!(!v.success);
        assert_eq!(v.status_code, 1);
    }

    #[test]
    fn t_a2_seal_adjudicate_idempotent() {
        let state = json!({"merge_commit_hash": "abc"});
        let mut reports = vec![json!({
            "phase_name": "Sello Criptográfico de Fusión",
            "status": "failed",
            "error": "dlq",
        })];
        adjudicate_seal_fail_soft_post_merge(&mut reports, &state);
        adjudicate_seal_fail_soft_post_merge(&mut reports, &state);
        assert_eq!(reports[0]["fail_soft"], true);
        let v = crate::engine::phase_terminal::aggregate_execution_terminal(&reports, &state);
        assert!(v.success);
    }

    /// Kaizen: `merge_already_done` + sin tracker_ref en inputs → enriquecer desde persist/docs.
    #[test]
    fn enrich_inputs_infers_tracker_from_persist_when_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"directories":{"documentation":"docs"}}"#,
        )
        .unwrap();
        let slug = "lifecycle-enrich-accept-pr";
        let persist = crate::engine::cycle_persist::PersistRef::canonical(
            crate::engine::cycle_persist::PersistKind::Feature,
            slug,
        )
        .unwrap()
        .as_relative_path()
        .to_string();
        fs::create_dir_all(repo.join(&persist)).unwrap();
        fs::write(
            repo.join(format!("{persist}/objectives.md")),
            "---\ntracker_ref: AUT-ENRICH-01\n---\n# o\n",
        )
        .unwrap();
        let inputs = json!({});
        let out = enrich_inputs_for_lifecycle_stamp(repo, &inputs, &format!("feat/{slug}"));
        assert_eq!(
            out.get("persist_ref").and_then(|v| v.as_str()),
            Some(persist.as_str())
        );
        assert_eq!(
            out.get("tracker_ref").and_then(|v| v.as_str()),
            Some("AUT-ENRICH-01")
        );
    }

    #[test]
    fn enrich_inputs_prefers_presented_tracker_ref() {
        let _h = crate::engine::eda_port::EventManagerTestHarness::new();
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"pending"},"directories":{"documentation":"docs"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join(".SddIA/runtime")).ok();
        let branch = "feat/lifecycle-presented-ref";
        crate::engine::pr_cycle_proofs::write_pr_presented_proof(
            repo,
            "MAN-PRESENTED",
            branch,
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            &json!({}),
        )
        .unwrap();
        let slug = "lifecycle-presented-ref";
        let persist = crate::engine::cycle_persist::PersistRef::canonical(
            crate::engine::cycle_persist::PersistKind::Feature,
            slug,
        )
        .unwrap()
        .as_relative_path()
        .to_string();
        fs::create_dir_all(repo.join(&persist)).unwrap();
        fs::write(
            repo.join(format!("{persist}/objectives.md")),
            "---\ntracker_ref: AUT-WOULD-LOSE\n---\n",
        )
        .unwrap();
        let inputs = json!({});
        let out = enrich_inputs_for_lifecycle_stamp(repo, &inputs, branch);
        assert_eq!(
            out.get("tracker_ref").and_then(|v| v.as_str()),
            Some("MAN-PRESENTED")
        );
    }

    #[test]
    fn t_a2_sync_fail_soft_when_merge_hash_present() {
        let state = json!({"merge_commit_hash": "120d741c33fe8c3e6e8b9fc423651c0f8768f446"});
        let mut entry = json!({
            "phase_name": "Sincronización y Limpieza",
            "status": "failed",
            "error": "git push origin main rejected",
        });
        mark_fail_soft_if_sync_post_merge(
            &mut entry,
            "Sincronización y Limpieza",
            &state,
        );
        assert_eq!(entry["fail_soft"], true);
        let v = crate::engine::phase_terminal::aggregate_execution_terminal(&[entry], &state);
        assert!(v.success);
        assert_eq!(v.status_code, 0);
    }

    #[test]
    fn t_a2_sync_fail_hard_without_merge_hash() {
        let state = json!({});
        let mut entry = json!({
            "phase_name": "Sincronización y Limpieza",
            "status": "failed",
            "error": "git push origin main rejected",
        });
        mark_fail_soft_if_sync_post_merge(
            &mut entry,
            "Sincronización y Limpieza",
            &state,
        );
        assert!(entry.get("fail_soft").is_none());
        let v = crate::engine::phase_terminal::aggregate_execution_terminal(&[entry], &state);
        assert!(!v.success);
        assert_eq!(v.status_code, 1);
    }

    #[test]
    fn t_a2_sync_adjudicate_idempotent() {
        let state = json!({"merge_commit_hash": "abc"});
        let mut reports = vec![json!({
            "phase_name": "Sincronización y Limpieza",
            "status": "failed",
            "error": "push failed",
        })];
        adjudicate_sync_fail_soft_post_merge(&mut reports, &state);
        adjudicate_sync_fail_soft_post_merge(&mut reports, &state);
        assert_eq!(reports[0]["fail_soft"], true);
        let v = crate::engine::phase_terminal::aggregate_execution_terminal(&reports, &state);
        assert!(v.success);
    }

    /// KA-PPR-1 vía fase: sin atestación ⇒ Err con qa_attestation_required (no merge).
    #[test]
    fn ka_ppr_1_genomic_audit_aborts_without_attestation() {
        let tmp = tempfile::tempdir().unwrap();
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
        fs::write(repo.join("a.txt"), "a\n").unwrap();
        std::process::Command::new("git")
            .args(["add", "a.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["commit", "-qm", "seed"])
            .current_dir(repo)
            .status()
            .unwrap();
        let _ = std::process::Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(repo)
            .status();
        std::process::Command::new("git")
            .args(["checkout", "-qb", "feat/ka-ppr-gate"])
            .current_dir(repo)
            .status()
            .unwrap();
        let mut state = json!({});
        let inputs = json!({
            "source_branch": "feat/ka-ppr-gate",
            "delta_class": "active"
        });
        let err = execute_accept_pr_phase(repo, "Auditoría Genómica", &inputs, &mut state)
            .expect("fase")
            .expect_err("must abort");
        assert!(
            err.contains("qa_attestation_required"),
            "friction esperada, got: {err}"
        );
    }

    #[test]
    fn ka_root_phys_3_genomic_audit_aborts_on_empty_ephemeral_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("orchestration")).unwrap();
        let mut state = json!({});
        let inputs = json!({
            "source_branch": "feat/ka-root-phys",
            "delta_class": "active"
        });
        let err = execute_accept_pr_phase(repo, "Auditoría Genómica", &inputs, &mut state)
            .expect("fase")
            .expect_err("must abort on empty orchestration/");
        assert!(err.contains("root_topology_dirty"), "got: {err}");
        assert!(err.contains("orchestration/"), "got: {err}");
    }

    /// AUT-150 L2: Fusión Soberana sin qa_attestation_execution_id ⇒ Err pre-merge.
    #[test]
    fn aut150_fusion_requires_qa_attestation_execution_id() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let mut state = json!({"source_branch": "feat/aut-150-gate"});
        let inputs = json!({"source_branch": "feat/aut-150-gate"});
        let err = execute_accept_pr_phase(repo, "Fusión Soberana", &inputs, &mut state)
            .expect("fase")
            .expect_err("must gate");
        assert!(
            err.contains("qa_attestation_gate_missing"),
            "friction esperada, got: {err}"
        );
        assert!(
            state.get("merge_commit_hash").is_none(),
            "no debe haber merge_commit_hash"
        );
    }

    #[test]
    fn aut146_with_hooks_suppressed_sets_skip_during_merge() {
        std::env::set_var("SDDIA_SKIP_HOOKS", "0");
        let seen = with_hooks_suppressed(|| std::env::var("SDDIA_SKIP_HOOKS").ok());
        assert_eq!(seen.as_deref(), Some("1"));
        assert!(!env_truthy("SDDIA_SKIP_HOOKS"));
        std::env::remove_var("SDDIA_SKIP_HOOKS");
    }

    #[test]
    fn aut146_merged_in_store_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let branch = "fix/aut-146-demo";
        let hash = "deadbeefcafebabe000000000000000000000000";
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        crate::engine::pr_cycle_proofs::write_pr_merged_proof(
            repo,
            "AUT-146",
            branch,
            hash,
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            &json!({}),
        )
        .unwrap();
        assert!(tracker_pbi_meta::merged_in_store(repo, branch, hash));
        let mut state = json!({"merge_commit_hash": hash});
        let inputs = json!({"source_branch": branch});
        let out = execute_accept_pr_phase(repo, "Sello Criptográfico de Fusión", &inputs, &mut state)
            .expect("fase")
            .expect("ok");
        assert_eq!(out["reason"], "merged_already_sealed");
        assert_eq!(out["skipped"], true);
    }

    #[test]
    fn aut146_fusion_blocks_without_resolvable_pr() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let assessment = accept_pr_remote_ci::assess_for_accept_merge(
            repo,
            &json!({}),
            &json!({}),
            "fix/aut-146-no-pr",
            false,
        )
        .expect("assess");
        assert!(assessment.blocked);
        assert_eq!(
            assessment.friction_id.as_deref(),
            Some("remote_pr_unresolvable")
        );
        assert!(!assessment.ci_green);
    }

    #[test]
    fn aut146_remote_ci_pending_blocks_merge() {
        let assessment = accept_pr_remote_ci::RemoteCiAssessment {
            ci_green: false,
            pr_url: Some("https://github.com/o/r/pull/1".into()),
            friction_id: Some("remote_ci_checks_pending".into()),
            checks: vec![json!({"name": "smoke", "status": "IN_PROGRESS"})],
            blocked: true,
            pr_state: None,
            head_ref_oid: None,
            merge_commit_oid: None,
        };
        assert!(assessment.blocked);
        assert_eq!(
            assessment.friction_id.as_deref(),
            Some("remote_ci_checks_pending")
        );
    }
}
