//! Intercept epoch-aware para fs_write / fs_patch (AUT-373).

use std::path::{Path, PathBuf};

use sddia_core::primitives::RelRepoPath;
use sw_cycle_persist::{write_bytes_atomic, ArtifactFsError, ArtifactFsPort};
use sw_cycle_persist::ops::{
    census, materialize_agent_slot_epoch_aware, try_parse_paired_slot_md, ExpedienteCensus,
};

#[derive(Debug, Clone)]
pub struct WorkspaceArtifactFs {
    root: PathBuf,
}

impl WorkspaceArtifactFs {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn abs(&self, relative_path: &str) -> Result<PathBuf, ArtifactFsError> {
        let trimmed = relative_path.trim().trim_start_matches("./");
        let rel = RelRepoPath::parse(trimmed).map_err(|e| ArtifactFsError::Io(e.to_string()))?;
        Ok(self.root.join(rel.as_str()))
    }
}

impl ArtifactFsPort for WorkspaceArtifactFs {
    fn read_text(&self, relative_path: &str) -> Result<String, ArtifactFsError> {
        let path = self.abs(relative_path)?;
        std::fs::read_to_string(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ArtifactFsError::NotFound(relative_path.to_string())
            } else {
                ArtifactFsError::Io(format!("{}: {e}", path.display()))
            }
        })
    }

    fn write_text(&self, relative_path: &str, content: &str) -> Result<(), ArtifactFsError> {
        let path = self.abs(relative_path)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| ArtifactFsError::Io(e.to_string()))?;
        }
        write_bytes_atomic(&path, content.as_bytes()).map_err(|e| ArtifactFsError::Io(e))
    }

    fn exists(&self, relative_path: &str) -> bool {
        self.abs(relative_path)
            .ok()
            .map(|p| p.is_file())
            .unwrap_or(false)
    }
}

pub fn apply_hunks_strict(original: &str, patch: &str) -> Result<String, String> {
    let orig_lines: Vec<&str> = original.lines().collect();
    let mut result: Vec<String> = Vec::new();
    let mut orig_idx = 0usize;
    let mut in_hunk = false;
    let mut hunk_old: Vec<String> = Vec::new();
    let mut hunk_new: Vec<String> = Vec::new();

    for line in patch.lines() {
        if line.starts_with("@@") {
            if in_hunk {
                if !flush_hunk(&orig_lines, &mut orig_idx, &hunk_old, &hunk_new, &mut result)? {
                    return Err("PATCH_FILE: hunk mismatch".into());
                }
                hunk_old.clear();
                hunk_new.clear();
            }
            in_hunk = true;
            continue;
        }
        if !in_hunk {
            continue;
        }
        if line.starts_with("---") || line.starts_with("+++") || line.starts_with("diff ") {
            continue;
        }
        if let Some(rest) = line.strip_prefix(' ') {
            let t = rest.to_string();
            hunk_old.push(t.clone());
            hunk_new.push(t);
        } else if let Some(rest) = line.strip_prefix('-') {
            hunk_old.push(rest.to_string());
        } else if let Some(rest) = line.strip_prefix('+') {
            hunk_new.push(rest.to_string());
        }
    }
    if in_hunk && !flush_hunk(&orig_lines, &mut orig_idx, &hunk_old, &hunk_new, &mut result)? {
        return Err("PATCH_FILE: hunk mismatch".into());
    }
    while orig_idx < orig_lines.len() {
        result.push(orig_lines[orig_idx].to_string());
        orig_idx += 1;
    }
    let mut out = result.join("\n");
    if original.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

fn flush_hunk(
    orig: &[&str],
    orig_idx: &mut usize,
    hunk_old: &[String],
    hunk_new: &[String],
    result: &mut Vec<String>,
) -> Result<bool, String> {
    if hunk_old.is_empty() && hunk_new.is_empty() {
        return Ok(true);
    }
    let mut oi = 0usize;
    while oi < hunk_old.len() {
        if *orig_idx >= orig.len() {
            return Ok(false);
        }
        if orig[*orig_idx] != hunk_old[oi] {
            return Ok(false);
        }
        *orig_idx += 1;
        oi += 1;
    }
    for line in hunk_new {
        result.push(line.clone());
    }
    Ok(true)
}

pub fn try_materialize_paired_slot(
    project_root: &Path,
    tool: &str,
    target_path: &str,
    content: Option<&str>,
    existing_content_for_patch: Option<&str>,
) -> Result<Option<String>, String> {
    let (pref, slot) = match try_parse_paired_slot_md(target_path) {
        Some(v) => v,
        None => return Ok(None),
    };
    let fs = WorkspaceArtifactFs::new(project_root);
    let census_result = census(&fs, &pref)?;
    match census_result {
        ExpedienteCensus::New | ExpedienteCensus::V1 => return Ok(None),
        ExpedienteCensus::V2 => {}
    }

    let narrative = match tool {
        "fs_write" => content.ok_or("content required")?.to_string(),
        "fs_patch" => {
            let original = if let Some(c) = existing_content_for_patch {
                c.to_string()
            } else {
                fs.read_text(target_path).map_err(|e| e.to_string())?
            };
            let patch = content.ok_or("content required")?;
            apply_hunks_strict(&original, patch)?
        }
        _ => return Ok(None),
    };

    let agent = if tool == "fs_write" {
        "mcp:fs_write"
    } else {
        "mcp:fs_patch"
    };
    let execution_id = std::env::var("SDDIA_EXECUTION_ID").unwrap_or_else(|_| "mcp-workspace-server".into());
    materialize_agent_slot_epoch_aware(&fs, &pref, &slot, &narrative, agent, &execution_id)?;
    Ok(Some(narrative))
}