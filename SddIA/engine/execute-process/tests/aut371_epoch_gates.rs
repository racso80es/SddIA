//! AUT-371: las cinco aduanas comparten la misma frontera de integridad v2.

use execute_process::engine::apto_coherence::{
    validate_apto_coherence, validate_doc_closure_coherence, FRICTION_AC_PARTIAL,
    FRICTION_EXECUTION_BLOCKED, FRICTION_OPEN_PHASES, FRICTION_TRUNK_GATE,
};
use execute_process::engine::cycle_persist::{
    GitRevResolverPort, GitSha40, PersistKind, PersistRef, RepoArtifactFs, RepoGitRevResolver,
};
use execute_process::engine::done_gate::{
    pre_push_check, resolve_done_gate, write_tracker_done_proof,
};
use execute_process::engine::parental_close_gate::{
    assert_parental_close_allowed, assert_rollup_allowed, ParentalCloseEvidence,
    ParentalCloseIntent, FRICTION_ROLLUP, FRICTION_SCOPE_CUT, FRICTION_SUCCESS,
};
use execute_process::engine::project_binding::DoneGate;
use execute_process::engine::pull_request_review::{
    execute_pull_request_review_phase, promote_ppr_verdict_after_veredicto,
    verify_diff_digest_ppr_from_inputs,
};
use execute_process::engine::qa_attestation::{ppr_verdict_aprobado, try_write_from_ppr};
use sddia_core::primitives::Sha256Digest;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use sw_cycle_persist::ops::write_pair;
use tempfile::TempDir;

const BRANCH: &str = "feat/aut-371";
const NARRATIVE: &str = "# Narrativa sin frontmatter\n";

struct Cycle {
    tmp: TempDir,
    persist: PersistRef,
}

impl Cycle {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut-371").unwrap();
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

    fn text(&self, name: &str, body: &str) {
        fs::write(self.file(name), body).unwrap();
    }

    // write_pair construye DualWriteRequest e invoca FsDualArtifactStore::write.
    fn pair(&self, slot: &str, payload: Value, narrative: &str) {
        write_pair(
            &RepoArtifactFs::new(self.repo()),
            self.rel(),
            slot,
            payload,
            narrative,
            "test",
            "371",
        )
        .unwrap();
    }

    fn objectives(&self, status: &str, narrative: &str) {
        self.pair(
            "objectives",
            json!({
                "feature_name":"aut-371", "process":"feature",
                "criteria":[{"id":"AC-1","name":"criterio","status":status}]
            }),
            narrative,
        );
    }

    fn plan(&self, status: &str) {
        self.pair("plan", json!({
            "feature_name":"aut-371",
            "phases":[{"id":"T1","name":"fase","status":status,"intent":"test","delegates_to":[]}]
        }), NARRATIVE);
    }

    fn execution(&self, status: &str, closed: &[&str]) {
        self.pair(
            "execution",
            json!({
                "feature_name":"aut-371","phases_closed":closed,
                "items_applied":[{"id":"E1","task_id":"T1","status":status,"commit_sha":null}]
            }),
            "# PARCIAL, pendiente, bloqueado: no son datos de control\n",
        );
    }

    fn validation(&self, global: &str) -> Value {
        json!({
            "feature_name":"aut-371","branch":BRANCH,"global":global,
            "checks":[{"id":"AC-1","name":"criterio","outcome":{"kind":"apto"},"evidence":[]}],
            "git_changes":[],"pbi_archived":false,"non_blocking_findings":[]
        })
    }

    fn complete(&self) {
        self.objectives("closed", NARRATIVE);
        self.plan("done");
        self.execution("applied", &[]);
        self.pair("validacion", self.validation("apto"), NARRATIVE);
        self.text("spec.md", "# Spec\n");
        self.text("implementation.md", "# Implementación\n");
    }

    fn inputs(&self) -> Value {
        json!({"persist_ref":self.rel(),"pr_branch":BRANCH,"target_branch":"main"})
    }

    fn triage(&self, state: &mut Value) -> Result<Value, String> {
        let mut inputs = self.inputs();
        inputs["qa_profile"] = json!("docs-only");
        execute_pull_request_review_phase(self.repo(), "Triaje documental", &inputs, state).unwrap()
    }

    fn handoff(&self, state: &mut Value) -> Value {
        execute_pull_request_review_phase(
            self.repo(),
            "Handoff materialización",
            &self.inputs(),
            state,
        )
        .unwrap()
        .unwrap()
    }

