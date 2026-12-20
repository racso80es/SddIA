//! Canal 1: `sddia-qa memory-query --json` (PBI-MEM2-02 / AUT-306).
//! Delega `atoms.query` en el proveedor resuelto por `memory.provider` (sin `lancedb` en QA).

use crate::repo_baseline_status::json_has_absolute_host_paths;
use crate::runtime_concurrency_status::sanitize_value;
use execute_process::engine::capsules::invoke_tool_capsule_json;
use execute_process::engine::memory_provider_resolve::{
    resolve_memory_tool_id, CAP_EVOLUTION_STORE,
};
use serde_json::{json, Value};
use std::path::Path;

pub const SCHEMA_ID: &str = "sddia.qa.memory-query.output/1.0.0";
pub const SCHEMA_VERSION: &str = "1.0.0";

fn strip_tool_prefix(tool_id: &str) -> &str {
    tool_id.strip_prefix("tool:").unwrap_or(tool_id)
}

fn is_absolute_host_path(raw: &str) -> bool {
    let p = Path::new(raw.trim());
    p.is_absolute() || raw.trim().starts_with("~/")
}

fn request_file_arg(args: &[String]) -> Option<&str> {
    for (i, a) in args.iter().enumerate() {
        if a == "--request-file" {
            return args.get(i + 1).map(|s| s.as_str());
        }
        if let Some(rest) = a.strip_prefix("--request-file=") {
            return Some(rest);
        }
    }
    None
}

fn read_request(args: &[String]) -> Result<Value, String> {
    if let Some(path) = request_file_arg(args) {
        if is_absolute_host_path(path) {
            return Err("--request-file debe ser ruta relativa al repo".into());
        }
    }
    sddia_io::read_capsule_json_from_args(args, false)
}

/// Construye el envelope satélite `atoms.query` (repository_path = ".").
pub fn build_atoms_query_envelope(request: &Value) -> Result<Value, String> {
    let budget = request
        .get("budget")
        .filter(|v| v.is_object())
        .ok_or_else(|| "budget objeto requerido".to_string())?;
    let max_results = budget
        .get("max_results")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "budget.max_results requerido (>0)".to_string())?;
    if max_results == 0 {
        return Err("budget.max_results debe ser > 0".into());
    }
    let trust = budget
        .get("trust_tier")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if trust.is_none() {
        return Err("budget.trust_tier requerido para atoms.query".into());
    }
    if request.get("actions").is_some() {
        return Err("campo actions no admitido en memory-query".into());
    }
    Ok(json!({
        "request": {
            "operation": "atoms.query",
            "repository_path": ".",
            "budget": budget,
            "query_text": request.get("query_text").cloned().unwrap_or(Value::Null),
            "query_embedding": request.get("query_embedding").cloned().unwrap_or(Value::Null),
        }
    }))
}

fn capsule_ok(cap_exit: i32, body: &Value) -> bool {
    cap_exit == 0 && body.get("success") != Some(&json!(false))
}

fn capsule_error_msg(body: &Value) -> String {
    body.get("error")
        .and_then(|v| v.as_str())
        .or_else(|| body.get("message").and_then(|v| v.as_str()))
        .unwrap_or("memory adapter failed")
        .to_string()
}

fn emit(repo: &Path, body: Value) -> i32 {
    let sanitized = sanitize_value(repo, body);
    let raw = serde_json::to_string(&sanitized).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        eprintln!("DA2_HOST_PATH_VIOLATION en memory-query");
        return 1;
    }
    println!("{raw}");
    if sanitized.get("success").and_then(|v| v.as_bool()) == Some(true) {
        0
    } else {
        1
    }
}

