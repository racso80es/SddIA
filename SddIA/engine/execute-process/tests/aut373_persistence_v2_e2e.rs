//! AUT-373: E2E convivencia V1ReadOnly / V2Strict, default v2, grant Cerbero.

use execute_process::engine::cycle_persist::{
    seal_or_reseal_validacion_v2, ValidacionSealV2, GitSha40, PersistKind, PersistRef,
    RepoArtifactFs,
};
use execute_process::engine::diff_seal::{
    compute_diff_seal_at_head, validacion_ready_for_seal, validate_for_accept_pr_merge,
    verify_diff_seal_at_head,
};
use sddia_core::primitives::Rfc3339Timestamp;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use sw_cycle_persist::epoch::{detect_epoch, ExpedienteEpoch};
use sw_cycle_persist::ops::epoch_gates::{
    evaluate_apto_coherence_v2, inspect_gate_epoch, GateEpochSnapshot,
};
use sw_cycle_persist::ops::{
    check_open_acs, close_objectives_criteria_from_validacion, lifecycle_forge_artifacts_ready_v2,
    materialize_agent_slot_epoch_aware, resolve_genesis_schema_from, wire_objectives_relative,
    write_pair, write_validacion_v2, CyclePersistEnv, GenesisSchema, VerdictProjectionInput,
};
use sw_cycle_persist::ArtifactFsPort;
use tempfile::TempDir;

const NARR: &str = "# n\n";
const AC1_BRANCH: &str = "feat/ac1-v2";
const AC1_EID: &str = "e373-ac1-full";

fn git(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

fn init_git_repo(repo: &Path) {
    git(repo, &["init", "-q", "-b", "main"]);
    git(repo, &["config", "user.name", "Test"]);
    git(repo, &["config", "user.email", "test@example.invalid"]);
    git(repo, &["config", "commit.gpgsign", "false"]);
    fs::write(repo.join("root.txt"), "v1\n").unwrap();
    git(repo, &["add", "root.txt"]);
    git(repo, &["commit", "-qm", "base"]);
    git(repo, &["checkout", "-qb", AC1_BRANCH]);
}

fn plan_md(slug: &str) -> String {
    format!(
        "---\nfeature_name: {slug}\nphases: [T0]\n---\n\n# Plan\n\n| Fase | Nombre | Intent | Delegates | Estado |\n| T0 | fase | intent | | done |\n"
    )
}

fn execution_md(slug: &str) -> String {
    format!(
        "---\nfeature_name: {slug}\n---\n\n# Execution\n\n| Tarea | Estado | Commit |\n| T0 | applied | |\n"
    )
}

fn ac1_v2_full_cycle_arc(
    kind: PersistKind,
    slug: &str,
    process_label: &str,
    ac_seed: &str,
    objectives_body: &str,
) {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path();
    init_git_repo(repo);
    let fs = RepoArtifactFs::new(repo);
    let persist = PersistRef::canonical(kind, slug).unwrap();
    let dir = persist.as_relative_path();
    fs::create_dir_all(repo.join(dir)).unwrap();

    wire_objectives_relative(
        &fs,
        &persist,
        GenesisSchema::V2,
        objectives_body,
        process_label,
        ac_seed,
        slug,
        "seed",
        Some(AC1_EID),
    )
    .unwrap();

    fs::write(repo.join(dir).join("spec.md"), "---\n---\n\n# Spec\n").unwrap();

    materialize_agent_slot_epoch_aware(&fs, &persist, "plan", &plan_md(slug), "dedalo", AC1_EID)
        .unwrap();
    materialize_agent_slot_epoch_aware(
        &fs,
        &persist,
        "execution",
        &execution_md(slug),
        "tekton",
        AC1_EID,
    )
    .unwrap();
    fs::write(
        repo.join(dir).join("implementation.md"),
        "---\n---\n\n# Impl\n",
    )
    .unwrap();

    let mut checks = BTreeMap::new();
    checks.insert("AC-1".into(), "apto".into());
    let proj = VerdictProjectionInput {
        feature_name: slug,
        branch: AC1_BRANCH,
        global: "apto",
        checks: &checks,
        git_changes: None,
        non_blocking_findings: &[],
    };
    write_validacion_v2(
        &fs,
        &persist,
        &proj,
        "---\nglobal: APTO\n---\n\n# Validacion\n",
        AC1_EID,
    )
    .unwrap();

    close_objectives_criteria_from_validacion(&fs, &persist, "argos", AC1_EID).unwrap();
    assert!(check_open_acs(&fs, &persist).unwrap().is_empty());

    let GateEpochSnapshot::V2Strict(snap) = inspect_gate_epoch(&fs, &persist).unwrap() else {
        panic!("esperado V2Strict");
    };
    evaluate_apto_coherence_v2(&snap).unwrap();
    assert!(lifecycle_forge_artifacts_ready_v2(&fs, &persist, true));
    assert_eq!(detect_epoch(&fs, &persist).unwrap(), ExpedienteEpoch::V2Strict);

    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-qm", "v2 cycle"]);

    validacion_ready_for_seal(repo, dir).unwrap();
    let head = git(repo, &["rev-parse", "HEAD"]);
    let seal_report = compute_diff_seal_at_head(repo, &head, "main", dir).unwrap();
    let ts = Rfc3339Timestamp::parse("2027-01-01T00:00:00Z").unwrap();
    let seal = ValidacionSealV2 {
        validated_base_sha: GitSha40::parse(&seal_report.validated_base_sha).unwrap(),
        validated_head_sha: GitSha40::parse(&seal_report.validated_head_sha).unwrap(),
        validated_tree_sha: GitSha40::parse(&seal_report.validated_tree_sha).unwrap(),
        diff_digest: seal_report.diff_digest,
    };
    seal_or_reseal_validacion_v2(&fs, &persist, &seal, "delivery-close", ts).unwrap();
    let val_raw = fs.read_text(&format!("{dir}/validacion.json")).unwrap();
    let val_env: serde_json::Value = serde_json::from_str(&val_raw).unwrap();
    assert_eq!(
        val_env["sealed"]["payload_sha256"].as_str(),
        val_env["integrity"]["state_sha256"].as_str()
    );

    git(repo, &["add", &format!("{dir}/validacion.json")]);
    git(repo, &["commit", "-qm", "seal validacion"]);

    let head = git(repo, &["rev-parse", "HEAD"]);
    verify_diff_seal_at_head(repo, &head, "main", dir).unwrap();
    validate_for_accept_pr_merge(repo, AC1_BRANCH, "main", Some(dir)).unwrap();
}

#[test]
fn ac1_feature_v2_full_cycle_pairs_and_seal() {
    ac1_v2_full_cycle_arc(
        PersistKind::Feature,
        "ac1-feat",
        "feature",
        "AC-1: uno\n",
        "---\nfeature_name: ac1-feat\n---\n\n# Objetivos\n",
    );
}

#[test]
fn ac1_bugfix_v2_full_cycle_pairs_and_seal() {
    ac1_v2_full_cycle_arc(
        PersistKind::Fix,
        "ac1-fix",
        "bug-fix",
        "AC-1: fix\n",
        "---\nfix_name: ac1-fix\n---\n\n# Objetivos\n",
    );
}

fn complete_pairs(fs: &RepoArtifactFs, rel: &str, slug: &str) {
    write_pair(
        fs,
        rel,
        "plan",
        json!({"feature_name":slug,"phases":[{"id":"T0","name":"f","intent":"i","delegates_to":[],"status":"done"}]}),
        NARR,
        "t",
        "373",
    )
    .unwrap();
    write_pair(
        fs,
        rel,
        "execution",
        json!({"feature_name":slug,"items_applied":[{"id":"E1","task_id":"T0","status":"applied","commit_sha":null}],"phases_closed":["T0"]}),
        NARR,
        "t",
        "373",
    )
    .unwrap();
}

#[test]
fn ac1_v1_fixture_lab_done_gate_lab_readonly() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let fs = RepoArtifactFs::new(&repo);
    let persist =
        PersistRef::parse_existing("docs/features/fixture-lab-done-gate-lab").unwrap();
    assert_eq!(detect_epoch(&fs, &persist).unwrap(), ExpedienteEpoch::V1ReadOnly);
    let dir = persist.as_relative_path();
    assert!(!fs.exists(&format!("{dir}/objectives.json")));
}