    fn promote(&self, state: &mut Value) -> bool {
        let entry = json!({"status":"executed","message":"aprobado"});
        promote_ppr_verdict_after_veredicto(self.repo(), state, &self.inputs(), &[], &entry)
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
        self.git(&["commit", "--allow-empty", "-qm", "base"]);
        self.git(&["checkout", "-qb", BRANCH]);
        self.text("change.md", "delta\n");
        self.git(&["add", &format!("{}/change.md", self.rel())]);
        self.git(&["commit", "-qm", "delta"]);
    }

    fn sealed(&self) -> Value {
        let git = RepoGitRevResolver::for_persist(self.repo(), self.rel());
        let head = GitSha40::parse(&self.git(&["rev-parse", "HEAD"])).unwrap();
        let base = GitSha40::parse(&self.git(&["rev-parse", "main"])).unwrap();
        assert_eq!(
            git.resolve_merge_base("refs/heads/main", &head).unwrap(),
            base
        );
        let mut v = self.validation("apto");
        v["validated_base_sha"] = json!(base.as_str());
        v["validated_head_sha"] = json!(head.as_str());
        v["validated_tree_sha"] = json!(git.resolve_tree_sha(&head).unwrap().as_str());
        v["diff_digest"] = json!(git.diff_digest(&base, &head).unwrap());
        v
    }

    fn linear(&self) {
        let uuid = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
        let root = self.repo().join(".SddIA");
        fs::create_dir_all(root.join("projects")).unwrap();
        fs::write(
            root.join("projects/core.md"),
            format!(
                "---
id: core
uuid: \"{uuid}\"
project_root: .
manifest_ref: .SddIA/project.md
codex_slug: codex-software-engineering
status: active
---
"
            ),
        )
        .unwrap();
        fs::write(
            root.join("project.md"),
            format!(
                "---
id: core
uuid: \"{uuid}\"
git_remote: https://example.invalid/core.git
default_branch: main
delivery_mode: branch_pr
contract_version: \"1.3.0\"
codex_slug: codex-software-engineering
tracker:
  provider: linear
  team_key: AUT
  done_gate: linear
  state_map:
    backlog: Backlog
    done: Done
docs_layout:
  features: {}
  fixes: {}
  todos_pending: docs/todos/pending
  todos_done: docs/todos/done
---
",
                PersistKind::Feature.canonical_root(),
                PersistKind::Fix.canonical_root()
            ),
        )
        .unwrap();
        fs::create_dir_all(self.repo().join("SddIA/core")).unwrap();
        fs::write(self.repo().join("SddIA/core/cumulo.paths.json"), "{}").unwrap();
    }
}

fn approved_state() -> Value {
    json!({"verdict":"aprobado","argos_verdict":"pass"})
}

#[test]
fn ac1_apto_coherence_v2_valid_without_yaml_frontmatter() {
    let c = Cycle::new();
    c.complete();
    validate_apto_coherence(c.repo(), c.rel()).unwrap();
    validate_doc_closure_coherence(c.repo(), c.rel()).unwrap();
    c.plan("in_progress");
    c.execution("applied", &["T1"]);
    validate_doc_closure_coherence(c.repo(), c.rel()).unwrap();
}

#[test]
fn ac1_apto_coherence_v2_blocks_c2_c3_c5_and_trunk_gates() {
    let c = Cycle::new();
    c.complete();
    let blocked = |code: &str| {
        for check in [validate_apto_coherence, validate_doc_closure_coherence] {
            let fault = check(c.repo(), c.rel()).unwrap_err();
            assert_eq!(fault.friction_id, code, "{fault:?}");
        }
    };
    c.execution("blocked", &[]);
    blocked(FRICTION_EXECUTION_BLOCKED);
    c.execution("applied", &[]);
    c.plan("in_progress");
    blocked(FRICTION_OPEN_PHASES);
    c.execution("applied", &["T1"]);
    for status in ["pending", "blocked"] {
        c.plan(status);
        blocked(FRICTION_OPEN_PHASES);
    }
    c.plan("done");
    c.objectives("open", NARRATIVE);
    blocked(FRICTION_AC_PARTIAL);
    c.objectives("closed", NARRATIVE);
    let mut v = c.validation("apto");
    v["checks"][0]["outcome"] = json!({"kind":"no_apto","reason":"error"});
    v["non_blocking_findings"] = json!(["AC-10: menor"]);
    c.pair("validacion", v.clone(), NARRATIVE);
    blocked(FRICTION_AC_PARTIAL);
    v["non_blocking_findings"] = json!(["AC-1: menor"]);
    c.pair("validacion", v.clone(), NARRATIVE);
    validate_apto_coherence(c.repo(), c.rel()).unwrap();
    for id in [
        "F2_DOC_GATE",
        "f3_tech_gate",
        "F4_RBAC_GATE",
        "ROOT_TOPOLOGY_CLEAN",
        "Doc_Honesty_matrix",
    ] {
        v["checks"][0]["id"] = json!(id);
        v["non_blocking_findings"] = json!([id]);
        c.pair("validacion", v.clone(), NARRATIVE);
        blocked(FRICTION_TRUNK_GATE);
        assert!(!ppr_verdict_aprobado(
            c.repo(),
            &approved_state(),
            &c.inputs()
        ));
    }
    v["checks"][0]["outcome"] = json!({"kind":"not_applicable"});
    c.pair("validacion", v, NARRATIVE);
    validate_apto_coherence(c.repo(), c.rel()).unwrap();
}

