//! AUT-383: atestación QA y normalización de verdict antes del handoff PPR (AC-1..AC-2).

use execute_process::engine::cycle_persist::{PersistKind, PersistRef};
use execute_process::engine::pull_request_review::{
    ensure_ppr_attestation_before_handoff, execute_pull_request_review_phase,
};
use execute_process::engine::qa_attestation::SCHEMA;
use serde_json::{json, Value};
use std::fs;
use std::process::Command;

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