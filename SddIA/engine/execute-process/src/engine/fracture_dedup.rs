//! Índice ligero `.SddIA/state/fracture-dedup.json` (AUT-218) — dedup sin store histórico.

use super::workspace::load_paths_config;
use chrono::Utc;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_FRACTURE_DEDUP_REL: &str = ".SddIA/state/fracture-dedup.json";
pub const DEFAULT_RETENTION_MAX: usize = 512;

pub fn resolve_fracture_dedup_path(repo: &Path) -> PathBuf {
    if let Ok(cfg) = load_paths_config(repo) {
        if let Some(rel) = cfg
            .get("paths")
            .and_then(|p| p.get("fractureDedup"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let pb = PathBuf::from(rel);
            return if pb.is_absolute() {
                pb
            } else {
                repo.join(pb)
            };
        }
    }
    repo.join(DEFAULT_FRACTURE_DEDUP_REL)
}

fn write_json_atomic(path: &Path, body: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(body).map_err(|e| e.to_string())?;
    fs::write(&tmp, format!("{text}\n")).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

fn load_index(repo: &Path) -> Value {
    let path = resolve_fracture_dedup_path(repo);
    if !path.is_file() {
        return json!({
            "schema_version": "1.0.0",
            "retention_max": DEFAULT_RETENTION_MAX,
            "entries": [],
        });
    }
    fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| {
            json!({
                "schema_version": "1.0.0",
                "retention_max": DEFAULT_RETENTION_MAX,
                "entries": [],
            })
        })
}

pub fn find_event_id_by_content_hash(repo: &Path, content_hash: &str) -> Option<String> {
    let root = load_index(repo);
    let entries = root.get("entries")?.as_array()?;
    for entry in entries {
        if entry.get("content_hash").and_then(|v| v.as_str()) == Some(content_hash) {
            return entry
                .get("event_id")
                .and_then(|v| v.as_str())
                .map(str::to_string);
        }
    }
    None
}

pub fn record_fracture(
    repo: &Path,
    content_hash: &str,
    event_id: &str,
    event_type: &str,
) -> Result<(), String> {
    let mut root = load_index(repo);
    let retention = root
        .get("retention_max")
        .and_then(|v| v.as_u64())
        .unwrap_or(DEFAULT_RETENTION_MAX as u64) as usize;
    let entries = root
        .as_object_mut()
        .and_then(|o| o.get_mut("entries"))
        .and_then(|v| v.as_array_mut())
        .ok_or("fracture-dedup entries")?;
    if let Some(existing) = entries
        .iter_mut()
        .find(|e| e.get("content_hash").and_then(|v| v.as_str()) == Some(content_hash))
    {
        if let Some(o) = existing.as_object_mut() {
            o.insert("event_id".into(), json!(event_id));
            o.insert("event_type".into(), json!(event_type));
            o.insert(
                "recorded_at".into(),
                json!(Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()),
            );
        }
    } else {
        entries.push(json!({
            "content_hash": content_hash,
            "event_id": event_id,
            "event_type": event_type,
            "recorded_at": Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        }));
    }
    // FIFO por recorded_at al exceder retention_max.
    if entries.len() > retention {
        entries.sort_by(|a, b| {
            let ta = a.get("recorded_at").and_then(|v| v.as_str()).unwrap_or("");
            let tb = b.get("recorded_at").and_then(|v| v.as_str()).unwrap_or("");
            ta.cmp(tb)
        });
        let drop_n = entries.len() - retention;
        entries.drain(0..drop_n);
    }
    let path = resolve_fracture_dedup_path(repo);
    write_json_atomic(&path, &root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fracture_dedup_roundtrip_and_retention() {
        let dir = std::env::temp_dir().join(format!("aut218-frac-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("SddIA/core")).unwrap();
        fs::write(
            dir.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"fractureDedup":".SddIA/state/fracture-dedup.json"}}"#,
        )
        .unwrap();
        record_fracture(&dir, "abc123def456", "eid-1", "System_Fracture_Detected").unwrap();
        assert_eq!(
            find_event_id_by_content_hash(&dir, "abc123def456").as_deref(),
            Some("eid-1")
        );
        // Forzar retention baja.
        let path = resolve_fracture_dedup_path(&dir);
        let mut root = load_index(&dir);
        root["retention_max"] = json!(2);
        write_json_atomic(&path, &root).unwrap();
        record_fracture(&dir, "hash-aaaaaa", "eid-2", "System_Fracture_Detected").unwrap();
        record_fracture(&dir, "hash-bbbbbb", "eid-3", "System_Fracture_Detected").unwrap();
        record_fracture(&dir, "hash-cccccc", "eid-4", "System_Fracture_Detected").unwrap();
        assert!(find_event_id_by_content_hash(&dir, "abc123def456").is_none());
        assert_eq!(
            find_event_id_by_content_hash(&dir, "hash-cccccc").as_deref(),
            Some("eid-4")
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
