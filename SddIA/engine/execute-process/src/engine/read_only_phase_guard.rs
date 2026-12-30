//! Guardia mecánica post-fase `read_only`: rechaza mutaciones Git fuera del workspace.

use crate::engine::git_porcelain::porcelain_path_from_line;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root(inputs: &Value, state: &Value) -> Option<PathBuf> {
    state
        .get("workspace_path")
        .or_else(|| inputs.get("workspace_path"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

pub fn assert_worktree_clean_outside_workspace(
    repo: &Path,
    inputs: &Value,
    state: &Value,
) -> Result<(), String> {
    let ws = workspace_root(inputs, state);
    let out = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(repo)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("git status falló en guardia read_only".into());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let Some(path) = porcelain_path_from_line(line) else {
            continue;
        };
        let p = Path::new(&path);
        if ws.as_ref().is_some_and(|w| {
            let w = w.strip_prefix("./").unwrap_or(w);
            p.starts_with(w) || path.starts_with(&format!("{}/", w.display()))
        }) {
            continue;
        }
        if path.starts_with(".SddIA/audits/") {
            continue;
        }
        return Err(format!("read_only: mutación fuera de workspace: {path}"));
    }
    Ok(())
}

pub fn phase_read_only(phase: &Value) -> bool {
    phase.get("read_only").and_then(|v| v.as_bool()).unwrap_or(false)
}