#[test]
fn ac1_v1_alias_docs_refactor_man59_readonly() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let fs = RepoArtifactFs::new(&repo);
    let persist = PersistRef::parse_existing("docs/refactor/man-59-capsule-json-io-v2-defaults").unwrap();
    assert!(persist.is_legacy_alias());
    assert_eq!(detect_epoch(&fs, &persist).unwrap(), ExpedienteEpoch::V1ReadOnly);
}

#[test]
fn ac1_orphan_plan_md_in_v2_is_mixed_fail_closed() {
    let tmp = TempDir::new().unwrap();
    let fs = RepoArtifactFs::new(tmp.path());
    let persist = PersistRef::canonical(PersistKind::Feature, "orphan-plan").unwrap();
    let dir = persist.as_relative_path();
    let body = "---\nfeature_name: orphan-plan\n---\n\n# Objetivos\n";
    wire_objectives_relative(
        &fs,
        &persist,
        GenesisSchema::V2,
        body,
        "feature",
        "AC-1: x\n",
        "orphan-plan",
        "seed",
        Some("e373"),
    )
    .unwrap();
    fs.write_text(&format!("{dir}/plan.md"), NARR).unwrap();
    assert!(detect_epoch(&fs, &persist).is_err());
}

#[test]
fn ac2_default_genesis_without_env_writes_objectives_pair() {
    assert_eq!(
        resolve_genesis_schema_from(None, CyclePersistEnv::Absent).unwrap(),
        GenesisSchema::V2
    );
    let tmp = TempDir::new().unwrap();
    let fs = RepoArtifactFs::new(tmp.path());
    let persist = PersistRef::canonical(PersistKind::Feature, "ac2-def").unwrap();
    let body = "---\nfeature_name: ac2-def\n---\n\n# Objetivos\n";
    wire_objectives_relative(
        &fs,
        &persist,
        GenesisSchema::V2,
        &body,
        "feature",
        "AC-2: def\n",
        "ac2-def",
        "seed",
        Some("e2"),
    )
    .unwrap();
    assert!(fs.exists(&format!("{}/objectives.json", persist.as_relative_path())));
}

