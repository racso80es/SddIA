//! Cápsula `sw-cycle-persist` — capsule-json-io v2; ops cerradas delegan en librería.

use sddia_io::{emit_error, emit_success, read_capsule_json_from_args};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::env;
use std::sync::Mutex;
use sw_cycle_persist::ops::{
    check_open_acs, read_validacion, reseal_validacion, resolve_persist_ref, verify_diff_seal,
};
use sw_cycle_persist::{
    ArtifactFsError, ArtifactFsPort, FakeArtifactFs, FakeGitRevResolver, GitRevError,
    GitRevResolverPort, GitSha40,
};

const ENTITY_ID: &str = "sw-cycle-persist";

fn extract_request(root: &Value) -> &Value {
    root.get("request").unwrap_or(root)
}

fn validate_meta(root: &Value) -> Result<(), String> {
    let Some(meta) = root.get("meta") else {
        return Ok(()); // envelope mínimo: solo request permitido en tests
    };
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

/// Adaptador FS real mínimo para ops de cápsula (solo paths relativos).
struct StdArtifactFs;

impl ArtifactFsPort for StdArtifactFs {
    fn read_text(&self, relative_path: &str) -> Result<String, ArtifactFsError> {
        std::fs::read_to_string(relative_path)
            .map_err(|e| ArtifactFsError::Io(format!("{relative_path}: {e}")))
    }

    fn write_text(&self, relative_path: &str, content: &str) -> Result<(), ArtifactFsError> {
        if let Some(parent) = std::path::Path::new(relative_path).parent() {
            std::fs::create_dir_all(parent).map_err(|e| ArtifactFsError::Io(e.to_string()))?;
        }
        std::fs::write(relative_path, content)
            .map_err(|e| ArtifactFsError::Io(format!("{relative_path}: {e}")))
    }

    fn exists(&self, relative_path: &str) -> bool {
        std::path::Path::new(relative_path).is_file()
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

fn run(root: &Value) -> Result<Value, String> {
    validate_meta(root)?;
    let req = extract_request(root);
    let op = req
        .get("op")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "request.op obligatorio".to_string())?;

    let use_fake = req
        .get("use_fake_fs")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    match op {
        "resolve_persist_ref" => {
            let kind = req.get("kind").and_then(|v| v.as_str());
            let slug = req.get("slug").and_then(|v| v.as_str());
            let path = req.get("path").and_then(|v| v.as_str());
            let resolved = if let Some(p) = path {
                resolve_persist_ref(Some(p), None).map_err(|e| e.to_string())?
            } else {
                resolve_persist_ref(kind, slug).map_err(|e| e.to_string())?
            };
            Ok(json!({
                "persist_ref": resolved.as_relative_path(),
                "canonical": resolved.canonical_relative_path(),
                "legacy_alias": resolved.is_legacy_alias(),
            }))
        }
        "read_validacion" => {
            let path = req
                .get("persist_ref")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "persist_ref obligatorio".to_string())?;
            let persist = resolve_persist_ref(Some(path), None).map_err(|e| e.to_string())?;
            let manifest = if use_fake {
                let fs = FakeArtifactFs::new();
                if let Some(seed) = req.get("seed_validacion").and_then(|v| v.as_str()) {
                    fs.seed(
                        &format!("{}/validacion.md", persist.as_relative_path()),
                        seed,
                    );
                }
                read_validacion(&fs, &persist)?
            } else {
                read_validacion(&StdArtifactFs, &persist)?
            };
            Ok(serde_json::to_value(manifest).map_err(|e| e.to_string())?)
        }
        "check_open_acs" => {
            let path = req
                .get("persist_ref")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "persist_ref obligatorio".to_string())?;
            let persist = resolve_persist_ref(Some(path), None).map_err(|e| e.to_string())?;
            let open = if use_fake {
                let fs = FakeArtifactFs::new();
                check_open_acs(&fs, &persist)?
            } else {
                check_open_acs(&StdArtifactFs, &persist)?
            };
            Ok(json!({ "open_acs": open }))
        }
        "verify_diff_seal" | "reseal_validacion" => {
            let path = req
                .get("persist_ref")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "persist_ref obligatorio".to_string())?;
            let base = GitSha40::parse(
                req.get("base_sha")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "base_sha obligatorio".to_string())?,
            )
            .map_err(|e| e.to_string())?;
            let head = GitSha40::parse(
                req.get("head_sha")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "head_sha obligatorio".to_string())?,
            )
            .map_err(|e| e.to_string())?;
            let persist = resolve_persist_ref(Some(path), None).map_err(|e| e.to_string())?;
            let git = if use_fake {
                let g = FakeGitRevResolver::new();
                if let Some(d) = req.get("diff_digest").and_then(|v| v.as_str()) {
                    g.set_diff_digest(&base, &head, d);
                }
                if let Some(t) = req.get("tree_sha").and_then(|v| v.as_str()) {
                    let tree = GitSha40::parse(t).map_err(|e| e.to_string())?;
                    g.set_tree(&head, &tree);
                }
                g.link_parent(&head, &base);
                Box::new(g) as Box<dyn GitRevResolverPort>
            } else {
                Box::new(RequestGit::from_request(req)) as Box<dyn GitRevResolverPort>
            };
            if op == "verify_diff_seal" {
                let fs: Box<dyn ArtifactFsPort> = if use_fake {
                    let f = FakeArtifactFs::new();
                    if let Some(seed) = req.get("seed_validacion").and_then(|v| v.as_str()) {
                        f.seed(
                            &format!("{}/validacion.md", persist.as_relative_path()),
                            seed,
                        );
                    }
                    Box::new(f)
                } else {
                    Box::new(StdArtifactFs)
                };
                let verdict = verify_diff_seal(fs.as_ref(), git.as_ref(), &persist, &base, &head)?;
                Ok(json!({ "verdict": format!("{verdict:?}") }))
            } else {
                let fs: Box<dyn ArtifactFsPort> = if use_fake {
                    Box::new(FakeArtifactFs::new())
                } else {
                    Box::new(StdArtifactFs)
                };
                let m = reseal_validacion(fs.as_ref(), git.as_ref(), &persist, &base, &head)?;
                Ok(serde_json::to_value(m).map_err(|e| e.to_string())?)
            }
        }
        other => Err(format!("UNKNOWN_OP: {other}")),
    }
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

    #[test]
    fn unknown_op_errors_without_side_effects() {
        let root = json!({
            "meta": {
                "schemaVersion": "2.0",
                "entityKind": "tool",
                "entityId": "sw-cycle-persist"
            },
            "request": { "op": "explode" }
        });
        let err = run(&root).unwrap_err();
        assert!(err.contains("UNKNOWN_OP"), "{err}");
    }

    #[test]
    fn resolve_persist_ref_op() {
        let root = json!({
            "meta": {
                "schemaVersion": "2.0",
                "entityKind": "tool",
                "entityId": "sw-cycle-persist"
            },
            "request": {
                "op": "resolve_persist_ref",
                "kind": "feature",
                "slug": "man-60"
            }
        });
        let v = run(&root).unwrap();
        assert_eq!(v["persist_ref"], "docs/features/man-60");
    }
}
