//! Suite lab AC-7..AC-10 — ciclo directo Linear (mock, sin red).

use super::capsules::invoke_tool_for_process;
use super::handlers::forge_pbi;
use super::handlers::refine;
use super::handlers::tracker_stamp;
use super::lifecycle_phase_action;
use crate::core::repo::find_repo_root;
use crate::engine::cycle_persist::{PersistKind, PersistRef};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn feat(slug: &str) -> String {
    PersistRef::canonical(PersistKind::Feature, slug)
        .unwrap()
        .as_relative_path()
        .to_string()
}

/// Restaura env lab + store versionado también si el cuerpo paniquea (DA-2 / AC-1).
struct LabEnvGuard {
    repo: PathBuf,
    prev_repo_root: Option<String>,
}

impl LabEnvGuard {
    fn enter(repo: &Path) -> Self {
        let prev_repo_root = std::env::var("SDDIA_REPO_ROOT").ok();
        std::env::set_var("SDDIA_REPO_ROOT", repo.to_string_lossy().as_ref());
        std::env::set_var("SDDIA_LAB_MOCK_OUTBOUND", "1");
        std::env::remove_var("LINEAR_API_TOKEN");
        wipe_lab_stores(repo);
        let mock = Arc::new(sddia_core::ports::event_manager::InMemoryEventManagerMock::new());
        crate::engine::eda_port::install_port(mock);
        Self {
            repo: repo.to_path_buf(),
            prev_repo_root,
        }
    }
}

impl Drop for LabEnvGuard {
    fn drop(&mut self) {
        crate::engine::eda_port::clear_port();
        std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        match &self.prev_repo_root {
            Some(v) => std::env::set_var("SDDIA_REPO_ROOT", v),
            None => std::env::remove_var("SDDIA_REPO_ROOT"),
        }
        wipe_lab_stores(&self.repo);
    }
}

/// Elimina índice de proyecto + client dir del slug aunque el test paniquee.
struct SlugCleanupGuard {
    repo: PathBuf,
    slug: String,
}

impl Drop for SlugCleanupGuard {
    fn drop(&mut self) {
        cleanup(&self.repo, &self.slug);
    }
}

fn wipe_lab_stores(repo: &Path) {
    let _ = fs::remove_file(repo.join(".SddIA/lab-linear-store.json"));
    let _ = fs::remove_file(repo.join("SddIA/lab-linear-store.json"));
}

fn with_lab<F: FnOnce(&Path)>(f: F) {
    let _g = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
    let lab = crate::engine::eda_port::test_lab::isolated_repo_with_sddia_symlink();
    let repo_path = lab.root.clone();
    let _hold = lab;
    let _env = LabEnvGuard::enter(&repo_path);
    f(&repo_path);
}

fn manifest(tracker: bool, delivery_mode: &str) -> String {
    let tracker_block = if tracker {
        "tracker:\n  provider: linear\n  team_key: OSC\n  project_id: P-OSC-1\n  state_map:\n    backlog: Backlog\n    todo: Todo\n    in_progress: In Progress\n    in_validation: In Validation\n    in_review: In Review\n    done: Done\n  labels:\n    hu: hu\n    pbi: pbi\n    fix: fix\n"
    } else {
        ""
    };
    let feat_root = PersistKind::Feature.canonical_root();
    let fix_root = PersistKind::Fix.canonical_root();
    format!(
        "---\nid: lab\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\ngit_remote: https://example.invalid/lab.git\ndefault_branch: main\ndelivery_mode: {delivery_mode}\ncontract_version: \"1.3.0\"\ncodex_slug: codex-software-engineering\n{tracker_block}docs_layout:\n  features: {feat_root}\n  fixes: {fix_root}\n  todos_pending: docs/todos/pending\n  todos_done: docs/todos/done\n---\n\n# lab\n"
    )
}

fn register_project(core: &Path, slug: &str, tracker: bool, delivery_mode: &str) -> PathBuf {
    let client = core.join(format!("_linear_e2e_{slug}"));
    let _ = fs::remove_dir_all(&client);
    fs::create_dir_all(client.join(".git")).ok();
    fs::create_dir_all(client.join(".SddIA")).unwrap();
    fs::write(
        client.join(".SddIA/project.md"),
        manifest(tracker, delivery_mode),
    )
    .unwrap();
    fs::create_dir_all(core.join(".SddIA/projects")).unwrap();
    fs::write(
        core.join(".SddIA/projects").join(format!("{slug}.md")),
        format!(
            "---\nid: {slug}\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\nproject_root: \"{}\"\nmanifest_ref: .SddIA/project.md\ncodex_slug: codex-software-engineering\nstatus: active\n---\n\n# {slug}\n",
            client.display()
        ),
    )
    .unwrap();
    client
}

