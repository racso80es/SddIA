//! Utilidades del bus EDA (paridad parcial `eda_bus_utils.py`).

use super::workspace::load_paths_config;
use crate::engine::eda_port;
#[cfg(not(test))]
use sddia_core::ports::event_manager::ListPendingRequest;
use serde_json::{json, Value};
#[cfg(test)]
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub struct EdaBusPaths {
    pub pending: PathBuf,
    pub processing: PathBuf,
    pub processed: PathBuf,
}

fn normalize_rel(rel: &str) -> String {
    rel.trim().replace('\\', "/")
}

fn resolve_bus_path(repo: &Path, rel: &str) -> PathBuf {
    let rel = normalize_rel(rel);
    if rel.starts_with("./") {
        repo.join(rel.trim_start_matches("./"))
    } else {
        repo.join(rel)
    }
}

pub fn load_eda_bus(repo: &Path) -> Result<EdaBusPaths, String> {
    let cfg = load_paths_config(repo)?;
    let bus = cfg.get("eda_bus");
    let pending = bus
        .and_then(|b| b.get("pending"))
        .and_then(|v| v.as_str())
        .filter(|s| crate::engine::eda_port::is_filesystem_rel(s))
        .unwrap_or("pending");
    let processing = bus
        .and_then(|b| b.get("processing"))
        .and_then(|v| v.as_str())
        .filter(|s| crate::engine::eda_port::is_filesystem_rel(s))
        .unwrap_or("processing");
    let processed = bus
        .and_then(|b| b.get("processed"))
        .and_then(|v| v.as_str())
        .filter(|s| crate::engine::eda_port::is_filesystem_rel(s))
        .unwrap_or("processed");
    Ok(EdaBusPaths {
        pending: resolve_bus_path(repo, pending),
        processing: resolve_bus_path(repo, processing),
        processed: resolve_bus_path(repo, processed),
    })
}

#[cfg(test)]
#[allow(dead_code)]
fn collect_json_headers(dir: &Path, seen: &mut HashSet<PathBuf>, out: &mut Vec<PathBuf>) {
    if !dir.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("json"))
        .collect();
    paths.sort();
    for path in paths {
        let resolved = path.canonicalize().unwrap_or_else(|_| path.clone());
        if seen.insert(resolved) {
            out.push(path);
        }
    }
}

pub fn iter_bus_event_files(repo: &Path) -> Result<Vec<PathBuf>, String> {
    #[cfg(not(test))]
    {
        let bus = load_eda_bus(repo)?;
        let listed = eda_port::with_event_port(repo, "iter_bus_pending", |port| {
            port.list_pending(ListPendingRequest {
                limit: Some(10_000),
            })
            .map_err(|e| e.to_string())
        })?;
        let mut files: Vec<PathBuf> = listed
            .events
            .into_iter()
            .map(|e| bus.pending.join(format!("{}.json", e.event_id)))
            .collect();
        files.sort();
        Ok(files)
    }
    #[cfg(test)]
    {
        let bus = load_eda_bus(repo)?;
        let mut seen = HashSet::new();
        let mut files = Vec::new();
        collect_json_headers(&bus.pending, &mut seen, &mut files);
        collect_json_headers(&bus.processing, &mut seen, &mut files);
        collect_json_headers(&bus.processed, &mut seen, &mut files);
        files.sort_by_key(|p| {
            p.strip_prefix(repo)
                .unwrap_or(p)
                .to_string_lossy()
                .replace('\\', "/")
        });
        Ok(files)
    }
}

/// Idempotencia soberana vía índices SSOT / frontmatter / `x-sddia` (AUT-218 §2.6).
/// `hash_signature_new` opcional: requerido para hit en `update`/`degrade`.
pub fn find_existing_domain_event(
    repo: &Path,
    entity_uuid: &str,
    lifecycle_operation: &str,
    event_type: &str,
) -> Result<Option<Value>, String> {
    find_existing_domain_event_with_hash(repo, entity_uuid, lifecycle_operation, event_type, None)
}

pub fn find_existing_domain_event_with_hash(
    repo: &Path,
    entity_uuid: &str,
    lifecycle_operation: &str,
    event_type: &str,
    hash_signature_new: Option<&str>,
) -> Result<Option<Value>, String> {
    let _bus = load_eda_bus(repo)?;
    let ssot = ssot_entity_by_uuid(repo, entity_uuid);
    // Idempotencia vía coverage/SSOT (no store histórico). La forja escribe el artefacto
    // *antes* del emit: no usar "uuid en índice" / "hash en disco" como hit de create/update.
    let hit = match lifecycle_operation {
        "create" | "restore" => crate::engine::eda_coverage::is_entity_covered(repo, entity_uuid),
        "update" | "degrade" => match hash_signature_new {
            Some(want) => {
                coverage_last_hash_eq(repo, entity_uuid, want)
                    || ssot
                        .as_ref()
                        .and_then(|s| s.hash.as_deref())
                        .is_some_and(|disk| disk == want)
            }
            None => false,
        },
        "delete" | "deprecate" => match ssot.as_ref() {
            None => true,
            Some(state) => state.deprecated,
        },
        _ => false,
    };
    if !hit {
        return Ok(None);
    }
    let event_id = format!("idempotent:{entity_uuid}:{lifecycle_operation}");
    Ok(Some(json!({
        "event_id": event_id,
        "event_uri": format!("eda://domain/{event_id}"),
        "event_type": event_type,
    })))
}

struct SsotEntityState {
    hash: Option<String>,
    deprecated: bool,
}

