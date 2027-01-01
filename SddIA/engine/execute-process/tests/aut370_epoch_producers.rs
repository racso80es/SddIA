//! AUT-370 — integración epoch-aware (excluido de walkdir_rs P7).

use execute_process::engine::cycle_persist::{PersistKind, PersistRef, RepoArtifactFs};
use execute_process::engine::lifecycle_phase_action;
use execute_process::engine::ppr_review_verdict;
use execute_process::engine::phase_capsules::capsule_feature_pbi_archive;
use sddia_io::ReviewVerdictDto;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use sw_cycle_persist::dto_v2::execution::{ExecutionItemV2, ExecutionPayloadV2, ItemStatusV2};
use sw_cycle_persist::dto_v2::validacion::{GlobalVerdictV2, ValidacionPayloadV2};
use sw_cycle_persist::dto_v2::objectives::{CriterionStatusV2, ObjectivesPayloadV2};
use sw_cycle_persist::ops::{
    census, materialize_objectives_epoch_aware, maybe_v1_upsert_objectives_execution,
    read_payload, resolve_genesis_schema_from, validacion_payload_from_verdict, write_pair,
    wire_objectives_relative, workspace_wire_objectives_relative, ExpedienteCensus, GenesisSchema,
    VerdictProjectionInput,
};
use sw_cycle_persist::{ArtifactFsPort, FakeArtifactFs};
use uuid::Uuid;

fn feat(slug: &str) -> PersistRef {
    PersistRef::canonical(PersistKind::Feature, slug).unwrap()
}

fn seed_v2_pair_fs(fs: &dyn ArtifactFsPort, persist: &PersistRef, eid: &str) {
    let body = "---\n---\n\n# Objetivos\n";
    let _ = wire_objectives_relative(
        fs,
        persist,
        GenesisSchema::V2,
        body,
        "feature",
        "AC-1: uno\n",
        persist.as_relative_path().rsplit('/').next().unwrap_or("f"),
        "seed",
        Some(eid),
    )
    .unwrap();
}

fn seed_v2_on_disk(repo: &std::path::Path, persist: &PersistRef, eid: &str) {
    seed_v2_pair_fs(&RepoArtifactFs::new(repo), persist, eid);
}

/// Expediente mixto: par v2 en `objectives` + `validacion.md` huérfano (sin `.json`).
fn mixed_expediente_fs(fs: &FakeArtifactFs, persist: &PersistRef) {
    seed_v2_pair_fs(fs, persist, "e-mix");
    let dir = persist.as_relative_path();
    fs.write_text(&format!("{dir}/validacion.md"), "---\nglobal: APTO\n---\n")
        .unwrap();
}

fn mixed_expediente_disk(repo: &std::path::Path, persist: &PersistRef) {
    seed_v2_on_disk(repo, persist, "e-mix");
    let dir = repo.join(persist.as_relative_path());
    fs::write(dir.join("validacion.md"), "---\nglobal: APTO\n---\n").unwrap();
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
fn genesis_bugfix_without_criteria_errs_and_writes_nothing() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-bf-empty");
    let err = materialize_objectives_epoch_aware(
        &fs,
        &persist,
        GenesisSchema::V2,
        "---\n---\n",
        "bug-fix",
        "sin AC ni criterio de cierre",
        "aut370-bf-empty",
        "seed",
        Some("e-bf"),
    )
    .unwrap_err();
    assert!(err.contains("CRITERIA_EXTRACTION_EMPTY") || err.contains("CRITERIA"));
    let dir = persist.as_relative_path();
    assert!(!fs.exists(&format!("{dir}/objectives.json")));
}

#[test]
fn reentry_v2_preserves_bytes_and_narrative_sha() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-reentry");
    seed_v2_pair_fs(&fs, &persist, "e-re");
    let rel = format!("{}/objectives.md", persist.as_relative_path());
    let before = fs.read_text(&rel).unwrap();
    let rep = materialize_objectives_epoch_aware(
        &fs,
        &persist,
        GenesisSchema::V2,
        "---\n---\n",
        "feature",
        "AC-1: x\n",
        "aut370-reentry",
        "seed",
        Some("e-re2"),
    )
    .unwrap();
    assert!(rep.v2_reentry);
    assert_eq!(fs.read_text(&rel).unwrap(), before);
}

