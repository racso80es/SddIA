//! AUT-370 — integración epoch-aware (excluido de walkdir_rs P7).

use execute_process::engine::cycle_persist::{PersistKind, PersistRef};
use sddia_io::ReviewVerdictDto;
use execute_process::engine::lifecycle_phase_action;
use execute_process::engine::ppr_review_verdict;
use serde_json::json;
use serde_json;
use std::collections::BTreeMap;
use std::fs;
use sw_cycle_persist::ops::{census, resolve_genesis_schema_from, wire_objectives_relative, ExpedienteCensus, GenesisSchema};
use sw_cycle_persist::{ArtifactFsPort, FakeArtifactFs};
use uuid::Uuid;

fn feat(slug: &str) -> PersistRef {
    PersistRef::canonical(PersistKind::Feature, slug).unwrap()
}

#[test]
fn genesis_without_optin_is_v1_byte_identical() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-v1");
    let body = "---\nfeature_name: aut370-v1\n---\n\n# Objetivos\n";
    let (rel, keys) = wire_objectives_relative(
        &fs,
        &persist,
        GenesisSchema::V1,
        body,
        "feature",
        "AC-1: x\n",
        "aut370-v1",
        "seed",
        None,
    )
    .unwrap();
    assert!(keys.is_none());
    assert!(rel.ends_with("objectives.md"));
    assert!(!fs.exists(&format!("{}/objectives.json", persist.canonical_relative_path())));
    assert_eq!(fs.read_text(&rel).unwrap(), body);
}

#[test]
fn genesis_with_optin_writes_valid_pair() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-v2-gen");
    let body = "---\nfeature_name: aut370-v2-gen\n---\n\n# Objetivos\n";
    let _ = wire_objectives_relative(
        &fs,
        &persist,
        GenesisSchema::V2,
        body,
        "feature",
        "AC-1: primero\n",
        "aut370-v2-gen",
        "seed",
        Some("e2"),
    )
    .unwrap();
    assert_eq!(census(&fs, &persist).unwrap(), ExpedienteCensus::V2);
}

#[test]
fn optin_precedence_input_over_env() {
    assert_eq!(
        resolve_genesis_schema_from(Some("v1"), true).unwrap(),
        GenesisSchema::V1
    );
    assert!(resolve_genesis_schema_from(Some("bogus"), false).is_err());
}

#[test]
fn lifecycle_v2_forge_ready_from_execution_json() {
    let dir = std::env::temp_dir().join(format!("aut370-lc-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let persist = feat("aut370-lc");
    let persist_dir = dir.join(persist.as_relative_path());
    fs::create_dir_all(&persist_dir).unwrap();
    fs::write(persist_dir.join("implementation.md"), "# impl\n").unwrap();
    let repo = dir.as_path();
    let inputs = json!({"persist_ref": persist.as_relative_path()});
    assert!(!lifecycle_phase_action::persist_forge_artifacts_ready(repo, &inputs));
    fs::write(persist_dir.join("execution.md"), "# exec\n").unwrap();
    assert!(lifecycle_phase_action::persist_forge_artifacts_ready(repo, &inputs));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ppr_v1_uses_imprenta_unchanged() {
    let dir = std::env::temp_dir().join(format!("aut370-ppr-v1-{}", Uuid::new_v4()));
    let persist = feat("aut370-ppr-v1");
    let persist_dir = dir.join(persist.as_relative_path());
    let ws = dir.join("ws");
    fs::create_dir_all(&persist_dir).unwrap();
    fs::create_dir_all(&ws).unwrap();
    fs::write(persist_dir.join("objectives.md"), "---\n---\n").unwrap();
    let mut checks: BTreeMap<String, String> = BTreeMap::new();
    checks.insert("TECH".into(), "APTO".into());
    let dto = ReviewVerdictDto {
        schema: ReviewVerdictDto::SCHEMA_ID.into(),
        version: ReviewVerdictDto::SCHEMA_VERSION.into(),
        global: "APTO".into(),
        checks,
        git_changes: None,
        branch: Some("feat/test".into()),
        formal_evidence_detail: None,
        verdict: "aprobado".into(),
        blocking_findings: vec![],
        non_blocking_findings: vec![],
        body_markdown: "# ok\n".into(),
    };
    fs::write(ws.join("verdict.json"), serde_json::to_vec_pretty(&dto).unwrap()).unwrap();
    let mut state = json!({});
    let inputs = json!({
        "persist_ref": persist.as_relative_path(),
        "workspace_path": ws.to_string_lossy(),
        "execution_id": "e3",
        "branch_name": "feat/test",
    });
    ppr_review_verdict::materialize_validacion_after_veredicto(dir.as_path(), &mut state, &inputs).unwrap();
    assert!(persist_dir.join("validacion.md").is_file());
    assert!(!persist_dir.join("validacion.json").exists());
    let _ = fs::remove_dir_all(&dir);
}