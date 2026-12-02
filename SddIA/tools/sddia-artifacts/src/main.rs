//! Imprenta determinista — valida JSON tipado y materializa Markdown (reject-before-write).

use sddia_io::{
    emit_error, emit_success, materialize_artifact_markdown, read_capsule_json_from_args,
    reject_source_code_target, validate_data_against_schema, validate_envelope,
    ImprentaArtifactV1,
};
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process;

fn repo_root() -> PathBuf {
    if let Ok(r) = env::var("SDDIA_REPO_ROOT") {
        let t = r.trim();
        if !t.is_empty() {
            return PathBuf::from(t);
        }
    }
    let mut dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    for _ in 0..8 {
        if dir.join("SddIA/Cargo.toml").is_file() {
            return dir;
        }
        if !dir.pop() {
            break;
        }
    }
    dir
}

fn extract_request(root: &Value) -> &Value {
    root.get("request").unwrap_or(root)
}

fn resolve_target(repo: &Path, persist_ref: Option<&str>, target_path: &str) -> Result<PathBuf, String> {
    let tp = target_path.trim().trim_start_matches("./");
    if tp.contains("..") {
        return Err("target_path no puede contener '..'".into());
    }
    if tp.starts_with("SddIA/") || tp.starts_with(".SddIA/") {
        let p = repo.join(tp);
        if !p.starts_with(repo.join("SddIA")) && !p.starts_with(repo.join(".SddIA")) {
            return Err("target_path fuera de ámbito SddIA/.SddIA".into());
        }
        return Ok(p);
    }
    if let Some(pr) = persist_ref.map(str::trim).filter(|s| !s.is_empty()) {
        let base = if Path::new(pr).is_absolute() {
            PathBuf::from(pr)
        } else {
            repo.join(pr.trim_start_matches("./"))
        };
        return Ok(base.join(tp));
    }
    Ok(repo.join(tp))
}

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("md.tmp");
    fs::write(&tmp, content).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

fn run(root: &Value) -> Result<Value, String> {
    let req = extract_request(root);
    let simulate = req.get("simulate").and_then(|v| v.as_bool()).unwrap_or(false);
    let persist_ref = req.get("persist_ref").and_then(|v| v.as_str());
    let repo = repo_root();

    let payload = req
        .get("envelope")
        .or_else(|| req.get("payload"))
        .ok_or_else(|| "request.envelope obligatorio".to_string())?;

    let envelope = validate_envelope(payload).map_err(|e| e.to_feedback())?;
    validate_data_against_schema(&envelope.schema, &envelope.version, &envelope.data)
        .map_err(|e| e.to_feedback())?;

    if envelope.schema != ImprentaArtifactV1::SCHEMA_ID
        || envelope.version != ImprentaArtifactV1::SCHEMA_VERSION
    {
        return Err(format!(
            "Ola 0 solo admite {}@{}",
            ImprentaArtifactV1::SCHEMA_ID,
            ImprentaArtifactV1::SCHEMA_VERSION
        ));
    }

    let artifact = ImprentaArtifactV1::from_value(&envelope.data)?;
    reject_source_code_target(&artifact.target_path, &artifact.template_id)?;

    let target = resolve_target(&repo, persist_ref, &artifact.target_path)?;

    if target.exists() && !simulate {
        return Err(format!(
            "reject-before-write: destino ya existe: {}",
            target.display()
        ));
    }

    let markdown = materialize_artifact_markdown(&artifact)?;

    if simulate {
        return Ok(json!({
            "simulated": true,
            "target_path": target.to_string_lossy(),
            "bytes": markdown.len(),
        }));
    }

    write_atomic(&target, &markdown)?;

    Ok(json!({
        "simulated": false,
        "target_path": target.strip_prefix(&repo).unwrap_or(&target).to_string_lossy(),
        "bytes": markdown.len(),
    }))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let root = match read_capsule_json_from_args(&args, true) {
        Ok(v) => v,
        Err(msg) => {
            emit_error(&msg, 1);
            process::exit(1);
        }
    };

    match run(&root) {
        Ok(result) => emit_success(Some(result)),
        Err(msg) => {
            let _ = writeln!(std::io::stderr(), "{msg}");
            emit_error(&msg, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    use sw_cycle_persist::{PersistKind, PersistRef};

    #[test]
    fn reject_before_write_missing_field() {
        let cycle = PersistRef::canonical(PersistKind::Feature, "demo").expect("slug");
        let target = format!("{}/x.md", cycle.as_relative_path());
        let bad = json!({
            "schema": "imprenta.artifact",
            "version": "1.0.0",
            "data": {
                "target_path": target,
                "frontmatter": {},
                "body_markdown": "hi",
                "template_id": ""
            }
        });
        let err = validate_data_against_schema(
            "imprenta.artifact",
            "1.0.0",
            bad.get("data").unwrap(),
        )
        .unwrap_err();
        assert_eq!(err.code, "CONTRACT_REQUIRED_FIELD");
    }

    #[test]
    fn reject_before_write_no_file_created_on_invalid() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("imprenta-reject-{nanos}.md"));
        let _ = std::fs::remove_file(&path);

        let req = json!({
            "request": {
                "simulate": false,
                "persist_ref": std::env::temp_dir().to_string_lossy(),
                "envelope": {
                    "schema": "imprenta.artifact",
                    "version": "9.9.9",
                    "data": {
                        "target_path": path.file_name().unwrap().to_string_lossy(),
                        "frontmatter": { "a": "b" },
                        "body_markdown": "c",
                        "template_id": "imprenta-artifact"
                    }
                }
            }
        });

        let r = run(&req);
        assert!(r.is_err(), "{r:?}");
        assert!(!path.is_file(), "no debe crear fichero en error");
    }
}