#[test]
fn workspace_wire_reentry_with_project_binding_root() {
    let dir = std::env::temp_dir().join(format!("aut370-bind-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let persist = feat("aut370-bind");
    let persist_dir = dir.join(persist.as_relative_path());
    fs::create_dir_all(&persist_dir).unwrap();
    seed_v2_on_disk(&dir, &persist, "e-bind");
    let fs = RepoArtifactFs::new(&dir);
    let body = "---\n---\n\n# Objetivos\n";
    let rel = format!("{}/objectives.md", persist.as_relative_path());
    let before = fs.read_text(&rel).unwrap();
    let (rel2, keys) = workspace_wire_objectives_relative(
        &fs,
        persist.as_relative_path(),
        GenesisSchema::V2,
        body,
        "feature",
        "AC-1: x\n",
        "aut370-bind",
        "seed",
        Some("e-bind2"),
    )
    .unwrap();
    assert!(keys.is_some());
    assert_eq!(rel2, rel);
    assert_eq!(fs.read_text(&rel).unwrap(), before);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn parse_existing_v1_legacy_invalid_ref_without_v2() {
    let fs = FakeArtifactFs::new();
    let err = workspace_wire_objectives_relative(
        &fs,
        "not-a-valid-persist-ref!!!",
        GenesisSchema::V1,
        "---\n---\n",
        "feature",
        "texto",
        "t",
        "seed",
        None,
    )
    .unwrap_err();
    assert!(!err.contains("V2_GENESIS_REQUIRES_PERSIST_REF"));
}

#[test]
fn parse_existing_v2_requires_valid_ref() {
    let fs = FakeArtifactFs::new();
    let err = workspace_wire_objectives_relative(
        &fs,
        "not-valid!!!",
        GenesisSchema::V2,
        "---\n---\n",
        "feature",
        "AC-1: x\n",
        "t",
        "seed",
        Some("e"),
    )
    .unwrap_err();
    assert!(err.contains("persist") || err.contains("V2_GENESIS_REQUIRES_PERSIST_REF"));
}

#[test]
fn mixed_is_err_workspace_materialize() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-mix-wi");
    mixed_expediente_fs(&fs, &persist);
    assert!(materialize_objectives_epoch_aware(
        &fs,
        &persist,
        GenesisSchema::V2,
        "---\n---\n",
        "feature",
        "AC-1: x\n",
        "aut370-mix-wi",
        "seed",
        Some("e"),
    )
    .is_err());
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
    seed_v2_on_disk(repo, &persist, "e-lc");
    let art = RepoArtifactFs::new(repo);
    let payload = ExecutionPayloadV2 {
        feature_name: "aut370-lc".into(),
        items_applied: vec![ExecutionItemV2 {
            id: "t1".into(),
            task_id: "t1".into(),
            status: ItemStatusV2::Applied,
            commit_sha: None,
        }],
        phases_closed: vec![],
    };
    let pj = serde_json::to_value(&payload).unwrap();
    write_pair(
        &art,
        persist.as_relative_path(),
        "execution",
        pj,
        "# exec ok\n",
        "test",
        "e-lc",
    )
    .unwrap();
    let inputs = json!({"persist_ref": persist.as_relative_path()});
    assert!(lifecycle_phase_action::persist_forge_artifacts_ready(repo, &inputs));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn lifecycle_v2_mixed_fail_closed() {
    let dir = std::env::temp_dir().join(format!("aut370-lc-mix-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let persist = feat("aut370-lc-mix");
    let persist_dir = dir.join(persist.as_relative_path());
    fs::create_dir_all(&persist_dir).unwrap();
    fs::write(persist_dir.join("implementation.md"), "# impl\n").unwrap();
    mixed_expediente_disk(&dir, &persist);
    let repo = dir.as_path();
    let inputs = json!({"persist_ref": persist.as_relative_path()});
    assert!(!lifecycle_phase_action::persist_forge_artifacts_ready(repo, &inputs));
    assert!(lifecycle_phase_action::persist_execution_oracles_incomplete(repo, &inputs));
    assert!(lifecycle_phase_action::validacion_blocks_delivery_close(repo, &inputs));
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

#[test]
fn ppr_mixed_is_err_with_friction() {
    let dir = std::env::temp_dir().join(format!("aut370-ppr-mix-{}", Uuid::new_v4()));
    let persist = feat("aut370-ppr-mix");
    let persist_dir = dir.join(persist.as_relative_path());
    let ws = dir.join("ws");
    fs::create_dir_all(&persist_dir).unwrap();
    fs::create_dir_all(&ws).unwrap();
    mixed_expediente_disk(&dir, &persist);
    assert!(
        census(&RepoArtifactFs::new(&dir), &persist).is_err(),
        "expediente debe ser mixto"
    );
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
    let err = ppr_review_verdict::materialize_validacion_after_veredicto(dir.as_path(), &mut state, &inputs)
        .unwrap_err();
    assert!(
        err.contains("FRICTION_REVIEW_VERDICT_CONTRACT")
            || err.to_ascii_lowercase().contains("mixed")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ppr_v2_writes_dual_pair_and_reads_back() {
    let dir = std::env::temp_dir().join(format!("aut370-ppr-v2-{}", Uuid::new_v4()));
    let persist = feat("aut370-ppr-v2");
    let persist_dir = dir.join(persist.as_relative_path());
    let ws = dir.join("ws");
    fs::create_dir_all(&persist_dir).unwrap();
    fs::create_dir_all(&ws).unwrap();
    seed_v2_on_disk(dir.as_path(), &persist, "e-v2");
    let mut checks: BTreeMap<String, String> = BTreeMap::new();
    checks.insert("TECH".into(), "APTO".into());
    let dto = ReviewVerdictDto {
        schema: ReviewVerdictDto::SCHEMA_ID.into(),
        version: ReviewVerdictDto::SCHEMA_VERSION.into(),
        global: "APTO".into(),
        checks: checks.clone(),
        git_changes: Some(vec!["rel/a.rs".into()]),
        branch: Some("feat/test".into()),
        formal_evidence_detail: None,
        verdict: "aprobado".into(),
        blocking_findings: vec![],
        non_blocking_findings: vec![],
        body_markdown: "# val\n".into(),
    };
    fs::write(ws.join("verdict.json"), serde_json::to_vec_pretty(&dto).unwrap()).unwrap();
    let mut state = json!({});
    let inputs = json!({
        "persist_ref": persist.as_relative_path(),
        "workspace_path": ws.to_string_lossy(),
        "execution_id": "e-v2",
        "branch_name": "feat/test",
    });
    ppr_review_verdict::materialize_validacion_after_veredicto(dir.as_path(), &mut state, &inputs).unwrap();
    assert!(persist_dir.join("validacion.md").is_file());
    assert!(persist_dir.join("validacion.json").is_file());
    let md1 = fs::read_to_string(persist_dir.join("validacion.md")).unwrap();
    ppr_review_verdict::materialize_validacion_after_veredicto(dir.as_path(), &mut state, &inputs).unwrap();
    let md2 = fs::read_to_string(persist_dir.join("validacion.md")).unwrap();
    assert_eq!(md1, md2);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn archive_v2_reads_pbi_archived_from_json_after_done_gate() {
    let dir = std::env::temp_dir().join(format!("aut370-arch-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let persist = feat("aut370-arch");
    let persist_dir = dir.join(persist.as_relative_path());
    fs::create_dir_all(&persist_dir).unwrap();
    fs::write(persist_dir.join("implementation.md"), "# impl\n").unwrap();
    let repo = dir.as_path();
    seed_v2_on_disk(repo, &persist, "e-arch");
    let art = RepoArtifactFs::new(repo);
    let (mut objectives, _derived): (ObjectivesPayloadV2, serde_json::Value) =
        read_payload(&art, &persist, "objectives").unwrap();
    for c in &mut objectives.criteria {
        c.status = CriterionStatusV2::Closed;
    }
    write_pair(
        &art,
        persist.as_relative_path(),
        "objectives",
        serde_json::to_value(&objectives).unwrap(),
        "# obj closed\n",
        "test",
        "e-arch",
    )
    .unwrap();
    let val = ValidacionPayloadV2 {
        feature_name: "aut370-arch".into(),
        branch: "b".into(),
        global: GlobalVerdictV2::Apto,
        checks: vec![],
        git_changes: vec![],
        pbi_archived: true,
        validated_base_sha: None,
        validated_head_sha: None,
        validated_tree_sha: None,
        diff_digest: None,
        non_blocking_findings: vec![],
    };
    write_pair(
        &art,
        persist.as_relative_path(),
        "validacion",
        serde_json::to_value(&val).unwrap(),
        "---\nglobal: APTO\npbi_archived: true\n---\n",
        "test",
        "e-arch",
    )
    .unwrap();
    let exec_payload = ExecutionPayloadV2 {
        feature_name: "aut370-arch".into(),
        items_applied: vec![],
        phases_closed: vec![],
    };
    write_pair(
        &art,
        persist.as_relative_path(),
        "execution",
        serde_json::to_value(&exec_payload).unwrap(),
        "# exec\n",
        "test",
        "e-arch",
    )
    .unwrap();
    let mut state = json!({});
    let out = capsule_feature_pbi_archive(
        repo,
        &json!({
            "persist_ref": persist.as_relative_path(),
            "related_todo": "docs/todos/pending/x.md",
        }),
        &mut state,
    )
    .unwrap();
    let skipped = out.get("skipped").and_then(|v| v.as_bool());
    let status = out.get("status").and_then(|v| v.as_str()).unwrap_or("");
    let reason = out.get("reason").and_then(|v| v.as_str()).unwrap_or("");
    assert_eq!(
        skipped,
        Some(true),
        "status={status} reason={reason} out={out}"
    );
    assert!(reason.contains("related") || !reason.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn archive_mixed_is_err() {
    let dir = std::env::temp_dir().join(format!("aut370-arch-mix-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let persist = feat("aut370-arch-mix");
    let persist_dir = dir.join(persist.as_relative_path());
    fs::create_dir_all(&persist_dir).unwrap();
    mixed_expediente_disk(&dir, &persist);
    let mut state = json!({});
    let out = capsule_feature_pbi_archive(
        dir.as_path(),
        &json!({"persist_ref": persist.as_relative_path()}),
        &mut state,
    )
    .unwrap();
    assert_eq!(out.get("status").and_then(|v| v.as_str()), Some("blocked"));
    assert_eq!(
        out.get("friction_id").and_then(|v| v.as_str()),
        Some("apto_coherence_v2_mixed_schema")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn reentry_v1_with_optin_stays_v1() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-v1-optin");
    let body = "---\n---\n\n# Objetivos\n";
    let (rel, keys) = wire_objectives_relative(
        &fs,
        &persist,
        GenesisSchema::V1,
        body,
        "feature",
        "AC-1: x\n",
        "aut370-v1-optin",
        "seed",
        Some("e1"),
    )
    .unwrap();
    assert!(keys.is_none());
    assert_eq!(census(&fs, &persist).unwrap(), ExpedienteCensus::V1);
    assert_eq!(fs.read_text(&rel).unwrap(), body);
}

#[test]
fn v1_alias_no_duplicate_plural_write() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-v1-alias");
    let rel_read = format!("{}/objectives.md", persist.as_relative_path());
    fs.write_text(&rel_read, "---\n---\n\nlegacy\n").unwrap();
    let rep = materialize_objectives_epoch_aware(
        &fs,
        &persist,
        GenesisSchema::V1,
        "---\nnew\n---\n",
        "feature",
        "text",
        "aut370-v1-alias",
        "seed",
        None,
    )
    .unwrap();
    assert!(!rep.v1_created);
    assert_eq!(rep.objectives_rel, rel_read);
    assert_eq!(fs.read_text(&rel_read).unwrap(), "---\n---\n\nlegacy\n");
}

#[test]
fn v1_reentry_upsert_preserves_blank_line_after_frontmatter() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-v1-upsert");
    let initial = "---\nfeature: x\n---\n\n# Body\n";
    let rel = format!("{}/objectives.md", persist.as_relative_path());
    fs.write_text(&rel, initial).unwrap();
    let rep = materialize_objectives_epoch_aware(
        &fs,
        &persist,
        GenesisSchema::V1,
        "---\nignored\n---\n",
        "feature",
        "text",
        "aut370-v1-upsert",
        "seed",
        Some("e-new"),
    )
    .unwrap();
    assert!(!rep.v1_created);
    maybe_v1_upsert_objectives_execution(&fs, &rep, Some("e-new")).unwrap();
    let updated = fs.read_text(&rel).unwrap();
    assert!(updated.contains("execution_id: \"e-new\""));
    assert!(updated.contains("---\n\n# Body"));
}

#[test]
fn lifecycle_v2_delivery_gate_from_validacion_json() {
    let dir = std::env::temp_dir().join(format!("aut370-v2-gate-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let persist = feat("aut370-v2-gate");
    seed_v2_on_disk(&dir, &persist, "e-gate");
    let repo = dir.as_path();
    let art = RepoArtifactFs::new(repo);
    let inputs = json!({"persist_ref": persist.as_relative_path()});
    assert!(!lifecycle_phase_action::validacion_blocks_delivery_close(repo, &inputs));
    let no_apto = ValidacionPayloadV2 {
        feature_name: "aut370-v2-gate".into(),
        branch: "b".into(),
        global: GlobalVerdictV2::NoApto,
        checks: vec![],
        git_changes: vec![],
        pbi_archived: false,
        validated_base_sha: None,
        validated_head_sha: None,
        validated_tree_sha: None,
        diff_digest: None,
        non_blocking_findings: vec![],
    };
    write_pair(
        &art,
        persist.as_relative_path(),
        "validacion",
        serde_json::to_value(&no_apto).unwrap(),
        "---\nglobal: NO_APTO\n---\n",
        "test",
        "e-gate",
    )
    .unwrap();
    assert!(lifecycle_phase_action::validacion_blocks_delivery_close(repo, &inputs));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ppr_v2_rejects_windows_git_changes_and_missing_execution_id() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-ppr-git");
    seed_v2_pair_fs(&fs, &persist, "e-git");
    let mut checks: BTreeMap<String, String> = BTreeMap::new();
    checks.insert("T".into(), "APTO".into());
    let input = VerdictProjectionInput {
        feature_name: "aut370-ppr-git",
        branch: "b",
        global: "APTO",
        checks: &checks,
        git_changes: Some(&["C:/foo".into()]),
        non_blocking_findings: &[],
    };
    assert!(validacion_payload_from_verdict(&input, None).is_err());
    let dir = std::env::temp_dir().join(format!("aut370-ppr-eid-{}", Uuid::new_v4()));
    let persist = feat("aut370-ppr-eid");
    let persist_dir = dir.join(persist.as_relative_path());
    let ws = dir.join("ws");
    fs::create_dir_all(&persist_dir).unwrap();
    fs::create_dir_all(&ws).unwrap();
    seed_v2_on_disk(&dir, &persist, "e-v2");
    let mut checks2: BTreeMap<String, String> = BTreeMap::new();
    checks2.insert("T".into(), "APTO".into());
    let dto = ReviewVerdictDto {
        schema: ReviewVerdictDto::SCHEMA_ID.into(),
        version: ReviewVerdictDto::SCHEMA_VERSION.into(),
        global: "APTO".into(),
        checks: checks2,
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
        "branch_name": "feat/test",
    });
    let err = ppr_review_verdict::materialize_validacion_after_veredicto(dir.as_path(), &mut state, &inputs)
        .unwrap_err();
    assert!(err.contains("V2_PRODUCER_EXECUTION_ID_MISSING"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn workspace_mixed_propagates_not_v2_genesis_err() {
    let fs = FakeArtifactFs::new();
    let persist = feat("aut370-mix-prop");
    mixed_expediente_fs(&fs, &persist);
    let err = wire_objectives_relative(
        &fs,
        &persist,
        GenesisSchema::V2,
        "---\n---\n",
        "feature",
        "AC-1: x\n",
        "aut370-mix-prop",
        "seed",
        Some("e"),
    )
    .unwrap_err();
    assert!(!err.contains("V2_GENESIS_REQUIRES_PERSIST_REF"));
}

#[test]
fn optin_precedence_input_over_env() {
    assert_eq!(
        resolve_genesis_schema_from(Some("v1"), sw_cycle_persist::ops::CyclePersistEnv::Truthy).unwrap(),
        GenesisSchema::V1
    );
    assert!(resolve_genesis_schema_from(Some("bogus"), sw_cycle_persist::ops::CyclePersistEnv::Falsy).is_err());
}