#[test]
fn ac1_apto_coherence_v2_validacion_apto_without_execution_blocks() {
    let c = Cycle::new();
    c.objectives("closed", NARRATIVE);
    validate_apto_coherence(c.repo(), c.rel()).unwrap();
    c.pair("validacion", c.validation("apto"), NARRATIVE);
    for check in [validate_apto_coherence, validate_doc_closure_coherence] {
        let fault = check(c.repo(), c.rel()).unwrap_err();
        assert_eq!(fault.friction_id, FRICTION_EXECUTION_BLOCKED);
        assert!(fault.reasons.contains(&"execution_missing".into()));
    }
    c.plan("pending");
    let fault = validate_doc_closure_coherence(c.repo(), c.rel()).unwrap_err();
    assert_eq!(fault.friction_id, FRICTION_OPEN_PHASES);
    assert!(fault.reasons.contains(&"execution_missing".into()));
    assert!(fault.reasons.contains(&"open_phase=T1".into()));
}

fn corrupt(c: &Cycle, mode: &str) {
    match mode {
        "mixed_schema" => c.text("execution.md", "huérfano"),
        "pair_incomplete" => fs::remove_file(c.file("objectives.md")).unwrap(),
        "narrative_integrity" => c.text("objectives.md", "alterado"),
        "not_found" => c.plan("done"),
        "storage" => c.text("objectives.json", "{"),
        "derived_mismatch" | "state_integrity" | "invalid_request" => {
            let mut env: Value =
                serde_json::from_slice(&fs::read(c.file("objectives.json")).unwrap()).unwrap();
            if mode == "invalid_request" {
                env["payload"]["criteria"] = json!([]);
            } else {
                env["derived"]["criterion_count"] = json!(42);
            }
            if mode != "state_integrity" {
                // El estado debe ser íntegro para alcanzar el recálculo de derivados.
                let mut state = env.clone();
                let map = state.as_object_mut().unwrap();
                map.remove("integrity");
                map.remove("sealed");
                env["integrity"]["state_sha256"] =
                    json!(Sha256Digest::of_jcs(&state).unwrap().as_str());
            }
            c.text("objectives.json", &env.to_string());
        }
        _ => unreachable!(),
    }
}

