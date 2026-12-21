//! Índice de evidencia de sesión desde workspaces (AUT-319). Solo I/O FS.

use crate::types::memory_usage::SessionEvidenceIndex;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_FILE_BYTES: usize = 256 * 1024;
const TEXT_EXTENSIONS: &[&str] = &["md", "json", "ndjson", "txt"];

fn path_token_is_absolute_host(raw: &str) -> bool {
    let t = raw.trim();
    if t.starts_with('/') || t.starts_with("~/") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

fn normalize_path_token(raw: &str) -> Option<String> {
    let mut t = raw.trim().trim_matches('`').trim_matches('"').trim_matches('\'');
    t = t.trim_start_matches("./");
    if t.is_empty() || path_token_is_absolute_host(t) {
        return None;
    }
    if t.starts_with("docs/")
        || t.starts_with("SddIA/")
        || t.starts_with(".SddIA/")
    {
        Some(t.to_string())
    } else {
        None
    }
}

fn push_path_token(tokens: &mut BTreeSet<String>, raw: &str) {
    if let Some(p) = normalize_path_token(raw) {
        tokens.insert(p);
    }
}

fn extract_tokens_from_text(text: &str, tokens: &mut BTreeSet<String>) {
    let prefixes = ["docs/", "SddIA/", ".SddIA/"];
    for prefix in prefixes {
        let mut start = 0usize;
        while let Some(rel) = text[start..].find(prefix) {
            let base = start + rel;
            let slice = &text[base..];
            let end = slice
                .char_indices()
                .take_while(|(_, c)| {
                    c.is_ascii_alphanumeric()
                        || *c == '/'
                        || *c == '.'
                        || *c == '_'
                        || *c == '-'
                })
                .map(|(i, c)| i + c.len_utf8())
                .last()
                .unwrap_or(0);
            if end > prefix.len() {
                push_path_token(tokens, &slice[..end]);
            }
            start = base + 1;
        }
    }
    let needle = "atom-id:";
    let mut pos = 0usize;
    while let Some(rel) = text[pos..].find(needle) {
        let base = pos + rel;
        let slice = &text[base..];
        let id_part: String = slice
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == ':' || *c == '-' || *c == '_')
            .collect();
        if id_part.len() >= needle.len() + 4 {
            tokens.insert(id_part);
        }
        pos = base + needle.len();
    }
}

fn walk_workspace_text_files(dir: &Path, tokens: &mut BTreeSet<String>) -> Result<(), String> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            walk_workspace_text_files(&path, tokens)?;
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        if !TEXT_EXTENSIONS.iter().any(|e| *e == ext) {
            continue;
        }
        let meta = fs::metadata(&path).map_err(|e| e.to_string())?;
        if meta.len() as usize > MAX_FILE_BYTES {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        extract_tokens_from_text(&text, tokens);
    }
    Ok(())
}

fn workspace_dirs_for_execution(ws_root: &Path, execution_id: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(processes) = fs::read_dir(ws_root) else {
        return out;
    };
    for process in processes.flatten() {
        let candidate = process.path().join(execution_id);
        if candidate.is_dir() {
            out.push(candidate);
        }
    }
    out
}

/// Unión de tokens de evidencia para todos los `execution_id` distintos de la ventana.
pub fn build_session_evidence_index_from_repo(
    repo: &Path,
    execution_ids: &BTreeSet<String>,
) -> Result<SessionEvidenceIndex, String> {
    let mut tokens = BTreeSet::new();
    let ws_root = repo.join(".SddIA/workspaces");
    if execution_ids.is_empty() || !ws_root.is_dir() {
        return Ok(SessionEvidenceIndex { tokens });
    }
    for eid in execution_ids {
        for dir in workspace_dirs_for_execution(&ws_root, eid) {
            walk_workspace_text_files(&dir, &mut tokens)?;
        }
    }
    Ok(SessionEvidenceIndex { tokens })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn extracts_relative_paths_and_atom_id() {
        let text = "Ver `docs/features/aut-319-useful-hit-rate/spec.md` y atom-id:abc12345deadbeef";
        let mut tokens = BTreeSet::new();
        extract_tokens_from_text(text, &mut tokens);
        assert!(tokens.contains("docs/features/aut-319-useful-hit-rate/spec.md"));
        assert!(tokens.iter().any(|t| t.contains("atom-id:")));
        assert!(!tokens.iter().any(|t| t.starts_with('/')));
    }

    #[test]
    fn workspace_scan_respects_execution_id() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let ws = repo.join(".SddIA/workspaces/feature/exec-a");
        fs::create_dir_all(&ws).unwrap();
        fs::write(
            ws.join("handoff.md"),
            "touch docs/features/foo/spec.md\n",
        )
        .unwrap();
        let mut ids = BTreeSet::new();
        ids.insert("exec-a".into());
        let idx = build_session_evidence_index_from_repo(repo, &ids).unwrap();
        assert!(idx.tokens.contains("docs/features/foo/spec.md"));
    }
}