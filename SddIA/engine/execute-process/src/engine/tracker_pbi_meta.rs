//! Metadatos de PBI/HU para cableado `tracker_ref` (HU Tracker Linear).

use crate::engine::cycle_persist::{self, PersistRef, RepoArtifactFs};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub fn tracker_ref_from_pbi(repo: &Path, pbi_rel: &str) -> Option<String> {
    let path = resolve_repo_path(repo, pbi_rel);
    let text = fs::read_to_string(path).ok()?;
    yaml_field(&text, "tracker_ref")
}

/// Resuelve `tracker_ref` desde `pbi_ref` de ciclo: identificador opaco (`AUT-74`) o frontmatter de fichero PBI.
pub fn resolve_tracker_ref_from_pbi_ref(repo: &Path, pbi_rel: &str) -> Option<String> {
    let pbi_rel = pbi_rel.trim();
    if pbi_rel.is_empty() {
        return None;
    }
    if looks_like_issue_identifier(pbi_rel) {
        return Some(pbi_rel.to_string());
    }
    tracker_ref_from_pbi(repo, pbi_rel)
}

pub fn expected_hu_tracker_ref_from_pbi(repo: &Path, pbi_rel: &str) -> Option<String> {
    let path = resolve_repo_path(repo, pbi_rel);
    let text = fs::read_to_string(path).ok()?;
    let historia = yaml_field(&text, "historia_ref")?;
    let hu_path = resolve_repo_path(repo, &historia);
    let hu_text = fs::read_to_string(hu_path).ok()?;
    yaml_field(&hu_text, "tracker_ref")
}

/// Resuelve ruta del PBI activo desde `persist_ref` (objectives `related_todo` o `pbi_ref`).
pub fn resolve_pbi_path_from_persist(repo: &Path, persist_ref: &str) -> Option<String> {
    let persist = PersistRef::parse_existing(persist_ref.trim()).ok()?;
    let fs = RepoArtifactFs::new(repo);
    for key in ["related_todo", "pbi_ref"] {
        if let Some(rel) =
            cycle_persist::read_persist_frontmatter_field(&fs, &persist, "objectives.md", key)
        {
            return Some(rel);
        }
    }
    None
}