fn coverage_last_hash_eq(repo: &Path, entity_uuid: &str, want: &str) -> bool {
    let Ok(cfg) = load_paths_config(repo) else {
        return false;
    };
    let rel = cfg
        .get("eda_coverage")
        .and_then(|v| v.as_str())
        .unwrap_or("SddIA/core/eda-coverage.json");
    let path = repo.join(rel.trim().replace('\\', "/"));
    let Ok(text) = fs::read_to_string(&path) else {
        return false;
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    data.pointer(&format!("/coverage_matrix/{entity_uuid}/last_hash"))
        .and_then(|v| v.as_str())
        == Some(want)
}

fn ssot_entity_dirs(repo: &Path) -> Vec<(String, String)> {
    let mut dirs: Vec<(String, String)> = vec![
        ("skill".into(), "SddIA/skills".into()),
        ("event".into(), "SddIA/events".into()),
        ("process".into(), "SddIA/process".into()),
        ("agent".into(), "SddIA/agents".into()),
        ("tool".into(), "SddIA/tools".into()),
        ("action".into(), "SddIA/actions".into()),
        ("norm".into(), "SddIA/library/norms".into()),
        ("codex".into(), "SddIA/library/codexes".into()),
        ("suite".into(), "SddIA/suites".into()),
        (
            "capability-contract".into(),
            "SddIA/library/norms/capability-contracts".into(),
        ),
        ("daemon".into(), "SddIA/daemons".into()),
    ];
    if let Ok(cfg) = load_paths_config(repo) {
        if let Some(arr) = cfg
            .get("directories")
            .and_then(|d| d.get("process_domain_roots"))
            .and_then(|v| v.as_array())
        {
            for item in arr {
                if let Some(rel) = item.as_str() {
                    let rel = rel.trim().trim_end_matches('/').replace('\\', "/");
                    if !rel.is_empty() {
                        dirs.push(("process".into(), rel));
                    }
                }
            }
        }
    }
    dirs
}

fn ssot_entity_by_uuid(repo: &Path, entity_uuid: &str) -> Option<SsotEntityState> {
    for (class, rel) in ssot_entity_dirs(repo) {
        let base = repo.join(&rel);
        let index = base.join("index.md");
        let Ok(text) = fs::read_to_string(&index) else {
            continue;
        };
        for line in text.lines() {
            if !line.contains(entity_uuid) {
                continue;
            }
            let name = line
                .split('|')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .next()
                .map(|s| {
                    s.trim_matches('`')
                        .trim_end_matches(".schema.json")
                        .trim_end_matches(".md")
                        .to_string()
                })?;
            let is_schema = class == "capability-contract";
            let artifact = if is_schema {
                base.join(format!("{name}.schema.json"))
            } else {
                base.join(format!("{name}.md"))
            };
            if !artifact.is_file() {
                return Some(SsotEntityState {
                    hash: None,
                    deprecated: true,
                });
            }
            if is_schema {
                let raw = fs::read_to_string(&artifact).ok()?;
                let v: Value = serde_json::from_str(&raw).ok()?;
                let hash = v
                    .pointer("/x-sddia/hash_signature")
                    .and_then(|h| h.as_str())
                    .map(str::to_string);
                let deprecated = v
                    .pointer("/x-sddia/deprecated")
                    .and_then(|d| d.as_bool())
                    .unwrap_or(false);
                return Some(SsotEntityState { hash, deprecated });
            }
            let raw = fs::read_to_string(&artifact).ok()?;
            let hash = raw.lines().find_map(|l| {
                let t = l.trim();
                t.strip_prefix("hash_signature:")
                    .map(|v| v.trim().trim_matches('"').to_string())
            });
            let deprecated = raw.lines().any(|l| {
                let t = l.trim();
                t == "deprecated: true" || t == "status: deprecated"
            });
            return Some(SsotEntityState { hash, deprecated });
        }
    }
    None
}

const FRACTAL_FAMILIES: &[&str] = &["telemetry", "orchestration", "domain"];

pub fn load_eda_fractal(repo: &Path) -> Result<std::collections::HashMap<String, String>, String> {
    let cfg = load_paths_config(repo)?;
    let mut defaults = std::collections::HashMap::from([
        ("telemetry".to_string(), "telemetry".to_string()),
        ("orchestration".to_string(), "orchestration".to_string()),
        ("domain".to_string(), "domain".to_string()),
    ]);
    if let Some(fractal) = cfg.get("eda_fractal").and_then(|v| v.as_object()) {
        for (key, value) in fractal {
            if let Some(rel) = value.as_str() {
                if crate::engine::eda_port::is_filesystem_rel(rel) {
                    defaults.insert(key.clone(), normalize_rel(rel));
                }
            }
        }
    }
    Ok(defaults)
}

#[allow(dead_code)]
fn ensure_fractal_bus_topology(
    repo: &Path,
) -> Result<std::collections::HashMap<String, String>, String> {
    load_eda_fractal(repo)
}

pub fn write_fractal_event(repo: &Path, event: &Value, family: &str) -> Result<Value, String> {
    if !FRACTAL_FAMILIES.contains(&family) {
        return Err(format!("invalid event family: {family}"));
    }
    let event_id = event
        .get("event_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("event_id required")?;
    let mut stamped = event.clone();
    if family == "domain" {
        sddia_eda_catalog::stamp_published_event(repo, &mut stamped)?;
    }
    eda_port::record_ecst(repo, family, &stamped)?;
    let uri = sddia_core::ports::event_manager::EventUri::new(
        sddia_core::ports::event_manager::EventFamily::parse(family)?,
        event_id,
    )?;
    Ok(json!({
        "event_id": event_id,
        "event_uri": uri.as_canonical(),
        "family": family,
    }))
}
