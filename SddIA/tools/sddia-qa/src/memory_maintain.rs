//! Canal 1: `sddia-qa memory-maintain --json` (PBI-MEM2-02 / AUT-306).
//! Delega compactación + import legado en el proveedor `memory.provider` (sin lógica Lance local).

use crate::repo_baseline_status::json_has_absolute_host_paths;
use crate::runtime_concurrency_status::sanitize_value;
use execute_process::engine::capsules::invoke_tool_capsule_json;
use execute_process::engine::memory_provider_resolve::{
    resolve_memory_tool_id, CAP_EVOLUTION_STORE,
};
use serde_json::{json, Value};
use std::path::Path;

pub const SCHEMA_ID: &str = "sddia.qa.memory-maintain.output/1.0.0";
pub const SCHEMA_VERSION: &str = "1.0.0";

const ACTION_COMPACT: &str = "compact_versions";
const ACTION_IMPORT: &str = "import_legacy";
const ACTION_REINDEX: &str = "reindex";
const OP_COMPACT: &str = "evolution.compact_versions";
const OP_IMPORT: &str = "evolution.import_legacy";
const OP_REINDEX: &str = "reindex";
const TABLE_ALL: &str = "all";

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

/// Normaliza `actions` (default sólo compact; dedupe; ambas → import luego compact).
pub fn normalize_actions(request: &Value) -> Result<Vec<&'static str>, String> {
    let Some(raw) = request.get("actions") else {
        return Ok(vec![ACTION_COMPACT]);
    };
    let arr = raw
        .as_array()
        .ok_or_else(|| "actions debe ser array".to_string())?;
    if arr.is_empty() {
        return Err("actions no puede estar vacío".into());
    }
    let mut out: Vec<&'static str> = Vec::new();
    for item in arr {
        let s = item
            .as_str()
            .ok_or_else(|| "cada action debe ser string".to_string())?;
        let mapped = match s {
            ACTION_COMPACT => ACTION_COMPACT,
            ACTION_IMPORT => ACTION_IMPORT,
            ACTION_REINDEX => ACTION_REINDEX,
            other => {
                return Err(format!(
                    "action desconocida: '{other}' (admitidas: compact_versions|import_legacy|reindex)"
                ));
            }
        };
        if !out.contains(&mapped) {
            out.push(mapped);
        }
    }
    if out.contains(&ACTION_IMPORT) && out.contains(&ACTION_COMPACT) {
        let import_idx = out.iter().position(|a| *a == ACTION_IMPORT).unwrap();
        let compact_idx = out.iter().position(|a| *a == ACTION_COMPACT).unwrap();
        if compact_idx < import_idx {
            out.swap(compact_idx, import_idx);
        }
    }
    Ok(out)
}

pub fn validate_dry_run(request: &Value) -> Result<bool, String> {
    match request.get("dry_run") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(v)) => Ok(*v),
        Some(_) => Err("dry_run debe ser bool".into()),
    }
}

/// `table` omitido en maintain → `all`. Inválido → fail-closed.
pub fn validate_table(request: &Value) -> Result<&'static str, String> {
    match request.get("table") {
        None | Some(Value::Null) => Ok(TABLE_ALL),
        Some(Value::String(s)) => match s.trim() {
            "" | "all" => Ok(TABLE_ALL),
            "evolution" => Ok("evolution"),
            "memory_atoms" => Ok("memory_atoms"),
            "thought_graph_collection" => Ok("thought_graph_collection"),
            other => Err(format!(
                "table desconocida: '{other}' (admitidas: evolution|memory_atoms|thought_graph_collection|all)"
            )),
        },
        Some(_) => Err("table debe ser string".into()),
    }
}

fn validate_legacy_json_rel(request: &Value) -> Result<Option<String>, String> {
    match request.get("legacy_json_rel") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                return Ok(None);
            }
            if is_absolute_host_path(t) {
                return Err("legacy_json_rel debe ser ruta relativa".into());
            }
            Ok(Some(t.to_string()))
        }
        Some(_) => Err("legacy_json_rel debe ser string o null".into()),
    }
}

fn build_action_envelope(
    action: &str,
    legacy_json_rel: Option<&str>,
    table: &str,
    dry_run: bool,
) -> Value {
    match action {
        ACTION_COMPACT => json!({
            "request": {
                "operation": OP_COMPACT,
                "repository_path": ".",
                "table": table,
            }
        }),
        ACTION_REINDEX => json!({
            "request": {
                "operation": OP_REINDEX,
                "repository_path": ".",
                "table": table,
                "dry_run": dry_run,
            }
        }),
        ACTION_IMPORT => {
            let mut req = json!({
                "operation": OP_IMPORT,
                "repository_path": ".",
            });
            if let Some(rel) = legacy_json_rel {
                if let Some(obj) = req.as_object_mut() {
                    obj.insert("legacy_json_rel".into(), json!(rel));
                }
            }
            json!({ "request": req })
        }
        _ => json!({ "request": { "operation": "unknown", "repository_path": "." } }),
    }
}

