//! Pruebas soberanas `pr-presented` / `pr-merged` (AUT-218) — SSOT de ciclo PR.

use super::persist_pec_correlation_proof::resolve_eda_proofs_dir;
use chrono::Utc;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub const PR_PRESENTED_KIND: &str = "pr-presented-proof";
pub const PR_MERGED_KIND: &str = "pr-merged-proof";
pub const PR_PRESENTED_NS: &str = "pr-presented";
pub const PR_MERGED_NS: &str = "pr-merged";
const BRIDGE_STATE_REL: &str = ".SddIA/.dev/github_bridge_state.json";

/// Misma sanitización que `done_gate::proof_filename`.
pub fn safe_tracker_ref(tracker_ref: &str) -> String {
    tracker_ref
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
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

pub fn pr_presented_path(repo: &Path, tracker_ref: &str) -> PathBuf {
    resolve_eda_proofs_dir(repo)
        .join(PR_PRESENTED_NS)
        .join(format!("{}.json", safe_tracker_ref(tracker_ref)))
}

pub fn pr_merged_path(repo: &Path, tracker_ref: &str) -> PathBuf {
    resolve_eda_proofs_dir(repo)
        .join(PR_MERGED_NS)
        .join(format!("{}.json", safe_tracker_ref(tracker_ref)))
}

pub fn write_pr_presented_proof(
    repo: &Path,
    tracker_ref: &str,
    branch: &str,
    event_id: &str,
    extras: &Value,
) -> Result<PathBuf, String> {
    let path = pr_presented_path(repo, tracker_ref);
    let mut body = json!({
        "kind": PR_PRESENTED_KIND,
        "schema_version": "1.0.0",
        "tracker_ref": tracker_ref,
        "branch": branch,
        "event_id": event_id,
        "presented_at": Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    });
    if let Some(obj) = body.as_object_mut() {
        for key in [
            "pr_url",
            "diff_digest",
            "persist_ref",
            "signer_identity_rbac",
            "qa_profile",
            "status",
        ] {
            if let Some(v) = extras.get(key) {
                if !v.is_null() {
                    obj.insert(key.to_string(), v.clone());
                }
            }
        }
    }
    write_json_atomic(&path, &body)?;
    if let Some(pr_url) = extras.get("pr_url").and_then(|v| v.as_str()) {
        let _ = upsert_bridge_pr_lifecycle(
            repo,
            pr_url,
            Some(branch),
            Some(tracker_ref),
            "presented",
            event_id,
        );
    }
    Ok(path)
}

pub fn write_pr_merged_proof(
    repo: &Path,
    tracker_ref: &str,
    source_branch: &str,
    merge_commit_hash: &str,
    event_id: &str,
    extras: &Value,
) -> Result<PathBuf, String> {
    let path = pr_merged_path(repo, tracker_ref);
    let mut body = json!({
        "kind": PR_MERGED_KIND,
        "schema_version": "1.0.0",
        "tracker_ref": tracker_ref,
        "source_branch": source_branch,
        "merge_commit_hash": merge_commit_hash,
        "event_id": event_id,
        "merged_at": Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    });
    if let Some(obj) = body.as_object_mut() {
        if let Some(v) = extras.get("pr_url") {
            if !v.is_null() {
                obj.insert("pr_url".into(), v.clone());
            }
        }
    }
    write_json_atomic(&path, &body)?;
    if let Some(pr_url) = extras.get("pr_url").and_then(|v| v.as_str()) {
        let _ = upsert_bridge_pr_lifecycle(
            repo,
            pr_url,
            Some(source_branch),
            Some(tracker_ref),
            "merged",
            event_id,
        );
    }
    Ok(path)
}

pub fn read_pr_presented_proof(repo: &Path, tracker_ref: &str) -> Option<Value> {
    let path = pr_presented_path(repo, tracker_ref);
    let text = fs::read_to_string(&path).ok()?;
    let body: Value = serde_json::from_str(&text).ok()?;
    if body.get("kind").and_then(|v| v.as_str()) != Some(PR_PRESENTED_KIND) {
        return None;
    }
    Some(body)
}

pub fn read_pr_merged_proof(repo: &Path, tracker_ref: &str) -> Option<Value> {
    let path = pr_merged_path(repo, tracker_ref);
    let text = fs::read_to_string(&path).ok()?;
    let body: Value = serde_json::from_str(&text).ok()?;
    if body.get("kind").and_then(|v| v.as_str()) != Some(PR_MERGED_KIND) {
        return None;
    }
    Some(body)
}

/// Escanea `pr-presented/` filtrando por `branch` (único o `presented_at` más reciente).
pub fn find_pr_presented_by_branch(repo: &Path, branch: &str) -> Option<Value> {
    let dir = resolve_eda_proofs_dir(repo).join(PR_PRESENTED_NS);
    let entries = fs::read_dir(&dir).ok()?;
    let mut best: Option<(String, std::time::SystemTime, Value)> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let mtime = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(body) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if body.get("kind").and_then(|v| v.as_str()) != Some(PR_PRESENTED_KIND) {
            continue;
        }
        if body.get("branch").and_then(|v| v.as_str()) != Some(branch) {
            continue;
        }
        let ts = body
            .get("presented_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let replace = match &best {
            None => true,
            Some((prev_ts, prev_mtime, _)) => {
                ts > *prev_ts || (ts == *prev_ts && mtime > *prev_mtime)
            }
        };
        if replace {
            best = Some((ts, mtime, body));
        }
    }
    best.map(|(_, _, v)| v)
}

