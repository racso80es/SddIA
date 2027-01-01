//! AUT-372: sellado criptográfico diff_seal v2 (AC-1..AC-4, L-DIGEST/L-CI/L-ANCHOR).

use execute_process::engine::cycle_persist::{
    seal_or_reseal_validacion_v2, GitSha40, PersistKind, PersistRef, RepoArtifactFs,
    ValidacionSealV2,
};
use execute_process::engine::diff_seal::{
    compute_diff_seal_at_head, list_persist_refs_with_validacion, recompute_digest_excluding_validacion,
    reseal_validacion_for_branch, validacion_ready_for_seal, validate_for_accept_pr_merge,
    verify_diff_seal_at_head, verify_diff_seal_ci, ResealOutcome,
};
use execute_process::engine::pr_cycle_proofs::{
    presented_anchors_in_validacion, presented_proof_for_branch, write_pr_presented_proof,
};
use execute_process::engine::qa_attestation::worktree_violations_except_validacion;
use execute_process::engine::tracker_pbi_meta::presented_event_id_from_validacion;
use sddia_core::primitives::Rfc3339Timestamp;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use sw_cycle_persist::ops::write_pair;
use tempfile::TempDir;

const BRANCH: &str = "feat/aut-372";
const NARRATIVE: &str = "# Narrativa sin frontmatter\n";

struct Cycle {
    tmp: TempDir,
    persist: PersistRef,
}

impl Cycle {
    fn new(slug: &str) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let persist = PersistRef::canonical(PersistKind::Feature, slug).unwrap();
        fs::create_dir_all(tmp.path().join(persist.as_relative_path())).unwrap();
        Self { tmp, persist }
    }

    fn repo(&self) -> &Path {
        self.tmp.path()
    }

    fn rel(&self) -> &str {
        self.persist.as_relative_path()
    }

    fn file(&self, name: &str) -> PathBuf {
        self.repo().join(self.rel()).join(name)
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(args)
            .current_dir(self.repo())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn init_git(&self) {
        self.git(&["init", "-q", "-b", "main"]);
        self.git(&["config", "user.name", "Test"]);
        self.git(&["config", "user.email", "test@example.invalid"]);
        self.git(&["config", "commit.gpgsign", "false"]);
        fs::write(self.repo().join("code.txt"), "v1\n").unwrap();
        self.git(&["add", "code.txt"]);
        self.git(&["commit", "-qm", "base"]);
        self.git(&["checkout", "-qb", BRANCH]);
        fs::write(self.repo().join("code.txt"), "v2\n").unwrap();
        self.git(&["add", "code.txt"]);
        self.git(&["commit", "-qm", "delta"]);
    }

    fn pair(&self, slot: &str, payload: Value, narrative: &str) {
        write_pair(
            &RepoArtifactFs::new(self.repo()),
            self.rel(),
            slot,
            payload,
            narrative,
            "test",
            "372",
        )
        .unwrap();
    }

    fn complete_v2(&self) {
        self.pair(
            "objectives",
            json!({
                "feature_name":"aut-372","process":"feature",
                "criteria":[{"id":"AC-1","name":"c","status":"closed"}]
            }),
            NARRATIVE,
        );
        self.pair(
            "plan",
            json!({
                "feature_name":"aut-372",
                "phases":[{"id":"T1","name":"fase","status":"done","intent":"test","delegates_to":[]}]
            }),
            NARRATIVE,
        );
        self.pair(
            "execution",
            json!({
                "feature_name":"aut-372","phases_closed":[],
                "items_applied":[{"id":"E1","task_id":"T1","status":"applied","commit_sha":null}]
            }),
            NARRATIVE,
        );
        self.pair("validacion", self.validation("apto"), NARRATIVE);
    }

    fn validation(&self, global: &str) -> Value {
        json!({
            "feature_name":"aut-372","branch":BRANCH,"global":global,
            "checks":[{"id":"AC-1","name":"criterio","outcome":{"kind":"apto"},"evidence":[]}],
            "git_changes":[],"pbi_archived":false,"non_blocking_findings":[]
        })
    }

    fn commit_all(&self, msg: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-qm", msg]);
    }

    fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"])
    }

    fn base(&self) -> String {
        self.git(&["merge-base", "main", "HEAD"])
    }
}