fn tracker_ref_already(action_inputs: &Value) -> bool {
    action_inputs
        .get("tracker_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .is_some_and(|s| !s.is_empty())
}

pub fn attach_tracker_ref_from_persist(repo: &Path, persist_ref: &str, action_inputs: &mut Value) {
    if !tracker_ref_already(action_inputs) {
        if let Some(tr) = tracker_ref_on_objectives(repo, persist_ref) {
            if let Some(obj) = action_inputs.as_object_mut() {
                obj.insert("tracker_ref".into(), json!(tr));
            }
        }
    }
    if let Some(pbi) = resolve_pbi_path_from_persist(repo, persist_ref) {
        if !tracker_ref_already(action_inputs) {
            let tr = if looks_like_issue_identifier(&pbi) {
                Some(pbi.clone())
            } else {
                tracker_ref_from_pbi(repo, &pbi)
            };
            if let Some(tr) = tr {
                if let Some(obj) = action_inputs.as_object_mut() {
                    obj.insert("tracker_ref".into(), json!(tr));
                }
            }
        }
        if let Some(hu) = expected_hu_tracker_ref_from_pbi(repo, &pbi) {
            if let Some(obj) = action_inputs.as_object_mut() {
                obj.insert("expected_hu_tracker_ref".into(), json!(hu));
            }
        }
    }
}

fn tracker_ref_on_objectives(repo: &Path, persist_ref: &str) -> Option<String> {
    cycle_persist::tracker_ref_from_persist_repo(repo, persist_ref)
}

/// Hereda `tracker_ref` del `PullRequest_Presented` de la misma rama (solo store).
pub fn tracker_ref_from_presented_for_branch(repo: &Path, branch: &str) -> Option<String> {
    tracker_ref_in_store(repo, branch)
}

/// Presented en `Family::Domain` del store para `branch` (modo con escritura a store).
pub(crate) fn presented_in_store(repo: &Path, branch: &str) -> bool {
    visit_presented_in_store(repo, |event| {
        event
            .get("payload")
            .and_then(|p| p.get("branch"))
            .and_then(|v| v.as_str())
            == Some(branch)
    })
}

/// `PullRequest_Merged` en store para `source_branch` + `merge_commit_hash` (AUT-146 AC-2).
pub(crate) fn merged_in_store(repo: &Path, source_branch: &str, merge_hash: &str) -> bool {
    let Ok(rows) = crate::engine::eda_port::load_domain_ecsts(repo, 5000) else {
        return false;
    };
    for ecst in rows {
        if ecst.get("event_type").and_then(|v| v.as_str()) != Some("PullRequest_Merged") {
            continue;
        }
        let Some(payload) = ecst.get("payload") else {
            continue;
        };
        let branch_ok = payload
            .get("source_branch")
            .and_then(|v| v.as_str())
            == Some(source_branch);
        let hash_ok = payload
            .get("merge_commit_hash")
            .and_then(|v| v.as_str())
            == Some(merge_hash);
        if branch_ok && hash_ok {
            return true;
        }
    }
    false
}

fn tracker_ref_in_store(repo: &Path, branch: &str) -> Option<String> {
    let mut found = None;
    visit_presented_in_store(repo, |event| {
        if let Some(tr) = tracker_ref_of_presented(event, branch) {
            found = Some(tr);
            true
        } else {
            false
        }
    });
    found
}

/// Recorre `PullRequest_Presented` en `Family::Domain`. `pred` true → corta.
fn visit_presented_in_store(repo: &Path, mut pred: impl FnMut(&Value) -> bool) -> bool {
    let Ok(rows) = crate::engine::eda_port::load_domain_ecsts(repo, 5000) else {
        return false;
    };
    for ecst in rows {
        if ecst.get("event_type").and_then(|v| v.as_str()) != Some("PullRequest_Presented") {
            continue;
        }
        if pred(&ecst) {
            return true;
        }
    }
    false
}

fn tracker_ref_of_presented(event: &Value, branch: &str) -> Option<String> {
    if event.get("event_type").and_then(|v| v.as_str()) != Some("PullRequest_Presented") {
        return None;
    }
    let payload = event.get("payload")?;
    if payload.get("branch").and_then(|v| v.as_str()) != Some(branch) {
        return None;
    }
    payload
        .get("tracker_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Fallback cuando el store no retiene `PullRequest_Presented` tras sweep (AUT-126 / reseal pre-push).
pub fn presented_event_id_from_validacion(repo: &Path, persist_ref: &str) -> Option<String> {
    let persist = PersistRef::parse_existing(persist_ref.trim()).ok()?;
    let fs = RepoArtifactFs::new(repo);
    const KEYS: [&str; 3] = [
        "pr_presented_event_id",
        "audit_event_reference",
        "correlation_id",
    ];
    for key in KEYS {
        if let Some(v) =
            cycle_persist::read_persist_frontmatter_field(&fs, &persist, "validacion.md", key)
        {
            return Some(v);
        }
    }
    None
}

/// `event_id` del `PullRequest_Presented` más reciente para `branch` (store).
pub fn presented_event_id_for_branch(repo: &Path, branch: &str) -> Option<String> {
    let mut best: Option<(String, String)> = None;
    presented_ids_in_store(repo, branch, &mut best);
    best.map(|(_, id)| id)
}

fn presented_ids_in_store(repo: &Path, branch: &str, best: &mut Option<(String, String)>) {
    let Ok(rows) = crate::engine::eda_port::load_domain_ecsts(repo, 5000) else {
        return;
    };
    for ecst in rows {
        if ecst.get("event_type").and_then(|v| v.as_str()) != Some("PullRequest_Presented") {
            continue;
        }
        consider_presented_event_id(&ecst, branch, best);
    }
}

fn consider_presented_event_id(event: &Value, branch: &str, best: &mut Option<(String, String)>) {
    if event.get("event_type").and_then(|v| v.as_str()) != Some("PullRequest_Presented") {
        return;
    }
    let payload = match event.get("payload") {
        Some(p) => p,
        None => return,
    };
    if payload.get("branch").and_then(|v| v.as_str()) != Some(branch) {
        return;
    }
    let Some(event_id) = event.get("event_id").and_then(|v| v.as_str()) else {
        return;
    };
    let ts = event
        .get("timestamp")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    match best {
        None => *best = Some((ts, event_id.to_string())),
        Some((prev_ts, _)) if ts >= *prev_ts => *best = Some((ts, event_id.to_string())),
        _ => {}
    }
}

fn resolve_repo_path(repo: &Path, rel: &str) -> PathBuf {
    let rel = rel.trim();
    if Path::new(rel).is_absolute() {
        PathBuf::from(rel)
    } else {
        repo.join(rel)
    }
}

fn yaml_field(text: &str, key: &str) -> Option<String> {
    let fm = cycle_persist::frontmatter_map_from_raw(text).ok()?;
    fm.get(key)
        .and_then(|v| {
            v.as_str()
                .map(|s| s.trim().to_string())
                .or_else(|| match v {
                    serde_yaml::Value::Number(n) => Some(n.to_string()),
                    serde_yaml::Value::Bool(b) => Some(b.to_string()),
                    _ => None,
                })
        })
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
}

pub fn tracker_ref_from_pbi_frontmatter_path(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    yaml_field(&text, "tracker_ref")
}

pub fn related_todo_from_objectives(repo: &Path, persist_ref: &str) -> Option<String> {
    resolve_pbi_path_from_persist(repo, persist_ref)
}

/// Identificador de issue (`AUT-45`), no ruta de fichero PBI.
pub fn looks_like_issue_identifier(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() || s.contains('/') || s.contains('\\') || s.ends_with(".md") {
        return false;
    }
    let Some((prefix, rest)) = s.split_once('-') else {
        return false;
    };
    !prefix.is_empty()
        && prefix.chars().all(|c| c.is_ascii_alphabetic())
        && !rest.is_empty()
        && rest.chars().all(|c| c.is_ascii_digit())
}

/// Resolución de `tracker_ref` para peaje lifecycle (inputs + objectives, AUT-47).
pub fn resolve_tracker_ref_for_lifecycle(repo: &Path, process_inputs: &Value) -> Option<String> {
    for key in ["tracker_ref", "pbi_ref", "issue_ref"] {
        if let Some(s) = process_inputs.get(key).and_then(|v| v.as_str()) {
            let t = s.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    let persist = process_inputs.get("persist_ref")?.as_str()?.trim();
    if persist.is_empty() {
        return None;
    }
    if let Some(tr) = tracker_ref_on_objectives(repo, persist) {
        return Some(tr);
    }
    if let Some(pbi_rel) = resolve_pbi_path_from_persist(repo, persist) {
        return resolve_tracker_ref_from_pbi_ref(repo, &pbi_rel);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use std::io::Write;

    fn feat(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Feature, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn fix(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Fix, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    #[test]
    fn tracker_ref_from_pbi_reads_frontmatter() {
        let dir = std::env::temp_dir().join(format!("pbi-meta-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let pbi = dir.join("pbi.md");
        let mut f = fs::File::create(&pbi).unwrap();
        writeln!(
            f,
            "---\ntracker_ref: OSC-99\nhistoria_ref: hu.md\n---\n# PBI\n"
        )
        .unwrap();
        let hu = dir.join("hu.md");
        fs::write(&hu, "---\ntracker_ref: OSC-5\n---\n# HU\n").unwrap();
        assert_eq!(
            tracker_ref_from_pbi(&dir, "pbi.md").as_deref(),
            Some("OSC-99")
        );
        assert_eq!(
            expected_hu_tracker_ref_from_pbi(&dir, "pbi.md").as_deref(),
            Some("OSC-5")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn looks_like_issue_identifier_rejects_paths() {
        assert!(looks_like_issue_identifier("AUT-46"));
        assert!(looks_like_issue_identifier("AUT-74"));
        assert!(!looks_like_issue_identifier("docs/todos/pending/x.md"));
        assert!(!looks_like_issue_identifier("AUT-46-extra"));
    }

    #[test]
    fn resolve_tracker_ref_from_opaque_pbi_ref_without_file() {
        let dir = std::env::temp_dir().join(format!("pbi-opaque-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(
            resolve_tracker_ref_from_pbi_ref(&dir, "AUT-74").as_deref(),
            Some("AUT-74")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_lifecycle_from_objectives_tracker_ref_only() {
        let dir = std::env::temp_dir().join(format!("pbi-lc-{}", std::process::id()));
        let persist_rel = fix("demo");
        let persist = dir.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(
            persist.join("objectives.md"),
            "---\ntracker_ref: AUT-12\n---\n# obj\n",
        )
        .unwrap();
        let inputs = json!({"persist_ref": persist_rel});
        assert_eq!(
            resolve_tracker_ref_for_lifecycle(&dir, &inputs).as_deref(),
            Some("AUT-12")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_lifecycle_pbi_ref_as_identifier_not_path() {
        let dir = std::env::temp_dir().join(format!("pbi-id-{}", std::process::id()));
        let persist_rel = feat("demo");
        let persist = dir.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(
            persist.join("objectives.md"),
            "---\npbi_ref: AUT-46\n---\n# obj\n",
        )
        .unwrap();
        let inputs = json!({"persist_ref": persist_rel});
        assert_eq!(
            resolve_tracker_ref_for_lifecycle(&dir, &inputs).as_deref(),
            Some("AUT-46")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn objectives_tracker_ref_feeds_the_seal() {
        let dir = std::env::temp_dir().join(format!("pbi-obj-{}", std::process::id()));
        let persist_rel = fix("demo");
        let persist = dir.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(
            persist.join("objectives.md"),
            "---\ntracker_ref: MAN-23\n---\n# obj\n",
        )
        .unwrap();
        let mut inputs = json!({});
        attach_tracker_ref_from_persist(&dir, &persist_rel, &mut inputs);
        assert_eq!(inputs["tracker_ref"], "MAN-23");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn attach_opaque_pbi_ref_from_objectives_for_merged_seal() {
        let dir = std::env::temp_dir().join(format!("pbi-attach-id-{}", std::process::id()));
        let persist_rel = feat("demo");
        let persist = dir.join(&persist_rel);
        fs::create_dir_all(&persist).unwrap();
        fs::write(
            persist.join("objectives.md"),
            "---\npbi_ref: AUT-32\n---\n# obj\n",
        )
        .unwrap();
        let mut inputs = json!({});
        attach_tracker_ref_from_persist(&dir, &persist_rel, &mut inputs);
        assert_eq!(inputs["tracker_ref"], "AUT-32");
        let _ = fs::remove_dir_all(&dir);
    }

    fn test_repo_layout(dir: &Path) {
        fs::create_dir_all(dir.join("SddIA/core")).unwrap();
        fs::write(
            dir.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"pending"}}"#,
        )
        .unwrap();
        fs::create_dir_all(dir.join(".SddIA/runtime")).ok();
    }

    fn record_presented_domain(dir: &Path, event: &Value) {
        let mut ev = event.clone();
        sddia_eda_catalog::stamp_published_event(dir, &mut ev).expect("stamp");
        crate::engine::eda_port::record_ecst(dir, "domain", &ev).expect("record");
    }

    #[test]
    fn presented_in_store_yields_tracker_ref() {
        let _h = crate::engine::eda_port::EventManagerTestHarness::new();
        let dir = std::env::temp_dir().join(format!("pbi-proc-{}", std::process::id()));
        test_repo_layout(&dir);
        record_presented_domain(
            &dir,
            &json!({
                "event_id": "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
                "event_type": "PullRequest_Presented",
                "timestamp": "2026-10-30T06:00:00Z",
                "emitter_agent": "test",
                "payload": {
                    "branch": "fix/pr-merged-witness-store",
                    "tracker_ref": "MAN-23"
                },
                "delivery_state": {},
            }),
        );
        assert_eq!(
            tracker_ref_from_presented_for_branch(&dir, "fix/pr-merged-witness-store").as_deref(),
            Some("MAN-23")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn presented_event_id_from_store_rows() {
        let _h = crate::engine::eda_port::EventManagerTestHarness::new();
        let dir = std::env::temp_dir().join(format!("pbi-pres-id-{}", std::process::id()));
        test_repo_layout(&dir);
        record_presented_domain(
            &dir,
            &json!({
                "event_id": "11111111-1111-4111-8111-111111111111",
                "event_type": "PullRequest_Presented",
                "timestamp": "2026-10-30T06:00:00Z",
                "emitter_agent": "test",
                "payload": { "branch": "feat/x" },
                "delivery_state": {},
            }),
        );
        record_presented_domain(
            &dir,
            &json!({
                "event_id": "22222222-2222-4222-8222-222222222222",
                "event_type": "PullRequest_Presented",
                "timestamp": "2026-10-30T07:00:00Z",
                "emitter_agent": "test",
                "payload": { "branch": "feat/x" },
                "delivery_state": {},
            }),
        );
        assert_eq!(
            presented_event_id_for_branch(&dir, "feat/x").as_deref(),
            Some("22222222-2222-4222-8222-222222222222")
        );
        assert!(presented_event_id_for_branch(&dir, "feat/other").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn presented_event_id_from_validacion_reads_frontmatter() {
        let repo = match crate::core::repo::find_repo_root() {
            Ok(r) => r,
            Err(_) => return,
        };
        let persist = feat("aut-126-tracker-item-title-composition");
        if !repo.join(&persist).join("validacion.md").is_file() {
            return;
        }
        assert!(
            presented_event_id_from_validacion(&repo, &persist).is_some(),
            "validacion.md debe exponer pr_presented_event_id o correlation_id"
        );
    }
}