#[test]
fn ac2_fail_closed_four_integrity_errors_all_five_gates() {
    for mode in [
        "mixed_schema",
        "pair_incomplete",
        "derived_mismatch",
        "state_integrity",
        "narrative_integrity",
        "not_found",
        "invalid_request",
        "storage",
    ] {
        let c = Cycle::new();
        c.init_git();
        if mode != "not_found" {
            c.objectives("closed", NARRATIVE);
        }
        // Sin validación: tampoco hay un .md que fuerce accidentalmente el control.
        corrupt(&c, mode);
        let (repo, rel, inputs) = (c.repo(), c.rel(), c.inputs());
        let apto = format!("apto_coherence_v2_{mode}");
        for check in [validate_apto_coherence, validate_doc_closure_coherence] {
            let fault = check(repo, rel).unwrap_err();
            assert_eq!(fault.friction_id, apto);
            let slot = if matches!(mode, "mixed_schema" | "storage") {
                "epoch"
            } else {
                "objectives"
            };
            assert_eq!(fault.reasons, [format!("v2_{mode}:slot={slot}")]);
        }
        let parent = assert_rollup_allowed(repo, rel, Some("AUT-1")).unwrap_err();
        assert_eq!(parent.friction_id, format!("parental_close_v2_{mode}"));
        assert_eq!(parent.child_ref.as_deref(), Some("AUT-1"));
        let done = format!("DONE_GATE_V2_{}:", mode.to_ascii_uppercase());
        assert!(resolve_done_gate(repo, rel).unwrap_err().starts_with(&done));
        assert!(pre_push_check(repo, Some(rel))
            .unwrap_err()
            .starts_with(&done));
        let mut state = approved_state();
        assert!(!ppr_verdict_aprobado(repo, &state, &inputs));
        assert!(try_write_from_ppr(repo, &state, &inputs)
            .unwrap_err()
            .starts_with(&apto));
        assert!(!c.promote(&mut state));
        assert_eq!(
            state["ppr_verdict_block_friction"],
            format!("ppr_verdict_v2_{mode}")
        );
        let mut triage = json!({});
        assert!(c.triage(&mut triage).is_err());
        assert_eq!(triage["friction_id"], format!("ppr_triage_v2_{mode}"));
        assert_eq!(triage["documental_triage_blocked"], true);
        assert!(triage.get("verdict").is_none());
        assert_eq!(c.handoff(&mut state)["friction_id"], apto);
        assert_eq!(state["accept_pr_handoff_status"], "blocked");
        let seal = verify_diff_digest_ppr_from_inputs(repo, &inputs).unwrap_err();
        assert!(seal.contains(&format!("diff_seal_v2_{mode}")), "{seal}");
    }

    // Un defecto en el último slot prevalece incluso ante global no_apto.
    let c = Cycle::new();
    c.complete();
    c.pair("validacion", c.validation("no_apto"), NARRATIVE);
    fs::remove_file(c.file("validacion.md")).unwrap();
    let fault = validate_apto_coherence(c.repo(), c.rel()).unwrap_err();
    assert_eq!(fault.reasons, ["v2_pair_incomplete:slot=validacion"]);
}

#[test]
fn ac3_parental_close_v2_open_acs_closed_acs_and_unpaired_refine() {
    let c = Cycle::new();
    c.complete();
    let mut evidence = ParentalCloseEvidence::rollup(Some("AUT-2"));
    evidence.merge_or_stamp_at = Some("2027-01-01T09:00:00Z".into());
    let check = |e: &ParentalCloseEvidence| assert_parental_close_allowed(c.repo(), c.rel(), e);
    check(&evidence).unwrap();
    c.objectives("open", NARRATIVE);
    assert_eq!(check(&evidence).unwrap_err().friction_id, FRICTION_ROLLUP);
    assert_eq!(
        check(&ParentalCloseEvidence::success_seal())
            .unwrap_err()
            .friction_id,
        FRICTION_SUCCESS
    );
    evidence.same_pass_validacion_rewrite = true;
    assert_eq!(
        check(&evidence).unwrap_err().friction_id,
        FRICTION_SCOPE_CUT
    );
    c.text(
        "clarify.md",
        "---\nscope_refine_sealed_at: 2027-01-02T01:00:00Z\n---\n",
    );
    assert_eq!(
        check(&evidence).unwrap_err().friction_id,
        FRICTION_SCOPE_CUT
    );
    c.text(
        "clarify.md",
        "---\nscope_refine_sealed_at: 2026-12-31T01:00:00Z\n---\n",
    );
    check(&evidence).unwrap();
    c.text("clarify.md", "# sin refine\n");
    c.text(
        "scope_refine_proof.md",
        "---\nscope_reduction: true\nsealed_at: 2026-12-31T02:00:00Z\n---\n",
    );
    check(&evidence).unwrap();
}

#[test]
fn ac3_parental_close_v2_ignores_prose_and_paired_refine_frontmatter() {
    let c = Cycle::new();
    let body = "---\nscope_cut_laudado: true\nmilestone: H1-only\ndelivery_state: success\n---\nciclo cerrado\n";
    c.objectives("open", body);
    c.pair("validacion", c.validation("no_apto"), body);
    let evidence = ParentalCloseEvidence {
        intent: Some(ParentalCloseIntent::NarrativeCheck),
        ..Default::default()
    };
    assert_parental_close_allowed(c.repo(), c.rel(), &evidence).unwrap();
    assert_eq!(
        assert_rollup_allowed(c.repo(), c.rel(), None)
            .unwrap_err()
            .friction_id,
        FRICTION_ROLLUP
    );
    c.pair("validacion", c.validation("apto"), body);
    let fault = assert_parental_close_allowed(c.repo(), c.rel(), &evidence).unwrap_err();
    assert_eq!(fault.friction_id, FRICTION_SUCCESS);
}