/// Escanea `pr-merged/` por `source_branch` + `merge_commit_hash`.
pub fn find_pr_merged_by_branch_hash(
    repo: &Path,
    source_branch: &str,
    merge_hash: &str,
) -> Option<Value> {
    let dir = resolve_eda_proofs_dir(repo).join(PR_MERGED_NS);
    let entries = fs::read_dir(&dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(body) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if body.get("kind").and_then(|v| v.as_str()) != Some(PR_MERGED_KIND) {
            continue;
        }
        if body.get("source_branch").and_then(|v| v.as_str()) != Some(source_branch) {
            continue;
        }
        if body.get("merge_commit_hash").and_then(|v| v.as_str()) != Some(merge_hash) {
            continue;
        }
        return Some(body);
    }
    None
}

pub fn presented_proof_for_branch(repo: &Path, branch: &str) -> bool {
    find_pr_presented_by_branch(repo, branch).is_some()
}

pub fn merged_already_sealed(repo: &Path, source_branch: &str, merge_hash: &str) -> bool {
    find_pr_merged_by_branch_hash(repo, source_branch, merge_hash).is_some()
}

pub fn presented_anchors_in_validacion(repo: &Path, persist_ref: &str) -> bool {
    use super::cycle_persist::{self, GateEpochSnapshot, PersistRef, RepoArtifactFs};
    use sddia_core::ports::cycle_artifact_store::{DualArtifactStore, DualReadRequest, ReadMode};
    use sw_cycle_persist::domain_computer::SeDomainComputer;
    use sw_cycle_persist::slots::locator_for;
    use sw_cycle_persist::FsDualArtifactStore;
    let Ok(persist) = PersistRef::parse_existing(persist_ref.trim()) else {
        return false;
    };
    let fs_art = RepoArtifactFs::new(repo);
    match cycle_persist::inspect_gate_epoch(&fs_art, &persist) {
        Err(_) => false,
        Ok(GateEpochSnapshot::V2Strict(snap)) => {
            let Some(val) = snap.validacion.as_ref() else {
                return false;
            };
            let digest_ok = val
                .payload
                .diff_digest
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_some();
            let Ok(loc) = locator_for(persist.as_relative_path(), "validacion") else {
                return false;
            };
            let Ok(computer) = SeDomainComputer::for_kind("validacion") else {
                return false;
            };
            let store = FsDualArtifactStore::new(&fs_art);
            let Ok(read) = store.read(
                DualReadRequest {
                    locator: loc,
                    mode: ReadMode::Full,
                },
                &computer,
            ) else {
                return false;
            };
            let Some(env) = read.envelope else {
                return false;
            };
            digest_ok || !env.producer.execution_id.trim().is_empty()
        }
        Ok(GateEpochSnapshot::V1ReadOnly) => {
            const KEYS: [&str; 5] = [
                "pr_presented_event_id",
                "pr_url",
                "diff_digest",
                "audit_event_reference",
                "correlation_id",
            ];
            KEYS.iter().any(|key| {
                cycle_persist::read_persist_frontmatter_field(
                    &fs_art,
                    &persist,
                    "validacion.md",
                    key,
                )
                .is_some()
            })
        }
    }
}

