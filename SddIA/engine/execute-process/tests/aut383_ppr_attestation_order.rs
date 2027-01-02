//! AUT-383: atestación QA y normalización de verdict antes del handoff PPR (AC-1..AC-2).

use execute_process::engine::cycle_persist::{
    seal_or_reseal_validacion_v2, GitSha40, PersistKind, PersistRef, RepoArtifactFs,
    ValidacionSealV2,
};
use execute_process::engine::pull_request_review::{
    ensure_ppr_attestation_before_handoff, execute_pull_request_review_phase,
};
use execute_process::engine::diff_seal::compute_diff_seal_at_head;
use sddia_core::primitives::Rfc3339Timestamp;
use execute_process::engine::qa_attestation::SCHEMA;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::process::Command;
use sw_cycle_persist::ops::write_pair;
use sw_cycle_persist::ArtifactFsPort;

fn fix(slug: &str) -> String {
    PersistRef::canonical(PersistKind::Fix, slug)
        .unwrap()
        .as_relative_path()
        .to_string()
}

fn run_git(repo: &std::path::Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(repo)
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

fn init_promotable_fix_repo(slug: &str, branch: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    let persist = repo.join(fix(slug));
    fs::create_dir_all(&persist).unwrap();
    run_git(repo, &["init", "-q"]);
    run_git(repo, &["config", "user.email", "test@example.com"]);
    run_git(repo, &["config", "user.name", "Test"]);
    fs::write(persist.join("README.md"), "x\n").unwrap();
    run_git(repo, &["add", "."]);
    run_git(repo, &["commit", "-q", "-m", "init"]);
    run_git(repo, &["branch", "-m", branch]);
    fs::write(
        persist.join("validacion.md"),
        "---\nglobal: APTO\n---\n\n# v\n",
    )
    .unwrap();
    fs::write(
        persist.join("execution.md"),
        "---\nverdict: ok\nstatus: complete\n---\n\n# e\n",
    )
    .unwrap();
    dir
}

fn seed_v2_fix_persist(repo: &Path, slug: &str) {
    let rel = fix(slug);
    let fs = RepoArtifactFs::new(repo);
  let branch = format!("fix/{slug}");
    write_pair(
        &fs,
        &rel,
        "objectives",
        json!({
            "feature_name": slug,
            "process": "bug-fix",
            "criteria": [{"id": "AC-1", "name": "c", "status": "closed"}]
        }),
        "# objectives\n",
        "aut383",
        "test",
    )
    .expect("objectives pair");
    write_pair(
        &fs,
        &rel,
        "plan",
        json!({
            "feature_name": slug,
            "phases": [{
                "id": "L0",
                "name": "n",
                "intent": "i",
                "delegates_to": [],
                "status": "done"
            }]
        }),
        "# plan\n",
        "aut383",
        "test",
    )
    .expect("plan pair");
    write_pair(
        &fs,
        &rel,
        "execution",
        json!({
            "feature_name": slug,
            "items_applied": [],
            "phases_closed": ["L0"]
        }),
        "# execution\n",
        "aut383",
        "test",
    )
    .expect("execution pair");
    write_pair(
        &fs,
        &rel,
        "validacion",
        json!({
            "feature_name": slug,
            "branch": branch,
            "global": "apto",
            "checks": [],
            "git_changes": [],
            "pbi_archived": false,
            "non_blocking_findings": [],
            "diff_digest": "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        }),
        "# validacion\n",
        "aut383",
        "test",
    )
    .expect("validacion pair");
}

fn veredicto_clear_reports() -> Vec<Value> {
    vec![
        json!({"phase_name": "Preparación de rama", "status": "executed"}),
        json!({
            "phase_name": "Veredicto y bloqueo",
            "status": "executed",
            "message": "Veredicto fase: ok"
        }),
    ]
}

#[test]
fn aut383_ensure_before_handoff_sets_verdict_and_writes_attestation() {
    let tmp = init_promotable_fix_repo("aut383-happy", "fix/aut383-happy");
    let repo = tmp.path();
    let mut state = json!({});
    let inputs = json!({
        "pr_branch": "fix/aut383-happy",
        "persist_ref": fix("aut383-happy")
    });
    let reports = veredicto_clear_reports();
    ensure_ppr_attestation_before_handoff(repo, &mut state, &inputs, &reports)
        .expect("ensure ok");
    assert_eq!(state["verdict"], "aprobado");
    assert_eq!(state["qa_attestation_written"], true);
    let path = state["attestation_path"].as_str().expect("path");
    assert!(std::path::Path::new(path).is_file());
    let doc: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(doc["schema"], SCHEMA);
    assert_eq!(doc["verdict"], "aprobado");
}

#[test]
fn aut383_resume_skip_veredicto_still_attests_before_handoff() {
    let tmp = init_promotable_fix_repo("aut383-resume", "fix/aut383-resume");
    let repo = tmp.path();
    let reports = veredicto_clear_reports();
    let mut state = json!({
        "phase_reports": reports.clone()
    });
    let inputs = json!({
        "pr_branch": "fix/aut383-resume",
        "persist_ref": fix("aut383-resume")
    });
    assert!(state.get("verdict").is_none());
    ensure_ppr_attestation_before_handoff(repo, &mut state, &inputs, &reports)
        .expect("resume path");
    assert_eq!(state["verdict"], "aprobado");
    assert_eq!(state["qa_attestation_written"], true);
}

#[test]
fn aut383_happy_path_attestation_exists_before_handoff_predicate() {
    let tmp = init_promotable_fix_repo("aut383-predicate", "fix/aut383-predicate");
    let repo = tmp.path();
    let reports = veredicto_clear_reports();
    let mut state = json!({});
    let inputs = json!({
        "pr_branch": "fix/aut383-predicate",
        "persist_ref": fix("aut383-predicate")
    });
    ensure_ppr_attestation_before_handoff(repo, &mut state, &inputs, &reports)
        .expect("ensure");
    assert_eq!(state["verdict"], "aprobado");
    let path = state["attestation_path"].as_str().unwrap();
    assert!(std::path::Path::new(path).is_file());
    let out = execute_pull_request_review_phase(
        repo,
        "Handoff materialización",
        &inputs,
        &mut state,
    )
    .unwrap()
    .unwrap();
    assert_ne!(out.get("reason"), Some(&json!("verdict_not_aprobado")));
}

#[test]
fn aut383_fail_closed_blocked_veredicto_does_not_attest() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    fs::create_dir_all(repo).unwrap();
    let reports = vec![json!({
        "phase_name": "Veredicto y bloqueo",
        "status": "blocked",
        "message": "blocked"
    })];
    let mut state = json!({});
    let inputs = json!({"pr_branch": "fix/x", "persist_ref": fix("aut383-block")});
    ensure_ppr_attestation_before_handoff(repo, &mut state, &inputs, &reports)
        .expect("no promote");
    assert!(state.get("verdict").is_none());
    assert_ne!(state.get("qa_attestation_written"), Some(&json!(true)));
}

#[test]
fn aut383_fail_closed_coherence_or_v2_blocks() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let persist = repo.join(fix("aut383-coh"));
    fs::create_dir_all(&persist).unwrap();
    fs::write(
        persist.join("validacion.md"),
        "---\nglobal: APTO\nchecks:\n  F3_TECH_GATE: NO_APTO\n---\n\n# v\n",
    )
    .unwrap();
    fs::write(
        persist.join("execution.md"),
        "---\nverdict: ok\nstatus: complete\n---\n\n# e\n",
    )
    .unwrap();
    let mut state = json!({"verdict": "aprobado"});
    let inputs = json!({
        "pr_branch": "fix/aut383-coh",
        "persist_ref": fix("aut383-coh")
    });
    let out = execute_pull_request_review_phase(
        repo,
        "Handoff materialización",
        &inputs,
        &mut state,
    )
    .unwrap()
    .unwrap();
    assert_eq!(out["accept_pr_handoff_status"], "blocked");
    assert_eq!(state["verdict"], "rechazado");
}

#[test]
fn aut383_restore_dirty_validacion_json_before_try_write() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let slug = "aut383-restore-wt";
    let persist_ref = fix(slug);
    let persist = repo.join(&persist_ref);
    fs::create_dir_all(&persist).unwrap();
    run_git(repo, &["init", "-q", "-b", "main"]);
    run_git(repo, &["config", "user.email", "test@example.com"]);
    run_git(repo, &["config", "user.name", "Test"]);
    fs::write(repo.join("base.txt"), "base\n").unwrap();
    run_git(repo, &["add", "base.txt"]);
    run_git(repo, &["commit", "-q", "-m", "main base"]);
    let branch = format!("fix/{slug}");
    run_git(repo, &["checkout", "-qb", &branch]);
    seed_v2_fix_persist(repo, slug);
    run_git(repo, &["add", "."]);
    run_git(repo, &["commit", "-q", "-m", "v2 persist sealed"]);
    let artifact_fs = RepoArtifactFs::new(repo);
    let persist_obj = PersistRef::parse_existing(&persist_ref).expect("persist ref");
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repo)
        .output()
        .expect("git");
    let head_sha = String::from_utf8(head.stdout).unwrap().trim().to_string();
    let seal_report =
        compute_diff_seal_at_head(repo, &head_sha, "main", &persist_ref).expect("diff seal");
    let ts = Rfc3339Timestamp::parse("2027-01-01T00:00:00Z").expect("ts");
    let v2_seal = ValidacionSealV2 {
        validated_base_sha: GitSha40::parse(&seal_report.validated_base_sha).expect("base"),
        validated_head_sha: GitSha40::parse(&seal_report.validated_head_sha).expect("head"),
        validated_tree_sha: GitSha40::parse(&seal_report.validated_tree_sha).expect("tree"),
        diff_digest: seal_report.diff_digest,
    };
    seal_or_reseal_validacion_v2(&artifact_fs, &persist_obj, &v2_seal, "aut383-test", ts)
        .expect("seal validacion");
    run_git(repo, &["add", &format!("{persist_ref}/validacion.json")]);
    run_git(repo, &["commit", "-q", "-m", "seal validacion v2"]);
    let sealed_bytes = artifact_fs
        .read_text(&format!("{persist_ref}/validacion.json"))
        .unwrap();
    write_pair(
        &artifact_fs,
        &persist_ref,
        "validacion",
        json!({
            "feature_name": slug,
            "branch": branch,
            "global": "apto",
            "checks": [],
            "git_changes": [],
            "pbi_archived": false,
            "non_blocking_findings": [],
            "diff_digest": Value::Null
        }),
        "# validacion\n",
        "argos",
        "f6",
    )
    .expect("argos worktree clobber");
    assert!(
        !artifact_fs
            .read_text(&format!("{persist_ref}/validacion.json"))
            .unwrap()
            .contains("\"sealed\"")
    );
    let reports = veredicto_clear_reports();
    let mut state = json!({});
    let inputs = json!({
        "pr_branch": branch.clone(),
        "persist_ref": persist_ref
    });
    ensure_ppr_attestation_before_handoff(repo, &mut state, &inputs, &reports)
        .expect("restore then attest");
    let on_disk = artifact_fs
        .read_text(&format!("{persist_ref}/validacion.json"))
        .unwrap();
    assert_eq!(on_disk, sealed_bytes);
    assert_eq!(state["qa_attestation_written"], true);
    let path = state["attestation_path"].as_str().expect("attestation path");
    assert!(std::path::Path::new(path).is_file());
    let doc: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(doc["verdict"], "aprobado");
}