#[test]
fn ac3_done_gate_v2_valid_degrade_and_pre_push_fail_closed() {
    let c = Cycle::new();
    c.complete();
    let resolve = || resolve_done_gate(c.repo(), c.rel());
    let push = || pre_push_check(c.repo(), Some(c.rel()));
    push().unwrap(); // Proyecto local sin registro.
    c.linear();
    assert_eq!(resolve().unwrap(), DoneGate::Git);
    push().unwrap();
    c.objectives("closed", "---\nproject_slug: bad/slug\n---\n");
    assert!(push().unwrap_err().starts_with("PROJECT_CONFIG_INVALID:"));
    c.objectives("closed", NARRATIVE);
    c.text("spec.md", "---\ntracker_ref: AUT-370\n---\n");
    assert_eq!(resolve().unwrap(), DoneGate::Linear);
    c.objectives(
        "closed",
        "---\nproject_slug: core\ntracker_ref: AUT-371\n---\n",
    );
    write_tracker_done_proof(c.repo(), "AUT-371", "deadbeef", &json!({})).unwrap();
    assert_eq!(resolve().unwrap(), DoneGate::Linear);
    push().unwrap();
    c.text("plan.md", "manipulado");
    assert!(push()
        .unwrap_err()
        .starts_with("DONE_GATE_V2_NARRATIVE_INTEGRITY:"));
}

#[test]
fn ac3_ppr_verdict_and_promote_ignore_memory_state_in_v2() {
    let c = Cycle::new();
    c.objectives("closed", NARRATIVE);
    let approved = |state: &Value| ppr_verdict_aprobado(c.repo(), state, &c.inputs());
    assert!(!approved(&approved_state()));
    assert!(!c.promote(&mut approved_state()));
    c.pair(
        "validacion",
        c.validation("no_apto"),
        "---\nglobal: APTO\nverdict: aprobado\n---\n",
    );
    assert!(!approved(&approved_state()));
    assert!(!c.promote(&mut approved_state()));
    let mut v = c.validation("apto");
    v["checks"][0]["outcome"] = json!({"kind":"pending_ci","run_id":"1"});
    c.pair("validacion", v, NARRATIVE);
    assert!(!approved(&approved_state()));
    assert!(!c.promote(&mut approved_state()));
    c.complete();
    let mut blocked = json!({"argos_verdict":"block","verdict":"aprobado"});
    assert!(!approved(&blocked));
    assert!(!c.promote(&mut blocked));
    let mut state = json!({});
    assert!(approved(&state));
    assert!(c.promote(&mut state));
    assert_eq!(state, approved_state());
    c.text("plan.md", "alterado");
    state["inputs"] = c.inputs();
    assert!(!ppr_verdict_aprobado(c.repo(), &state, &json!({})));
}

#[test]
fn ac3_ppr_docs_only_triage_and_handoff_fail_closed_in_v2() {
    let c = Cycle::new();
    c.init_git();
    c.objectives("closed", NARRATIVE);
    c.plan("done");
    c.text("spec.md", "spec");
    c.text("implementation.md", "implementation");
    for global in [None, Some("no_apto")] {
        if let Some(g) = global {
            c.pair("validacion", c.validation(g), NARRATIVE);
        }
        let mut state = json!({});
        let err = c.triage(&mut state).unwrap_err();
        assert!(err.starts_with("ppr_triage_v2_not_apto:"), "{err}");
        assert_eq!(state["documental_triage_blocked"], true);
        assert!(state.get("verdict").is_none());
        let mut state = approved_state();
        let result = c.handoff(&mut state);
        assert_eq!(result["friction_id"], "ppr_handoff_v2_not_apto");
        assert_eq!(state["accept_pr_handoff"], false);
        assert_eq!(state["accept_pr_handoff_status"], "blocked");
        assert_eq!(state["verdict"], "rechazado");
    }
    c.complete();
    let mut state = json!({});
    assert!(c
        .triage(&mut state)
        .unwrap_err()
        .contains("diff_seal_v2_missing_seal"));
    assert!(state.get("verdict").is_none());
    assert_eq!(state["documental_triage_blocked"], true);
    c.pair("validacion", c.sealed(), NARRATIVE);
    let mut state = json!({});
    c.triage(&mut state).unwrap();
    assert_eq!(state["verdict"], "aprobado");
    assert_eq!(state["argos_verdict"], "pass");
    fs::remove_file(c.file("implementation.md")).unwrap();
    assert!(c.triage(&mut json!({})).is_err());
}