fn feat(slug: &str) -> String {
    PersistRef::canonical(PersistKind::Feature, slug)
        .unwrap()
        .as_relative_path()
        .to_string()
}

fn seal_v2(c: &Cycle) {
    validacion_ready_for_seal(c.repo(), c.rel()).unwrap();
    let head = c.head();
    let seal = compute_diff_seal_at_head(c.repo(), &head, "main", c.rel()).unwrap();
    let ts = Rfc3339Timestamp::parse("2027-01-01T00:00:00Z").unwrap();
    let v2 = ValidacionSealV2 {
        validated_base_sha: GitSha40::parse(&seal.validated_base_sha).unwrap(),
        validated_head_sha: GitSha40::parse(&seal.validated_head_sha).unwrap(),
        validated_tree_sha: GitSha40::parse(&seal.validated_tree_sha).unwrap(),
        diff_digest: seal.diff_digest,
    };
    seal_or_reseal_validacion_v2(
        &RepoArtifactFs::new(c.repo()),
        &c.persist,
        &v2,
        "delivery-close",
        ts,
    )
    .unwrap();
}

fn envelope(c: &Cycle) -> Value {
    serde_json::from_str(&fs::read_to_string(c.file("validacion.json")).unwrap()).unwrap()
}

#[test]
fn ac1_v2_digest_excludes_json_includes_md_and_tamper_fails() {
    let c = Cycle::new("aut-372-ac1");
    c.init_git();
    c.complete_v2();
    c.commit_all("v2 pair");
    let (base, head) = (c.base(), c.head());
    let d0 = recompute_digest_excluding_validacion(c.repo(), &base, &head, c.rel()).unwrap();
    let mut env = envelope(&c);
    env["producer"]["agent"] = json!("tamper-json");
    fs::write(c.file("validacion.json"), env.to_string()).unwrap();
    c.commit_all("json only");
    let d1 = recompute_digest_excluding_validacion(c.repo(), &base, &c.head(), c.rel()).unwrap();
    assert_eq!(d0, d1, "validacion.json no debe entrar al digest v2");
    fs::write(c.file("validacion.md"), "# tamper narrativa\n").unwrap();
    c.commit_all("md tamper");
    let d2 = recompute_digest_excluding_validacion(c.repo(), &base, &c.head(), c.rel()).unwrap();
    assert_ne!(d0, d2, "tamper de validacion.md debe cambiar el digest v2");
}

#[test]
fn ac1_v2_mixed_schema_fails_closed_digest_and_ci() {
    let c = Cycle::new("aut-372-mix");
    c.init_git();
    c.complete_v2();
    fs::write(c.file("plan.md"), "huerfano").unwrap();
    fs::remove_file(c.file("plan.json")).unwrap();
    c.commit_all("mixed");
    let err = recompute_digest_excluding_validacion(c.repo(), &c.base(), &c.head(), c.rel())
        .unwrap_err();
    assert!(
        err.contains("mixed") || err.contains("Mixed"),
        "{err}"
    );
    let report = verify_diff_seal_ci(c.repo(), &c.head(), "main").unwrap();
    let errors = report["errors"].as_array().cloned().unwrap_or_default();
    assert!(!errors.is_empty(), "mixed debe ir a errors: {report}");
    let skipped = report["skipped"].as_array().cloned().unwrap_or_default();
    assert!(
        !skipped.iter().any(|v| v.as_str() == Some(c.rel())),
        "mixed no debe omitirse: {report}"
    );
}