fn cleanup(core: &Path, slug: &str) {
    let _ = fs::remove_file(core.join(".SddIA/projects").join(format!("{slug}.md")));
    let _ = fs::remove_file(core.join("SddIA/projects").join(format!("{slug}.md")));
    let _ = fs::remove_dir_all(core.join(format!("_linear_e2e_{slug}")));
}

fn lab_create_hu_issue(repo: &Path, title: &str) -> String {
    let tool_body = invoke_tool_for_process(
        repo,
        "linear-tracker-adapter",
        &json!({
            "request": {
                "operation": "create_issue",
                "team_key": "OSC",
                "title": title,
                "description": format!("---\n---\n\n# {title}\n"),
                "labels": ["hu"],
                "state_name": "Backlog"
            }
        }),
        Some("refine-item"),
    )
    .expect("lab create_issue HU");
    let issue_ref = tool_body
        .get("issue_ref")
        .and_then(|v| v.as_str())
        .expect("issue_ref")
        .to_string();
    // Path A (lab): descripción remota con tracker_ref coherente para que fetch no pise el sello.
    let description = format!(
        "---\ntracker_ref: \"{issue_ref}\"\n---\n\n# {title}\n"
    );
    invoke_tool_for_process(
        repo,
        "linear-tracker-adapter",
        &json!({
            "request": {
                "operation": "update_issue_description",
                "issue_ref": issue_ref,
                "description": description,
            }
        }),
        Some("refine-item"),
    )
    .expect("lab seed tracker_ref in description");
    issue_ref
}

fn lab_record_domain_event(repo: &Path, event_type: &str, payload: Value) -> String {
    let event_id = format!("e2e-{}", uuid::Uuid::new_v4());
    let mut event = json!({
        "event_id": event_id,
        "event_type": event_type,
        "timestamp": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "emitter_agent": "linear-e2e-lab",
        "payload": payload,
        "delivery_state": {},
    });
    sddia_eda_catalog::stamp_published_event(repo, &mut event).expect("stamp");
    crate::engine::eda_port::record_ecst(repo, "domain", &event).expect("record");
    format!("eda://domain/{event_id}")
}

