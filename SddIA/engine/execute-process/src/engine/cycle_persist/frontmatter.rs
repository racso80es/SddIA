//! Lectura tipada de frontmatter YAML vía ArtifactFsPort (sin parsers ad-hoc dispersos).

use super::RepoArtifactFs;
use std::collections::HashMap;
use std::path::Path;
use sw_cycle_persist::{ArtifactFsPort, PersistRef};

pub fn extract_frontmatter_block(raw: &str) -> Option<&str> {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with("---") {
        return None;
    }
    let rest = trimmed.strip_prefix("---")?;
    let end = rest.find("\n---")?;
    Some(rest[..end].trim())
}

pub fn frontmatter_map_from_raw(raw: &str) -> Result<HashMap<String, serde_yaml::Value>, String> {
    let Some(fm) = extract_frontmatter_block(raw) else {
        return Ok(HashMap::new());
    };
    let value: serde_yaml::Value =
        serde_yaml::from_str(fm).map_err(|e| format!("frontmatter yaml: {e}"))?;
    let serde_yaml::Value::Mapping(m) = value else {
        return Ok(HashMap::new());
    };
    Ok(m.into_iter()
        .filter_map(|(k, v)| k.as_str().map(|key| (key.to_string(), v)))
        .collect())
}

pub fn read_frontmatter_map(
    fs: &dyn ArtifactFsPort,
    rel_path: &str,
) -> Result<HashMap<String, serde_yaml::Value>, String> {
    let raw = fs
        .read_text(rel_path)
        .map_err(|e| format!("read {rel_path}: {e}"))?;
    frontmatter_map_from_raw(&raw)
}

pub fn read_persist_frontmatter_field(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    file: &str,
    key: &str,
) -> Option<String> {
    let rel = format!("{}/{}", persist.as_relative_path(), file);
    if !fs.exists(&rel) {
        return None;
    }
    let fm = read_frontmatter_map(fs, &rel).ok()?;
    fm.get(key).and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub fn tracker_ref_from_persist_repo(repo: &Path, persist_ref: &str) -> Option<String> {
    let fs = RepoArtifactFs::new(repo);
    let persist = PersistRef::parse_existing(persist_ref.trim()).ok()?;
    for file in ["objectives.md", "spec.md"] {
        if let Some(r) = read_persist_frontmatter_field(&fs, &persist, file, "tracker_ref") {
            return Some(r);
        }
    }
    None
}

pub fn project_slug_from_persist_repo(repo: &Path, persist_ref: &str) -> String {
    let fs = RepoArtifactFs::new(repo);
    if let Ok(persist) = PersistRef::parse_existing(persist_ref.trim()) {
        if let Some(s) = read_persist_frontmatter_field(&fs, &persist, "objectives.md", "project_slug") {
            return s;
        }
    }
    if crate::engine::project_binding::repo_is_core(repo) {
        "core".into()
    } else {
        "default".into()
    }
}