#[test]
fn ac3_seal_v2_missing_mismatch_ancestor_and_coherent_git_repo() {
    let c = Cycle::new();
    c.init_git();
    c.objectives("closed", NARRATIVE);
    let inputs = c.inputs();
    let verify = || verify_diff_digest_ppr_from_inputs(c.repo(), &inputs);
    let attest = || try_write_from_ppr(c.repo(), &approved_state(), &inputs);
    assert!(verify()
        .unwrap_err()
        .contains("diff_seal_v2_missing_validacion"));
    c.complete();
    let blocked = |code: &str| {
        for error in [verify().unwrap_err(), attest().unwrap_err()] {
            assert!(error.contains(code), "{error}");
        }
    };
    blocked("diff_seal_v2_missing_seal");
    let sealed = c.sealed();
    let mut wrong = sealed.clone();
    wrong["diff_digest"] = json!(format!("sha256:{}", "0".repeat(64)));
    c.pair("validacion", wrong, NARRATIVE);
    blocked("diff_seal_v2_digest_mismatch");
    // Un commit real de otra línea no es ancestro del HEAD auditado.
    let other = c.git(&["commit-tree", "HEAD^{tree}", "-m", "otro"]);
    let mut wrong = sealed.clone();
    wrong["validated_base_sha"] = json!(other);
    c.pair("validacion", wrong, NARRATIVE);
    blocked("diff_seal_v2_ancestor_violation");
    let mut wrong = sealed.clone();
    wrong["validated_tree_sha"] = json!(c.git(&["rev-parse", "main^{tree}"]));
    c.pair("validacion", wrong, NARRATIVE);
    blocked("diff_seal_v2_tree_mismatch");
    c.pair("validacion", sealed, NARRATIVE);
    verify().unwrap();
    let doc: Value = serde_json::from_slice(&fs::read(attest().unwrap()).unwrap()).unwrap();
    assert_eq!(doc["head_sha"], c.git(&["rev-parse", "HEAD"]));
    assert_eq!(doc["verdict"], "aprobado");
}

#[test]
fn ac3_v1_readonly_regression_all_five_gates() {
    let c = Cycle::new();
    c.init_git();
    c.linear();
    c.text(
        "objectives.md",
        "---\nproject_slug: core\n---\n# objetivos\n",
    );
    c.text("plan.md", "---\nphases: [H0]\n---\n## H0\n");
    c.text(
        "execution.md",
        "---\nverdict: ok\nstatus: complete\nphases_closed: [H0]\n---\n# H0 closed\n",
    );
    c.text(
        "validacion.md",
        "---\nglobal: APTO\nverdict: aprobado\n---\n",
    );
    c.text("spec.md", "# spec\n");
    c.text("implementation.md", "# implementación\n");
    let (repo, rel) = (c.repo(), c.rel());
    validate_apto_coherence(repo, rel).unwrap();
    validate_doc_closure_coherence(repo, rel).unwrap();
    assert_rollup_allowed(repo, rel, None).unwrap();
    assert_eq!(resolve_done_gate(repo, rel).unwrap(), DoneGate::Git);
    pre_push_check(repo, Some(rel)).unwrap();
    assert!(ppr_verdict_aprobado(repo, &json!({}), &c.inputs()));
    assert!(c.promote(&mut json!({})));
    verify_diff_digest_ppr_from_inputs(repo, &c.inputs()).unwrap();
    c.triage(&mut json!({})).unwrap();
    assert!(try_write_from_ppr(repo, &approved_state(), &c.inputs())
        .unwrap()
        .is_file());
    c.text(
        "validacion.md",
        "---\nglobal: NO_APTO\nchecks:\n  AC-1: pending\n---\n",
    );
    assert!(ppr_verdict_aprobado(repo, &approved_state(), &c.inputs()));
    assert_eq!(
        assert_rollup_allowed(repo, rel, None)
            .unwrap_err()
            .friction_id,
        FRICTION_ROLLUP
    );
    for slot in sw_cycle_persist::slots::PAIRED_SLOTS {
        assert!(!c.file(&format!("{slot}.json")).exists());
    }
}
