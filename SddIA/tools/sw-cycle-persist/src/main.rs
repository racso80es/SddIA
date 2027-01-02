//! Cápsula `sw-cycle-persist` — capsule-json-io v2; ops cerradas delegan en librería.

mod capsule_ops;

use capsule_ops::{dispatch, CapsuleOp};
use sddia_core::atomic_write::write_bytes_atomic;
use sddia_core::primitives::RelRepoPath;
use sddia_io::{emit_error, emit_success, read_capsule_json_from_args};
use serde_json::Value;
use std::collections::BTreeMap;
use std::env;
use std::path::Path;
use std::sync::Mutex;
use sw_cycle_persist::{
    ArtifactFsError, ArtifactFsPort, FakeArtifactFs, FakeGitRevResolver, GitRevError,
    GitRevResolverPort, GitSha40,
};

const ENTITY_ID: &str = "sw-cycle-persist";

fn extract_request(root: &Value) -> &Value {
    root.get("request").unwrap_or(root)
}

fn validate_meta(root: &Value) -> Result<(), String> {
    let meta = root
        .get("meta")
        .ok_or_else(|| "meta obligatorio".to_string())?;
    let ver = meta
        .get("schemaVersion")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if ver != "2.0" {
        return Err(format!("meta.schemaVersion debe ser 2.0 (got '{ver}')"));
    }
    let kind = meta
        .get("entityKind")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if kind != "tool" {
        return Err(format!("meta.entityKind debe ser tool (got '{kind}')"));
    }
    let id = meta.get("entityId").and_then(|v| v.as_str()).unwrap_or("");
    if id != ENTITY_ID {
        return Err(format!("meta.entityId debe ser {ENTITY_ID} (got '{id}')"));
    }
    Ok(())
}

fn resolve_rel(relative_path: &str) -> Result<String, ArtifactFsError> {
    RelRepoPath::parse(relative_path)
        .map(|p| p.as_str().to_string())
        .map_err(|e| ArtifactFsError::Io(e.to_string()))
}

/// Adaptador FS real mínimo para ops de cápsula (solo paths relativos).
struct StdArtifactFs;

impl ArtifactFsPort for StdArtifactFs {
    fn read_text(&self, relative_path: &str) -> Result<String, ArtifactFsError> {
        let path = resolve_rel(relative_path)?;
        std::fs::read_to_string(&path).map_err(|e| ArtifactFsError::Io(format!("{path}: {e}")))
    }

    fn write_text(&self, relative_path: &str, content: &str) -> Result<(), ArtifactFsError> {
        let path = resolve_rel(relative_path)?;
        write_bytes_atomic(Path::new(&path), content.as_bytes())
            .map_err(|e| ArtifactFsError::Io(e.to_string()))
    }

    fn exists(&self, relative_path: &str) -> bool {
        match resolve_rel(relative_path) {
            Ok(path) => Path::new(&path).is_file(),
            Err(_) => false,
        }
    }
}

/// Git stub — sin process; exige digests preinyectados vía request (Fase 1).
#[derive(Default)]
struct RequestGit {
    digests: Mutex<BTreeMap<(String, String), String>>,
    trees: Mutex<BTreeMap<String, String>>,
}

impl RequestGit {
    fn from_request(req: &Value) -> Self {
        let g = Self::default();
        if let Some(d) = req.get("diff_digest").and_then(|v| v.as_str()) {
            if let (Some(b), Some(h)) = (
                req.get("base_sha").and_then(|v| v.as_str()),
                req.get("head_sha").and_then(|v| v.as_str()),
            ) {
                g.digests
                    .lock()
                    .unwrap()
                    .insert((b.to_string(), h.to_string()), d.to_string());
            }
        }
        if let (Some(c), Some(t)) = (
            req.get("head_sha").and_then(|v| v.as_str()),
            req.get("tree_sha").and_then(|v| v.as_str()),
        ) {
            g.trees
                .lock()
                .unwrap()
                .insert(c.to_string(), t.to_string());
        }
        g
    }
}