/// Upsert no destructivo en ledger del daemon GitHub bridge.
pub fn upsert_bridge_pr_lifecycle(
    repo: &Path,
    pr_url: &str,
    branch: Option<&str>,
    tracker_ref: Option<&str>,
    kind: &str,
    event_id: &str,
) -> Result<(), String> {
    let path = repo.join(BRIDGE_STATE_REL);
    let mut root = if path.is_file() {
        let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        serde_json::from_str::<Value>(&text).unwrap_or_else(|_| json!({}))
    } else {
        json!({})
    };
    let obj = root.as_object_mut().ok_or("bridge state root")?;
    if !obj.contains_key("processed_pr_urls") {
        obj.insert("processed_pr_urls".into(), json!([]));
    }
    if !obj.contains_key("processed_check_run_ids") {
        obj.insert("processed_check_run_ids".into(), json!([]));
    }
    let lifecycle = obj
        .entry("pr_lifecycle".to_string())
        .or_insert_with(|| json!([]));
    let arr = lifecycle
        .as_array_mut()
        .ok_or("pr_lifecycle must be array")?;
    if let Some(existing) = arr.iter_mut().find(|e| {
        e.get("pr_url").and_then(|v| v.as_str()) == Some(pr_url)
            && e.get("kind").and_then(|v| v.as_str()) == Some(kind)
    }) {
        if let Some(o) = existing.as_object_mut() {
            o.insert("event_id".into(), json!(event_id));
            o.insert(
                "at".into(),
                json!(Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()),
            );
            if let Some(b) = branch {
                o.insert("branch".into(), json!(b));
            }
            if let Some(tr) = tracker_ref {
                o.insert("tracker_ref".into(), json!(tr));
            }
        }
    } else {
        arr.push(json!({
            "pr_url": pr_url,
            "branch": branch,
            "tracker_ref": tracker_ref,
            "kind": kind,
            "event_id": event_id,
            "at": Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        }));
    }
    write_json_atomic(&path, &root)
}

pub fn bridge_has_pr_lifecycle(repo: &Path, pr_url: &str, branch: Option<&str>) -> bool {
    let path = repo.join(BRIDGE_STATE_REL);
    let Ok(text) = fs::read_to_string(&path) else {
        return false;
    };
    let Ok(root) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    let Some(arr) = root.get("pr_lifecycle").and_then(|v| v.as_array()) else {
        return false;
    };
    arr.iter().any(|e| {
        if e.get("pr_url").and_then(|v| v.as_str()) == Some(pr_url) {
            return true;
        }
        if let Some(b) = branch.filter(|s| !s.is_empty()) {
            return e.get("branch").and_then(|v| v.as_str()) == Some(b);
        }
        false
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_and_read_pr_presented_by_tracker_and_branch() {
        let dir = std::env::temp_dir().join(format!("aut218-proof-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("SddIA/core")).unwrap();
        fs::write(
            dir.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        write_pr_presented_proof(
            &dir,
            "AUT-218",
            "refactor/aut-218",
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            &json!({"pr_url": "https://example.com/pull/1", "diff_digest": "sha256:abc"}),
        )
        .unwrap();
        assert!(read_pr_presented_proof(&dir, "AUT-218").is_some());
        assert!(presented_proof_for_branch(&dir, "refactor/aut-218"));
        assert!(!presented_proof_for_branch(&dir, "other"));
        assert!(bridge_has_pr_lifecycle(
            &dir,
            "https://example.com/pull/1",
            Some("refactor/aut-218")
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn merged_proof_seals_idempotency() {
        let dir = std::env::temp_dir().join(format!("aut218-merged-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("SddIA/core")).unwrap();
        fs::write(
            dir.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        write_pr_merged_proof(
            &dir,
            "AUT-218",
            "fix/x",
            "deadbeef",
            "bbbbbbbb-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            &json!({}),
        )
        .unwrap();
        assert!(merged_already_sealed(&dir, "fix/x", "deadbeef"));
        assert!(!merged_already_sealed(&dir, "fix/x", "other"));
        let _ = fs::remove_dir_all(&dir);
    }
}