#[test]
fn ac2_explicit_v1_escape_stays_md_only() {
    assert_eq!(
        resolve_genesis_schema_from(None, CyclePersistEnv::Falsy).unwrap(),
        GenesisSchema::V1
    );
}

#[test]
fn ac2_existing_v1_persist_not_converted_by_default() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let fs = RepoArtifactFs::new(&repo);
    let persist =
        PersistRef::parse_existing("docs/features/aut-373-persistence-v2-e2e-activation").unwrap();
    assert_eq!(detect_epoch(&fs, &persist).unwrap(), ExpedienteEpoch::V1ReadOnly);
}

#[test]
fn ac2_ppr_apto_closes_matching_criteria() {
    let tmp = TempDir::new().unwrap();
    let fs = RepoArtifactFs::new(tmp.path());
    let persist = PersistRef::canonical(PersistKind::Feature, "ac2-crit").unwrap();
    let dir = persist.as_relative_path();
    write_pair(
        &fs,
        dir,
        "objectives",
        json!({"feature_name":"ac2-crit","process":"feature","criteria":[{"id":"AC-1","name":"c","status":"open"}]}),
        NARR,
        "t",
        "1",
    )
    .unwrap();
    write_pair(
        &fs,
        dir,
        "validacion",
        json!({
            "feature_name":"ac2-crit","branch":"b","global":"apto",
            "checks":[{"id":"AC-1","name":"c","outcome":{"kind":"apto"},"evidence":[]}],
            "git_changes":[],"pbi_archived":false,"non_blocking_findings":[]
        }),
        NARR,
        "t",
        "1",
    )
    .unwrap();
    close_objectives_criteria_from_validacion(&fs, &persist, "test", "2").unwrap();
    assert!(check_open_acs(&fs, &persist).unwrap().is_empty());
}

#[test]
fn ac2_seal_converges_payload_sha() {
    let tmp = TempDir::new().unwrap();
    let fs = RepoArtifactFs::new(tmp.path());
    let persist = PersistRef::canonical(PersistKind::Feature, "ac2-seal").unwrap();
    let dir = persist.as_relative_path();
    let body = "---\nfeature_name: ac2-seal\n---\n\n# Objetivos\n";
    wire_objectives_relative(
        &fs,
        &persist,
        GenesisSchema::V2,
        body,
        "feature",
        "AC-1: s\n",
        "ac2-seal",
        "seed",
        Some("e373"),
    )
    .unwrap();
    complete_pairs(&fs, dir, "ac2-seal");
    write_pair(
        &fs,
        dir,
        "validacion",
        json!({
            "feature_name":"ac2-seal","branch":"b","global":"apto",
            "checks":[],"git_changes":[],"pbi_archived":false,"non_blocking_findings":[]
        }),
        NARR,
        "t",
        "373",
    )
    .unwrap();
    let seal = ValidacionSealV2 {
        validated_base_sha: GitSha40::parse("a000000000000000000000000000000000000001").unwrap(),
        validated_head_sha: GitSha40::parse("b000000000000000000000000000000000000002").unwrap(),
        validated_tree_sha: GitSha40::parse("c000000000000000000000000000000000000003").unwrap(),
        diff_digest: "sha256:ac2".into(),
    };
    let ts = Rfc3339Timestamp::parse("2027-01-01T00:00:00Z").unwrap();
    let payload = seal_or_reseal_validacion_v2(&fs, &persist, &seal, "test", ts).unwrap();
    assert_eq!(
        payload.validated_head_sha.as_ref(),
        Some(&seal.validated_head_sha)
    );
    assert_eq!(payload.diff_digest.as_deref(), Some(seal.diff_digest.as_str()));
    let raw = fs.read_text(&format!("{dir}/validacion.json")).unwrap();
    let env: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(
        env["sealed"]["payload_sha256"].as_str(),
        env["integrity"]["state_sha256"].as_str()
    );
}

#[test]
fn ac3_cycle_process_contracts_omit_seal_grant() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../SddIA/library/codexes/codex-software-engineering/process");
    for name in [
        "feature.md",
        "bug-fix.md",
        "refactorization.md",
        "delivery-close-cycle.md",
    ] {
        let path = base.join(name);
        let text = fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!("{}: {e}", path.display())
        });
        assert!(
            !text.contains("tool:sw-cycle-persist#seal"),
            "{name} no debe declarar seal"
        );
    }
}

#[test]
fn ac3_filesystem_ops_alone_does_not_authorize_seal() {
    use sddia_aduana::engine::cerbero_di_rbac::authorize_persist_operation;
    use std::collections::HashSet;
    let grants = HashSet::new();
    let r = authorize_persist_operation(&["filesystem-ops".into()], &grants, "seal");
    assert!(r.is_err());
}