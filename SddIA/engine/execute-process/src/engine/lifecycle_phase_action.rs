//! AUT-75 — sello de estado del ítem como acción de fase (no vía suscriptor de eventos).

use super::cycle_persist::{self, PersistRef, RepoArtifactFs};
use sw_cycle_persist::ops::{lifecycle_v2_bool_from_persist_ref, LifecycleV2Op};
use super::handlers::tracker_stamp;
use super::item_lifecycle_frontmatter::{
    self, yaml_patch_forge_closed, yaml_patch_forge_started, yaml_patch_pr_opened,
    yaml_patch_review_ci_green, yaml_patch_review_ci_red, yaml_patch_validation_apto,
    yaml_patch_validation_no_apto, COLUMN_IN_PROGRESS, COLUMN_IN_VALIDATION, COLUMN_IN_REVIEW,
    COLUMN_VALIDATED, COLUMN_DONE,
};
use super::project_binding::{self, TrackerConfig};
use super::tracker_lifecycle_port;
use super::tracker_pbi_meta;
use chrono::Utc;
use serde_json::{json, Value};
use serde_yaml::Value as YamlValue;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleMilestone {
    ForgeStarted,
    ForgeClosed,
    ValidationApto,
    ValidationNoApto,
    PrOpened,
    ReviewCiGreen,
    ReviewCiRed,
}

const SOURCE: &str = "lifecycle-phase-action";

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn iso_date() -> String {
    Utc::now().format("%Y-%m-%d").to_string()
}

pub fn persist_ref_from_inputs(repo: &Path, inputs: &Value) -> Option<PathBuf> {
    let persist = str_field(inputs, "persist_ref")?;
    let p = if Path::new(&persist).is_absolute() {
        PathBuf::from(&persist)
    } else {
        repo.join(&persist)
    };
    Some(p)
}

fn v2(repo: &Path, inputs: &Value, op: LifecycleV2Op) -> Option<bool> {
    str_field(inputs, "persist_ref").and_then(|p| lifecycle_v2_bool_from_persist_ref(&RepoArtifactFs::new(repo), &p, op))
}

pub fn persist_forge_artifacts_ready(repo: &Path, inputs: &Value) -> bool {
    let Some(dir) = persist_ref_from_inputs(repo, inputs) else {
        return false;
    };
    let impl_ok = dir.join("implementation.md").is_file();
    if let Some(v) = v2(repo, inputs, LifecycleV2Op::ForgeReady(impl_ok)) { return v; }
    impl_ok && dir.join("execution.md").is_file()
}

/// AUT-166: strip YAML frontmatter (`---` … `---`) and return the markdown body.
pub fn strip_markdown_frontmatter(raw: &str) -> &str {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with("---") {
        return raw;
    }
    let after_open = &trimmed[3..];
    let after_open = after_open.strip_prefix('\n').unwrap_or(after_open);
    match after_open.find("\n---") {
        Some(idx) => {
            let rest = &after_open[idx + 4..];
            rest.strip_prefix('\n').unwrap_or(rest)
        }
        None => raw,
    }
}

/// AUT-166: canonical markers that mean Ejecución oracles did not complete.
pub fn execution_body_oracles_incomplete(body: &str) -> bool {
    let body = strip_markdown_frontmatter(body);
    let lower = body.to_ascii_lowercase();
    lower.contains("no ejecutado")
        || lower.contains("shell rejected")
        || lower.contains("oráculos pendientes")
        || lower.contains("oraculos pendientes")
        || lower.contains("parcial") // AUT-193
}

/// `true` when `execution.md` exists under `persist_ref` and its body trips the incomplete predicate.
pub fn persist_execution_oracles_incomplete(repo: &Path, inputs: &Value) -> bool {
    if let Some(v) = v2(repo, inputs, LifecycleV2Op::OraclesIncomplete) { return v; }
    let Some(dir) = persist_ref_from_inputs(repo, inputs) else {
        return false;
    };
    let path = dir.join("execution.md");
    if !path.is_file() {
        return false;
    }
    match fs::read_to_string(&path) {
        Ok(raw) => execution_body_oracles_incomplete(&raw),
        Err(_) => false,
    }
}