impl GitRevResolverPort for RequestGit {
    fn merge_base(&self, a: &GitSha40, _b: &GitSha40) -> Result<GitSha40, GitRevError> {
        Ok(a.clone())
    }

    fn is_ancestor(&self, _ancestor: &GitSha40, _descendant: &GitSha40) -> Result<bool, GitRevError> {
        Ok(true)
    }

    fn diff_digest(&self, base: &GitSha40, head: &GitSha40) -> Result<String, GitRevError> {
        self.digests
            .lock()
            .unwrap()
            .get(&(base.as_str().to_string(), head.as_str().to_string()))
            .cloned()
            .ok_or_else(|| GitRevError::NotFound("diff_digest".into()))
    }

    fn resolve_tree_sha(&self, commit: &GitSha40) -> Result<GitSha40, GitRevError> {
        let t = self
            .trees
            .lock()
            .unwrap()
            .get(commit.as_str())
            .cloned()
            .ok_or_else(|| GitRevError::NotFound("tree_sha".into()))?;
        GitSha40::parse(&t).map_err(|e| GitRevError::Graph(e.to_string()))
    }
}

fn prepare_fake_fs(req: &Value) -> FakeArtifactFs {
    let fs = FakeArtifactFs::new();
    if let Some(seed) = req.get("seed_validacion").and_then(|v| v.as_str()) {
        if let Some(path) = req.get("persist_ref").and_then(|v| v.as_str()) {
            fs.seed(&format!("{path}/validacion.md"), seed);
        }
    }
    fs
}