#[test]
fn ac1_v1_digest_pathspec_unchanged() {
    let c = Cycle::new("aut-372-v1");
    c.init_git();
    fs::write(
        c.file("validacion.md"),
        "---\nglobal: APTO\n---\n\n# v1\n",
    )
    .unwrap();
    c.commit_all("v1");
    let (base, head) = (c.base(), c.head());
    let d0 = recompute_digest_excluding_validacion(c.repo(), &base, &head, c.rel()).unwrap();
    fs::write(
        c.file("validacion.md"),
        "---\nglobal: APTO\ndiff_digest: sha256:x\n---\n\n# v1b\n",
    )
    .unwrap();
    c.commit_all("v1 seal md");
    let d1 = recompute_digest_excluding_validacion(c.repo(), &base, &c.head(), c.rel()).unwrap();
    assert_eq!(d0, d1, "V1ReadOnly conserva exclusión de validacion.md");
}

#[test]
fn ac1_v2_sibling_v1_seal_does_not_recouple_digest() {
    let c = Cycle::new("aut-372-sib");
    c.init_git();
    c.complete_v2();
    let sibling = feat("aut-372-v1-sib");
    fs::create_dir_all(c.repo().join(&sibling)).unwrap();
    fs::write(
        c.repo().join(&sibling).join("validacion.md"),
        "---\nglobal: APTO\n---\n\n# sib\n",
    )
    .unwrap();
    c.commit_all("v2 + sibling v1");
    let (base, _) = (c.base(), c.head());
    let d0 = recompute_digest_excluding_validacion(c.repo(), &base, &c.head(), c.rel()).unwrap();
    fs::write(
        c.repo().join(&sibling).join("validacion.md"),
        "---\nglobal: APTO\ndiff_digest: sha256:sib\n---\n\n# sib sealed\n",
    )
    .unwrap();
    c.commit_all("sibling v1 seal");
    let d1 = recompute_digest_excluding_validacion(c.repo(), &base, &c.head(), c.rel()).unwrap();
    assert_eq!(d0, d1, "sello v1 hermano no debe reacoplar digest v2");
}

#[test]
fn ac2_dcc_and_reseal_seal_validacion_json_preserve_narrative() {
    let c = Cycle::new("aut-372-ac2");
    c.init_git();
    c.complete_v2();
    c.commit_all("v2");
    let md_before = fs::read_to_string(c.file("validacion.md")).unwrap();
    seal_v2(&c);
    let env = envelope(&c);
    assert_eq!(
        env["sealed"]["payload_sha256"], env["integrity"]["state_sha256"],
        "convergencia sealed"
    );
    assert!(env["payload"]["diff_digest"].as_str().unwrap().starts_with("sha256:"));
    assert_eq!(
        fs::read_to_string(c.file("validacion.md")).unwrap(),
        md_before,
        "DCC/helper no muta validacion.md"
    );
    c.git(&["add", &format!("{}/validacion.json", c.rel())]);
    c.git(&["commit", "-qm", "dcc seal json"]);
    fs::write(c.repo().join("code.txt"), "v3\n").unwrap();
    c.git(&["add", "code.txt"]);
    c.git(&["commit", "-qm", "drift"]);
    match reseal_validacion_for_branch(c.repo(), &c.head(), BRANCH, "main", c.rel()).unwrap() {
        ResealOutcome::Committed { .. } => {}
        other => panic!("reseal v2 debía commitear json, got {other:?}"),
    }
    assert_eq!(
        fs::read_to_string(c.file("validacion.md")).unwrap(),
        md_before
    );
    let env = envelope(&c);
    assert_eq!(
        env["sealed"]["payload_sha256"], env["integrity"]["state_sha256"]
    );
}

