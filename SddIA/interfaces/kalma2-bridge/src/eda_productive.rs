//! Productivo: EventManagerPort (sin `sddia_event_store` directo).
//! AUT-218: bus solo vivos `pending`/`dlq`; hechos durables vía proofs/telemetry FS.

use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

use serde_json::Value;
use sddia_core::ports::event_manager::{
    publish_ecst, ListDlqRequest, ListPendingRequest, ListProgressRequest,
};
use sddia_event_manager_host::with_productive_port;

pub fn store_active(repo: &Path) -> bool {
    with_productive_port(repo, "store_active_probe", |_| Ok(())).is_ok()
}

pub fn publish_pending(repo: &Path, event: &Value) -> Result<(), String> {
    with_productive_port(repo, "publish_pending", |port| {
        publish_ecst(port, repo, "pending", event).map(|_| ())
    })
}

#[cfg(test)]
pub fn db_path(repo: &Path) -> PathBuf {
    sddia_event_manager_host::productive_redb_file(repo)
        .unwrap_or_else(|_| repo.join(".SddIA/runtime/events.redb"))
}

/// Lookup por `event_id` solo en vivos pending/dlq (AUT-218). No reconstrucción `processed`.
pub fn domain_event(repo: &Path, event_id: &str) -> Option<(Value, bool)> {
    with_productive_port(repo, "domain_event_live", |port| {
        let pending = port
            .list_pending(ListPendingRequest {
                limit: Some(10_000),
            })
            .map_err(|e| e.to_string())?;
        if let Some(row) = pending.events.into_iter().find(|e| e.event_id == event_id) {
            return Ok(Some((row.ecst, false)));
        }
        let dlq = port
            .list_dlq(ListDlqRequest {
                limit: Some(10_000),
            })
            .map_err(|e| e.to_string())?;
        if let Some(row) = dlq.events.into_iter().find(|e| e.event_id == event_id) {
            return Ok(Some((row.ecst, true)));
        }
        Ok(None)
    })
    .ok()
    .flatten()
}

fn pec_match(ecst: &Value, correlation_id: &str) -> bool {
    if ecst.get("event_type").and_then(|v| v.as_str()) != Some("Process_Execution_Completed") {
        return false;
    }
    let cid = ecst
        .get("payload")
        .and_then(|p| p.get("correlation_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    cid == correlation_id
}

/// PEC solo desde vivos pending/dlq. El caller debe preferir proof (AUT-218 §2.4).
pub fn pec_for_correlation(repo: &Path, correlation_id: &str) -> Option<Value> {
    with_productive_port(repo, "pec_for_correlation_live", |port| {
        let mut best: Option<Value> = None;
        let mut best_ts = String::new();
        let pending = port
            .list_pending(ListPendingRequest {
                limit: Some(500),
            })
            .map_err(|e| e.to_string())?;
        for row in pending.events {
            if !pec_match(&row.ecst, correlation_id) {
                continue;
            }
            let ts = row
                .ecst
                .get("timestamp")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if best.is_none() || ts >= best_ts {
                best_ts = ts;
                best = Some(row.ecst);
            }
        }
        let dlq = port
            .list_dlq(ListDlqRequest { limit: Some(500) })
            .map_err(|e| e.to_string())?;
        for row in dlq.events {
            if !pec_match(&row.ecst, correlation_id) {
                continue;
            }
            let ts = row
                .ecst
                .get("timestamp")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if best.is_none() || ts >= best_ts {
                best_ts = ts;
                best = Some(row.ecst);
            }
        }
        Ok(best)
    })
    .ok()
    .flatten()
}

/// Telemetría desde artefactos FS bajo telemetryRoot (AUT-218). No `list_events` histórico.
pub fn list_telemetry_ecsts(repo: &Path, limit: u32) -> Vec<Value> {
    let mut out = Vec::new();
    let root = resolve_telemetry_root(repo);
    for rel in ["cards", "rollups", "clusters"] {
        let dir = root.join(rel);
        if !dir.is_dir() {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(body) = serde_json::from_str::<Value>(&text) else {
                continue;
            };
            out.push(body);
            if out.len() >= limit as usize {
                return out;
            }
        }
    }
    out
}

fn resolve_telemetry_root(repo: &Path) -> std::path::PathBuf {
    let default = repo.join(".SddIA/telemetry");
    let cfg_path = repo.join("SddIA/core/cumulo.paths.json");
    let Ok(text) = std::fs::read_to_string(&cfg_path) else {
        return default;
    };
    let Ok(cfg) = serde_json::from_str::<Value>(&text) else {
        return default;
    };
    cfg.get("paths")
        .and_then(|p| p.get("telemetryRoot"))
        .and_then(|v| v.as_str())
        .map(|r| {
            let r = r.trim().trim_end_matches('/');
            repo.join(r)
        })
        .unwrap_or(default)
}

pub fn list_progress_frames(repo: &Path, correlation_id: &str) -> Vec<Value> {
    with_productive_port(repo, "list_progress", |port| {
        port.list_progress(ListProgressRequest {
            trace_id: None,
            correlation_id: Some(correlation_id.to_string()),
        })
        .map(|r| r.frames)
        .map_err(|e| e.to_string())
    })
    .unwrap_or_default()
}