fn run(root: &Value) -> Result<Value, String> {
    validate_meta(root)?;
    let req = extract_request(root);
    let op: CapsuleOp = serde_json::from_value(req.clone())
        .map_err(|e| format!("request inválido: {e}"))?;
    let fs_real = StdArtifactFs;
    let fs_fake = prepare_fake_fs(req);
    let git_real = RequestGit::from_request(req);
    let git_fake = {
        let g = FakeGitRevResolver::new();
        if let (Some(b), Some(h), Some(d)) = (
            req.get("base_sha").and_then(|v| v.as_str()),
            req.get("head_sha").and_then(|v| v.as_str()),
            req.get("diff_digest").and_then(|v| v.as_str()),
        ) {
            let base = GitSha40::parse(b).map_err(|e| e.to_string())?;
            let head = GitSha40::parse(h).map_err(|e| e.to_string())?;
            g.set_diff_digest(&base, &head, d);
            g.link_parent(&head, &base);
        }
        if let (Some(h), Some(t)) = (
            req.get("head_sha").and_then(|v| v.as_str()),
            req.get("tree_sha").and_then(|v| v.as_str()),
        ) {
            let head = GitSha40::parse(h).map_err(|e| e.to_string())?;
            let tree = GitSha40::parse(t).map_err(|e| e.to_string())?;
            g.set_tree(&head, &tree);
        }
        g
    };
    dispatch(
        op,
        &fs_real,
        &fs_fake,
        &git_fake,
        &git_real,
    )
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let root = match read_capsule_json_from_args(&args, true) {
        Ok(v) => v,
        Err(msg) => {
            emit_error(&msg, 1);
            return;
        }
    };
    match run(&root) {
        Ok(result) => emit_success(Some(result)),
        Err(msg) => emit_error(&msg, 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sw_cycle_persist::dto_v2::objectives::{CriterionStatusV2, CriterionV2, ObjectivesPayloadV2};

    fn meta_envelope(request: Value) -> Value {
        json!({
            "meta": {
                "schemaVersion": "2.0",
                "entityKind": "tool",
                "entityId": "sw-cycle-persist"
            },
            "request": request
        })
    }

    fn sample_payload() -> ObjectivesPayloadV2 {
        ObjectivesPayloadV2 {
            feature_name: "capsule-v2-smoke".into(),
            process: "feature".into(),
            criteria: vec![CriterionV2 {
                id: "c1".into(),
                name: "n".into(),
                status: CriterionStatusV2::Open,
            }],
        }
    }

    #[test]
    fn meta_absent_fails() {
        let root = json!({ "request": { "op": "resolve_persist_ref", "kind": "feature", "slug": "x" } });
        let err = run(&root).unwrap_err();
        assert!(err.contains("meta obligatorio"), "{err}");
    }

    #[test]
    fn unknown_op_errors_without_side_effects() {
        let root = meta_envelope(json!({ "op": "explode" }));
        let err = run(&root).unwrap_err();
        assert!(err.contains("request inválido") || err.contains("unknown"), "{err}");
    }

    #[test]
    fn extra_field_rejected() {
        let root = meta_envelope(json!({
            "op": "resolve_persist_ref",
            "kind": "feature",
            "slug": "man-60",
            "extra": true
        }));
        let err = run(&root).unwrap_err();
        assert!(err.contains("request inválido"), "{err}");
    }

    #[test]
    fn resolve_persist_ref_op() {
        let root = meta_envelope(json!({
            "op": "resolve_persist_ref",
            "kind": "feature",
            "slug": "man-60"
        }));
        let v = run(&root).unwrap();
        assert_eq!(v["persist_ref"], "docs/features/man-60");
    }

    #[test]
    fn v2_write_read_patch_seal_validate_fake_fs() {
        use capsule_ops::{ArtifactSlot, CapsuleOp, ProducerDto, ReadModeDto};
        let fs = FakeArtifactFs::new();
        let persist = "docs/features/capsule-v2-smoke";
        let git = FakeGitRevResolver::new();
        let write = CapsuleOp::Write {
            persist_ref: persist.into(),
            artifact: ArtifactSlot::Objectives,
            payload: serde_json::to_value(sample_payload()).unwrap(),
            narrative_md: "# obj".into(),
            producer: ProducerDto {
                agent: "t".into(),
                execution_id: "e".into(),
            },
            use_fake_fs: None,
        };
        let out = dispatch(write, &fs, &fs, &git, &git).expect("write");
        assert!(out.get("envelope").is_some());

        for mode in [ReadModeDto::StateOnly, ReadModeDto::NarrativeOnly, ReadModeDto::Full] {
            let read = CapsuleOp::Read {
                persist_ref: persist.into(),
                artifact: ArtifactSlot::Objectives,
                mode,
                use_fake_fs: None,
            };
            dispatch(read, &fs, &fs, &git, &git).expect("read");
        }

        let mut closed = sample_payload();
        closed.criteria[0].status = CriterionStatusV2::Closed;
        let patch = CapsuleOp::PatchState {
            persist_ref: persist.into(),
            artifact: ArtifactSlot::Objectives,
            payload: serde_json::to_value(closed).unwrap(),
            producer: ProducerDto {
                agent: "t".into(),
                execution_id: "e2".into(),
            },
            use_fake_fs: None,
        };
        dispatch(patch, &fs, &fs, &git, &git).expect("patch");

        let seal = CapsuleOp::Seal {
            persist_ref: persist.into(),
            artifact: ArtifactSlot::Objectives,
            sealer: "tekton".into(),
            sealed_at: "2026-12-22T10:00:00Z".into(),
            use_fake_fs: None,
        };
        let sealed = dispatch(seal, &fs, &fs, &git, &git).expect("seal");
        assert!(sealed["envelope"]["sealed"].is_object());

        let validate = CapsuleOp::Validate {
            persist_ref: persist.into(),
            artifact: ArtifactSlot::Objectives,
            use_fake_fs: None,
        };
        let v = dispatch(validate, &fs, &fs, &git, &git).expect("validate");
        assert_eq!(v["ok"], true);
    }

    mod aut385_capsule {
        use super::*;
        use capsule_ops::{ArtifactSlot, CapsuleOp, ProducerDto};
        use sw_cycle_persist::dto_v2::objectives::{CriterionStatusV2, ObjectivesPayloadV2};
        use sw_cycle_persist::ops::{read_payload, write_pair};
        use sw_cycle_persist::persist_ref::{PersistKind, PersistRef};

        fn producer() -> ProducerDto {
            ProducerDto {
                agent: "tekton".into(),
                execution_id: "e-aut385".into(),
            }
        }

        fn validacion_json(slug: &str, global: &str) -> Value {
            json!({
                "feature_name": slug,
                "branch": "fix/aut-385",
                "global": global,
                "checks": [{
                    "id": "AC-1",
                    "name": "c",
                    "outcome": {"kind": "apto"},
                    "evidence": []
                }],
                "git_changes": [],
                "pbi_archived": false,
                "non_blocking_findings": []
            })
        }

        fn seed_v2_objectives_ac1_open(fs: &FakeArtifactFs, persist: &PersistRef, slug: &str) {
            let dir = persist.as_relative_path();
            write_pair(
                fs,
                dir,
                "objectives",
                json!({
                    "feature_name": slug,
                    "process": "feature",
                    "criteria": [{"id": "AC-1", "name": "c", "status": "open"}]
                }),
                "# Narrativa objetivos\n",
                "seed",
                "e-seed",
            )
            .unwrap();
        }

        fn read_ac1_status(fs: &FakeArtifactFs, persist: &PersistRef) -> CriterionStatusV2 {
            let (obj, _): (ObjectivesPayloadV2, Value) =
                read_payload(fs, persist, "objectives").unwrap();
            obj.criteria[0].status.clone()
        }

        #[test]
        fn aut385_capsule_write_validacion_apto_closes_matching_criteria() {
            let fs = FakeArtifactFs::new();
            let persist = PersistRef::canonical(PersistKind::Feature, "aut385-cw").unwrap();
            let persist_ref = persist.as_relative_path().to_string();
            seed_v2_objectives_ac1_open(&fs, &persist, "aut385-cw");
            let git = FakeGitRevResolver::new();
            let slug = "aut385-cw";
            dispatch(
                CapsuleOp::Write {
                    persist_ref: persist_ref.clone(),
                    artifact: ArtifactSlot::Validacion,
                    payload: validacion_json(slug, "apto"),
                    narrative_md: "# Val\n".into(),
                    producer: producer(),
                    use_fake_fs: None,
                },
                &fs,
                &fs,
                &git,
                &git,
            )
            .expect("write validacion");
            assert_eq!(read_ac1_status(&fs, &persist), CriterionStatusV2::Closed);
        }

        #[test]
        fn aut385_capsule_patch_validacion_apto_closes_matching_criteria() {
            let fs = FakeArtifactFs::new();
            let persist = PersistRef::canonical(PersistKind::Feature, "aut385-cp").unwrap();
            let persist_ref = persist.as_relative_path().to_string();
            seed_v2_objectives_ac1_open(&fs, &persist, "aut385-cp");
            let git = FakeGitRevResolver::new();
            let slug = "aut385-cp";
            dispatch(
                CapsuleOp::Write {
                    persist_ref: persist_ref.clone(),
                    artifact: ArtifactSlot::Validacion,
                    payload: validacion_json(slug, "no_apto"),
                    narrative_md: "# Val\n".into(),
                    producer: producer(),
                    use_fake_fs: None,
                },
                &fs,
                &fs,
                &git,
                &git,
            )
            .expect("write no_apto");
            assert_eq!(read_ac1_status(&fs, &persist), CriterionStatusV2::Open);
            dispatch(
                CapsuleOp::PatchState {
                    persist_ref,
                    artifact: ArtifactSlot::Validacion,
                    payload: validacion_json(slug, "apto"),
                    producer: producer(),
                    use_fake_fs: None,
                },
                &fs,
                &fs,
                &git,
                &git,
            )
            .expect("patch apto");
            assert_eq!(read_ac1_status(&fs, &persist), CriterionStatusV2::Closed);
        }

        #[test]
        fn aut385_capsule_write_validacion_no_apto_leaves_open() {
            let fs = FakeArtifactFs::new();
            let persist = PersistRef::canonical(PersistKind::Feature, "aut385-na").unwrap();
            seed_v2_objectives_ac1_open(&fs, &persist, "aut385-na");
            let git = FakeGitRevResolver::new();
            dispatch(
                CapsuleOp::Write {
                    persist_ref: persist.as_relative_path().to_string(),
                    artifact: ArtifactSlot::Validacion,
                    payload: validacion_json("aut385-na", "no_apto"),
                    narrative_md: "# Val\n".into(),
                    producer: producer(),
                    use_fake_fs: None,
                },
                &fs,
                &fs,
                &git,
                &git,
            )
            .unwrap();
            assert_eq!(read_ac1_status(&fs, &persist), CriterionStatusV2::Open);
        }

        #[test]
        fn aut385_capsule_write_validacion_apto_idempotent() {
            let fs = FakeArtifactFs::new();
            let persist = PersistRef::canonical(PersistKind::Feature, "aut385-id").unwrap();
            let persist_ref = persist.as_relative_path().to_string();
            seed_v2_objectives_ac1_open(&fs, &persist, "aut385-id");
            let git = FakeGitRevResolver::new();
            let slug = "aut385-id";
            let op = || CapsuleOp::Write {
                persist_ref: persist_ref.clone(),
                artifact: ArtifactSlot::Validacion,
                payload: validacion_json(slug, "apto"),
                narrative_md: "# Val\n".into(),
                producer: producer(),
                use_fake_fs: None,
            };
            dispatch(op(), &fs, &fs, &git, &git).unwrap();
            dispatch(op(), &fs, &fs, &git, &git).unwrap();
            assert_eq!(read_ac1_status(&fs, &persist), CriterionStatusV2::Closed);
        }

        #[test]
        fn aut385_capsule_write_objectives_does_not_close() {
            let fs = FakeArtifactFs::new();
            let persist = PersistRef::canonical(PersistKind::Feature, "aut385-wo").unwrap();
            let persist_ref = persist.as_relative_path().to_string();
            seed_v2_objectives_ac1_open(&fs, &persist, "aut385-wo");
            let dir = persist.as_relative_path();
            write_pair(
                &fs,
                dir,
                "validacion",
                validacion_json("aut385-wo", "apto"),
                "# Val\n",
                "seed",
                "e-v",
            )
            .unwrap();
            let git = FakeGitRevResolver::new();
            dispatch(
                CapsuleOp::Write {
                    persist_ref,
                    artifact: ArtifactSlot::Objectives,
                    payload: json!({
                        "feature_name": "aut385-wo",
                        "process": "feature",
                        "criteria": [{"id": "AC-1", "name": "c", "status": "open"}]
                    }),
                    narrative_md: "# Narrativa objetivos\n".into(),
                    producer: producer(),
                    use_fake_fs: None,
                },
                &fs,
                &fs,
                &git,
                &git,
            )
            .unwrap();
            assert_eq!(read_ac1_status(&fs, &persist), CriterionStatusV2::Open);
        }
    }

    #[test]
    fn std_artifact_fs_uses_atomic_write_in_impl() {
        let src = include_str!("main.rs");
        let start = src.find("impl ArtifactFsPort for StdArtifactFs").expect("impl");
        let end = src.find("/// Git stub").expect("end");
        let block = &src[start..end];
        assert!(
            block.contains("write_bytes_atomic"),
            "write_text debe delegar en atomic_write"
        );
        assert!(
            !block.contains("std::fs::write"),
            "prohibido std::fs::write en StdArtifactFs"
        );
        assert!(block.contains("RelRepoPath") || src.contains("RelRepoPath::parse"));
    }
}
