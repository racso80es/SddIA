//! Inicialización de espacio de trabajo (git-manager + objectives.md).

use super::capsules::skill_git_invoke_for;
use super::cycle_persist::{PersistKind, PersistRef, RepoArtifactFs};
use sw_cycle_persist::ops::{
    classify_cycle_persist_env, extract_criteria, GenesisSchema, resolve_genesis_schema_from, wire_objectives_relative,
    workspace_apply_v2_keys,
};
use super::domain_profile::resolve_execution_profile;
use super::execution_registry::resume_requested;
use super::project_binding::{self, DeliveryMode};
use super::git_porcelain;
use super::workspace::load_paths_config;
use chrono::Utc;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

fn workspace_task_name(inputs: &Value) -> Option<String> {
    for key in ["feature_name", "fix_name", "refactor_name"] {
        if let Some(v) = inputs.get(key).and_then(|x| x.as_str()) {
            let t = v.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    if let Some(branch) = inputs.get("branch_name").and_then(|v| v.as_str()) {
        let b = branch.trim();
        if let Some((prefix, slug)) = b.split_once('/') {
            if matches!(prefix, "feat" | "feature" | "fix" | "refactor") && !slug.trim().is_empty()
            {
                return Some(slug.trim().to_string());
            }
        }
    }
    None
}

fn has_work_branch_prefix(branch: &str) -> bool {
    ["feat/", "feature/", "fix/", "refactor/"]
        .iter()
        .any(|p| branch.starts_with(p))
}

fn default_branch_prefix(process_label: &str) -> &'static str {
    match process_label {
        "bug-fix" => "fix",
        "refactorization" => "refactor",
        _ => "feat",
    }
}

/// Conserva feat/fix/refactor si ya vienen; si no, aplica el default del proceso.
fn canonicalize_branch_name(branch_name: String, process_label: &str, task_name: &str) -> String {
    if has_work_branch_prefix(&branch_name) {
        return branch_name;
    }
    format!("{}/{task_name}", default_branch_prefix(process_label))
}

fn workspace_process_label(inputs: &Value, branch_name: &str, process_name: &str) -> String {
    if let Some(l) = inputs.get("process_label").and_then(|v| v.as_str()) {
        if !l.trim().is_empty() {
            return l.trim().to_string();
        }
    }
    if process_name == "refactorization"
        || inputs.get("source_process").and_then(|v| v.as_str()) == Some("refactorization")
    {
        return "refactorization".into();
    }
    if process_name == "bug-fix"
        || inputs.get("source_process").and_then(|v| v.as_str()) == Some("bug-fix")
        || branch_name.starts_with("fix/")
    {
        return "bug-fix".into();
    }
    "feature".into()
}

fn env_truthy(key: &str) -> bool {
    std::env::var(key)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

fn git_pull_divergence_soft_fail(err: &str) -> bool {
    let e = err.to_lowercase();
    e.contains("reconciliar")
        || e.contains("diverg")
        || e.contains("diverged")
        || e.contains("non-fast-forward")
}

fn pull_base_step(
    repo: &Path,
    git_root: &Path,
    base_branch: &str,
    git_steps: &mut Vec<Value>,
) -> Result<(), String> {
    let pull = skill_git_invoke_for(
        repo,
        git_root,
        "pull",
        &json!({"remote": "origin", "branch": base_branch}),
    );
    match pull {
        Ok(r) => git_steps.push(json!({"op": "pull_base", "result": r})),
        Err(e) if env_truthy("SDDIA_LAB_ALLOW_DIRTY") && git_pull_divergence_soft_fail(&e) => {
            git_steps.push(json!({
                "op": "pull_base",
                "result": {
                    "skipped": true,
                    "reason": "pull_diverged_lab_allow_dirty",
                    "error": e,
                }
            }));
        }
        Err(e) => return Err(e),
    }
    Ok(())
}

/// Misión destilada: no volcar YAML+cuerpo del PBI (F7).
fn distill_mission(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let (fm, after) = if trimmed.starts_with("---") {
        let rest = trimmed.strip_prefix("---").unwrap_or(trimmed);
        if let Some(idx) = rest.find("\n---") {
            let fm = rest[..idx].trim();
            let after = rest[idx + 4..].trim();
            (Some(fm), after)
        } else {
            (None, trimmed)
        }
    } else {
        (None, trimmed)
    };
    let doc_id = fm.and_then(|block| {
        block.lines().find_map(|l| {
            l.trim()
                .strip_prefix("document_id:")
                .map(|s| s.trim().trim_matches('"').to_string())
                .filter(|s| !s.is_empty())
        })
    });
    let title = after.lines().find_map(|l| {
        l.trim()
            .strip_prefix("# ")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    });
    let para: String = after
        .lines()
        .skip_while(|l| {
            let t = l.trim();
            t.is_empty()
                || t.starts_with('#')
                || t.starts_with('|')
                || t.starts_with('>')
                || t.starts_with('-')
        })
        .take_while(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let para_cut: String = para.chars().take(400).collect();
    let mut out = String::new();
    if let Some(t) = title {
        out.push_str(&t);
        out.push('\n');
    }
    if let Some(d) = doc_id {
        out.push_str("document_id: ");
        out.push_str(&d);
        out.push('\n');
    }
    if !para_cut.is_empty() {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&para_cut);
    }
    let distilled = out.trim().to_string();
    if distilled.is_empty() {
        trimmed.chars().take(400).collect()
    } else {
        distilled
    }
}

fn path_in_scope(
    path: &str,
    persist_ref: &str,
    pbi_ref: Option<&str>,
    tracker_ref: Option<&str>,
    audits_path: Option<&str>,
) -> bool {
    let norm = path.trim_start_matches("./");
    let persist = persist_ref.trim_start_matches("./");
    if norm == persist || norm.starts_with(&format!("{}/", persist)) {
        return true;
    }
    // `git status` puede listar un directorio padre (`docs`) al crear bajo `persist_ref`.
    if persist.starts_with(&format!("{}/", norm)) || persist == norm {
        return true;
    }
    if let Some(pbi) = pbi_ref {
        if norm == pbi.trim_start_matches("./") {
            return true;
        }
    }
    if let (Some(tr), Some(ap)) = (tracker_ref, audits_path) {
        let ap = ap.trim_start_matches("./").trim_end_matches('/');
        let audit_rel = format!("{ap}/{tr}.md");
        if norm == audit_rel {
            return true;
        }
    }
    if matches!(
        norm,
        ".SddIA/state/active-executions.json"
            | ".SddIA/state/active-executions.json.tmp"
            | ".SddIA/state/active-executions.lock"
    ) {
        return true;
    }
    // AUT-290: tmp único `active-executions.<uuid>.tmp` junto al índice.
    if norm.starts_with(".SddIA/state/active-executions.") && norm.ends_with(".tmp") {
        return true;
    }
    // AUT-246: configuración local de IDE (solo untracked habitual); no abre bypass a tracked fuera de alcance.
    if norm == ".vscode" || norm.starts_with(".vscode/") {
        return true;
    }
    // AUT-354: peaje `Raw_Execution_Finished` de `skill_git_invoke` anidado (familias fractales + bus local).
    if norm == ".SddIA" {
        return true;
    }
    if norm.starts_with(".SddIA/") {
        return true;
    }
    for fam in ["telemetry", "orchestration", "domain", "progress"] {
        if norm == fam || norm.starts_with(&format!("{fam}/")) {
            return true;
        }
    }
    false
}

fn current_branch_from_branch_list(stdout: &str) -> Option<String> {
    for line in stdout.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("* ") else {
            continue;
        };
        let name = rest.split_whitespace().next().unwrap_or("");
        if name.is_empty() || name.starts_with('(') {
            continue;
        }
        return Some(name.to_string());
    }
    None
}

fn git_current_branch(capsule_repo: &Path, git_repo: &Path) -> Result<Option<String>, String> {
    let status = skill_git_invoke_for(capsule_repo, git_repo, "status", &json!({}))?;
    let stdout = status
        .get("gitStdout")
        .or_else(|| status.get("stdout"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    for line in stdout.lines() {
        if let Some(b) = line.strip_prefix("On branch ") {
            return Ok(Some(b.trim().to_string()));
        }
        if let Some(b) = line.strip_prefix("En la rama ") {
            return Ok(Some(b.trim().to_string()));
        }
    }
    let list = skill_git_invoke_for(capsule_repo, git_repo, "branch_list", &json!({}))?;
    let list_out = list
        .get("gitStdout")
        .or_else(|| list.get("stdout"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    Ok(current_branch_from_branch_list(list_out))
}

/// Nombre de rama local a partir de una línea de `git branch -a -v` (`*`, `+` worktrees).
fn local_branch_name_from_list_line(line: &str) -> Option<String> {
    let raw = line.trim();
    if raw.is_empty() {
        return None;
    }
    let rest = if let Some(r) = raw.strip_prefix("* ") {
        r
    } else if let Some(r) = raw.strip_prefix("+ ") {
        r
    } else if let Some(r) = raw.strip_prefix('*') {
        r.trim_start()
    } else if let Some(r) = raw.strip_prefix('+') {
        r.trim_start()
    } else {
        raw
    };
    let rest = rest.trim();
    if rest.starts_with("remotes/") {
        return None;
    }
    let name = rest.split_whitespace().next()?;
    if name.is_empty() || name.starts_with('(') {
        return None;
    }
    Some(name.to_string())
}

fn local_branch_exists(
    capsule_repo: &Path,
    git_repo: &Path,
    branch_name: &str,
) -> Result<bool, String> {
    let list = skill_git_invoke_for(capsule_repo, git_repo, "branch_list", &json!({}))?;
    let branches = list.get("branches").and_then(|v| v.as_array()).ok_or_else(|| {
        "local_branch_exists: branch_list response missing or invalid branches field".to_string()
    })?;
    Ok(branches.iter().any(|line| {
        line.as_str()
            .and_then(local_branch_name_from_list_line)
            .as_deref()
            == Some(branch_name)
    }))
}

fn git_ref_commit_oid(
    capsule_repo: &Path,
    git_repo: &Path,
    ref_name: &str,
) -> Result<String, String> {
    let data = skill_git_invoke_for(
        capsule_repo,
        git_repo,
        "get_last_commit",
        &json!({ "ref": ref_name }),
    )?;
    data.get("commitHash")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| format!("get_last_commit({ref_name}): missing commitHash"))
}

/// `ancestor_oid` es ancestro estricto o igual a `descendant_oid`.
fn commit_oid_is_ancestor_of(
    capsule_repo: &Path,
    git_repo: &Path,
    ancestor_oid: &str,
    descendant_oid: &str,
) -> Result<bool, String> {
    if ancestor_oid == descendant_oid {
        return Ok(true);
    }
    let mut cur = descendant_oid.to_string();
    loop {
        if cur == ancestor_oid {
            return Ok(true);
        }
        let parent_ref = format!("{cur}^");
        let parent = match git_ref_commit_oid(capsule_repo, git_repo, &parent_ref) {
            Ok(p) => p,
            Err(_) => return Ok(false),
        };
        cur = parent;
    }
}

/// Borrado forzado solo para ramas efímeras creadas en este arranque (no `resume`, no preexistentes).
fn may_force_delete_ephemeral_work_branch(
    inputs: &Value,
    capsule_repo: &Path,
    git_repo: &Path,
    branch_name: &str,
    base_branch: &str,
    branch_existed_before_checkout: bool,
) -> Result<bool, String> {
    if resume_requested(inputs) {
        return Ok(false);
    }
    if branch_existed_before_checkout {
        return Ok(false);
    }
    let branch_tip = git_ref_commit_oid(capsule_repo, git_repo, branch_name)?;
    let base_tip = git_ref_commit_oid(capsule_repo, git_repo, base_branch)?;
    if branch_tip == base_tip {
        return Ok(true);
    }
    Ok(commit_oid_is_ancestor_of(
        capsule_repo,
        git_repo,
        &branch_tip,
        &base_tip,
    )?)
}

/// Si el gate dirty aborta después de crear la rama, volver a `prior_branch`
/// y borrar la rama nueva cuando no existía.
fn rollback_stranded_work_branch(
    capsule_repo: &Path,
    git_repo: &Path,
    inputs: &Value,
    prior_branch: Option<&str>,
    branch_name: &str,
    branch_existed: bool,
) -> Result<(), String> {
    if let Some(prior) = prior_branch {
        if prior != branch_name {
            skill_git_invoke_for(
                capsule_repo,
                git_repo,
                "checkout",
                &json!({"branch_name": prior, "create_if_not_exists": false}),
            )?;
        }
    }
    if !resume_requested(inputs) && !branch_existed {
        skill_git_invoke_for(
            capsule_repo,
            git_repo,
            "delete_branch",
            &json!({"branch_name": branch_name, "remote": false, "force": true}),
        )?;
    }
    Ok(())
}

struct InitGitRollback {
    prior_branch: Option<String>,
    branch_existed: bool,
}

fn has_hydratable_tracker_anchor(pbi_ref: Option<&str>, inputs: &Value) -> bool {
    if let Some(anchor) = pbi_ref.map(str::trim).filter(|s| !s.is_empty()) {
        if !anchor_is_file_path(anchor) {
            return true;
        }
    }
    for key in ["tracker_ref", "item_ref", "issue_ref"] {
        if let Some(s) = nonempty_input(inputs, key) {
            if !anchor_is_file_path(s) {
                return true;
            }
        }
    }
    false
}

fn bug_summary_suppressed_for_hydrate(
    inputs: &Value,
    process_name: &str,
    pbi_ref: Option<&str>,
) -> bool {
    process_name == "bug-fix"
        && has_hydratable_tracker_anchor(pbi_ref, inputs)
        && nonempty_input(inputs, "bug_summary")
            .is_some_and(|s| extract_criteria("bug-fix", s, "").is_err())
}

fn workspace_init_mission_summary(
    process_name: &str,
    inputs: &Value,
    refined: &str,
    process_label: &str,
    task_name: &str,
) -> String {
    if process_name == "bug-fix" {
        if let Some(bs) = nonempty_input(inputs, "bug_summary") {
            if extract_criteria("bug-fix", bs, "").is_err() {
                return distill_mission(bs);
            }
        }
    }
    if refined.trim().is_empty() {
        format!("{process_label} {task_name}")
    } else {
        distill_mission(refined)
    }
}

fn path_is_untracked_porcelain(capsule_repo: &Path, git_repo: &Path, rel_path: &str) -> Result<bool, String> {
    if env_truthy("SDDIA_LAB_SKIP_GIT") {
        return Ok(true);
    }
    let status =
        super::capsules::skill_git_invoke_for(capsule_repo, git_repo, "status", &json!({}))?;
    let stdout = status
        .get("gitStdout")
        .or_else(|| status.get("stdout"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let norm = rel_path.replace('\\', "/");
    for line in stdout.lines() {
        if !line.starts_with("?? ") {
            continue;
        }
        if let Some(path) = git_porcelain::porcelain_path_from_line(line) {
            if path.replace('\\', "/") == norm {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub(crate) fn snapshot_audit_existed_for_inputs(repo: &Path, inputs: &Value) -> bool {
    let tracker = super::llm_interaction_audit::resolve_tracker_ref(inputs).or_else(|| {
        super::tracker_pbi_meta::resolve_tracker_ref_for_lifecycle(repo, inputs)
    });
    let Some(tr) = tracker else {
        return false;
    };
    super::llm_interaction_audit::tracker_audit_path(repo, &tr)
        .map(|p| p.is_file())
        .unwrap_or(false)
}

pub(crate) fn cleanup_untracked_audit_created_this_run(
    repo: &Path,
    git_repo: &Path,
    inputs: &Value,
    audit_existed_before: bool,
) -> Result<(), String> {
    if audit_existed_before {
        return Ok(());
    }
    let Some(tr) = super::llm_interaction_audit::resolve_tracker_ref(inputs).or_else(|| {
        super::tracker_pbi_meta::resolve_tracker_ref_for_lifecycle(repo, inputs)
    }) else {
        return Ok(());
    };
    let path = super::llm_interaction_audit::tracker_audit_path(repo, &tr)?;
    if !path.is_file() {
        return Ok(());
    }
    let rel = crate::engine::diff_seal::path_for_json(repo, &path)
        .ok_or_else(|| "audit path rel".to_string())?;
    if path_is_untracked_porcelain(repo, git_repo, &rel)? {
        fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(crate) fn maybe_cleanup_audit_after_peaje_if_init_failed(
    repo: &Path,
    inputs: &Value,
    state: &Value,
    phase_reports: &[Value],
) {
    let failed = phase_reports.iter().any(|p| {
        p.get("handler").and_then(|v| v.as_str()) == Some("workspace-init")
            && p.get("status").and_then(|v| v.as_str()) == Some("failed")
    });
    if !failed {
        return;
    }
    let before = state
        .get("workspace_init_audit_existed_before")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let git_root = project_binding::bind(repo, inputs)
        .ok()
        .flatten()
        .map(|b| b.project_root)
        .unwrap_or_else(|| repo.to_path_buf());
    let _ = cleanup_untracked_audit_created_this_run(repo, &git_root, inputs, before);
}

fn workspace_init_abort(
    repo: &Path,
    git_repo: &Path,
    inputs: &Value,
    branch_name: &str,
    rollback: &Option<InitGitRollback>,
    audit_existed_before: bool,
    err: impl Into<String>,
) -> Result<Value, String> {
    let err = err.into();
    if let Some(ctx) = rollback {
        if let Err(restore_err) = rollback_stranded_work_branch(
            repo,
            git_repo,
            inputs,
            ctx.prior_branch.as_deref(),
            branch_name,
            ctx.branch_existed,
        ) {
            return Err(format!("{err}; rollback: {restore_err}"));
        }
    }
    let _ = cleanup_untracked_audit_created_this_run(repo, git_repo, inputs, audit_existed_before);
    Err(err)
}

/// Primer paso git de la inicialización: aislar `branch_name` antes del gate dirty.
fn checkout_work_branch(
    capsule_repo: &Path,
    git_repo: &Path,
    branch_name: &str,
) -> Result<Value, String> {
    let created = skill_git_invoke_for(
        capsule_repo,
        git_repo,
        "checkout",
        &json!({"branch_name": branch_name, "create_if_not_exists": true}),
    );
    match created {
        Ok(r) => Ok(json!({"op": "checkout_feature", "result": r})),
        Err(create_err) => {
            let existing = skill_git_invoke_for(
                capsule_repo,
                git_repo,
                "checkout",
                &json!({"branch_name": branch_name, "create_if_not_exists": false}),
            );
            match existing {
                Ok(r) => Ok(json!({"op": "checkout_feature_existing", "result": r})),
                Err(existing_err) => Err(format!(
                    "checkout-work-branch: {branch_name}: {create_err}; {existing_err}"
                )),
            }
        }
    }
}

fn dirty_paths_outside_scope(
    capsule_repo: &Path,
    git_repo: &Path,
    persist_ref: &str,
    pbi_ref: Option<&str>,
    tracker_ref: Option<&str>,
    audits_path: Option<&str>,
) -> Result<Vec<String>, String> {
    if env_truthy("SDDIA_LAB_ALLOW_DIRTY") {
        return Ok(vec![]);
    }
    let status =
        super::capsules::skill_git_invoke_for(capsule_repo, git_repo, "status", &json!({}))?;
    let stdout = status
        .get("gitStdout")
        .or_else(|| status.get("stdout"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let mut dirty = Vec::new();
    for line in stdout.lines() {
        if let Some(path) = git_porcelain::porcelain_path_from_line(line) {
            if !path_in_scope(&path, persist_ref, pbi_ref, tracker_ref, audits_path) {
                dirty.push(path);
            }
        }
    }
    dirty.sort();
    dirty.dedup();
    Ok(dirty)
}

fn emit_scope_fracture(repo: &Path, detail: &str) {
    let _ = super::route_domain_core::materialize_pending_domain_event(
        repo,
        "System_Fracture_Detected",
        "workspace-init",
        json!({
            "friction_id": "F-PROJECT-SCOPE-ESCAPE",
            "detail": detail,
        }),
    );
}

fn upsert_execution_id_in_markdown(text: &str, eid: &str) -> Option<String> {
    let trimmed = text.trim_start();
    if !trimmed.starts_with("---") {
        return None;
    }
    let rest = trimmed.strip_prefix("---")?;
    let end = rest.find("\n---")?;
    let fm = rest[..end].trim_end();
    let body = rest[end + 4..].trim_start();
    let mut lines: Vec<String> = fm
        .lines()
        .filter(|l| !l.trim_start().starts_with("execution_id:"))
        .map(|l| l.to_string())
        .collect();
    lines.push(format!("execution_id: \"{eid}\""));
    Some(format!("---\n{}\n---\n{}", lines.join("\n"), body))
}

fn upsert_execution_id_file(path: &Path, eid: &str) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if let Some(updated) = upsert_execution_id_in_markdown(&text, eid) {
        fs::write(path, updated).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn nonempty_input<'a>(inputs: &'a Value, key: &str) -> Option<&'a str> {
    inputs
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// D3: `pbi_ref` explícito gana; si no, `item_ref` → `tracker_ref` → `issue_ref`.
fn hydrate_pbi_ref(inputs: &Value) -> Option<String> {
    if let Some(p) = nonempty_input(inputs, "pbi_ref") {
        return Some(p.to_string());
    }
    for key in ["item_ref", "tracker_ref", "issue_ref"] {
        if let Some(s) = nonempty_input(inputs, key) {
            return Some(s.to_string());
        }
    }
    None
}

fn explicit_refined_body(
    inputs: &Value,
    process_name: &str,
    pbi_ref: Option<&str>,
) -> Option<String> {
    for key in [
        "pbi_body",
        "refined_requirements",
        "refactor_goal",
        "bug_summary",
        "description",
    ] {
        if key == "bug_summary"
            && bug_summary_suppressed_for_hydrate(inputs, process_name, pbi_ref)
        {
            continue;
        }
        if let Some(s) = nonempty_input(inputs, key) {
            return Some(s.to_string());
        }
    }
    None
}

fn anchor_is_file_path(anchor: &str) -> bool {
    anchor.contains('/') || anchor.contains('\\') || anchor.ends_with(".md")
}

/// D2/D4: cuerpo explícito gana. Si no, FS local (ruta o issue opaco). Fail-soft.
/// AUT-286: tras miss FS + `LifecycleTarget::Remote` → `fetch_issue.description`.
fn hydrate_refined_body(
    repo: &Path,
    inputs: &Value,
    pbi_ref: Option<&str>,
    process_name: &str,
) -> String {
    if let Some(body) = explicit_refined_body(inputs, process_name, pbi_ref) {
        return body;
    }
    let Some(anchor) = pbi_ref.map(str::trim).filter(|s| !s.is_empty()) else {
        return String::new();
    };
    if anchor_is_file_path(anchor) {
        return super::handlers::task_queue_manager::load_pbi_body(repo, anchor).unwrap_or_default();
    }
    if let Some(path) =
        super::handlers::tracker_markdown_apply::resolve_markdown_by_tracker_ref(repo, anchor)
    {
        if let Some(body) = fs::read_to_string(path)
            .ok()
            .map(|text| text.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            return body;
        }
    }
    match super::tracker_lifecycle_port::resolve_target(repo, inputs) {
        Ok(super::tracker_lifecycle_port::LifecycleTarget::Remote { .. }) => {
            let mut request = json!({
                "operation": "fetch_issue",
                "issue_ref": anchor,
            });
            if let Some(slug) = nonempty_input(inputs, "project_slug") {
                if let Some(obj) = request.as_object_mut() {
                    obj.insert("project_slug".into(), json!(slug));
                }
            }
            match super::tracker_lifecycle_port::invoke(repo, inputs, request, process_name) {
                Ok(fetched) => fetched
                    .get("description")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .unwrap_or_default(),
                Err(_) => String::new(),
            }
        }
        _ => String::new(),
    }
}

/// D5: vista local para dirty-gate y lifecycle. No muta el `inputs` del llamador.
fn inputs_with_hydrated_anchors(inputs: &Value, pbi_ref: Option<&str>) -> Value {
    let mut cloned = inputs.clone();
    let Some(anchor) = pbi_ref.map(str::trim).filter(|s| !s.is_empty()) else {
        return cloned;
    };
    let Some(obj) = cloned.as_object_mut() else {
        return cloned;
    };
    if nonempty_input(inputs, "pbi_ref").is_none() {
        obj.insert("pbi_ref".to_string(), json!(anchor));
    }
    if nonempty_input(inputs, "tracker_ref").is_none() && !anchor_is_file_path(anchor) {
        obj.insert("tracker_ref".to_string(), json!(anchor));
    }
    cloned
}

pub fn run(repo: &Path, inputs: &Value, process_name: &str) -> Result<Value, String> {
    let cfg = load_paths_config(repo)?;
    let profile = resolve_execution_profile(repo, inputs);
    let bound = match project_binding::bind(repo, inputs) {
        Ok(b) => b,
        Err(e) => {
            if e.starts_with("PROJECT_SCOPE_ESCAPE") {
                emit_scope_fracture(repo, &e);
            }
            return Err(e);
        }
    };
    let task_name = workspace_task_name(inputs);
    let branch_name = inputs
        .get("branch_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let process_label =
        workspace_process_label(inputs, branch_name.as_deref().unwrap_or(""), process_name);
    let task_name = task_name.unwrap_or_else(|| {
        branch_name
            .as_deref()
            .and_then(|b| b.split_once('/').map(|(_, s)| s.to_string()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| branch_name.clone().unwrap_or_default())
    });
    if task_name.is_empty() && branch_name.is_none() {
        return Err("branch_name inválido".into());
    }
    let trunk = bound
        .as_ref()
        .map(|b| b.delivery_mode == DeliveryMode::TrunkDirect)
        .unwrap_or(false);
    let branch_name = if trunk {
        bound
            .as_ref()
            .map(|b| b.default_branch.clone())
            .unwrap_or_else(|| "main".into())
    } else {
        match branch_name {
            Some(b) => canonicalize_branch_name(b, &process_label, &task_name),
            None => format!("{}/{task_name}", default_branch_prefix(&process_label)),
        }
    };

    let base_branch = inputs
        .get("base_branch")
        .and_then(|v| v.as_str())
        .unwrap_or("main")
        .trim()
        .to_string();

    let persist_logical = if let Some(p) = inputs
        .get("persist_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        p.to_string()
    } else {
        let kind = PersistKind::from_process(&process_label).unwrap_or(PersistKind::Feature);
        PersistRef::canonical(kind, &task_name)
            .map_err(|e| e.to_string())?
            .as_relative_path()
            .to_string()
    };

    // AUT-235: ancla FS (abs efímero) vs literal documental relativo a project_root/repo.
    let (persist_ref, persist_abs_opt) = if let Some(project) = &bound {
        match project_binding::anchor_persist(&project.project_root, &persist_logical) {
            Ok(abs) => {
                let rel = abs
                    .strip_prefix(&project.project_root)
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|_| persist_logical.clone());
                (rel, Some(abs))
            }
            Err(e) => {
                if e.starts_with("PROJECT_SCOPE_ESCAPE") {
                    emit_scope_fracture(repo, &e);
                }
                return Err(e);
            }
        }
    } else {
        let rel = super::diff_seal::normalize_persist_ref_relative(repo, &persist_logical);
        (rel, None)
    };

    let git_root = bound
        .as_ref()
        .map(|b| b.project_root.as_path())
        .unwrap_or(repo);

    let persist_scope = persist_ref.clone();

    // AUT-283: hidratar ancla y cuerpo antes de objectives / peaje.
    let pbi_ref_owned = hydrate_pbi_ref(inputs);
    let refined_owned = hydrate_refined_body(repo, inputs, pbi_ref_owned.as_deref(), process_name);
    let refined = refined_owned.as_str();
    let pbi_ref_meta = pbi_ref_owned.as_deref();
    let peaje_inputs = inputs_with_hydrated_anchors(inputs, pbi_ref_meta);

    let mut git_steps: Vec<Value> = Vec::new();
    let mut init_git_rollback: Option<InitGitRollback> = None;
    let mut audit_existed_before = false;
    let skip_lab = env_truthy("SDDIA_LAB_SKIP_GIT");
    let skip_profile = !profile.git_required;

    if skip_lab {
        git_steps.push(json!({
            "op": "git",
            "result": {"skipped": true, "reason": "SDDIA_LAB_SKIP_GIT"},
        }));
    } else if skip_profile {
        git_steps.push(json!({
            "op": "git",
            "result": {
                "skipped": true,
                "reason": "profile_git_not_required",
                "profile_source": profile.source,
                "codex_slug": profile.codex_slug,
            },
        }));
    } else {
        // Lectura previa. El primer paso que aísla la rama de trabajo va antes del gate.
        let prior_branch = git_current_branch(repo, git_root)?;
        let on_feature_branch = prior_branch.as_deref() == Some(branch_name.as_str());
        let branch_existed = local_branch_exists(repo, git_root, &branch_name)?;

        let checkout_step = checkout_work_branch(repo, git_root, &branch_name)?;
        git_steps.push(checkout_step);
        init_git_rollback = Some(InitGitRollback {
            prior_branch: prior_branch.clone(),
            branch_existed,
        });

        let audits_path = cfg
            .get("paths")
            .and_then(|p| p.get("auditsPath"))
            .and_then(|v| v.as_str());
        let tracker_ref = super::llm_interaction_audit::resolve_tracker_ref(&peaje_inputs).or_else(|| {
            super::tracker_pbi_meta::resolve_tracker_ref_for_lifecycle(repo, &peaje_inputs)
        });
        audit_existed_before = snapshot_audit_existed_for_inputs(repo, inputs);
        let dirty = dirty_paths_outside_scope(
            repo,
            git_root,
            &persist_scope,
            pbi_ref_meta,
            tracker_ref.as_deref(),
            audits_path,
        )?;
        if !dirty.is_empty() {
            let msg = format!(
                "dirty-worktree: cambios fuera de persist_ref/pbi_ref/tracker peaje: {}",
                dirty.join(", ")
            );
            return workspace_init_abort(
                repo,
                git_root,
                inputs,
                &branch_name,
                &init_git_rollback,
                audit_existed_before,
                msg,
            );
        }

        if on_feature_branch {
            git_steps.push(json!({
                "op": "git_reentry",
                "result": {
                    "skipped": true,
                    "reason": "already_on_branch_no_dirty_outside_scope",
                    "branch_name": branch_name,
                },
            }));
        } else {
            let fetch = skill_git_invoke_for(
                repo,
                git_root,
                "fetch",
                &json!({"remote": "origin", "prune": true}),
            )
            .map_err(|e| {
                workspace_init_abort(
                    repo,
                    git_root,
                    inputs,
                    &branch_name,
                    &init_git_rollback,
                    audit_existed_before,
                    e,
                )
                .unwrap_err()
            })?;
            git_steps.push(json!({"op": "fetch", "result": fetch}));

            let checkout_base = skill_git_invoke_for(
                repo,
                git_root,
                "checkout",
                &json!({"branch_name": base_branch, "create_if_not_exists": false}),
            )?;
            git_steps.push(json!({"op": "checkout_base", "result": checkout_base}));

            let offline = fetch.get("offline").and_then(|v| v.as_bool()) == Some(true);
            if !offline {
                pull_base_step(repo, git_root, &base_branch, &mut git_steps)?;
            } else {
                git_steps.push(json!({
                    "op": "pull_base",
                    "result": {"skipped": true, "reason": "offline_fetch", "offline": true}
                }));
            }

            if may_force_delete_ephemeral_work_branch(
                inputs,
                repo,
                git_root,
                &branch_name,
                &base_branch,
                branch_existed,
            )? {
                // El alta inicial nació del HEAD previo al pull. Se recrea sobre la base ya actualizada.
                let deleted = skill_git_invoke_for(
                    repo,
                    git_root,
                    "delete_branch",
                    &json!({"branch_name": branch_name, "remote": false, "force": true}),
                )?;
                git_steps.push(json!({"op": "delete_new_feature_before_recreate", "result": deleted}));
            } else if !resume_requested(inputs) && !branch_existed {
                git_steps.push(json!({
                    "op": "delete_new_feature_before_recreate",
                    "result": {
                        "skipped": true,
                        "reason": "work_branch_has_local_commits_or_resume",
                        "branch_name": branch_name,
                    }
                }));
            }
            let checkout_feature = checkout_work_branch(repo, git_root, &branch_name)?;
            git_steps.push(checkout_feature);
        }
    }

    let execution_id_meta = inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let abs_persist_dir: Option<PathBuf> = persist_abs_opt.or_else(|| {
        Path::new(&persist_ref)
            .is_absolute()
            .then(|| PathBuf::from(&persist_ref))
    });
    let env_v2 = classify_cycle_persist_env(std::env::var("SDDIA_CYCLE_PERSIST_V2").ok().as_deref());
    let genesis = resolve_genesis_schema_from(
        inputs.get("cycle_schema").and_then(|v| v.as_str()),
        env_v2,
    )
    .map_err(|e| {
        workspace_init_abort(
            repo,
            git_root,
            inputs,
            &branch_name,
            &init_git_rollback,
            audit_existed_before,
            e,
        )
        .unwrap_err()
    })?;
    let execution_id_v2_lab = (execution_id_meta.is_none() && genesis == GenesisSchema::V2)
        .then(|| uuid::Uuid::new_v4().to_string());
    let execution_id_for_wire = execution_id_meta
        .or(execution_id_v2_lab.as_deref());

    let created = Utc::now().format("%Y-%m-%d").to_string();
    let summary =
        workspace_init_mission_summary(process_name, inputs, refined, &process_label, &task_name);
    let pbi_line = pbi_ref_meta
        .map(|p| format!("pbi_ref: {p}\n"))
        .unwrap_or_default();
    let execution_id_line = execution_id_for_wire
        .map(|eid| format!("execution_id: \"{eid}\"\n"))
        .unwrap_or_default();
    let objectives_body = format!(
        "---\nfeature_name: {task_name}\ncreated: \"{created}\"\nprocess: {process_label}\nbranch_name: {branch_name}\npersist_ref: {persist_ref}\n{pbi_line}{execution_id_line}---\n\n# Objetivos — {task_name}\n\n## Misión\n\n{summary}\n\n## Alcance (manifiesto)\n\nInicialización de contexto vía orquestador nativo `execute-process` (laboratorio).\n\n## Ley aplicada\n\n- Git exclusivamente vía `skill:git-manager`.\n- Jerarquía: Acción → Agente → Skill → Tools.\n"
    );
    let fs_root = bound
        .as_ref()
        .map(|b| b.project_root.as_path())
        .unwrap_or(repo);
    let refined_body = super::lifecycle_phase_action::strip_markdown_frontmatter(refined);
    let art_fs = RepoArtifactFs::new(fs_root);
    let (objectives_rel, v2_keys) = match PersistRef::parse_existing(&persist_ref) {
        Ok(pref) => wire_objectives_relative(
            &art_fs,
            &pref,
            genesis,
            &objectives_body,
            &process_label,
            refined_body,
            &task_name,
            &summary,
            execution_id_for_wire,
        )
        .map_err(|e| {
            workspace_init_abort(
                repo,
                git_root,
                inputs,
                &branch_name,
                &init_git_rollback,
                audit_existed_before,
                e,
            )
            .unwrap_err()
        })?,
        Err(_) if genesis == GenesisSchema::V2 => {
            return workspace_init_abort(
                repo,
                git_root,
                inputs,
                &branch_name,
                &init_git_rollback,
                audit_existed_before,
                "V2_GENESIS_REQUIRES_PERSIST_REF",
            );
        }
        Err(_) => {
            let persist_dir = abs_persist_dir
                .unwrap_or_else(|| repo.join(persist_ref.trim().trim_start_matches("./")));
            fs::create_dir_all(&persist_dir).map_err(|e| e.to_string())?;
            let objectives_path = persist_dir.join("objectives.md");
            if !objectives_path.is_file() {
                fs::write(&objectives_path, &objectives_body).map_err(|e| e.to_string())?;
            } else if let Some(eid) = execution_id_for_wire {
                upsert_execution_id_file(&objectives_path, eid)?;
            }
            let rel = objectives_path
                .strip_prefix(repo)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| objectives_path.to_string_lossy().into_owned());
            (rel, None)
        }
    };

    let delivery_process = matches!(process_name, "feature" | "bug-fix" | "refactorization");
    let work_initiated = json!(null);

    let lifecycle_forge_started = if delivery_process {
        super::lifecycle_phase_action::apply_forge_started_fail_soft(repo, &peaje_inputs, process_name)
    } else {
        json!(null)
    };

    Ok(workspace_apply_v2_keys(
        json!({
            "feature_name": task_name,
            "task_name": task_name,
            "process_label": process_label,
            "branch_name": branch_name,
            "persist_ref": persist_ref,
            "objectives_path": objectives_rel,
            "git_steps": git_steps,
            "work_initiated": work_initiated,
            "work_initiated_emitted": false,
            "lifecycle_forge_started": lifecycle_forge_started,
            "execution_profile": profile.to_json(),
            "delivery_mode": bound.as_ref().map(|b| b.delivery_mode.as_str()),
            "delivery_mode_source": bound.as_ref().map(|b| b.delivery_mode_source),
            "project_root": bound.as_ref().and_then(|b| crate::engine::diff_seal::path_for_json(repo, &b.project_root)),
        }),
        v2_keys,
    ))
}

fn input_non_empty_str(inputs: &Value, key: &str) -> bool {
    inputs
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .is_some_and(|s| !s.is_empty())
}

/// Primera fase de ejecución Tekton (`agent:tekton` en `delegates_to`).
pub fn phase_delegates_to_tekton(delegates: &[Value]) -> bool {
    delegates
        .iter()
        .any(|d| d.as_str() == Some("agent:tekton"))
}

fn pbi_ref_from_inputs(inputs: &Value) -> Option<&str> {
    inputs
        .get("pbi_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// Emisión fail-soft de `Work_Initiated` (D5). Payload estable respecto al cierre de init previo.
pub fn emit_work_initiated_fail_soft(
    repo: &Path,
    process_name: &str,
    inputs: &Value,
) -> Value {
    if !matches!(process_name, "feature" | "bug-fix" | "refactorization")
        || env_truthy("SDDIA_LAB_SKIP_WORK_INITIATED")
    {
        return json!(null);
    }
    let branch = inputs
        .get("branch_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("");
    let persist = inputs
        .get("persist_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("");
    if branch.is_empty() || persist.is_empty() {
        return json!({"warn": "work_initiated: branch_name o persist_ref ausentes"});
    }
    let mut emit_inputs = json!({
        "branch": branch,
        "persist_ref": persist,
        "source_process": process_name,
    });
    if let Some(slug) = inputs
        .get("project_slug")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        emit_inputs["project_slug"] = json!(slug);
    }
    if let Some(pbi) = pbi_ref_from_inputs(inputs) {
        emit_inputs["pbi_ref"] = json!(pbi);
        if let Some(tr) = super::tracker_pbi_meta::resolve_tracker_ref_from_pbi_ref(repo, pbi) {
            emit_inputs["tracker_ref"] = json!(tr);
        }
    }
    match super::actions::try_run_native(repo, "emit-work-initiated-event", &emit_inputs) {
        Ok(Some(v)) => v,
        Ok(None) => json!({"warn": "emit-work-initiated-event no nativo"}),
        Err(e) => json!({"warn": e}),
    }
}

/// Propaga el sello `Work_Initiated` (AUT-65) desde el resultado de Fase 1 al estado de la ejecución.
pub fn merge_work_initiated_workspace_success(
    result: &Value,
    state: &mut Value,
    entry: &mut Value,
) {
    if !result
        .get("work_initiated_emitted")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return;
    }
    if let Some(wi) = result.get("work_initiated") {
        entry["work_initiated"] = wi.clone();
        if let Some(obj) = state.as_object_mut() {
            obj.insert("work_initiated_emitted".into(), json!(true));
            obj.insert("work_initiated".into(), wi.clone());
        }
    }
}

/// L-WI / KA-STOP-7: emitir Work_Initiated una sola vez al entrar en primera fase efectiva agent:tekton.
pub fn maybe_emit_work_initiated_on_tekton_entry(
    repo: &Path,
    process_name: &str,
    delegates: &[Value],
    state: &mut Value,
    entry: &mut Value,
) {
    if !phase_delegates_to_tekton(delegates) {
        return;
    }
    if state
        .get("work_initiated_emitted")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        if let Some(wi) = state.get("work_initiated") {
            entry["work_initiated"] = wi.clone();
        }
        return;
    }
    let inputs = state.get("inputs").cloned().unwrap_or(json!({}));
    let wi = emit_work_initiated_fail_soft(repo, process_name, &inputs);
    entry["work_initiated"] = wi.clone();
    if let Some(obj) = state.as_object_mut() {
        obj.insert("work_initiated_emitted".into(), json!(true));
        obj.insert("work_initiated".into(), wi);
    }
}

/// Emisión fail-soft de `Validation_Started` (AUT-66) tras Tekton ejecutado.
pub fn emit_validation_started_fail_soft(
    repo: &Path,
    process_name: &str,
    inputs: &Value,
) -> Value {
    if !matches!(process_name, "feature" | "bug-fix" | "refactorization") {
        return json!(null);
    }
    let persist = inputs
        .get("persist_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("");
    if persist.is_empty() {
        return json!({"warn": "validation_started: persist_ref ausente"});
    }
    let mut emit_inputs = json!({
        "persist_ref": persist,
        "source_process": process_name,
    });
    if let Some(slug) = inputs
        .get("project_slug")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        emit_inputs["project_slug"] = json!(slug);
    }
    if let Some(branch) = inputs
        .get("branch_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        emit_inputs["branch"] = json!(branch);
    }
    if let Some(pbi) = pbi_ref_from_inputs(inputs) {
        emit_inputs["pbi_ref"] = json!(pbi);
        if let Some(tr) = super::tracker_pbi_meta::resolve_tracker_ref_from_pbi_ref(repo, pbi) {
            emit_inputs["tracker_ref"] = json!(tr);
        }
    }
    match super::actions::try_run_native(repo, "emit-validation-started-event", &emit_inputs) {
        Ok(Some(v)) => v,
        Ok(None) => json!({"warn": "emit-validation-started-event no nativo"}),
        Err(e) => json!({"warn": e}),
    }
}

/// AUT-75: In Validation la escribe `lifecycle_phase_action` al entrar en Verificación.
pub fn maybe_emit_validation_started_after_tekton_agent(
    _repo: &Path,
    _process_name: &str,
    _delegates: &[Value],
    _agent_status: &str,
    _inputs: &Value,
    _state: &mut Value,
    _entry: &mut Value,
) {
}

/// Detector de fase Inicialización (I7 / L-SPLIT-A D4).
/// Identidad de tarea primero; no exigir `delegates_to` post-DI para interceptar `workspace-init`.
pub fn is_workspace_init_phase(phase: &Value, inputs: &Value, process_name: &str) -> bool {
    if !matches!(process_name, "feature" | "bug-fix" | "refactorization") {
        return false;
    }
    if phase.get("name").and_then(|v| v.as_str()) != Some("Inicialización de Espacio de Trabajo") {
        return false;
    }
    
    workspace_task_name(inputs).is_some()
        || input_non_empty_str(inputs, "project_slug")
        || (process_name == "bug-fix"
            && input_non_empty_str(inputs, "branch_name")
            && input_non_empty_str(inputs, "persist_ref"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use std::fs;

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

    fn art(persist: &str, file: &str) -> String {
        format!("{persist}/{file}")
    }

    fn write_cumulo(root: &Path) {
        fs::create_dir_all(root.join("SddIA/core")).unwrap();
        let feat_root = PersistKind::Feature.canonical_root();
        let fix_root = PersistKind::Fix.canonical_root();
        fs::write(
            root.join("SddIA/core/cumulo.paths.json"),
            format!(
                r#"{{
  "directories": {{ "documentation": "docs" }},
  "paths": {{ "featurePath": "{feat_root}", "fixPath": "{fix_root}" }}
}}"#
            ),
        )
        .unwrap();
    }

    #[test]
    fn detector_accepts_requires_capability_without_delegates() {
        let phase = json!({
            "name": "Inicialización de Espacio de Trabajo",
            "requires_capability": [
                { "id": "proc:git-sync", "contract": "proc.git_sync", "version": ">=1.0.0" }
            ]
        });
        let inputs = json!({ "feature_name": "demo-task" });
        assert!(is_workspace_init_phase(&phase, &inputs, "feature"));
    }

    #[test]
    fn detector_accepts_delegates_git_manager() {
        let phase = json!({
            "name": "Inicialización de Espacio de Trabajo",
            "delegates_to": ["skill:git-manager"]
        });
        let inputs = json!({ "feature_name": "demo-task" });
        assert!(is_workspace_init_phase(&phase, &inputs, "feature"));
    }

    #[test]
    fn detector_accepts_bug_fix_with_project_slug_only() {
        let phase = json!({
            "name": "Inicialización de Espacio de Trabajo",
            "requires_capability": [
                { "id": "proc:git-sync", "contract": "proc.git_sync", "version": ">=1.0.0" }
            ]
        });
        let inputs = json!({
            "project_slug": "barcelonaxplorer",
            "branch_name": "fix/demo",
            "persist_ref": fix("demo")
        });
        assert!(is_workspace_init_phase(&phase, &inputs, "bug-fix"));
    }

    #[test]
    fn workspace_init_emits_work_initiated_after_phase1() {
        let _fs = crate::engine::eda_port::test_lab::filesystem_eda();
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let _skip_wi = crate::engine::eda_port::test_lab::EnvVarGuard::remove(
            "SDDIA_LAB_SKIP_WORK_INITIATED",
        );
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let inputs = json!({
            "feature_name": "wi-phase1",
            "branch_name": "feat/wi-phase1",
            "persist_ref": feat("wi-phase1"),
            "refined_requirements": "AUT-65 ignition"
        });
        let out = run(root, &inputs, "feature").expect("run ok");
        // MAN-34 D-WI: Fase 1 (workspace_init) ya no emite Work_Initiated; se emite al entrar en Tekton.
        assert_eq!(out["work_initiated_emitted"], json!(false));
        assert_eq!(out["work_initiated"], json!(null));
    }

    #[test]
    fn workspace_init_respects_lab_skip_work_initiated() {
        let _scope = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let _skip_wi = crate::engine::eda_port::test_lab::EnvVarGuard::set(
            "SDDIA_LAB_SKIP_WORK_INITIATED",
            "1",
        );
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let inputs = json!({
            "feature_name": "wi-skip",
            "branch_name": "feat/wi-skip",
            "persist_ref": feat("wi-skip"),
        });
        let out = run(root, &inputs, "feature").expect("run ok");
        assert_eq!(out["work_initiated_emitted"], json!(false));
        assert_eq!(out["work_initiated"], json!(null));
    }

    #[test]
    fn tekton_delegate_detector() {
        assert!(phase_delegates_to_tekton(&[json!("agent:tekton")]));
        assert!(!phase_delegates_to_tekton(&[json!("agent:argos")]));
    }

    #[test]
    fn maybe_emit_work_initiated_only_propagates_after_phase1() {
        let _scope = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let prev_skip_wi = std::env::var("SDDIA_LAB_SKIP_WORK_INITIATED").ok();
        std::env::remove_var("SDDIA_LAB_SKIP_WORK_INITIATED");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let wi = json!({"success": true, "event_type": "Work_Initiated"});
        let mut state = json!({
            "work_initiated_emitted": true,
            "work_initiated": wi,
            "inputs": {
                "branch_name": "feat/wi-tekton",
                "persist_ref": feat("wi-tekton"),
            },
        });
        let mut entry = json!({});
        let delegates = vec![json!("agent:tekton")];
        maybe_emit_work_initiated_on_tekton_entry(
            root,
            "feature",
            &delegates,
            &mut state,
            &mut entry,
        );
        assert_eq!(entry["work_initiated"], wi);
        state["work_initiated_emitted"] = json!(false);
        state["work_initiated"] = json!(null);
        entry = json!({});
        maybe_emit_work_initiated_on_tekton_entry(
            root,
            "feature",
            &delegates,
            &mut state,
            &mut entry,
        );
        assert_eq!(state["work_initiated_emitted"], json!(true));
        assert_eq!(entry["work_initiated"]["event_type"], json!("Work_Initiated"));
        match prev_skip_wi {
            Some(v) => std::env::set_var("SDDIA_LAB_SKIP_WORK_INITIATED", v),
            None => std::env::remove_var("SDDIA_LAB_SKIP_WORK_INITIATED"),
        }
    }

    #[test]
    fn maybe_emit_validation_started_is_aut75_noop() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let mut state = json!({});
        let mut entry = json!({"status": "executed"});
        let delegates = vec![json!("agent:tekton")];
        let inputs = json!({
            "persist_ref": feat("demo"),
            "branch_name": "feat/demo",
        });
        maybe_emit_validation_started_after_tekton_agent(
            root,
            "feature",
            &delegates,
            "executed",
            &inputs,
            &mut state,
            &mut entry,
        );
        assert!(state.get("validation_started_emitted").is_none());
        assert!(entry.get("validation_started").is_none());
    }

    #[test]
    fn maybe_emit_validation_started_skips_simulated() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let mut state = json!({});
        let mut entry = json!({"status": "simulated"});
        maybe_emit_validation_started_after_tekton_agent(
            root,
            "feature",
            &[json!("agent:tekton")],
            "simulated",
            &json!({"persist_ref": feat("demo")}),
            &mut state,
            &mut entry,
        );
        assert!(state.get("validation_started_emitted").is_none());
    }

    #[test]
    fn detector_rejects_unrelated_phase() {
        let phase = json!({
            "name": "Estabilización de Requisitos",
            "requires_capability": [{ "id": "proc:git-sync" }]
        });
        let inputs = json!({ "feature_name": "demo-task" });
        assert!(!is_workspace_init_phase(&phase, &inputs, "feature"));
    }

    #[test]
    fn run_skips_git_when_profile_git_not_required() {
        let _scope = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::clear();
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let inputs = json!({
            "feature_name": "no-git-boot",
            "branch_name": "feat/no-git-boot",
            "persist_ref": feat("no-git-boot"),
            "refined_requirements": "smoke AC-WSINIT",
            "execution_profile": { "git_required": false }
        });
        let out = run(root, &inputs, "feature").expect("run ok");
        let steps = out["git_steps"].as_array().unwrap();
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0]["result"]["skipped"], json!(true));
        assert_eq!(
            steps[0]["result"]["reason"],
            json!("profile_git_not_required")
        );
        assert!(root
            .join(art(&feat("no-git-boot"), "objectives.md"))
            .is_file());
        assert_eq!(out["execution_profile"]["git_required"], json!(false));
    }

    #[test]
    fn refactor_prefix_is_not_rewritten_to_feat() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::clear();
        let inputs = json!({
            "refactor_name": "kalma2-phase-barrier-timeout-persist",
            "branch_name": "refactor/kalma2-phase-barrier-timeout-persist",
            "persist_ref": feat("kalma2-phase-barrier-timeout-persist"),
            "refactor_goal": "AC-BRANCH",
            "execution_profile": { "git_required": false }
        });
        let out = run(root, &inputs, "refactorization").expect("run ok");
        assert_eq!(
            out["branch_name"].as_str().unwrap(),
            "refactor/kalma2-phase-barrier-timeout-persist"
        );
        assert_eq!(out["process_label"].as_str().unwrap(), "refactorization");
        assert!(root
            .join(art(
                &feat("kalma2-phase-barrier-timeout-persist"),
                "objectives.md"
            ))
            .is_file());
    }

    #[test]
    fn refactorization_default_prefix_is_refactor() {
        assert_eq!(
            canonicalize_branch_name("kalma2-x".into(), "refactorization", "kalma2-x"),
            "refactor/kalma2-x"
        );
        assert_eq!(
            canonicalize_branch_name("feat/keep".into(), "refactorization", "keep"),
            "feat/keep"
        );
        assert_eq!(
            canonicalize_branch_name("fix/keep".into(), "feature", "keep"),
            "fix/keep"
        );
    }

    #[test]
    fn path_in_scope_accepts_pbi_ref_with_unicode_after_unescape() {
        use crate::engine::git_porcelain;
        let pbi = "docs/todos/pending/[REGRESIÓN] route-domain-event — fractura sistémica (6a49e0ad310e)-R1.md";
        let line = r#" M "docs/todos/pending/[REGRESI\303\223N] route-domain-event \342\200\224 fractura sist\303\251mica (6a49e0ad310e)-R1.md""#;
        let path = git_porcelain::porcelain_path_from_line(line).expect("path");
        assert!(path_in_scope(&path, &fix("other"), Some(pbi), None, None));
    }

    #[test]
    fn path_in_scope_accepts_tracker_peaje_audit() {
        assert!(path_in_scope(
            "docs/audits/MAN-39.md",
            &feat("x"),
            None,
            Some("MAN-39"),
            Some("docs/audits")
        ));
        assert!(!path_in_scope(
            "docs/audits/MAN-40.md",
            &feat("x"),
            None,
            Some("MAN-39"),
            Some("docs/audits")
        ));
    }

    #[test]
    fn distill_mission_strips_pbi_yaml_dump() {
        let raw = "---\ndocument_id: PBI-KAIZEN-X\ntitle: dump\n---\n\n# Título visible\n\nPárrafo corto de misión.\n\n## Alcance\n\nNo debe entrar el YAML.\n";
        let got = distill_mission(raw);
        assert!(got.contains("Título visible"));
        assert!(got.contains("document_id: PBI-KAIZEN-X"));
        assert!(got.contains("Párrafo corto"));
        assert!(!got.contains("title: dump"));
        assert!(!got.contains("## Alcance"));
    }

    fn init_git_repo(root: &Path) {
        use std::process::Command;
        for args in [
            &["init"][..],
            &["config", "user.email", "wsinit@test.local"],
            &["config", "user.name", "wsinit-test"],
        ] {
            let status = Command::new("git").args(args).current_dir(root).status();
            assert!(status.is_ok_and(|s| s.success()), "git {:?}", args);
        }
        fs::write(root.join("README.md"), "seed\n").unwrap();
        for args in [&["add", "."][..], &["commit", "-m", "init"][..]] {
            let status = Command::new("git").args(args).current_dir(root).status();
            assert!(status.is_ok_and(|s| s.success()), "git {:?}", args);
        }
    }

    fn count_system_fracture_pending(repo: &Path) -> usize {
        let pending = repo.join("pending");
        if !pending.is_dir() {
            return 0;
        }
        let Ok(entries) = fs::read_dir(&pending) else {
            return 0;
        };
        entries
            .filter_map(Result::ok)
            .filter(|e| {
                e.path()
                    .extension()
                    .and_then(|x| x.to_str())
                    .is_some_and(|x| x == "json")
            })
            .filter(|e| {
                fs::read_to_string(e.path())
                    .map(|t| t.contains("System_Fracture_Detected"))
                    .unwrap_or(false)
            })
            .count()
    }

    fn link_capsule_target(root: &Path) {
        let sddia_ws = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("SddIA cargo workspace");
        let target_parent = root.join("SddIA");
        fs::create_dir_all(&target_parent).unwrap();
        let link = target_parent.join("target");
        if !link.exists() {
            std::os::unix::fs::symlink(sddia_ws.join("target"), &link).expect("symlink target");
        }
    }

    #[test]
    fn run_reentry_on_branch_skips_git_sync_when_dirty_only_in_persist() {
        use std::process::Command;
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        link_capsule_target(root);
        init_git_repo(root);
        let branch = "fix/reentry-persist";
        let persist = fix("reentry-persist");
        let status = Command::new("git")
            .args(["checkout", "-b", branch])
            .current_dir(root)
            .status();
        assert!(status.is_ok_and(|s| s.success()));
        fs::create_dir_all(root.join(&persist)).unwrap();
        fs::write(root.join(&persist).join("validacion.md"), "draft reentry\n").unwrap();

        std::env::remove_var("SDDIA_LAB_ALLOW_DIRTY");
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::clear();

        let inputs = json!({
            "fix_name": "reentry-persist",
            "branch_name": branch,
            "persist_ref": persist,
            "execution_profile": { "git_required": true }
        });
        let out = run(root, &inputs, "bug-fix").expect("reentry init");
        let steps = out["git_steps"].as_array().unwrap();
        assert!(
            steps
                .iter()
                .any(|s| s.get("op") == Some(&json!("git_reentry"))),
            "steps: {steps:?}"
        );
    }

    #[test]
    fn run_dirty_outside_scope_aborts_without_system_fracture() {
        use std::process::Command;
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        link_capsule_target(root);
        fs::create_dir_all(root.join("pending")).unwrap();
        init_git_repo(root);
        fs::write(root.join("outside-dirty.txt"), "dirty\n").unwrap();
        let prior_out = Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(root)
            .output()
            .expect("rev-parse prior");
        let prior = String::from_utf8_lossy(&prior_out.stdout).trim().to_string();

        std::env::remove_var("SDDIA_LAB_ALLOW_DIRTY");
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::clear();

        let inputs = json!({
            "fix_name": "dirty-scope-test",
            "branch_name": "fix/dirty-scope-test",
            "persist_ref": fix("dirty-scope-test"),
            "execution_profile": { "git_required": true }
        });
        let err = run(root, &inputs, "bug-fix").expect_err("dirty abort");
        assert!(
            err.starts_with("dirty-worktree:"),
            "unexpected err: {err}"
        );
        assert!(err.contains("outside-dirty.txt"));
        assert_eq!(
            count_system_fracture_pending(root),
            0,
            "F-DIRTY-WORKTREE must not emit System_Fracture_Detected"
        );
        let head = Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(root)
            .output()
            .expect("rev-parse");
        let head = String::from_utf8_lossy(&head.stdout);
        assert_eq!(head.trim(), prior);
        let show = Command::new("git")
            .args(["show-ref", "--verify", "--quiet", "refs/heads/fix/dirty-scope-test"])
            .current_dir(root)
            .status()
            .expect("show-ref");
        assert!(!show.success(), "la rama nueva debe borrarse tras el abort dirty");
        assert!(
            !root
                .join(art(&fix("dirty-scope-test"), "objectives.md"))
                .is_file(),
            "el gate dirty aborta antes de mutar persist_ref"
        );
    }

    #[test]
    fn run_checkout_failure_stops_before_base_and_persist() {
        use std::process::Command;
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        link_capsule_target(root);
        init_git_repo(root);
        std::env::remove_var("SDDIA_LAB_ALLOW_DIRTY");
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::clear();

        let inputs = json!({
            "fix_name": "bad-branch",
            "branch_name": "fix/bad..name",
            "persist_ref": fix("bad-branch"),
            "base_branch": "main",
            "execution_profile": { "git_required": true }
        });
        let err = run(root, &inputs, "bug-fix").expect_err("checkout abort");
        assert!(
            err.starts_with("checkout-work-branch:"),
            "unexpected err: {err}"
        );
        let verify = Command::new("git")
            .args(["rev-parse", "--verify", "--quiet", "refs/heads/fix/bad..name"])
            .current_dir(root)
            .status();
        assert!(verify.is_ok_and(|s| !s.success()));
        assert!(!root.join(art(&fix("bad-branch"), "objectives.md")).is_file());
    }

    #[test]
    fn run_clean_tree_checks_out_work_branch_before_base_sync() {
        use std::process::Command;
        let td = tempfile::tempdir().unwrap();
        let root = td.path().join("repo");
        let origin = td.path().join("origin.git");
        fs::create_dir_all(&root).unwrap();
        write_cumulo(&root);
        link_capsule_target(&root);
        init_git_repo(&root);
        let rename = Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(&root)
            .status();
        assert!(rename.is_ok_and(|s| s.success()));
        let bare = Command::new("git")
            .args(["init", "--bare", "-b", "main"])
            .arg(&origin)
            .status();
        assert!(bare.is_ok_and(|s| s.success()));
        for args in [
            &["remote", "add", "origin", origin.to_str().unwrap()][..],
            &["push", "-u", "origin", "HEAD:main"][..],
            &["config", "pull.ff", "only"][..],
        ] {
            let status = Command::new("git").args(args).current_dir(&root).status();
            assert!(status.is_ok_and(|s| s.success()), "git {:?}", args);
        }
        let other = td.path().join("other");
        let clone = Command::new("git")
            .args(["clone", origin.to_str().unwrap(), other.to_str().unwrap()])
            .status();
        assert!(clone.is_ok_and(|s| s.success()));
        for args in [
            &["config", "user.email", "wsinit@test.local"][..],
            &["config", "user.name", "wsinit-test"][..],
        ] {
            let status = Command::new("git").args(args).current_dir(&other).status();
            assert!(status.is_ok_and(|s| s.success()));
        }
        fs::write(other.join("advance.txt"), "b\n").unwrap();
        for args in [&["add", "."][..], &["commit", "-m", "advance"][..], &["push"][..]] {
            let status = Command::new("git").args(args).current_dir(&other).status();
            assert!(status.is_ok_and(|s| s.success()), "git {:?}", args);
        }

        std::env::remove_var("SDDIA_LAB_ALLOW_DIRTY");
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::clear();
        let branch = "fix/ca1-clean";
        let inputs = json!({
            "fix_name": "ca1-clean",
            "branch_name": branch,
            "persist_ref": fix("ca1-clean"),
            "base_branch": "main",
            "execution_profile": { "git_required": true },
            "cycle_schema": "v1"
        });
        let out = run(&root, &inputs, "bug-fix").expect("clean init");
        let steps = out["git_steps"].as_array().unwrap();
        assert_eq!(steps[0]["op"], json!("checkout_feature"), "steps: {steps:?}");
        assert!(
            steps.iter().any(|s| s.get("op") == Some(&json!("checkout_base"))),
            "steps: {steps:?}"
        );
        let head = Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(&root)
            .output()
            .expect("head");
        assert_eq!(String::from_utf8_lossy(&head.stdout).trim(), branch);
        let tip = Command::new("git")
            .args(["rev-parse", branch, "main"])
            .current_dir(&root)
            .output()
            .expect("tips");
        let tips = String::from_utf8_lossy(&tip.stdout);
        let mut lines = tips.lines();
        let feature_tip = lines.next().unwrap_or("");
        let main_tip = lines.next().unwrap_or("");
        assert_eq!(feature_tip, main_tip, "la rama nueva queda sobre la base actualizada");
        assert!(!feature_tip.is_empty());
    }

    #[test]
    fn dot_vscode_untracked_is_not_reported_as_dirty() {
        use std::process::Command;

        assert!(path_in_scope(".vscode", &feat("x"), None, None, None));
        assert!(path_in_scope(".vscode/settings.json", &feat("x"), None, None, None));

        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        link_capsule_target(root);
        init_git_repo(root);
        std::fs::create_dir_all(root.join(".vscode")).unwrap();
        std::fs::write(root.join(".vscode/settings.json"), "{}\n").unwrap();

        let status = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(root)
            .output()
            .unwrap();
        let porcelain = String::from_utf8_lossy(&status.stdout);
        assert!(
            porcelain.contains(".vscode"),
            "fixture debe listar .vscode sin seguimiento: {porcelain}"
        );

        std::env::remove_var("SDDIA_LAB_ALLOW_DIRTY");
        let dirty =
            dirty_paths_outside_scope(root, root, &feat("x"), None, None, None).unwrap();
        assert!(dirty.is_empty(), ".vscode no debe ser dirty: {dirty:?}");
    }

    #[test]
    fn active_executions_registry_is_not_reported_as_dirty() {
        use crate::engine::execution_registry::{active_execution_entry, upsert_active_execution};
        use std::process::Command;

        assert!(path_in_scope(
            ".SddIA/state/active-executions.json",
            &feat("x"),
            None,
            None,
            None,
        ));
        assert!(path_in_scope(
            ".SddIA/state/active-executions.json.tmp",
            &feat("x"),
            None,
            None,
            None,
        ));
        assert!(path_in_scope(
            ".SddIA/state/active-executions.lock",
            &feat("x"),
            None,
            None,
            None,
        ));
        assert!(path_in_scope(
            ".SddIA/state/active-executions.aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee.tmp",
            &feat("x"),
            None,
            None,
            None,
        ));

        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        link_capsule_target(root);
        fs::create_dir_all(root.join(".SddIA/state")).unwrap();
        fs::write(root.join(".SddIA/state/.keep"), "").unwrap();
        init_git_repo(root);

        let persist_x = feat("x");
        upsert_active_execution(
            root,
            "exec-aut-98",
            active_execution_entry(
                "feature",
                ".SddIA/workspaces/feature/exec-aut-98/",
                Some(persist_x.as_str()),
                "running",
                &[],
            ),
        )
        .unwrap();
        assert!(root.join(".SddIA/state/active-executions.json").is_file());

        // Verificar que git status lo ve sin seguimiento y dirty_paths_outside_scope lo excluye.
        let status = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(root)
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&status.stdout)
            .contains(".SddIA/state/active-executions.json"));

        std::env::remove_var("SDDIA_LAB_ALLOW_DIRTY");
        let dirty =
            dirty_paths_outside_scope(root, root, &feat("x"), None, None, None).unwrap();
        assert!(dirty.is_empty(), "active-executions.json no debe ser dirty: {dirty:?}");
    }

    /// Layout mínimo tipo `project_binding::tests::layout` (cliente bajo repo temp).
    fn aut235_binding_layout(repo: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let uuid = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
        let client = repo.join("client-demo");
        fs::create_dir_all(client.join(".git")).unwrap();
        let _ = fs::set_permissions(client.join(".git"), fs::Permissions::from_mode(0o755));
        fs::create_dir_all(client.join(".SddIA")).unwrap();
        let fix_root = PersistKind::Fix.canonical_root();
        let feat_root = PersistKind::Feature.canonical_root();
        let manifest = format!(
            "---\nid: demo\nuuid: \"{uuid}\"\ngit_remote: https://example.invalid/demo.git\ndefault_branch: main\ndelivery_mode: branch_pr\ncontract_version: \"1.0.0\"\ncodex_slug: codex-software-engineering\ndocs_layout:\n  features: {feat_root}\n  fixes: {fix_root}\n  todos_pending: docs/todos/pending\n  todos_done: docs/todos/done\n---\n\n# demo\n"
        );
        fs::write(client.join(".SddIA/project.md"), manifest).unwrap();
        fs::create_dir_all(repo.join(".SddIA/projects")).unwrap();
        let index = format!(
            "---\nid: demo\nuuid: \"{uuid}\"\nproject_root: \"{}\"\nmanifest_ref: .SddIA/project.md\ncodex_slug: codex-software-engineering\nstatus: active\n---\n\n# demo\n",
            client.display()
        );
        fs::write(repo.join(".SddIA/projects/demo.md"), index).unwrap();
        client
    }

    fn aut235_frontmatter_persist_ref(objectives: &str) -> String {
        let fm = objectives
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---"))
            .map(|(fm, _)| fm)
            .unwrap_or("");
        fm.lines()
            .find_map(|l| l.strip_prefix("persist_ref:").map(|v| v.trim().to_string()))
            .unwrap_or_default()
    }

    #[test]
    fn aut235_persist_ref_relative_with_project_binding() {
        let _scope = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let client = aut235_binding_layout(root);

        let logical = fix("aut235-bound");
        let inputs = json!({
            "project_slug": "demo",
            "fix_name": "aut235-bound",
            "branch_name": "fix/aut235-bound",
            "persist_ref": logical,
            "bug_summary": "AUT-235 relative persist_ref",
            "cycle_schema": "v1"
        });
        let out = run(root, &inputs, "bug-fix").expect("run ok");
        let out_ref = out["persist_ref"].as_str().unwrap_or("");
        assert_eq!(out_ref, logical, "out.persist_ref debe ser el relativo lógico");
        assert!(
            !out_ref.starts_with('/'),
            "out.persist_ref no debe ser absoluto: {out_ref}"
        );
        let client_abs = client.to_string_lossy().replace('\\', "/");
        assert!(
            !out_ref.starts_with(&client_abs),
            "out.persist_ref no debe prefijar project_root: {out_ref}"
        );

        let objectives_path = client.join(art(&logical, "objectives.md"));
        assert!(
            objectives_path.is_file(),
            "objectives.md bajo project_root: {}",
            objectives_path.display()
        );
        let body = fs::read_to_string(&objectives_path).unwrap();
        let fm_ref = aut235_frontmatter_persist_ref(&body);
        assert_eq!(fm_ref, logical, "frontmatter persist_ref relativo");
        assert!(!fm_ref.starts_with('/'), "frontmatter no absoluto: {fm_ref}");
        assert!(
            !fm_ref.contains(&client_abs),
            "frontmatter sin path de host: {fm_ref}"
        );
    }

    #[test]
    fn aut235_persist_ref_relative_without_binding() {
        let _scope = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);

        let logical = fix("aut235-unbound");
        let inputs = json!({
            "fix_name": "aut235-unbound",
            "branch_name": "fix/aut235-unbound",
            "persist_ref": logical,
            "bug_summary": "AUT-235 unbound relative",
            "cycle_schema": "v1"
        });
        let out = run(root, &inputs, "bug-fix").expect("run ok");
        let out_ref = out["persist_ref"].as_str().unwrap_or("");
        assert_eq!(out_ref, logical);
        assert!(!out_ref.starts_with('/'));
        let body = fs::read_to_string(root.join(art(&logical, "objectives.md"))).unwrap();
        assert_eq!(aut235_frontmatter_persist_ref(&body), logical);
    }

    #[test]
    fn aut235_persist_ref_absolute_input_relativized_with_binding() {
        let _scope = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let client = aut235_binding_layout(root);

        let logical = fix("aut235-abs-in");
        let abs_in = client.join(&logical).to_string_lossy().replace('\\', "/");
        let inputs = json!({
            "project_slug": "demo",
            "fix_name": "aut235-abs-in",
            "branch_name": "fix/aut235-abs-in",
            "persist_ref": abs_in,
            "bug_summary": "AUT-235 abs input under project_root",
            "cycle_schema": "v1"
        });
        let out = run(root, &inputs, "bug-fix").expect("run ok");
        let out_ref = out["persist_ref"].as_str().unwrap_or("");
        assert_eq!(out_ref, logical, "abs bajo project_root → relativo");
        assert!(!out_ref.starts_with('/'));
        let body = fs::read_to_string(client.join(art(&logical, "objectives.md"))).unwrap();
        assert_eq!(aut235_frontmatter_persist_ref(&body), logical);
    }

    #[test]
    fn aut269_project_root_relative_with_project_binding() {
        let _scope = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let client = aut235_binding_layout(root);

        let logical = fix("aut269-wsinit");
        let inputs = json!({
            "project_slug": "demo",
            "fix_name": "aut269-wsinit",
            "branch_name": "fix/aut269-wsinit",
            "persist_ref": logical,
            "bug_summary": "AUT-269 project_root relative",
            "cycle_schema": "v1"
        });
        let out = run(root, &inputs, "bug-fix").expect("run ok");
        let out_ref = out["persist_ref"].as_str().unwrap_or("");
        assert_eq!(out_ref, logical, "persist_ref sigue relativo (AUT-235)");
        assert!(!out_ref.starts_with('/'));

        let pr = out["project_root"].as_str().unwrap_or("");
        assert!(!pr.is_empty(), "project_root presente");
        assert!(!pr.starts_with('/'), "project_root no path de host: {pr}");
        let client_rel = client
            .strip_prefix(root)
            .expect("client bajo root")
            .to_string_lossy()
            .replace('\\', "/");
        assert_eq!(pr, client_rel, "project_root relativo al repo Core: {pr}");
    }

    #[test]
    fn aut174_local_branch_name_parses_star_and_plus_markers() {
        assert_eq!(
            local_branch_name_from_list_line("* fix/foo   abc1234 msg"),
            Some("fix/foo".into())
        );
        assert_eq!(
            local_branch_name_from_list_line("+ fix/bar   def5678 msg"),
            Some("fix/bar".into())
        );
        assert_eq!(
            local_branch_name_from_list_line("  remotes/origin/main   xyz"),
            None
        );
    }

    fn aut174_stash_tip_oid(repo: &Path) -> String {
        use std::process::Command;
        let out = Command::new("git")
            .args(["rev-parse", "stash@{0}"])
            .current_dir(repo)
            .output()
            .expect("stash rev-parse");
        assert!(
            out.status.success(),
            "stash@{0} ausente: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    #[test]
    fn aut174_workspace_init_preserves_existing_stash_oid() {
        use std::process::Command;
        let td = tempfile::tempdir().unwrap();
        let root = td.path().join("repo");
        let origin = td.path().join("origin.git");
        fs::create_dir_all(&root).unwrap();
        write_cumulo(&root);
        link_capsule_target(&root);
        init_git_repo(&root);
        Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(
            Command::new("git")
                .args(["init", "--bare", "-b", "main"])
                .arg(&origin)
                .status()
                .is_ok_and(|s| s.success())
        );
        for args in [
            &["remote", "add", "origin", origin.to_str().unwrap()][..],
            &["push", "-u", "origin", "HEAD:main"][..],
            &["config", "pull.ff", "only"][..],
        ] {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(&root)
                    .status()
                    .is_ok_and(|s| s.success())
            );
        }
        fs::write(root.join("tracked.txt"), "v1\n").unwrap();
        for args in [&["add", "tracked.txt"][..], &["commit", "-m", "track"][..]] {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(&root)
                    .status()
                    .is_ok_and(|s| s.success())
            );
        }
        Command::new("git")
            .args(["push"])
            .current_dir(&root)
            .status()
            .unwrap();
        fs::write(root.join("tracked.txt"), "v2-stash\n").unwrap();
        let stash = Command::new("git")
            .args(["stash", "push", "-m", "aut174-fixture", "--", "tracked.txt"])
            .current_dir(&root)
            .status()
            .expect("stash push");
        assert!(stash.success());
        let before = aut174_stash_tip_oid(&root);

        std::env::remove_var("SDDIA_LAB_ALLOW_DIRTY");
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::clear();
        let branch = "fix/aut174-stash";
        let inputs = json!({
            "fix_name": "aut174-stash",
            "branch_name": branch,
            "persist_ref": fix("aut174-stash"),
            "base_branch": "main",
            "execution_profile": { "git_required": true },
            "cycle_schema": "v1"
        });
        run(&root, &inputs, "bug-fix").expect("workspace init ok");
        let after = aut174_stash_tip_oid(&root);
        assert_eq!(
            before, after,
            "stash tip OID debe permanecer intacto tras workspace-init"
        );
    }

    #[test]
    fn aut174_resume_skips_delete_recreate_when_branch_has_local_commits() {
        use std::process::Command;
        let td = tempfile::tempdir().unwrap();
        let root = td.path().join("repo");
        let origin = td.path().join("origin.git");
        fs::create_dir_all(&root).unwrap();
        write_cumulo(&root);
        link_capsule_target(&root);
        init_git_repo(&root);
        Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(&root)
            .status()
            .unwrap();
        let bare = Command::new("git")
            .args(["init", "--bare", "-b", "main"])
            .arg(&origin)
            .status()
            .unwrap();
        assert!(bare.success());
        for args in [
            &["remote", "add", "origin", origin.to_str().unwrap()][..],
            &["push", "-u", "origin", "HEAD:main"][..],
            &["config", "pull.ff", "only"][..],
        ] {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(&root)
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            );
        }
        let branch = "fix/aut174-resume";
        assert!(
            Command::new("git")
                .args(["checkout", "-b", branch])
                .current_dir(&root)
                .status()
                .is_ok_and(|s| s.success())
        );
        fs::write(root.join("resume-local.txt"), "ahead\n").unwrap();
        for args in [&["add", "."][..], &["commit", "-m", "resume-local"][..]] {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(&root)
                    .status()
                    .is_ok_and(|s| s.success())
            );
        }
        let ahead_tip = String::from_utf8_lossy(
            &Command::new("git")
                .args(["rev-parse", "HEAD"])
                .current_dir(&root)
                .output()
                .unwrap()
                .stdout,
        )
        .trim()
        .to_string();
        assert!(
            Command::new("git")
                .args(["checkout", "main"])
                .current_dir(&root)
                .status()
                .is_ok_and(|s| s.success())
        );

        std::env::remove_var("SDDIA_LAB_ALLOW_DIRTY");
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::clear();
        let inputs = json!({
            "fix_name": "aut174-resume",
            "branch_name": branch,
            "persist_ref": fix("aut174-resume"),
            "base_branch": "main",
            "resume": true,
            "execution_profile": { "git_required": true },
            "cycle_schema": "v1"
        });
        let out = run(&root, &inputs, "bug-fix").expect("resume init");
        let steps = out["git_steps"].as_array().unwrap();
        assert!(
            !steps.iter().any(|s| {
                s.get("op") == Some(&json!("delete_new_feature_before_recreate"))
                    && s.get("result").and_then(|r| r.get("gitStdout")).is_some()
            }),
            "resume no debe forzar delete_new_feature_before_recreate: {steps:?}"
        );
        let tip_after = String::from_utf8_lossy(
            &Command::new("git")
                .args(["rev-parse", branch])
                .current_dir(&root)
                .output()
                .unwrap()
                .stdout,
        )
        .trim()
        .to_string();
        assert_eq!(ahead_tip, tip_after, "commits locales preservados en resume");
    }

    #[test]
    fn aut174_worktree_plus_prefix_makes_branch_existed_true() {
        use std::process::Command;
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        let wt = td.path().join("wt");
        write_cumulo(root);
        link_capsule_target(root);
        init_git_repo(root);
        assert!(
            Command::new("git")
                .args(["branch", "-M", "main"])
                .current_dir(root)
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        );
        let branch = "fix/aut174-wt";
        assert!(
            Command::new("git")
                .args(["checkout", "-b", branch])
                .current_dir(root)
                .status()
                .is_ok_and(|s| s.success())
        );
        fs::write(root.join("wt.txt"), "x\n").unwrap();
        assert!(
            Command::new("git")
                .args(["add", "wt.txt"])
                .current_dir(root)
                .status()
                .is_ok_and(|s| s.success())
        );
        assert!(
            Command::new("git")
                .args(["commit", "-m", "wt-seed"])
                .current_dir(root)
                .status()
                .is_ok_and(|s| s.success())
        );
        assert!(
            Command::new("git")
                .args(["checkout", "main"])
                .current_dir(root)
                .status()
                .is_ok_and(|s| s.success())
        );
        assert!(
            Command::new("git")
                .args(["worktree", "add", wt.to_str().unwrap(), branch])
                .current_dir(root)
                .status()
                .is_ok_and(|s| s.success())
        );
        assert!(
            local_branch_exists(root, root, branch).expect("branch_list"),
            "rama con marcador + debe contar como existente"
        );
        let _ = Command::new("git")
            .args(["worktree", "remove", wt.to_str().unwrap(), "--force"])
            .current_dir(root)
            .status();
    }

    fn aut283_mission(text: &str) -> String {
        let rest = text
            .split_once("## Misión")
            .map(|(_, r)| r)
            .unwrap_or("");
        let rest = rest.trim_start_matches(['\n', '\r']);
        let end = rest.find("## Alcance").unwrap_or(rest.len());
        rest[..end].trim().to_string()
    }

    fn aut283_write_opaque(root: &Path, tracker: &str) {
        let rel = "docs/todos/pending/aut283-item.md";
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let name = path.file_name().and_then(|s| s.to_str()).unwrap();
        assert!(name.len() <= 128, "ecryptfs file_name");
        fs::write(
            path,
            format!(
                "---\ntracker_ref: {tracker}\ndocument_id: aut283-fixture\n---\n\n# Mision fixture aut283\n\nParrafo destilable unico.\n"
            ),
        )
        .unwrap();
    }

    fn aut283_feature(slug: &str, extra: serde_json::Value) -> serde_json::Value {
        let mut inputs = json!({
            "feature_name": slug,
            "branch_name": format!("feat/{slug}"),
            "persist_ref": feat(slug),
            "base_branch": "main",
            "execution_profile": { "git_required": false }
        });
        if let (Some(obj), Some(add)) = (inputs.as_object_mut(), extra.as_object()) {
            for (k, v) in add {
                obj.insert(k.clone(), v.clone());
            }
        }
        inputs
    }

    fn aut283_objectives(root: &Path, slug: &str) -> String {
        fs::read_to_string(root.join(feat(slug)).join("objectives.md")).unwrap()
    }

    #[test]
    fn aut283_hydrate_from_item_ref() {
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let tracker = "AUT-283-FIXTURE";
        aut283_write_opaque(root, tracker);
        let inputs = aut283_feature("aut283-hydrate", json!({"item_ref": tracker}));
        run(root, &inputs, "feature").expect("run ok");
        let text = aut283_objectives(root, "aut283-hydrate");
        assert!(text.contains("pbi_ref: AUT-283-FIXTURE\n"));
        let mission = aut283_mission(&text);
        assert!(mission.contains("Mision fixture aut283"));
        assert!(mission.contains("Parrafo destilable unico."));
        assert_ne!(mission, "feature aut283-hydrate");
    }

    #[test]
    fn aut283_hydrate_from_tracker_ref() {
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let tracker = "AUT-283-FIXTURE";
        aut283_write_opaque(root, tracker);
        let inputs = aut283_feature("aut283-tracker", json!({"tracker_ref": tracker}));
        run(root, &inputs, "feature").expect("run ok");
        let text = aut283_objectives(root, "aut283-tracker");
        assert!(text.contains("pbi_ref: AUT-283-FIXTURE\n"));
        let mission = aut283_mission(&text);
        assert!(mission.contains("Mision fixture aut283"));
        assert_ne!(mission, "feature aut283-tracker");
    }

    #[test]
    fn aut283_explicit_refined_wins() {
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        aut283_write_opaque(root, "AUT-283-FIXTURE");
        let inputs = aut283_feature(
            "aut283-explicit",
            json!({
                "item_ref": "AUT-283-FIXTURE",
                "refined_requirements": "Cuerpo explicito gana"
            }),
        );
        run(root, &inputs, "feature").expect("run ok");
        let text = aut283_objectives(root, "aut283-explicit");
        assert!(text.contains("pbi_ref: AUT-283-FIXTURE\n"));
        assert_eq!(aut283_mission(&text), "Cuerpo explicito gana");
    }

    #[test]
    fn aut283_missing_markdown_fail_soft() {
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let inputs = aut283_feature("aut283-missing", json!({"item_ref": "AUT-999"}));
        run(root, &inputs, "feature").expect("run ok");
        let text = aut283_objectives(root, "aut283-missing");
        assert!(text.contains("pbi_ref: AUT-999\n"));
        assert_eq!(aut283_mission(&text), "feature aut283-missing");
    }

    #[test]
    fn aut283_pbi_path_body() {
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let rel = "docs/todos/pending/aut283-path.md";
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let name = path.file_name().and_then(|s| s.to_str()).unwrap();
        assert!(name.len() <= 128, "ecryptfs file_name");
        fs::write(
            path,
            "---\ndocument_id: aut283-path\n---\n\n# Cuerpo por ruta\n\nTexto de ruta pbi.\n",
        )
        .unwrap();
        let inputs = aut283_feature("aut283-path", json!({"pbi_ref": rel}));
        run(root, &inputs, "feature").expect("run ok");
        let text = aut283_objectives(root, "aut283-path");
        assert!(text.contains(&format!("pbi_ref: {rel}\n")));
        let mission = aut283_mission(&text);
        assert!(mission.contains("Cuerpo por ruta"));
        assert!(mission.contains("Texto de ruta pbi."));
    }

    #[test]
    fn aut283_resolve_tracker_ref_includes_item_ref() {
        let inputs = json!({"item_ref": "AUT-283-FIXTURE"});
        assert_eq!(
            super::super::llm_interaction_audit::resolve_tracker_ref(&inputs).as_deref(),
            Some("AUT-283-FIXTURE")
        );
        assert_eq!(
            super::super::tracker_pbi_meta::resolve_tracker_ref_for_lifecycle(
                Path::new("."),
                &inputs
            )
            .as_deref(),
            Some("AUT-283-FIXTURE")
        );
    }

    fn aut286_mission(text: &str) -> String {
        aut283_mission(text)
    }

    fn aut286_docs_layout() -> String {
        let feat_root = PersistKind::Feature.canonical_root();
        let fix_root = PersistKind::Fix.canonical_root();
        format!(
            "docs_layout:\n  features: {feat_root}\n  fixes: {fix_root}\n  todos_pending: docs/todos/pending\n  todos_done: docs/todos/done"
        )
    }

    fn aut286_write_linear_project(core: &Path, slug: &str) {
        fs::create_dir_all(core.join(".SddIA/projects")).unwrap();
        let root_abs = core
            .canonicalize()
            .unwrap_or_else(|_| core.to_path_buf())
            .display()
            .to_string()
            .replace('\\', "/");
        fs::write(
            core.join(".SddIA/projects").join(format!("{slug}.md")),
            format!(
                "---\nid: {slug}\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\nproject_root: \"{root_abs}\"\nmanifest_ref: .SddIA/{slug}.md\ncodex_slug: codex-software-engineering\nstatus: active\n---\n"
            ),
        )
        .unwrap();
        let layout = aut286_docs_layout();
        fs::write(
            core.join(".SddIA").join(format!("{slug}.md")),
            format!(
                "---\nid: {slug}\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\ngit_remote: https://example.invalid/lab.git\ndefault_branch: main\ndelivery_mode: branch_pr\ncontract_version: \"1.3.0\"\ncodex_slug: codex-software-engineering\ntracker:\n  provider: linear\n  team_key: MAN\n  project_id: lab-project-uuid\n  state_map:\n    done: Done\n{layout}\n---\n"
            ),
        )
        .unwrap();
    }

    fn aut286_cleanup_linear(core: &Path, slug: &str) {
        let _ = fs::remove_file(core.join(".SddIA/projects").join(format!("{slug}.md")));
        let _ = fs::remove_file(core.join(".SddIA").join(format!("{slug}.md")));
        let _ = fs::remove_file(core.join(".SddIA/lab-linear-store.json"));
        let real = crate::core::repo::find_repo_root().expect("repo");
        assert!(
            !real.join(".SddIA/lab-linear-store.json").exists(),
            "store lab no debe quedar en worktree real"
        );
    }

    fn aut286_prep_linear_core(core: &Path) -> String {
        use std::os::unix::fs::PermissionsExt;
        std::env::remove_var("SDDIA_LAB_MOCK_LINEAR_URL");
        std::env::remove_var("SDDIA_LINEAR_API_URL");
        // No dejar RESET_STORE=1 en el padre: cada hijo lo heredaría y vaciaría el store.
        std::env::remove_var("SDDIA_LAB_RESET_STORE");
        let _ = fs::remove_file(core.join(".SddIA/lab-linear-store.json"));
        fs::create_dir_all(core.join(".git")).unwrap();
        let _ = fs::set_permissions(core.join(".git"), fs::Permissions::from_mode(0o755));
        let slug = format!("aut286-{}", uuid::Uuid::new_v4().simple());
        aut286_write_linear_project(core, &slug);
        slug
    }

    #[test]
    fn aut286_hydrate_from_linear_fetch() {
        let _parallel = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let lab = crate::engine::eda_port::test_lab::isolated_repo_with_sddia_symlink();
        let core = lab.root.clone();
        let _hold = lab;
        let _env = crate::engine::eda_port::test_lab::LabOutboundEnvGuard::enter(Some(core.as_path()));
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let slug = aut286_prep_linear_core(&core);
        let inputs_base = json!({"project_slug": slug});
        let created = super::super::tracker_lifecycle_port::invoke(
            &core,
            &inputs_base,
            json!({
                "operation": "create_issue",
                "title": "AUT-286-FIXTURE",
                "description": "---\ndocument_id: AUT-286-FIXTURE\nstatus: pending\n---\n\n# Mision fixture aut286\n\nParrafo remoto destilable unico.\n",
                "team_key": "MAN",
                "labels": ["pbi"],
            }),
            "tracker-stamp",
        )
        .expect("create_issue");
        let issue_ref = created["issue_ref"].as_str().expect("issue_ref").to_string();
        assert!(issue_ref.starts_with("MAN-"), "{issue_ref}");

        let inputs = aut283_feature(
            "aut286-solo-linear",
            json!({
                "item_ref": issue_ref,
                "project_slug": slug,
            }),
        );
        run(&core, &inputs, "feature").expect("run ok");
        let text = aut283_objectives(&core, "aut286-solo-linear");
        assert!(text.contains(&format!("pbi_ref: {issue_ref}\n")));
        let mission = aut286_mission(&text);
        assert!(
            mission.contains("Mision fixture aut286"),
            "mission={mission:?}"
        );
        assert!(
            mission.contains("Parrafo remoto destilable unico."),
            "mission={mission:?}"
        );
        assert_ne!(mission, "feature aut286-solo-linear");
        aut286_cleanup_linear(&core, &slug);
    }

    #[test]
    fn aut286_explicit_refined_wins_over_remote() {
        let _parallel = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let lab = crate::engine::eda_port::test_lab::isolated_repo_with_sddia_symlink();
        let core = lab.root.clone();
        let _hold = lab;
        let _env = crate::engine::eda_port::test_lab::LabOutboundEnvGuard::enter(Some(core.as_path()));
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let slug = aut286_prep_linear_core(&core);
        let inputs_base = json!({"project_slug": slug});
        let created = super::super::tracker_lifecycle_port::invoke(
            &core,
            &inputs_base,
            json!({
                "operation": "create_issue",
                "title": "AUT-286-EXPLICIT",
                "description": "---\ndocument_id: AUT-286-EXPLICIT\n---\n\n# Remoto no debe ganar\n\nTexto remoto.\n",
                "team_key": "MAN",
                "labels": ["pbi"],
            }),
            "tracker-stamp",
        )
        .expect("create_issue");
        let issue_ref = created["issue_ref"].as_str().expect("issue_ref").to_string();
        let inputs = aut283_feature(
            "aut286-explicit",
            json!({
                "item_ref": issue_ref,
                "project_slug": slug,
                "refined_requirements": "Cuerpo explicito gana sobre remoto"
            }),
        );
        run(&core, &inputs, "feature").expect("run ok");
        let text = aut283_objectives(&core, "aut286-explicit");
        assert_eq!(
            aut286_mission(&text),
            "Cuerpo explicito gana sobre remoto"
        );
        aut286_cleanup_linear(&core, &slug);
    }

    #[test]
    fn aut286_local_markdown_wins_over_remote() {
        let _parallel = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let lab = crate::engine::eda_port::test_lab::isolated_repo_with_sddia_symlink();
        let core = lab.root.clone();
        let _hold = lab;
        let _env = crate::engine::eda_port::test_lab::LabOutboundEnvGuard::enter(Some(core.as_path()));
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let slug = aut286_prep_linear_core(&core);
        let inputs_base = json!({"project_slug": slug});
        let created = super::super::tracker_lifecycle_port::invoke(
            &core,
            &inputs_base,
            json!({
                "operation": "create_issue",
                "title": "AUT-286-FS",
                "description": "---\ndocument_id: AUT-286-FS\n---\n\n# Remoto no debe ganar\n\nTexto remoto.\n",
                "team_key": "MAN",
                "labels": ["pbi"],
            }),
            "tracker-stamp",
        )
        .expect("create_issue");
        let issue_ref = created["issue_ref"].as_str().expect("issue_ref").to_string();
        let rel = "docs/todos/pending/aut286-local.md";
        let path = core.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            format!(
                "---\ntracker_ref: {issue_ref}\ndocument_id: aut286-local\n---\n\n# Mision local aut286\n\nParrafo local gana sobre remoto.\n"
            ),
        )
        .unwrap();
        let inputs = aut283_feature(
            "aut286-fs-wins",
            json!({
                "item_ref": issue_ref,
                "project_slug": slug,
            }),
        );
        run(&core, &inputs, "feature").expect("run ok");
        let text = aut283_objectives(&core, "aut286-fs-wins");
        let mission = aut286_mission(&text);
        assert!(mission.contains("Mision local aut286"), "mission={mission:?}");
        assert!(
            mission.contains("Parrafo local gana sobre remoto."),
            "mission={mission:?}"
        );
        assert!(!mission.contains("Remoto no debe ganar"));
        let _ = fs::remove_file(&path);
        aut286_cleanup_linear(&core, &slug);
    }

    fn aut381_bugfix_inputs(slug: &str, extra: serde_json::Value) -> serde_json::Value {
        let mut inputs = json!({
            "fix_name": slug,
            "branch_name": format!("fix/{slug}"),
            "persist_ref": fix(slug),
            "base_branch": "main",
            "bug_summary": "Resumen breve sin criterios extraibles.",
            "execution_profile": { "git_required": false },
            "cycle_schema": "v2",
        });
        if let (Some(obj), Some(add)) = (inputs.as_object_mut(), extra.as_object()) {
            for (k, v) in add {
                obj.insert(k.clone(), v.clone());
            }
        }
        inputs
    }

    #[test]
    fn aut381_bugfix_brief_summary_hydrates_linear_criteria() {
        let _parallel = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let lab = crate::engine::eda_port::test_lab::isolated_repo_with_sddia_symlink();
        let core = lab.root.clone();
        let _hold = lab;
        let _env = crate::engine::eda_port::test_lab::LabOutboundEnvGuard::enter(Some(core.as_path()));
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let slug = aut286_prep_linear_core(&core);
        let inputs_base = json!({"project_slug": slug});
        let created = super::super::tracker_lifecycle_port::invoke(
            &core,
            &inputs_base,
            json!({
                "operation": "create_issue",
                "title": "AUT-381-HYDRATE",
                "description": "AC-1: Criterio remoto desde Linear para bug-fix v2.",
                "team_key": "MAN",
                "labels": ["pbi"],
            }),
            "tracker-stamp",
        )
        .expect("create_issue");
        let issue_ref = created["issue_ref"].as_str().expect("issue_ref").to_string();
        let inputs = aut381_bugfix_inputs(
            "aut381-hydrate",
            json!({"item_ref": issue_ref, "project_slug": slug}),
        );
        run(&core, &inputs, "bug-fix").expect("run ok");
        let obj_json = fs::read_to_string(core.join(fix("aut381-hydrate")).join("objectives.json")).unwrap();
        let parsed: Value = serde_json::from_str(&obj_json).unwrap();
        let criteria = parsed["payload"]["criteria"]
            .as_array()
            .expect("payload.criteria");
        assert!(criteria.iter().any(|c| c.get("id").and_then(|v| v.as_str()) == Some("AC-1")));
        aut286_cleanup_linear(&core, &slug);
    }

    #[test]
    fn aut381_bugfix_summary_with_acs_skips_fetch() {
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        let inputs = aut381_bugfix_inputs(
            "aut381-explicit-ac",
            json!({
                "tracker_ref": "AUT-381-LOCAL",
                "bug_summary": "AC-1: Criterio local gana sobre fetch hipotetico.",
            }),
        );
        run(root, &inputs, "bug-fix").expect("run ok");
        let obj_json = fs::read_to_string(root.join(fix("aut381-explicit-ac")).join("objectives.json")).unwrap();
        let parsed: Value = serde_json::from_str(&obj_json).unwrap();
        let criteria = parsed["payload"]["criteria"].as_array().unwrap();
        assert_eq!(criteria[0].get("id").and_then(|v| v.as_str()), Some("AC-1"));
    }

    fn aut381_init_git_main_with_origin(root: &Path, origin: &Path) {
        use std::process::Command;
        init_git_repo(root);
        assert!(
            Command::new("git")
                .args(["branch", "-M", "main"])
                .current_dir(root)
                .status()
                .is_ok_and(|s| s.success())
        );
        let _ = fs::remove_dir_all(origin);
        assert!(
            Command::new("git")
                .args(["init", "--bare"])
                .arg(&origin)
                .status()
                .is_ok_and(|s| s.success())
        );
        assert!(
            Command::new("git")
                .args(["remote", "add", "origin"])
                .arg(&origin)
                .current_dir(root)
                .status()
                .is_ok_and(|s| s.success())
        );
        assert!(
            Command::new("git")
                .args(["push", "-u", "origin", "main"])
                .current_dir(root)
                .status()
                .is_ok_and(|s| s.success())
        );
    }

    #[test]
    fn aut381_wire_objectives_failure_rolls_back_ephemeral_branch() {
        use std::process::Command;
        let td = tempfile::tempdir().unwrap();
        let root = td.path().join("repo");
        fs::create_dir_all(&root).unwrap();
        let origin = td.path().join("origin.git");
        write_cumulo(&root);
        link_capsule_target(&root);
        aut381_init_git_main_with_origin(&root, &origin);
        std::env::remove_var("SDDIA_LAB_ALLOW_DIRTY");
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::clear();
        let prior = String::from_utf8_lossy(
            &Command::new("git")
                .args(["rev-parse", "--abbrev-ref", "HEAD"])
                .current_dir(&root)
            .output()
            .unwrap()
            .stdout,
        )
        .trim()
        .to_string();
        let inputs = aut381_bugfix_inputs(
            "aut381-rollback",
            json!({
                "tracker_ref": "AUT-381-MISS",
                "execution_profile": { "git_required": true },
            }),
        );
        let err = run(&root, &inputs, "bug-fix").expect_err("wire empty");
        assert!(
            err.contains("CRITERIA_EXTRACTION_EMPTY") || err.contains("CRITERIA"),
            "err={err}"
        );
        let head_out = Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(&root)
            .output()
            .unwrap();
        let head = String::from_utf8_lossy(&head_out.stdout);
        assert_eq!(head.trim(), prior);
        let show = Command::new("git")
            .args([
                "show-ref",
                "--verify",
                "--quiet",
                "refs/heads/fix/aut381-rollback",
            ])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(!show.success());
    }

    #[test]
    fn aut286_remote_miss_fail_soft() {
        // O-4: sin tracker remoto / Unconfigured → misión genérica.
        // Soltar LabSkipGit antes de ParallelLabGuard (evitar inversión de locks).
        {
            let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
            let td = tempfile::tempdir().unwrap();
            let root = td.path();
            write_cumulo(root);
            let inputs = aut283_feature("aut286-unconfigured", json!({"item_ref": "AUT-286-MISS"}));
            run(root, &inputs, "feature").expect("run ok");
            let text = aut283_objectives(root, "aut286-unconfigured");
            assert!(text.contains("pbi_ref: AUT-286-MISS\n"));
            assert_eq!(aut286_mission(&text), "feature aut286-unconfigured");
        }

        // O-5: remoto configurado pero fetch falla → fail-soft.
        // Orden de locks: ParallelLabGuard → LabSkipGitEnvGuard (igual que el resto).
        let _parallel = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let lab = crate::engine::eda_port::test_lab::isolated_repo_with_sddia_symlink();
        let core = lab.root.clone();
        let _hold = lab;
        let _env = crate::engine::eda_port::test_lab::LabOutboundEnvGuard::enter(Some(core.as_path()));
        let _skip_git = crate::engine::eda_port::test_lab::LabSkipGitEnvGuard::set("1");
        let slug = aut286_prep_linear_core(&core);
        let inputs = aut283_feature(
            "aut286-fetch-miss",
            json!({
                "item_ref": "MISSING-1",
                "project_slug": slug,
            }),
        );
        run(&core, &inputs, "feature").expect("run ok");
        let text = aut283_objectives(&core, "aut286-fetch-miss");
        assert!(text.contains("pbi_ref: MISSING-1\n"));
        assert_eq!(aut286_mission(&text), "feature aut286-fetch-miss");
        aut286_cleanup_linear(&core, &slug);
    }

}