#[test]
fn ac2_reseal_v2_after_already_sealed() {
    let c = Cycle::new("aut-372-reseal");
    c.init_git();
    c.complete_v2();
    c.commit_all("v2");
    seal_v2(&c);
    c.git(&["add", &format!("{}/validacion.json", c.rel())]);
    c.git(&["commit", "-qm", "first seal"]);
    fs::write(c.repo().join("code.txt"), "drift\n").unwrap();
    c.git(&["add", "code.txt"]);
    c.git(&["commit", "-qm", "drift"]);
    let md_before = fs::read_to_string(c.file("validacion.md")).unwrap();
    match reseal_validacion_for_branch(c.repo(), &c.head(), BRANCH, "main", c.rel()).unwrap() {
        ResealOutcome::Committed { diff_digest, .. } => {
            assert!(diff_digest.starts_with("sha256:"));
        }
        other => panic!("expected Committed, got {other:?}"),
    }
    assert_eq!(fs::read_to_string(c.file("validacion.md")).unwrap(), md_before);
}

#[test]
fn ac2_worktree_allows_dirty_validacion_json_in_v2() {
    let c = Cycle::new("aut-372-wt");
    c.init_git();
    c.complete_v2();
    c.commit_all("v2");
    fs::write(c.file("validacion.json"), envelope(&c).to_string() + "\n").unwrap();
    let v = worktree_violations_except_validacion(c.repo(), c.rel()).unwrap();
    assert!(v.is_empty(), "json sucio permitido en v2: {v:?}");
    fs::write(c.file("validacion.md"), "# dirty md\n").unwrap();
    let v = worktree_violations_except_validacion(c.repo(), c.rel()).unwrap();
    assert!(v.is_empty(), "md sucio permitido en v2: {v:?}");
    fs::write(c.repo().join("other.txt"), "x\n").unwrap();
    let v = worktree_violations_except_validacion(c.repo(), c.rel()).unwrap();
    assert_eq!(v, vec!["other.txt".to_string()]);
}

#[test]
fn ac3_orphan_merge_v2_without_yaml_uses_envelope_anchor() {
    let c = Cycle::new("aut-372-ac3");
    c.init_git();
    c.complete_v2();
    assert!(
        presented_anchors_in_validacion(c.repo(), c.rel()),
        "producer.execution_id debe anclar v2 sin YAML"
    );
    assert!(
        presented_event_id_from_validacion(c.repo(), c.rel()).is_none(),
        "execution_id no es event_id Presented"
    );
    assert!(!presented_proof_for_branch(c.repo(), BRANCH));
    seal_v2(&c);
    assert!(presented_anchors_in_validacion(c.repo(), c.rel()));
}

#[test]
fn ac3_orphan_merge_proof_remains_primary() {
    let c = Cycle::new("aut-372-proof");
    c.init_git();
    c.complete_v2();
    write_pr_presented_proof(
        c.repo(),
        "AUT-372",
        BRANCH,
        "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
        &json!({}),
    )
    .unwrap();
    assert!(presented_proof_for_branch(c.repo(), BRANCH));
    assert!(!accept_pr_orphan(c.repo(), BRANCH, Some(c.rel())));
}

fn accept_pr_orphan(repo: &Path, branch: &str, persist: Option<&str>) -> bool {
    // orphan_merge es pub(crate); el predicado público es proof ∥ anclas.
    if presented_proof_for_branch(repo, branch) {
        return false;
    }
    if let Some(p) = persist {
        if presented_anchors_in_validacion(repo, p) {
            return false;
        }
    }
    true
}