fn read_validacion_global(repo: &Path, inputs: &Value) -> Option<String> {
    let persist = str_field(inputs, "persist_ref")?;
    let pref = PersistRef::parse_existing(&persist).ok()?;
    let fs = RepoArtifactFs::new(repo);
    let manifest = cycle_persist::read_cycle_validacion(&fs, &pref).ok()?;
    manifest
        .global
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// AUT-344 D7: `validacion.md` existe y `global` trim uppercase ≠ `APTO`.
/// Ausencia de fichero = false (el invoke DCC ya espera si falta el fichero).
pub fn validacion_blocks_delivery_close(repo: &Path, inputs: &Value) -> bool {
    if let Some(v) = v2(repo, inputs, LifecycleV2Op::ValidacionBlocks(read_validacion_global(repo, inputs))) { return v; }
    let Some(dir) = persist_ref_from_inputs(repo, inputs) else {
        return false;
    };
    if !dir.join("validacion.md").is_file() {
        return false;
    }
    match read_validacion_global(repo, inputs) {
        Some(g) => g.trim().to_uppercase() != "APTO",
        None => true,
    }
}

pub fn build_cycle_payload(repo: &Path, inputs: &Value) -> Value {
    let mut payload = json!({});
    for key in [
        "persist_ref",
        "branch_name",
        "branch",
        "pbi_ref",
        "project_slug",
        "tracker_ref",
        "pr_url",
    ] {
        if let Some(v) = inputs.get(key) {
            payload[key] = v.clone();
        }
    }
    if payload.get("tracker_ref").is_none() {
        if let Some(pbi) = str_field(inputs, "pbi_ref") {
            if let Some(tr) = tracker_pbi_meta::resolve_tracker_ref_from_pbi_ref(repo, &pbi) {
                payload["tracker_ref"] = json!(tr);
            }
        }
    }
    if payload.get("tracker_ref").is_none() {
        if let Some(persist) = str_field(inputs, "persist_ref") {
            let slim = json!({ "persist_ref": persist });
            if let Some(tr) = tracker_pbi_meta::resolve_tracker_ref_for_lifecycle(repo, &slim) {
                payload["tracker_ref"] = json!(tr);
            }
        }
    }
    if payload.get("project_slug").is_none() && project_binding::repo_is_core(repo) {
        payload["project_slug"] = json!("core");
    }
    payload
}

fn milestone_column_and_patch(milestone: LifecycleMilestone, actor: &str) -> (&'static str, YamlValue) {
    let date = iso_date();
    let actor = actor.trim();
    match milestone {
        LifecycleMilestone::ForgeStarted => (COLUMN_IN_PROGRESS, yaml_patch_forge_started()),
        LifecycleMilestone::ForgeClosed => (
            COLUMN_IN_VALIDATION,
            yaml_patch_forge_closed(&date, actor),
        ),
        LifecycleMilestone::ValidationApto => (
            COLUMN_VALIDATED,
            yaml_patch_validation_apto(&date, actor),
        ),
        LifecycleMilestone::ValidationNoApto => (
            COLUMN_IN_PROGRESS,
            yaml_patch_validation_no_apto(&date, actor),
        ),
        LifecycleMilestone::PrOpened => (COLUMN_IN_REVIEW, yaml_patch_pr_opened(&date, actor)),
        LifecycleMilestone::ReviewCiGreen => (COLUMN_DONE, yaml_patch_review_ci_green(&date, actor)),
        LifecycleMilestone::ReviewCiRed => (COLUMN_IN_PROGRESS, yaml_patch_review_ci_red(&date, actor)),
    }
}

fn state_key_for_column(column: &str) -> &str {
    match column {
        item_lifecycle_frontmatter::COLUMN_IN_PROGRESS => "in_progress",
        item_lifecycle_frontmatter::COLUMN_IN_VALIDATION => "in_validation",
        item_lifecycle_frontmatter::COLUMN_VALIDATED => "validated",
        item_lifecycle_frontmatter::COLUMN_IN_REVIEW => "in_review",
        item_lifecycle_frontmatter::COLUMN_DONE => "done",
        _ => column,
    }
}

fn resolve_local_item_path(repo: &Path, payload: &Value) -> Option<PathBuf> {
    if let Some(pbi) = str_field(payload, "pbi_ref") {
        if looks_like_opaque_ref(&pbi) {
            if let Some(tr) = str_field(payload, "tracker_ref") {
                if let Some(p) =
                    super::handlers::tracker_markdown_apply::resolve_markdown_by_tracker_ref(repo, &tr)
                {
                    if p.is_file() {
                        return Some(p);
                    }
                }
            }
        } else {
            let direct = repo.join(pbi.trim_start_matches("./"));
            if direct.is_file() {
                return Some(direct);
            }
        }
    }
    if let Some(tr) = str_field(payload, "tracker_ref") {
        if let Some(p) =
            super::handlers::tracker_markdown_apply::resolve_markdown_by_tracker_ref(repo, &tr)
        {
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if let Some(persist) = str_field(payload, "persist_ref") {
        if let Some(pbi) = tracker_pbi_meta::resolve_pbi_path_from_persist(repo, &persist) {
            let direct = repo.join(pbi.trim_start_matches("./"));
            if direct.is_file() {
                return Some(direct);
            }
        }
    }
    None
}

fn looks_like_opaque_ref(s: &str) -> bool {
    tracker_pbi_meta::looks_like_issue_identifier(s)
}

fn patch_local_path(path: &Path, patch: &YamlValue) -> Result<(), String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let patched = item_lifecycle_frontmatter::seal_markdown(&raw, patch)?;
    fs::write(path, patched).map_err(|e| e.to_string())
}

fn apply_file(
    repo: &Path,
    payload: &Value,
    patch: &YamlValue,
    state_key: &str,
    tc: Option<&TrackerConfig>,
) -> Result<Value, String> {
    if let Some(tc) = tc {
        if !tc.state_map.contains_key(state_key) {
            return Ok(json!({
                "success": false,
                "error": format!("state_map sin {state_key}"),
            }));
        }
    }
    let path = resolve_local_item_path(repo, payload)
        .ok_or_else(|| "ítem local no resuelto".to_string())?;
    patch_local_path(&path, patch)?;
    Ok(json!({"success": true, "path": path.to_string_lossy()}))
}

fn tool_fetch_issue(repo: &Path, issue_ref: &str, tc: &TrackerConfig) -> Result<Value, String> {
    super::capsules::invoke_tool_for_process(
        repo,
        &tracker_stamp::lifecycle_tool_name(repo)?,
        &json!({
            "request": {
                "operation": "fetch_issue",
                "issue_ref": issue_ref,
                "project_id": tc.project_id,
            }
        }),
        Some(SOURCE),
    )
}

fn tool_update_description(
    repo: &Path,
    issue_ref: &str,
    description: &str,
    tc: &TrackerConfig,
    project_slug: Option<&str>,
) -> Result<(), String> {
    let mut req = json!({
        "operation": "update_issue_description",
        "issue_ref": issue_ref,
        "description": description,
    });
    if let Some(pid) = tc.project_id.as_deref() {
        req["project_id"] = json!(pid);
    }
    if let Some(slug) = project_slug {
        req["project_slug"] = json!(slug);
    }
    super::capsules::invoke_tool_for_process(
        repo,
        &tracker_stamp::lifecycle_tool_name(repo)?,
        &json!({ "request": req }),
        Some(SOURCE),
    )
    .map(|_| ())
}

fn expected_workflow_state_name(tc: &TrackerConfig, state_key: &str) -> Result<String, String> {
    tc.state_map
        .get(state_key)
        .cloned()
        .ok_or_else(|| format!("state_map sin {state_key}"))
}

/// Tras `update_issue_state`, exige que `fetch_issue.state` coincida (evita éxito silencioso).
fn verify_workflow_state_after_update(
    fetch: &Value,
    expected_state_name: &str,
) -> Result<(), String> {
    let actual = fetch
        .get("state")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if actual.eq_ignore_ascii_case(expected_state_name) {
        return Ok(());
    }
    Err(format!(
        "linear workflow state mismatch tras update_issue_state: esperado '{expected_state_name}', observado '{actual}'"
    ))
}

fn tool_update_state(
    repo: &Path,
    tc: &TrackerConfig,
    issue_ref: &str,
    state_key: &str,
    process_name: &str,
) -> Result<(), String> {
    let expected_state_name = expected_workflow_state_name(tc, state_key)?;
    let req = tracker_stamp::update_issue_state_request(tc, issue_ref, state_key)?;
    super::capsules::invoke_tool_for_process(
        repo,
        &tracker_stamp::lifecycle_tool_name(repo)?,
        &json!({ "request": req }),
        Some(process_name),
    )?;
    let fetch = tool_fetch_issue(repo, issue_ref, tc)?;
    verify_workflow_state_after_update(&fetch, &expected_state_name)
}

fn apply_remote(
    repo: &Path,
    payload: &Value,
    patch: &YamlValue,
    state_key: &str,
    tc: &TrackerConfig,
    comment: &str,
    process_name: &str,
) -> Result<Value, String> {
    if !tc.state_map.contains_key(state_key) {
        return Ok(json!({
            "success": false,
            "error": format!("state_map sin {state_key}"),
        }));
    }
    let issue_ref = str_field(payload, "tracker_ref")
        .or_else(|| str_field(payload, "pbi_ref"))
        .ok_or("tracker_ref ausente")?;
    let fetch = tool_fetch_issue(repo, &issue_ref, tc)?;
    let desc = fetch
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let sealed = if desc.trim().is_empty() {
        return Ok(json!({"success": false, "error": "descripción vacía"}));
    } else {
        item_lifecycle_frontmatter::seal_markdown(desc, patch)?
    };
    if let Err(e) = tool_update_state(repo, tc, &issue_ref, state_key, process_name) {
        return Ok(json!({"success": false, "error": e}));
    }
    tool_update_description(
        repo,
        &issue_ref,
        &sealed,
        tc,
        str_field(payload, "project_slug").as_deref(),
    )?;
    let _ = super::capsules::invoke_tool_for_process(
        repo,
        &tracker_stamp::lifecycle_tool_name(repo)?,
        &json!({
            "request": {
                "operation": "create_comment",
                "issue_ref": issue_ref,
                "body": comment,
                "project_id": tc.project_id,
                "project_slug": str_field(payload, "project_slug"),
            }
        }),
        Some(SOURCE),
    );
    Ok(json!({"success": true, "tracker_ref": issue_ref}))
}

pub fn apply_milestone(
    repo: &Path,
    inputs: &Value,
    milestone: LifecycleMilestone,
    actor: &str,
) -> Value {
    let payload = build_cycle_payload(repo, inputs);
    let (_column, patch) = milestone_column_and_patch(milestone, actor);
    let state_key = state_key_for_column(_column);
    let comment = format!("lifecycle: {milestone:?} ({actor})");
    let process_name = if actor.trim().is_empty() {
        SOURCE
    } else {
        actor
    };
    let target = tracker_lifecycle_port::resolve_target(repo, &payload);
    let result = match target {
        Ok(tracker_lifecycle_port::LifecycleTarget::File) => {
            apply_file(repo, &payload, &patch, state_key, None)
        }
        Ok(tracker_lifecycle_port::LifecycleTarget::Remote { .. }) => {
            match project_binding::tracker_config_for_inputs(repo, &payload) {
                Ok(Some(tc)) => apply_remote(
                    repo,
                    &payload,
                    &patch,
                    state_key,
                    &tc,
                    &comment,
                    process_name,
                ),
                Ok(None) => Ok(json!({"success": false, "error": "sin tracker config"})),
                Err(e) => Err(e),
            }
        }
        Ok(tracker_lifecycle_port::LifecycleTarget::Unconfigured) => {
            Ok(json!({"success": false, "error": "tracker no configurado"}))
        }
        Err(e) => Err(e),
    };
    match result {
        Ok(v) => {
            let mut out = v;
            if let Some(obj) = out.as_object_mut() {
                obj.insert("milestone".into(), json!(format!("{milestone:?}")));
            }
            out
        }
        Err(e) => json!({"success": false, "error": e, "milestone": format!("{milestone:?}")}),
    }
}

pub fn apply_forge_started_fail_soft(repo: &Path, inputs: &Value, actor: &str) -> Value {
    apply_milestone(repo, inputs, LifecycleMilestone::ForgeStarted, actor)
}

pub fn maybe_apply_forge_closed(repo: &Path, inputs: &Value, actor: &str) -> Option<Value> {
    if !persist_forge_artifacts_ready(repo, inputs) {
        return None;
    }
    if persist_execution_oracles_incomplete(repo, inputs) {
        return None;
    }
    Some(apply_milestone(
        repo,
        inputs,
        LifecycleMilestone::ForgeClosed,
        actor,
    ))
}

pub fn maybe_apply_validation_from_validacion(repo: &Path, inputs: &Value, actor: &str) -> Option<Value> {
    let global = read_validacion_global(repo, inputs)?;
    let milestone = if global.eq_ignore_ascii_case("APTO") {
        LifecycleMilestone::ValidationApto
    } else {
        LifecycleMilestone::ValidationNoApto
    };
    Some(apply_milestone(repo, inputs, milestone, actor))
}

pub fn apply_pr_opened_fail_soft(repo: &Path, inputs: &Value, actor: &str) -> Value {
    apply_milestone(repo, inputs, LifecycleMilestone::PrOpened, actor)
}

pub fn apply_review_ci_fail_soft(repo: &Path, inputs: &Value, ci_green: bool, actor: &str) -> Value {
    let m = if ci_green {
        LifecycleMilestone::ReviewCiGreen
    } else {
        LifecycleMilestone::ReviewCiRed
    };
    apply_milestone(repo, inputs, m, actor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use std::io::Write;

    fn fix(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Fix, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn art(persist: &str, file: &str) -> String {
        format!("{persist}/{file}")
    }

    fn write_file(root: &Path, rel: &str, body: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::File::create(&p)
            .unwrap()
            .write_all(body.as_bytes())
            .unwrap();
    }

    fn file_project(root: &Path) {
        write_file(
            root,
            "SddIA/core/cumulo.paths.json",
            r#"{ "instance": { "projects": ".SddIA/projects" } }"#,
        );
        write_file(
            root,
            ".SddIA/projects/demo.md",
            "---\nmanifest_ref: .SddIA/project.md\nproject_root: .\n---\n",
        );
        write_file(
            root,
            ".SddIA/project.md",
            "---\ntracker:\n  provider: file\n  state_map:\n    backlog: Backlog\n    todo: Todo\n    in_progress: In Progress\n    in_validation: In Validation\n    validated: Validated\n    in_review: In Review\n    done: Done\n---\n",
        );
    }

    #[test]
    fn aut75_forge_closed_when_execution_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        file_project(root);
        write_file(
            root,
            "docs/todos/pending/wi.md",
            "---\ntracker_column: in_progress\nrefinement: refined\n---\n\n# wi\n",
        );
        let persist = fix("x");
        write_file(
            root,
            &art(&persist, "objectives.md"),
            "---\npbi_ref: docs/todos/pending/wi.md\n---\n\n# o\n",
        );
        write_file(root, &art(&persist, "implementation.md"), "# impl\n");
        write_file(root, &art(&persist, "execution.md"), "# exec\n");
        let inputs = json!({
            "project_slug": "demo",
            "persist_ref": persist,
            "pbi_ref": "docs/todos/pending/wi.md",
        });
        assert!(persist_forge_artifacts_ready(root, &inputs));
        let out = maybe_apply_forge_closed(root, &inputs, "argos-preflight").unwrap();
        assert_eq!(out.get("success"), Some(&json!(true)));
        let text = fs::read_to_string(root.join("docs/todos/pending/wi.md")).unwrap();
        assert!(text.contains("tracker_column: in_validation"));
        assert!(text.contains("forge_by:"));
        assert!(text.contains("argos-preflight"));
    }

    #[test]
    fn aut75_argos_apto_sets_validated() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        file_project(root);
        write_file(
            root,
            "docs/todos/pending/wi.md",
            "---\ntracker_column: in_validation\n---\n\n# wi\n",
        );
        let persist = fix("x");
        write_file(
            root,
            &art(&persist, "validacion.md"),
            "---\nglobal: APTO\n---\n\n# v\n",
        );
        let inputs = json!({
            "project_slug": "demo",
            "persist_ref": persist,
            "pbi_ref": "docs/todos/pending/wi.md",
        });
        let out = maybe_apply_validation_from_validacion(root, &inputs, "argos").unwrap();
        assert_eq!(out.get("success"), Some(&json!(true)));
        let text = fs::read_to_string(root.join("docs/todos/pending/wi.md")).unwrap();
        assert!(text.contains("tracker_column: validated"));
        assert!(text.contains("validated_status: apto"));
    }

    #[test]
    fn aut75_argos_no_apto_returns_in_progress() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        file_project(root);
        write_file(
            root,
            "docs/todos/pending/wi.md",
            "---\ntracker_column: in_validation\n---\n\n# wi\n",
        );
        let persist = fix("x");
        write_file(
            root,
            &art(&persist, "validacion.md"),
            "---\nglobal: NO_APTO\n---\n\n# v\n",
        );
        let inputs = json!({
            "project_slug": "demo",
            "persist_ref": persist,
            "pbi_ref": "docs/todos/pending/wi.md",
        });
        let out = maybe_apply_validation_from_validacion(root, &inputs, "argos").unwrap();
        assert_eq!(out.get("success"), Some(&json!(true)));
        let text = fs::read_to_string(root.join("docs/todos/pending/wi.md")).unwrap();
        assert!(text.contains("tracker_column: in_progress"));
        assert!(text.contains("validated_status: no apto"));
    }

    #[test]
    fn aut75_stamp_subscriber_does_not_move_state() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        file_project(root);
        write_file(
            root,
            "docs/todos/pending/wi.md",
            "---\ntracker_column: todo\n---\n\n# wi\n",
        );
        let persist = fix("x");
        for event_type in [
            "Work_Initiated",
            "Validation_Started",
            "PullRequest_Presented",
            "PullRequest_Merged",
        ] {
            let event = json!({
                "event_type": event_type,
                "payload": {
                    "project_slug": "demo",
                    "tracker_ref": "OSC-1",
                    "pbi_ref": "docs/todos/pending/wi.md",
                    "branch": "feat/x",
                    "persist_ref": persist.clone(),
                }
            });
            let (stamped, note) = super::super::handlers::tracker_stamp::stamp_event(root, &event)
                .expect("stamp");
            assert!(!stamped, "{event_type}");
            assert!(note.as_deref().unwrap_or("").contains("sellado en origen"));
        }
        let text = fs::read_to_string(root.join("docs/todos/pending/wi.md")).unwrap();
        assert!(text.contains("tracker_column: todo"));
    }

    #[test]
    fn verify_workflow_state_rejects_mismatch() {
        let fetch = json!({ "state": "In Progress" });
        let err = super::verify_workflow_state_after_update(&fetch, "In Review").unwrap_err();
        assert!(err.contains("mismatch"));
        assert!(super::verify_workflow_state_after_update(
            &json!({ "state": "In Review" }),
            "In Review"
        )
        .is_ok());
    }

    #[test]
    fn build_cycle_payload_resolves_tracker_ref_from_persist_objectives_only() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let persist = fix("aut-129-demo");
        write_file(
            root,
            &art(&persist, "objectives.md"),
            "---\ntracker_ref: AUT-129\n---\n\n# objectives\n",
        );
        let inputs = json!({
            "persist_ref": persist,
            "branch_name": "fix/aut-129-demo",
        });
        let payload = build_cycle_payload(root, &inputs);
        assert_eq!(
            payload.get("tracker_ref").and_then(|v| v.as_str()),
            Some("AUT-129")
        );
        assert!(payload.get("pbi_ref").is_none());
    }

    #[test]
    fn aut166_execution_body_oracles_incomplete_markers() {
        assert!(execution_body_oracles_incomplete(
            "---\nverdict: blocked\n---\n\n# exec\n\n`git status` **NO EJECUTADO (Shell Rejected)**\n"
        ));
        assert!(execution_body_oracles_incomplete(
            "# exec\n\nBaseline: Shell Rejected\n"
        ));
        assert!(execution_body_oracles_incomplete(
            "# exec\n\n## Oráculos pendientes\n- cargo test\n"
        ));
        assert!(execution_body_oracles_incomplete(
            "# exec\n\nEstado PARCIAL en verificacion\n"
        ));
        assert!(!execution_body_oracles_incomplete(
            "---\nverdict: ok\n---\n\n# exec\n\nOráculos: git_status OK; cargo test OK.\n"
        ));
    }

    #[test]
    fn aut166_persist_execution_oracles_incomplete_reads_body() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let persist = fix("aut-166-oracles");
        write_file(
            root,
            &art(&persist, "execution.md"),
            "# exec\n\nNO EJECUTADO\n",
        );
        let inputs = json!({ "persist_ref": persist });
        assert!(persist_execution_oracles_incomplete(root, &inputs));
        write_file(
            root,
            &art(&persist, "execution.md"),
            "# exec\n\nveredicto ok; oráculos citados verdes\n",
        );
        assert!(!persist_execution_oracles_incomplete(root, &inputs));
    }

    #[test]
    fn aut166_forge_closed_blocked_when_oracles_incomplete() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        file_project(root);
        write_file(
            root,
            "docs/todos/pending/wi.md",
            "---\ntracker_column: in_progress\nrefinement: refined\n---\n\n# wi\n",
        );
        let persist = fix("aut-166-incomplete");
        write_file(
            root,
            &art(&persist, "objectives.md"),
            "---\npbi_ref: docs/todos/pending/wi.md\n---\n\n# o\n",
        );
        write_file(root, &art(&persist, "implementation.md"), "# impl\n");
        write_file(
            root,
            &art(&persist, "execution.md"),
            "# exec\n\nNO EJECUTADO (Shell Rejected)\n",
        );
        let inputs = json!({
            "project_slug": "demo",
            "persist_ref": persist,
            "pbi_ref": "docs/todos/pending/wi.md",
        });
        assert!(persist_forge_artifacts_ready(root, &inputs));
        assert!(persist_execution_oracles_incomplete(root, &inputs));
        assert!(maybe_apply_forge_closed(root, &inputs, "argos-preflight").is_none());
    }

    #[test]
    fn pr_opened_remote_request_uses_linear_state_name() {
        let mut state_map = std::collections::BTreeMap::new();
        state_map.insert("in_review".into(), "In Review".into());
        let tc = TrackerConfig {
            team_key: "AUT".into(),
            project_id: None,
            state_map,
            label_hu: "HU".into(),
            label_pbi: "Pbi".into(),
            done_gate: project_binding::DoneGate::Linear,
        };
        let req = tracker_stamp::update_issue_state_request(&tc, "AUT-76", "in_review").unwrap();
        assert_eq!(req["state_name"], "In Review");
        assert_eq!(req["team_key"], "AUT");
        assert!(req.get("state_key").is_none());
    }

    #[test]
    fn aut344_apto_does_not_block_delivery_gate() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let persist = fix("aut344-apto");
        write_file(
            root,
            &art(&persist, "validacion.md"),
            "---\nglobal: APTO\n---\n\n# v\n",
        );
        let inputs = json!({ "persist_ref": persist });
        assert!(!validacion_blocks_delivery_close(root, &inputs));
        let missing = json!({ "persist_ref": persist });
        let empty = tempfile::tempdir().unwrap();
        assert!(!validacion_blocks_delivery_close(empty.path(), &missing));
    }

    #[test]
    fn aut344_no_apto_sets_delivery_gate() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let persist = fix("aut344-noapto-gate");
        write_file(
            root,
            &art(&persist, "validacion.md"),
            "---\nglobal: NO_APTO\n---\n\n# v\n",
        );
        let inputs = json!({ "persist_ref": persist });
        assert!(validacion_blocks_delivery_close(root, &inputs));
    }
}