fn operation_for(action: &str) -> &'static str {
    match action {
        ACTION_COMPACT => OP_COMPACT,
        ACTION_IMPORT => OP_IMPORT,
        ACTION_REINDEX => OP_REINDEX,
        _ => "unknown",
    }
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
        eprintln!("DA2_HOST_PATH_VIOLATION en memory-maintain");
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
        "error": error,
        "actions": [],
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
        eprintln!("memory-maintain requiere --json");
        return 1;
    }

    let request = match read_request(args) {
        Ok(v) => v,
        Err(e) => {
            return emit(repo, fail_body(Value::Null, None, &e));
        }
    };

    let actions = match normalize_actions(&request) {
        Ok(a) => a,
        Err(e) => {
            return emit(repo, fail_body(Value::Null, None, &e));
        }
    };

    let legacy_rel = match validate_legacy_json_rel(&request) {
        Ok(v) => v,
        Err(e) => {
            return emit(repo, fail_body(Value::Null, None, &e));
        }
    };

    let table = match validate_table(&request) {
        Ok(v) => v,
        Err(e) => {
            return emit(repo, fail_body(Value::Null, None, &e));
        }
    };

    let dry_run = match validate_dry_run(&request) {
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

    let mut action_results: Vec<Value> = Vec::with_capacity(actions.len());
    let mut all_ok = true;

    for action in &actions {
        let op = operation_for(action);
        let envelope = build_action_envelope(action, legacy_rel.as_deref(), table, dry_run);
        match invoke_tool_capsule_json(repo, &tool_id, &envelope, false) {
            Ok(cap) => {
                let ok = capsule_ok(cap.exit_code, &cap.body);
                if !ok {
                    all_ok = false;
                }
                let result = cap
                    .body
                    .get("result")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let mut row = json!({
                    "action": action,
                    "operation": op,
                    "success": ok,
                    "result": result,
                });
                if !ok {
                    if let Some(obj) = row.as_object_mut() {
                        obj.insert("error".into(), json!(capsule_error_msg(&cap.body)));
                    }
                }
                action_results.push(row);
            }
            Err(e) => {
                all_ok = false;
                action_results.push(json!({
                    "action": action,
                    "operation": op,
                    "success": false,
                    "error": e,
                    "result": {},
                }));
            }
        }
    }

    emit(
        repo,
        json!({
            "schema_version": SCHEMA_VERSION,
            "success": all_ok,
            "output_schema": { "$id": SCHEMA_ID },
            "active_provider": provider,
            "actions": action_results,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ac2a_normalize_actions_default() {
        let req = json!({});
        let acts = normalize_actions(&req).expect("default");
        assert_eq!(acts, vec![ACTION_COMPACT]);
    }

    #[test]
    fn aut334_maintain_default_actions_compact_only() {
        let req = json!({});
        let acts = normalize_actions(&req).expect("default");
        assert_eq!(acts, vec![ACTION_COMPACT]);
        assert!(!acts.contains(&ACTION_IMPORT));
    }

    #[test]
    fn ac2a_normalize_actions_dedupe_preserves_order() {
        let req = json!({
            "actions": ["import_legacy", "compact_versions", "import_legacy"]
        });
        let acts = normalize_actions(&req).expect("dedupe");
        assert_eq!(acts, vec![ACTION_IMPORT, ACTION_COMPACT]);
    }

    #[test]
    fn aut334_maintain_both_actions_canonical_order() {
        let req = json!({
            "actions": ["compact_versions", "import_legacy"]
        });
        let acts = normalize_actions(&req).expect("both");
        assert_eq!(acts, vec![ACTION_IMPORT, ACTION_COMPACT]);
    }

    #[test]
    fn aut334_maintain_invalid_table_fail_closed() {
        let req = json!({ "table": "user_preferences" });
        let err = validate_table(&req).expect_err("invalid table");
        assert!(err.contains("table desconocida"), "{err}");
    }

    #[test]
    fn ac2b_unknown_action_err() {
        let req = json!({ "actions": ["vacuum"] });
        assert!(normalize_actions(&req).is_err());
    }

    #[test]
    fn ac2b_absolute_legacy_json_rel_err() {
        let req = json!({
            "actions": ["import_legacy"],
            "legacy_json_rel": "/tmp/legacy.json"
        });
        let err = validate_legacy_json_rel(&req).expect_err("abs");
        assert!(err.contains("relativa"), "{err}");
    }

    #[test]
    fn empty_actions_err() {
        let req = json!({ "actions": [] });
        assert!(normalize_actions(&req).is_err());
    }

    #[test]
    fn rejects_missing_json_flag() {
        let tmp = tempfile::tempdir().unwrap();
        let code = run(tmp.path(), &[]);
        assert_eq!(code, 1);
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
        assert!(crate::capabilities_manifest::qa_command_slugs().contains(&"memory-maintain"));
        assert_eq!(SCHEMA_ID, "sddia.qa.memory-maintain.output/1.0.0");
        assert!(!SCHEMA_ID.is_empty());
    }

    #[test]
    fn ac5a_serialized_fixture_no_abs_host() {
        let body = json!({
            "schema_version": SCHEMA_VERSION,
            "success": true,
            "output_schema": { "$id": SCHEMA_ID },
            "active_provider": "lancedb-memory-adapter",
            "actions": [{
                "action": "compact_versions",
                "operation": "evolution.compact_versions",
                "success": true,
                "result": { "table": "evolution", "compacted": true }
            }]
        });
        let tmp = tempfile::tempdir().unwrap();
        let sanitized = sanitize_value(tmp.path(), body);
        let raw = serde_json::to_string(&sanitized).unwrap();
        assert!(!json_has_absolute_host_paths(&raw), "{raw}");
    }

    #[test]
    fn build_envelopes_ops() {
        let compact = build_action_envelope(ACTION_COMPACT, None, TABLE_ALL, false);
        assert_eq!(compact["request"]["operation"], OP_COMPACT);
        assert_eq!(compact["request"]["repository_path"], ".");
        assert_eq!(compact["request"]["table"], TABLE_ALL);
        let import = build_action_envelope(ACTION_IMPORT, Some(".SddIA/vector_store/evolution"), TABLE_ALL, false);
        assert_eq!(import["request"]["operation"], OP_IMPORT);
        assert_eq!(
            import["request"]["legacy_json_rel"],
            ".SddIA/vector_store/evolution"
        );
    }

    #[test]
    fn aut334_maintain_propagates_table() {
        let req = json!({ "table": "memory_atoms" });
        let table = validate_table(&req).expect("table");
        assert_eq!(table, "memory_atoms");
        let compact = build_action_envelope(ACTION_COMPACT, None, table, false);
        assert_eq!(compact["request"]["table"], "memory_atoms");
        assert_eq!(compact["request"]["operation"], OP_COMPACT);
        let omitted = validate_table(&json!({})).expect("default table");
        assert_eq!(omitted, TABLE_ALL);
    }

    #[test]
    fn module_has_no_lancedb_import_marker() {
        let src = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/memory_maintain.rs"));
        assert!(!src.lines().any(|l| {
            let t = l.trim();
            t.starts_with("use ") && t.contains("lancedb")
        }));
    }

    #[test]
    fn ac3_normalize_actions_admits_reindex() {
        let req = json!({ "actions": ["reindex"] });
        let acts = normalize_actions(&req).expect("reindex admitido");
        assert_eq!(acts, vec!["reindex"]);
    }

    #[test]
    fn ac3_preferences_table_fail_closed() {
        let req = json!({ "table": "preferences" });
        let err = validate_table(&req).expect_err("preferences");
        assert!(err.contains("table desconocida"), "{err}");
    }

    #[test]
    fn ac3_reindex_envelope_propagates_table_and_dry_run() {
        let env = build_action_envelope(ACTION_REINDEX, None, TABLE_ALL, true);
        assert_eq!(env["request"]["operation"], OP_REINDEX);
        assert_eq!(env["request"]["repository_path"], ".");
        assert_eq!(env["request"]["table"], TABLE_ALL);
        assert_eq!(env["request"]["dry_run"], true);
        let omitted = validate_table(&json!({})).expect("default table");
        assert_eq!(omitted, TABLE_ALL);
        assert!(!validate_dry_run(&json!({})).unwrap());
        assert!(validate_dry_run(&json!({"dry_run": "yes"})).is_err());
    }

    #[test]
    fn ac3_reindex_keeps_first_appearance_with_import_compact_rule() {
        let req = json!({
            "actions": ["reindex", "compact_versions", "import_legacy"]
        });
        let acts = normalize_actions(&req).expect("mixed");
        assert_eq!(acts, vec![ACTION_REINDEX, ACTION_IMPORT, ACTION_COMPACT]);
    }
}