#[test]
fn ac4_ci_verify_v1_v2_and_fails_on_md_tamper_or_mixed() {
    let v1 = Cycle::new("aut-372-ci-v1");
    v1.init_git();
    fs::write(
        v1.file("validacion.md"),
        "---\nglobal: APTO\n---\n\n# ok\n",
    )
    .unwrap();
    v1.commit_all("v1 val");
    let head = v1.head();
    let seal = compute_diff_seal_at_head(v1.repo(), &head, "main", v1.rel()).unwrap();
    execute_process::engine::diff_seal::apply_diff_seal_to_validacion(v1.repo(), v1.rel(), &seal)
        .unwrap();
    v1.git(&["add", &format!("{}/validacion.md", v1.rel())]);
    v1.git(&["commit", "-qm", "v1 seal"]);
    let report = verify_diff_seal_ci(v1.repo(), &v1.head(), "main").unwrap();
    assert_eq!(report["ok"], true, "{report}");

    let c = Cycle::new("aut-372-ci-v2");
    c.init_git();
    c.complete_v2();
    c.commit_all("v2");
    seal_v2(&c);
    c.git(&["add", &format!("{}/validacion.json", c.rel())]);
    c.git(&["commit", "-qm", "v2 seal"]);
    verify_diff_seal_at_head(c.repo(), &c.head(), "main", c.rel()).expect("v2 seal");
    let report = verify_diff_seal_ci(c.repo(), &c.head(), "main").unwrap();
    assert_eq!(report["ok"], true, "{report}");
    fs::write(c.file("validacion.md"), "# tampered\n").unwrap();
    c.commit_all("md tamper");
    let report = verify_diff_seal_ci(c.repo(), &c.head(), "main").unwrap();
    assert_eq!(report["ok"], false, "tamper md debe fallar CI: {report}");
}

#[test]
fn ac4_ci_pair_incomplete_json_without_md_is_error_not_skip() {
    let c = Cycle::new("aut-372-pair");
    c.init_git();
    c.complete_v2();
    fs::remove_file(c.file("validacion.md")).unwrap();
    c.commit_all("json sin md");
    let listed = list_persist_refs_with_validacion(c.repo(), &c.head()).unwrap();
    assert!(listed.iter().any(|p| p == c.rel()), "{listed:?}");
    let report = verify_diff_seal_ci(c.repo(), &c.head(), "main").unwrap();
    let skipped = report["skipped"].as_array().cloned().unwrap_or_default();
    assert!(
        !skipped.iter().any(|v| v.as_str() == Some(c.rel())),
        "pair incomplete no skip: {report}"
    );
    assert_eq!(report["ok"], false, "{report}");
}

#[test]
fn ac4_lab_fixture_still_skipped() {
    let c = Cycle::new("aut-372-lab-real");
    c.init_git();
    let fixture = feat("fixture-lab-done-gate-lab");
    fs::create_dir_all(c.repo().join(&fixture)).unwrap();
    fs::write(
        c.repo().join(&fixture).join("validacion.md"),
        "---\nglobal: APTO\n---\n\n# fixture\n",
    )
    .unwrap();
    c.commit_all("fixture");
    let report = verify_diff_seal_ci(c.repo(), &c.head(), "main").unwrap();
    let skipped = report["skipped"].as_array().cloned().unwrap_or_default();
    assert!(
        skipped.iter().any(|v| v.as_str() == Some(fixture.as_str())),
        "{report}"
    );
}

#[test]
fn accept_pr_v2_uses_epoch_aware_seal_not_yaml() {
    let c = Cycle::new("aut-372-accept");
    c.init_git();
    c.complete_v2();
    c.commit_all("v2");
    seal_v2(&c);
    c.git(&["add", &format!("{}/validacion.json", c.rel())]);
    c.git(&["commit", "-qm", "seal"]);
    validate_for_accept_pr_merge(c.repo(), BRANCH, "main", Some(c.rel()))
        .expect("v2 sellado sin YAML debe pasar el gate");
    let mut env = envelope(&c);
    env["payload"]["diff_digest"] = json!(format!("sha256:{}", "0".repeat(64)));
    fs::write(c.file("validacion.json"), env.to_string()).unwrap();
    c.commit_all("stale digest");
    let err = validate_for_accept_pr_merge(c.repo(), BRANCH, "main", Some(c.rel())).unwrap_err();
    assert!(
        err.contains("diff_digest")
            || err.contains("digest")
            || err.contains("integrity")
            || err.contains("state"),
        "{err}"
    );
}