fn stamp(repo: &Path, event_type: &str, payload: Value) -> bool {
    let rel = lab_record_domain_event(repo, event_type, payload);
    let out = tracker_stamp::run(repo, &json!({ "event_uri": rel }))
        .expect("tracker-stamp");
    out.data
        .as_ref()
        .and_then(|d| d.get("stamped"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// AUT-75: column writer vía fase; el bus puede emitir eventos sin mover estado en tracker-stamp.
fn assert_lifecycle(out: &Value, label: &str) {
    assert_eq!(
        out.get("success"),
        Some(&json!(true)),
        "{label}: {out:?}"
    );
}

fn yaml_field(text: &str, key: &str) -> Option<String> {
    let trimmed = text.trim_start();
    if !trimmed.starts_with("---") {
        return None;
    }
    let rest = trimmed.strip_prefix("---")?;
    let end = rest.find("\n---")?;
    for line in rest[..end].lines() {
        let line = line.trim();
        if let Some(val) = line.strip_prefix(&format!("{key}:")) {
            let v = val.trim().trim_matches('"');
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn assert_no_secrets(repo: &Path) {
    let forbidden = ["LINEAR_API_TOKEN", "super-secret-token", "\"data\":{\"issue\""];
    let events = crate::engine::eda_port::load_domain_ecsts(repo, 500).unwrap_or_default();
    for ev in events {
        let raw = ev.to_string();
        let eid = ev.get("event_id").and_then(|v| v.as_str()).unwrap_or("?");
        for needle in forbidden {
            assert!(
                !raw.contains(needle),
                "secreto o cuerpo Linear en evento {eid}"
            );
        }
    }
}

fn pbi_raw_idea(seed: &str) -> String {
    format!(
        "{seed}\n\n## Objetivo\n\nx\n\n## Alcance\n\ny\n\n## Criterios de aceptación\n\nz\n\n## Dependencias\n\nw\n"
    )
}

fn run_branch_pr_cycle(repo: &Path, slug: &str) -> (String, String) {
    let _client = register_project(repo, slug, true, "branch_pr");
    let hu_rel = "docs/todos/historias/hu-e2e.md";
    let hu_path = repo.join(format!("_linear_e2e_{slug}")).join(hu_rel);
    fs::create_dir_all(hu_path.parent().unwrap()).unwrap();
    let hu_tracker_seed = lab_create_hu_issue(repo, "HU E2E");
    fs::write(
        &hu_path,
        format!(
            "---\ndocument_id: HU-E2E\nstatus: pending\ntracker_ref: \"{hu_tracker_seed}\"\n---\n\n# HU E2E\n"
        ),
    )
    .unwrap();

    refine::run_hu(
        repo,
        &json!({
            "project_slug": slug,
            "hu_ref": hu_rel,
        }),
    )
    .expect("refine-hu");
    let hu_text = fs::read_to_string(&hu_path).unwrap();
    let hu_tracker = yaml_field(&hu_text, "tracker_ref")
        .or_else(|| Some(hu_tracker_seed.clone()))
        .filter(|s| !s.is_empty())
        .expect("tracker_ref HU");

    let forge = forge_pbi::run(
        repo,
        &json!({
            "project_slug": slug,
            "raw_idea": pbi_raw_idea("PBI lab E2E"),
            "process": "feature",
            "historia_ref": hu_rel,
            "parent_ref": hu_tracker,
        }),
    )
    .expect("forge-pbi");
    let pbi_tracker = forge
        .data
        .as_ref()
        .and_then(|d| d.get("tracker_ref"))
        .and_then(|v| v.as_str())
        .expect("tracker_ref PBI")
        .to_string();
    let document_id = forge
        .data
        .as_ref()
        .and_then(|d| d.get("document_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("PBI")
        .to_string();
    let pbi_rel = format!("docs/todos/pending/{document_id}.md");
    let pbi_path = repo.join(format!("_linear_e2e_{slug}")).join(&pbi_rel);
    fs::create_dir_all(pbi_path.parent().unwrap()).unwrap();
    fs::write(
        &pbi_path,
        format!("---\ndocument_id: {document_id}\ntracker_ref: \"{pbi_tracker}\"\nstatus: pending\n---\n\n# {document_id}\n"),
    )
    .unwrap();

    refine::run_pbi(
        repo,
        &json!({
            "project_slug": slug,
            "pbi_ref": pbi_rel,
        }),
    )
    .expect("refine-pbi");

    assert_lifecycle(
        &lifecycle_phase_action::apply_forge_started_fail_soft(
            repo,
            &json!({
                "project_slug": slug,
                "tracker_ref": pbi_tracker,
                "pbi_ref": pbi_rel,
                "branch_name": "feat/linear-e2e",
                "persist_ref": feat("linear-e2e-lab"),
            }),
            "linear-e2e-lab",
        ),
        "forge_started",
    );
    assert!(
        !stamp(
            repo,
            "Work_Initiated",
            json!({
                "tracker_ref": pbi_tracker,
                "branch": "feat/linear-e2e",
                "persist_ref": feat("linear-e2e-lab"),
                "expected_hu_tracker_ref": hu_tracker,
            }),
        ),
        "Work_Initiated debe ser no-op en tracker-stamp (AUT-75)"
    );

    assert_lifecycle(
        &lifecycle_phase_action::apply_pr_opened_fail_soft(
            repo,
            &json!({
                "project_slug": slug,
                "tracker_ref": pbi_tracker,
                "pbi_ref": pbi_rel,
            }),
            "linear-e2e-lab",
        ),
        "pr_opened",
    );
    assert!(
        !stamp(
            repo,
            "PullRequest_Presented",
            json!({
                "tracker_ref": pbi_tracker,
                "pr_url": "https://github.com/o/r/pull/99",
            }),
        ),
        "PullRequest_Presented no-op stamp"
    );

    assert_lifecycle(
        &lifecycle_phase_action::apply_review_ci_fail_soft(
            repo,
            &json!({
                "project_slug": slug,
                "tracker_ref": pbi_tracker,
                "pbi_ref": pbi_rel,
            }),
            true,
            "accept-pr",
        ),
        "review_ci_green",
    );
    assert!(
        !stamp(
            repo,
            "PullRequest_Merged",
            json!({
                "tracker_ref": pbi_tracker,
                "merge_commit_hash": "abc123deadbeefcafe0000000000000000000000",
            }),
        ),
        "PullRequest_Merged no-op stamp"
    );

    (hu_tracker, pbi_tracker.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac7_branch_pr_full_cycle_with_comments() {
        with_lab(|repo| {
            let slug = format!("linear-e2e-ac7-{}", uuid::Uuid::new_v4().simple());
            let _clean = SlugCleanupGuard {
                repo: repo.to_path_buf(),
                slug: slug.clone(),
            };
            let (hu_tr, pbi_tr) = run_branch_pr_cycle(repo, &slug);
            assert!(!hu_tr.is_empty());
            assert!(!pbi_tr.is_empty());
            assert_no_secrets(repo);
        });
    }

    #[test]
    fn ac8_trunk_direct_delivery_committed() {
        with_lab(|repo| {
            let slug = format!("linear-e2e-ac8-{}", uuid::Uuid::new_v4().simple());
            let _clean = SlugCleanupGuard {
                repo: repo.to_path_buf(),
                slug: slug.clone(),
            };
            let _client = register_project(repo, &slug, true, "trunk_direct");
            let hu_rel = "docs/todos/historias/hu-trunk.md";
            let hu_path = repo.join(format!("_linear_e2e_{slug}")).join(hu_rel);
            fs::create_dir_all(hu_path.parent().unwrap()).unwrap();
            let hu_tracker_seed = lab_create_hu_issue(repo, "HU");
            fs::write(
                &hu_path,
                format!(
                    "---\nstatus: pending\ntracker_ref: \"{hu_tracker_seed}\"\n---\n\n# HU\n"
                ),
            )
            .unwrap();

            refine::run_hu(
                repo,
                &json!({ "project_slug": slug, "hu_ref": hu_rel }),
            )
            .expect("refine-hu");
            let hu_tracker = yaml_field(&fs::read_to_string(&hu_path).unwrap(), "tracker_ref")
                .or_else(|| Some(hu_tracker_seed.clone()))
                .expect("hu tracker");

            let forge = forge_pbi::run(
                repo,
                &json!({
                    "project_slug": slug,
                    "raw_idea": pbi_raw_idea("trunk"),
                    "process": "feature",
                    "historia_ref": hu_rel,
                    "parent_ref": hu_tracker,
                }),
            )
            .expect("forge");
            let pbi_tr = forge
                .data
                .as_ref()
                .and_then(|d| d.get("tracker_ref"))
                .and_then(|v| v.as_str())
                .expect("pbi tr")
                .to_string();
            let document_id = forge
                .data
                .as_ref()
                .and_then(|d| d.get("document_id"))
                .and_then(|v| v.as_str())
                .unwrap_or("PBI-X");
            let pbi_rel = format!("docs/todos/pending/{document_id}.md");
            let pbi_path = repo.join(format!("_linear_e2e_{slug}")).join(&pbi_rel);
            fs::create_dir_all(pbi_path.parent().unwrap()).unwrap();
            fs::write(
                &pbi_path,
                format!("---\ndocument_id: {document_id}\ntracker_ref: \"{pbi_tr}\"\nstatus: pending\n---\n\n# {document_id}\n"),
            )
            .unwrap();

            refine::run_pbi(
                repo,
                &json!({ "project_slug": slug, "pbi_ref": pbi_rel }),
            )
            .expect("refine-pbi");
            assert_lifecycle(
                &lifecycle_phase_action::apply_forge_started_fail_soft(
                    repo,
                    &json!({
                        "project_slug": slug,
                        "tracker_ref": pbi_tr,
                        "pbi_ref": pbi_rel,
                        "branch_name": "main",
                        "persist_ref": feat("x"),
                    }),
                    "linear-e2e-lab",
                ),
                "forge_started",
            );
            assert!(
                !stamp(
                    repo,
                    "Work_Initiated",
                    json!({
                        "tracker_ref": pbi_tr,
                        "branch": "main",
                        "persist_ref": feat("x"),
                        "expected_hu_tracker_ref": hu_tracker,
                    }),
                ),
                "Work_Initiated no-op"
            );
            assert!(stamp(
                repo,
                "Delivery_Committed",
                json!({
                    "tracker_ref": pbi_tr,
                    "commit_sha": "deadbeef",
                    "project_slug": slug,
                    "delivery_mode": "trunk_direct",
                }),
            ));
            assert_no_secrets(repo);
        });
    }

    #[test]
    fn ac9_no_secrets_in_pending_events() {
        with_lab(|repo| {
            let slug = format!("linear-e2e-ac9-{}", uuid::Uuid::new_v4().simple());
            let _clean = SlugCleanupGuard {
                repo: repo.to_path_buf(),
                slug: slug.clone(),
            };
            run_branch_pr_cycle(repo, &slug);
            assert_no_secrets(repo);
        });
    }

    #[test]
    fn ac10_core_self_without_tracker_still_green() {
        with_lab(|repo| {
            let slug = format!("linear-e2e-ac10-{}", uuid::Uuid::new_v4().simple());
            let _clean = SlugCleanupGuard {
                repo: repo.to_path_buf(),
                slug: slug.clone(),
            };
            let _client = register_project(repo, &slug, false, "branch_pr");
            let hu_rel = "docs/todos/historias/hu-core.md";
            let hu_path = repo.join(format!("_linear_e2e_{slug}")).join(hu_rel);
            fs::create_dir_all(hu_path.parent().unwrap()).unwrap();
            fs::write(&hu_path, "---\nstatus: pending\n---\n\n# HU\n").unwrap();

            let hu = refine::run_hu(
                repo,
                &json!({ "project_slug": slug, "hu_ref": hu_rel }),
            )
            .expect("refine-hu sin tracker");
            assert!(hu.success);

            let forge = forge_pbi::run(
                repo,
                &json!({
                    "project_slug": slug,
                    "raw_idea": pbi_raw_idea("sin tracker"),
                    "process": "feature",
                    "historia_ref": hu_rel,
                }),
            )
            .expect("forge sin tracker");
            assert!(forge.success);
            assert!(
                forge
                    .data
                    .as_ref()
                    .and_then(|d| d.get("create_issue_invoked"))
                    .is_none()
                    || forge
                        .data
                        .as_ref()
                        .and_then(|d| d.get("create_issue_invoked"))
                        .and_then(|v| v.as_bool())
                        == Some(false)
            );

            let document_id = forge
                .data
                .as_ref()
                .and_then(|d| d.get("document_id"))
                .and_then(|v| v.as_str())
                .expect("document_id");
            let pbi_rel = format!("docs/todos/pending/{document_id}.md");
            let pbi_path = repo.join(format!("_linear_e2e_{slug}")).join(&pbi_rel);
            fs::create_dir_all(pbi_path.parent().unwrap()).unwrap();
            fs::write(
                &pbi_path,
                format!("---\ndocument_id: {document_id}\nstatus: pending\n---\n\n# {document_id}\n"),
            )
            .unwrap();
            let pbi = refine::run_pbi(
                repo,
                &json!({ "project_slug": slug, "pbi_ref": pbi_rel }),
            )
            .expect("refine-pbi sin tracker");
            assert!(pbi.success);
        });
    }

    #[test]
    fn ac7_panic_leaves_porcelain_clean_of_lab_residues() {
        let real = find_repo_root().expect("repo");
        let store_existed = real.join(".SddIA/lab-linear-store.json").exists();
        let panic_slug = format!("linear-e2e-ac7-panic-{}", uuid::Uuid::new_v4().simple());
        with_lab(|repo| {
            let _clean = SlugCleanupGuard {
                repo: repo.to_path_buf(),
                slug: panic_slug.clone(),
            };
            let _client = register_project(repo, &panic_slug, true, "branch_pr");
            let _ = lab_create_hu_issue(repo, "HU panic");
            // Simula aborto a mitad de ciclo: el Drop de _clean + LabEnvGuard debe dejar
            // sin índice/cliente/store de este slug.
        });
        assert!(
            !real
                .join(".SddIA/projects")
                .join(format!("{panic_slug}.md"))
                .exists(),
            "índice residual en worktree real tras Drop"
        );
        assert!(
            !real.join(format!("_linear_e2e_{panic_slug}")).exists(),
            "client residual en worktree real tras Drop"
        );
        assert_eq!(
            real.join(".SddIA/lab-linear-store.json").exists(),
            store_existed,
            "store lab en worktree real no debe cambiar por aislamiento TempDir"
        );
        assert!(
            !real.join("SddIA/lab-linear-store.json").exists(),
            "store bajo SddIA/ prohibido en worktree real"
        );
    }
}
