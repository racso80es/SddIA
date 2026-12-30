//! Guardia mecánica post-fase `read_only`: rechaza mutaciones Git nuevas fuera del workspace.

use crate::engine::capsules::skill_git_invoke;
use crate::engine::git_porcelain::porcelain_path_from_line;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const BASELINE_KEY: &str = "read_only_porcelain_before";

pub fn phase_read_only(phase: &Value) -> bool {
    phase.get("read_only").and_then(|v| v.as_bool()).unwrap_or(false)
}

fn porcelain_paths_from_status(repo: &Path) -> Result<HashSet<String>, String> {
    let data = skill_git_invoke(repo, "status", &json!({}))?;
    let stdout = data
        .get("gitStdout")
        .or_else(|| data.get("data").and_then(|d| d.get("gitStdout")))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let mut out = HashSet::new();
    for line in stdout.lines() {
        if let Some(path) = porcelain_path_from_line(line) {
            out.insert(path);
        }
    }
    Ok(out)
}

fn workspace_root(inputs: &Value, state: &Value) -> Option<PathBuf> {
    state
        .get("workspace_path")
        .or_else(|| inputs.get("workspace_path"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

fn path_allowed_during_read_only(path: &str, ws: Option<&PathBuf>) -> bool {
    let p = path.trim_start_matches("./");
    if p.starts_with(".SddIA/workspaces/") {
        return true;
    }
    if p.contains("/audits/") && p.starts_with(".SddIA/") {
        return true;
    }
    if let Some(ws) = ws {
        let w = ws
            .to_string_lossy()
            .trim_start_matches("./")
            .to_string();
        if p.starts_with(&w) || p.starts_with(&format!("{w}/")) {
            return true;
        }
    }
    false
}

/// Captura porcelana inicial vía `skill:git-manager` (antes de fase read_only).
pub fn begin_read_only_snapshot(repo: &Path, state: &mut Value) -> Result<(), String> {
    let paths = porcelain_paths_from_status(repo)?;
    let arr: Vec<Value> = paths.iter().map(|p| json!(p)).collect();
    if let Some(obj) = state.as_object_mut() {
        obj.insert(BASELINE_KEY.into(), json!(arr));
    }
    Ok(())
}

pub fn inject_agent_read_only(inputs: &mut Value) {
    if let Some(obj) = inputs.as_object_mut() {
        obj.insert("agent_read_only".into(), json!(true));
    }
}

pub fn prepare_read_only_phase(repo: &Path, phase: &Value, state: &mut Value, inputs: &mut Value) {
    if !phase_read_only(phase) {
        return;
    }
    inject_agent_read_only(inputs);
    let _ = begin_read_only_snapshot(repo, state);
}

pub fn fail_entry_on_read_only_violation(
    repo: &Path,
    phase: &Value,
    inputs: &Value,
    state: &Value,
    entry: &mut Value,
) {
    if !phase_read_only(phase) {
        return;
    }
    if let Err(msg) = assert_read_only_phase_delta(repo, inputs, state) {
        entry["status"] = json!("failed");
        entry["error"] = json!(msg);
        entry["error_code"] = json!("READ_ONLY_WORKTREE_VIOLATION");
    }
}

pub fn assert_read_only_phase_delta(
    repo: &Path,
    inputs: &Value,
    state: &Value,
) -> Result<(), String> {
    let before: HashSet<String> = state
        .get(BASELINE_KEY)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let after = porcelain_paths_from_status(repo)?;
    let ws = workspace_root(inputs, state);
    for path in after.difference(&before) {
        if path_allowed_during_read_only(path, ws.as_ref()) {
            continue;
        }
        return Err(format!("read_only: mutación nueva fuera de workspace: {path}"));
    }
    Ok(())
}
