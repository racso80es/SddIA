//! Suite lab AC-21 — ciclo inverso `done_gate: both` (mock Linear, sin red).

use super::capsules::invoke_tool_for_process;
use super::handlers::tracker_markdown_apply::{apply_tracker_issue_changed, sync_branch_name};
use super::handlers::tracker_stamp;
use crate::core::repo::find_repo_root;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const PROJECT_SLUG: &str = "lab-done-gate-both";
const ISSUE_REF: &str = "LAB-AC21-BOTH";

fn wipe_lab_store(repo: &Path) {
    let _ = fs::remove_file(repo.join(".SddIA/lab-linear-store.json"));
}

/// Restaura env lab + store bajo el TempDir aunque el cuerpo paniquee.
struct LabEnvGuard {
    repo: PathBuf,
    prev_repo_root: Option<String>,
    prev_skip_git: Option<String>,
}

impl LabEnvGuard {
    fn enter(repo: &Path) -> Self {
        let prev_repo_root = std::env::var("SDDIA_REPO_ROOT").ok();
        let prev_skip_git = std::env::var("SDDIA_TRACKER_MARKDOWN_APPLY_SKIP_GIT").ok();
        std::env::set_var("SDDIA_REPO_ROOT", repo.to_string_lossy().as_ref());
        std::env::set_var("SDDIA_LAB_MOCK_OUTBOUND", "1");
        std::env::set_var("SDDIA_TRACKER_MARKDOWN_APPLY_SKIP_GIT", "1");
        std::env::remove_var("LINEAR_API_TOKEN");
        wipe_lab_store(repo);
        let mock = Arc::new(sddia_core::ports::event_manager::InMemoryEventManagerMock::new());
        crate::engine::eda_port::install_port(mock);
        Self {
            repo: repo.to_path_buf(),
            prev_repo_root,
            prev_skip_git,
        }
    }
}

impl Drop for LabEnvGuard {
    fn drop(&mut self) {
        crate::engine::eda_port::clear_port();
        std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        match &self.prev_skip_git {
            Some(v) => std::env::set_var("SDDIA_TRACKER_MARKDOWN_APPLY_SKIP_GIT", v),
            None => std::env::remove_var("SDDIA_TRACKER_MARKDOWN_APPLY_SKIP_GIT"),
        }
        match &self.prev_repo_root {
            Some(v) => std::env::set_var("SDDIA_REPO_ROOT", v),
            None => std::env::remove_var("SDDIA_REPO_ROOT"),
        }
        wipe_lab_store(&self.repo);
    }
}

fn seed_lab_layout(lab_root: &Path) {
    let core = find_repo_root().expect("repo");
    fs::create_dir_all(lab_root.join(".SddIA/state/tracker-outbound")).ok();
    fs::create_dir_all(lab_root.join(".SddIA/projects")).ok();
    fs::create_dir_all(lab_root.join("docs/todos/pending")).ok();
    fs::create_dir_all(lab_root.join("docs/todos/done")).ok();
    let fixture_dir = lab_root.join("docs/_fixtures/lab-done-gate-project-both/.SddIA");
    fs::create_dir_all(&fixture_dir).ok();
    fs::copy(
        core.join(".SddIA/projects/lab-done-gate-both.md"),
        lab_root.join(".SddIA/projects/lab-done-gate-both.md"),
    )
    .expect("copy index");
    fs::copy(
        core.join("docs/_fixtures/lab-done-gate-project-both/.SddIA/project.md"),
        fixture_dir.join("project.md"),
    )
    .expect("copy fixture manifest");
}

fn with_lab<F: FnOnce(&Path)>(f: F) {
    let _g = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
    let lab = crate::engine::eda_port::test_lab::isolated_repo_with_sddia_symlink();
    let repo_path = lab.root.clone();
    seed_lab_layout(&repo_path);
    let _hold = lab;
    let _env = LabEnvGuard::enter(&repo_path);
    f(&repo_path);
}

fn outbound_path(repo: &Path, issue_ref: &str) -> PathBuf {
    let safe = issue_ref
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' })
        .collect::<String>();
    repo.join(".SddIA/state/tracker-outbound")
        .join(format!("{safe}.jsonl"))
}

fn cleanup_test_pbi(repo: &Path) {
    for sub in ["pending", "done"] {
        let dir = repo.join("docs/todos").join(sub);
        if let Ok(rd) = fs::read_dir(&dir) {
            for ent in rd.flatten() {
                let name = ent.file_name().to_string_lossy().to_string();
                if name.starts_with("PBI-TEST-AC21") {
                    let _ = fs::remove_file(ent.path());
                }
            }
        }
    }
    let _ = fs::remove_file(outbound_path(repo, ISSUE_REF));
}

fn fixture_pbi(repo: &Path) -> PathBuf {
    cleanup_test_pbi(repo);
    let dir = repo.join("docs/todos/pending");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("PBI-TEST-AC21-BOTH.md");
    fs::write(
        &path,
        format!(
            "---\ndocument_id: PBI-TEST-AC21\ntracker_ref: \"{ISSUE_REF}\"\ntitle: \"AC21 lab\"\nstatus: pending\ntracker_state: in_progress\n---\n\n# AC21\n"
        ),
    )
    .unwrap();
    path
}