fn fail_body(
    active_provider: Value,
    provider_resolution_error: Option<String>,
    error: &str,
) -> Value {
    let mut body = json!({
        "schema_version": SCHEMA_VERSION,
        "success": false,
        "output_schema": { "$id": SCHEMA_ID },
        "active_provider": active_provider,
        "operation": "atoms.query",
        "error": error,
        "result": {},
    });
    if let Some(msg) = provider_resolution_error {
        if let Some(obj) = body.as_object_mut() {
            obj.insert("provider_resolution_error".into(), json!(msg));
        }
    }
    body
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    if !args.iter().any(|a| a == "--json") {
        eprintln!("memory-query requiere --json");
        return 1;
    }

    let request = match read_request(args) {
        Ok(v) => v,
        Err(e) => {
            return emit(repo, fail_body(Value::Null, None, &e));
        }
    };

    let envelope = match build_atoms_query_envelope(&request) {
        Ok(v) => v,
        Err(e) => {
            return emit(repo, fail_body(Value::Null, None, &e));
        }
    };

    let tool_id = match resolve_memory_tool_id(repo, CAP_EVOLUTION_STORE) {
        Ok(id) => id,
        Err(msg) => {
            return emit(
                repo,
                fail_body(Value::Null, Some(msg.clone()), &format!("provider_resolution: {msg}")),
            );
        }
    };
    let provider = strip_tool_prefix(&tool_id);

    match invoke_tool_capsule_json(repo, &tool_id, &envelope, false) {
        Ok(cap) => {
            let ok = capsule_ok(cap.exit_code, &cap.body);
            let result = cap
                .body
                .get("result")
                .cloned()
                .unwrap_or_else(|| json!({}));
            if ok {
                emit(
                    repo,
                    json!({
                        "schema_version": SCHEMA_VERSION,
                        "success": true,
                        "output_schema": { "$id": SCHEMA_ID },
                        "active_provider": provider,
                        "operation": "atoms.query",
                        "result": result,
                    }),
                )
            } else {
                emit(
                    repo,
                    json!({
                        "schema_version": SCHEMA_VERSION,
                        "success": false,
                        "output_schema": { "$id": SCHEMA_ID },
                        "active_provider": provider,
                        "operation": "atoms.query",
                        "error": capsule_error_msg(&cap.body),
                        "result": result,
                    }),
                )
            }
        }
        Err(e) => emit(repo, fail_body(json!(provider), None, &e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ac1a_build_atoms_query_envelope() {
        let req = json!({
            "budget": {
                "max_results": 8,
                "trust_tier": "core_sovereign",
                "namespace": null,
                "domain": null,
                "collection": null,
                "status": null,
                "top_k": null,
                "max_tokens": null,
                "max_scan": null
            },
            "query_text": "hola",
            "query_embedding": null
        });
        let env = build_atoms_query_envelope(&req).expect("envelope");
        assert_eq!(env["request"]["operation"], "atoms.query");
        assert_eq!(env["request"]["repository_path"], ".");
        assert_eq!(env["request"]["budget"]["max_results"], 8);
        assert_eq!(env["request"]["query_text"], "hola");
    }

    #[test]
    fn ac1b_rejects_missing_json_flag() {
        let tmp = tempfile::tempdir().unwrap();
        let code = run(tmp.path(), &[]);
        assert_eq!(code, 1);
    }

    #[test]
    fn rejects_missing_trust_tier_without_invoke() {
        let req = json!({
            "budget": { "max_results": 3 }
        });
        let err = build_atoms_query_envelope(&req).expect_err("trust_tier");
        assert!(err.contains("trust_tier"), "{err}");
    }

    #[test]
    fn rejects_zero_max_results() {
        let req = json!({
            "budget": { "max_results": 0, "trust_tier": "core_sovereign" }
        });
        assert!(build_atoms_query_envelope(&req).is_err());
    }

    #[test]
    fn cargo_toml_has_no_store_deps() {
        let manifest = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"));
        for forbidden in ["lancedb", "arrow", "tokio"] {
            let hit = manifest.lines().any(|line| {
                let t = line.trim();
                !t.starts_with('#') && t.contains(forbidden)
            });
            assert!(!hit, "Cargo.toml de sddia-qa no debe declarar {forbidden}");
        }
    }

    #[test]
    fn ac4a_ssot_nonempty() {
        assert!(crate::capabilities_manifest::qa_command_slugs().contains(&"memory-query"));
        assert_eq!(SCHEMA_ID, "sddia.qa.memory-query.output/1.0.0");
        assert!(!SCHEMA_ID.is_empty());
    }

    #[test]
    fn ac5a_serialized_fixture_no_abs_host() {
        let body = json!({
            "schema_version": SCHEMA_VERSION,
            "success": true,
            "output_schema": { "$id": SCHEMA_ID },
            "active_provider": "lancedb-memory-adapter",
            "operation": "atoms.query",
            "result": { "hits": [], "store_rel": ".SddIA/vector_store/lancedb" }
        });
        let tmp = tempfile::tempdir().unwrap();
        let sanitized = sanitize_value(tmp.path(), body);
        let raw = serde_json::to_string(&sanitized).unwrap();
        assert!(!json_has_absolute_host_paths(&raw), "{raw}");
    }

    #[test]
    fn request_file_absolute_rejected() {
        let args = vec![
            "--json".into(),
            "--request-file".into(),
            "/tmp/abs.json".into(),
        ];
        let err = read_request(&args).expect_err("abs");
        assert!(err.contains("relativa"), "{err}");
    }

    #[test]
    fn module_has_no_lancedb_import_marker() {
        let src = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/memory_query.rs"));
        assert!(!src.lines().any(|l| {
            let t = l.trim();
            t.starts_with("use ") && t.contains("lancedb")
        }));
    }
}