#[test]
fn aut383_fail_closed_argos_no_apto_worktree_not_restored_from_head() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let slug = "aut383-fc-no-apto";
    let persist_ref = fix(slug);
    let persist = repo.join(&persist_ref);
    fs::create_dir_all(&persist).unwrap();
    run_git(repo, &["init", "-q", "-b", "main"]);
    run_git(repo, &["config", "user.email", "test@example.com"]);
    run_git(repo, &["config", "user.name", "Test"]);
    fs::write(repo.join("base.txt"), "base\n").unwrap();
    run_git(repo, &["add", "base.txt"]);
    run_git(repo, &["commit", "-q", "-m", "main base"]);
    let branch = format!("fix/{slug}");
    run_git(repo, &["checkout", "-qb", &branch]);
    seed_v2_fix_persist(repo, slug);
    run_git(repo, &["add", "."]);
    run_git(repo, &["commit", "-q", "-m", "v2 persist sealed"]);
    let artifact_fs = RepoArtifactFs::new(repo);
    let persist_obj = PersistRef::parse_existing(&persist_ref).expect("persist ref");
    let head_sha = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repo)
        .output()
        .expect("git");
    let head_sha = String::from_utf8(head_sha.stdout).unwrap().trim().to_string();
    let seal_report =
        compute_diff_seal_at_head(repo, &head_sha, "main", &persist_ref).expect("diff seal");
    let ts = Rfc3339Timestamp::parse("2027-01-01T00:00:00Z").expect("ts");
    let v2_seal = ValidacionSealV2 {
        validated_base_sha: GitSha40::parse(&seal_report.validated_base_sha).expect("base"),
        validated_head_sha: GitSha40::parse(&seal_report.validated_head_sha).expect("head"),
        validated_tree_sha: GitSha40::parse(&seal_report.validated_tree_sha).expect("tree"),
        diff_digest: seal_report.diff_digest,
    };
    seal_or_reseal_validacion_v2(&artifact_fs, &persist_obj, &v2_seal, "aut383-fc", ts)
        .expect("seal validacion");
    run_git(repo, &["add", &format!("{persist_ref}/validacion.json")]);
    run_git(repo, &["commit", "-q", "-m", "seal validacion v2"]);
    let sealed_bytes = artifact_fs
        .read_text(&format!("{persist_ref}/validacion.json"))
        .unwrap();
    write_pair(
        &artifact_fs,
        &persist_ref,
        "validacion",
        json!({
            "feature_name": slug,
            "branch": branch,
            "global": "no_apto",
            "checks": [],
            "git_changes": [],
            "pbi_archived": false,
            "non_blocking_findings": [],
            "diff_digest": Value::Null
        }),
        "# validacion\n",
        "argos",
        "f6",
    )
    .expect("argos no_apto clobber");
    let argos_on_disk = artifact_fs
        .read_text(&format!("{persist_ref}/validacion.json"))
        .unwrap();
    let reports = veredicto_clear_reports();
    let mut state = json!({});
    let inputs = json!({
        "pr_branch": branch.clone(),
        "persist_ref": persist_ref
    });
    ensure_ppr_attestation_before_handoff(repo, &mut state, &inputs, &reports)
        .expect("ensure ok without promote");
    assert_ne!(state.get("verdict"), Some(&json!("aprobado")));
    assert_ne!(state.get("qa_attestation_written"), Some(&json!(true)));
    let still = fs::read_to_string(persist.join("validacion.json")).unwrap();
    assert!(still.contains("no_apto"));
    assert_ne!(still, sealed_bytes);
}

#[test]
fn aut383_try_write_err_after_promote_does_not_dispatch() {
    let tmp = init_promotable_fix_repo("aut383-write-err", "fix/aut383-write-err");
    let repo = tmp.path();
    let persist = repo.join(fix("aut383-write-err"));
    fs::write(
        persist.join("validacion.md"),
        "---\nglobal: APTO\nchecks:\n  F3_TECH_GATE: NO_APTO\n---\n\n# v\n",
    )
    .unwrap();
    let reports = veredicto_clear_reports();
    let mut state = json!({});
    let inputs = json!({
        "pr_branch": "fix/aut383-write-err",
        "persist_ref": fix("aut383-write-err")
    });
    let err = ensure_ppr_attestation_before_handoff(repo, &mut state, &inputs, &reports)
        .expect_err("try_write fail-closed");
    assert!(
        err.contains("apto_coherence") || err.contains("trunk") || err.contains("NO_APTO"),
        "unexpected err: {err}"
    );
    assert_ne!(state.get("qa_attestation_written"), Some(&json!(true)));
}