/// AUT-75: Done lo sella `lifecycle_phase_action` en accept-pr; el lab simula el outbound anti-eco.
fn merge_done_lab_setup(repo: &Path, tracker_ref: &str) {
    invoke_tool_for_process(
        repo,
        "linear-tracker-adapter",
        &json!({
            "request": {
                "operation": "update_issue_state",
                "issue_ref": tracker_ref,
                "state_key": "done",
                "team_key": "LAB",
            }
        }),
        Some("accept-pr"),
    )
    .expect("lab update_issue_state done");
    let event_id = format!("ac21-{}", uuid::Uuid::new_v4());
    let rel = format!("eda://domain/{event_id}");
    let mut event = json!({
        "event_id": event_id,
        "event_type": "PullRequest_Merged",
        "timestamp": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "emitter_agent": "linear-e2e-lab",
        "payload": {
            "tracker_ref": tracker_ref,
            "project_slug": PROJECT_SLUG,
            "merge_commit_hash": "ac21merge00000000000000000000000000000001",
        },
        "delivery_state": {},
    });
    sddia_eda_catalog::stamp_published_event(repo, &mut event).expect("stamp");
    crate::engine::eda_port::record_ecst(repo, "domain", &event).expect("record");
    let out = tracker_stamp::run(repo, &json!({ "event_uri": rel }))
        .expect("tracker-stamp PullRequest_Merged");
    let stamped = out
        .data
        .as_ref()
        .and_then(|d| d.get("stamped"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    assert!(
        !stamped,
        "PullRequest_Merged debe ser no-op en tracker-stamp (AUT-75): {:?}",
        out.data
    );
}

fn tracker_done_event(linear_updated_at: &str) -> Value {
    json!({
        "event_id": uuid::Uuid::new_v4().to_string(),
        "event_type": "Tracker_Issue_Changed",
        "payload": {
            "correlation_id": uuid::Uuid::new_v4().to_string(),
            "occurred_at": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            "linear_updated_at": linear_updated_at,
            "project_slug": PROJECT_SLUG,
            "issue_ref": ISSUE_REF,
            "source": "poll",
            "changes": [{
                "field": "state",
                "from": "In Progress",
                "to": "Done",
            }],
        }
    })
}

fn collect_sync_failed_diverged(repo: &Path) -> Vec<String> {
    let mut hits = Vec::new();
    let events = crate::engine::eda_port::load_domain_ecsts(repo, 500).unwrap_or_default();
    for ev in events {
        let raw = ev.to_string();
        if raw.contains("Tracker_Sync_Failed") && raw.contains("TRACKER_STATE_DIVERGED") {
            let eid = ev
                .get("event_id")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            hits.push(eid);
        }
    }
    hits
}

/// AC-21d: el índice lab-done-gate-both existe; `done_gate: both` queda deprecado (linear en fixture).
fn assert_ac21d_both_fixture_unchanged(repo: &Path) {
    let both_manifest = repo.join("docs/_fixtures/lab-done-gate-project-both/.SddIA/project.md");
    let text = fs::read_to_string(&both_manifest).expect("fixture both");
    assert!(
        text.contains("done_gate: linear"),
        "AC-21d: fixture migrado a linear"
    );
    assert!(
        !text.contains("done_gate: both"),
        "AC-21d: both ya no es legal en manifiesto"
    );
    let index = repo.join(".SddIA/projects/lab-done-gate-both.md");
    assert!(index.is_file(), "índice lab-done-gate-both");
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use sddia_daemon_runtime::linear_bridge::outbound_suppresses;

    #[test]
    fn ac21_merge_stamp_then_apply_archives_without_manual_pbi_move() {
        with_lab(|repo| {
            let pending = fixture_pbi(repo);
            let fname = pending.file_name().unwrap().to_owned();
            assert!(pending.starts_with(repo.join("docs/todos/pending")));

            merge_done_lab_setup(repo, ISSUE_REF);

            let lu = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
            let event = tracker_done_event(&lu);
            let out = apply_tracker_issue_changed(repo, &event).expect("apply");
            assert!(out.applied, "warn={:?}", out.warn);
            assert!(
                out.warn.as_deref() != Some("warn: TRACKER_STATE_DIVERGED"),
                "diverged: {:?}",
                out.warn
            );

            assert!(!pending.is_file(), "pending debe quedar vacío tras archive");
            let done_path = repo.join("docs/todos/done").join(fname);
            assert!(done_path.is_file(), "PBI archivado por tracker-markdown-apply");
            let text = fs::read_to_string(&done_path).unwrap();
            assert!(text.contains("status: done"));
            assert!(text.contains("tracker_state: done"));
            let git = out.git.expect("git plan");
            assert_eq!(git.get("branch"), Some(&json!(sync_branch_name(PROJECT_SLUG))));
            assert_ne!(git.get("branch"), Some(&json!("main")));

            let diverged = collect_sync_failed_diverged(repo);
            assert!(diverged.is_empty(), "AC-21c: {diverged:?}");

            let _ = fs::remove_file(done_path);
            cleanup_test_pbi(repo);
        });
    }

    #[test]
    fn ac21b_stamp_outbound_suppresses_poll_echo() {
        with_lab(|repo| {
            let _pending = fixture_pbi(repo);
            merge_done_lab_setup(repo, ISSUE_REF);
            let ob = outbound_path(repo, ISSUE_REF);
            assert!(ob.is_file(), "sello debe registrar outbound anti-eco");
            let raw = fs::read_to_string(&ob).unwrap();
            assert!(raw.contains("update_issue_state"));
            assert!(outbound_suppresses(repo, ISSUE_REF, Utc::now()));
            cleanup_test_pbi(repo);
        });
    }

    #[test]
    fn ac21d_no_manifest_sets_done_gate_linear() {
        let repo = find_repo_root().expect("repo");
        assert_ac21d_both_fixture_unchanged(&repo);
    }
}
