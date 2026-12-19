//! Configuración saneada (`sanitized-config --json`) — AUT-293.
//! Matriz estática write_only / forbidden / readable_mutable; fail-closed DA-2.

use crate::repo_baseline_status::json_has_absolute_host_paths;
use execute_process::core::env::load_hierarchical_env_merged;
use execute_process::core::paths::load_paths_config;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process;

const SCHEMA_ID: &str = "sddia.qa.sanitized-config.output/1.0.0";
const SCHEMA_VERSION: &str = "1.0.0";

const WRITE_ONLY: &[&str] = &[
    "GEMINI_API_KEY",
    "CURSOR_API_KEY",
    "CURSOR_AUTH_TOKEN",
    "GROK_BUILD_API_KEY",
    "OPENAI_API_KEY",
    "ANTHROPIC_API_KEY",
];

const FORBIDDEN_EXACT: &[&str] = &[
    "SDDIA_AGY_ALLOW_SKIP_PERMISSIONS",
    "SDDIA_AGENT_RUNTIME_COMMAND",
    "SDDIA_AGENT_RUNTIME_CLI",
    "SDDIA_LLM_CLI_COMMAND",
    "SDDIA_LLM_INFER_COMMAND",
    "SDDIA_LLM_CHAT_COMMAND",
    "SDDIA_CURSOR_VSCDB",
    "SDDIA_CURSOR_SQLITE_WRITE",
];

const READABLE_ENV: &[&str] = &[
    "SDDIA_LLM_ACTIVE_PROVIDER",
    "SDDIA_GEMINI_THINKING_LEVEL",
    "SDDIA_GEMINI_HTTP_TIMEOUT_SECS",
    "SDDIA_AGENT_RUNTIME_TIMEOUT_SECS",
];

const PROFILE_KEYS: &[&str] = &["llm_runtime_local", "llm_registry"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyClass {
    WriteOnly,
    Forbidden,
    ReadableMutable,
}

#[derive(Debug)]
pub struct TypedError {
    pub code: &'static str,
    pub message: &'static str,
    pub class: KeyClass,
    pub key: String,
    pub op: &'static str,
}

impl TypedError {
    fn forbidden(key: impl Into<String>, code: &'static str) -> Self {
        Self {
            code,
            message: "key rejected by matrix",
            class: KeyClass::Forbidden,
            key: key.into(),
            op: "",
        }
    }

    fn invalid_args(msg: &'static str) -> Self {
        Self {
            code: "invalid_args",
            message: msg,
            class: KeyClass::Forbidden,
            key: String::new(),
            op: "",
        }
    }

    fn vault_io(msg: &'static str) -> Self {
        Self {
            code: "vault_io",
            message: msg,
            class: KeyClass::ReadableMutable,
            key: String::new(),
            op: "",
        }
    }

    fn da2() -> Self {
        Self {
            code: "da2_reject",
            message: "output contains host-absolute paths",
            class: KeyClass::Forbidden,
            key: String::new(),
            op: "",
        }
    }
}

pub fn classify_key(key: &str) -> KeyClass {
    if WRITE_ONLY.contains(&key) {
        return KeyClass::WriteOnly;
    }
    if FORBIDDEN_EXACT.contains(&key) || key.starts_with("SDDIA_LAB_") {
        return KeyClass::Forbidden;
    }
    if READABLE_ENV.contains(&key) || PROFILE_KEYS.contains(&key) {
        return KeyClass::ReadableMutable;
    }
    KeyClass::Forbidden
}

fn class_label(c: KeyClass) -> &'static str {
    match c {
        KeyClass::WriteOnly => "write_only",
        KeyClass::Forbidden => "forbidden",
        KeyClass::ReadableMutable => "readable_mutable",
    }
}

fn error_code_for_forbidden(key: &str, class: KeyClass) -> &'static str {
    if class != KeyClass::Forbidden {
        return "forbidden_key";
    }
    if FORBIDDEN_EXACT.contains(&key) || key.starts_with("SDDIA_LAB_") {
        "forbidden_key"
    } else {
        "unknown_key"
    }
}

fn env_hierarchy_paths() -> (&'static str, &'static str) {
    (".dev/.env", ".SddIA/.dev/.env")
}

fn instance_env_path(repo: &Path) -> PathBuf {
    let (_, inst) = env_hierarchy_paths();
    repo.join(inst)
}

fn load_vault_merged(repo: &Path) -> Result<HashMap<String, String>, TypedError> {
    load_hierarchical_env_merged(repo).map_err(|_| TypedError::vault_io("vault read failed"))
}

fn write_only_status(
    key: &str,
    merged: &HashMap<String, String>,
) -> (bool, &'static str) {
    let in_env = env::var(key).map(|v| !v.is_empty()).unwrap_or(false);
    let in_vault = merged
        .get(key)
        .map(|v| !v.is_empty())
        .unwrap_or(false);
    let configured = in_env || in_vault;
    let source = if in_env {
        "env"
    } else if in_vault {
        "vault"
    } else {
        "none"
    };
    (configured, source)
}

fn sanitize_scalar(raw: &str) -> Result<Value, TypedError> {
    let v = json!(raw);
    let ser = serde_json::to_string(&v).map_err(|_| TypedError::da2())?;
    if json_has_absolute_host_paths(&ser) {
        return Err(TypedError::da2());
    }
    Ok(v)
}

fn read_profile(repo: &Path, rel: &str) -> Result<Value, TypedError> {
    let path = repo.join(rel);
    if !path.is_file() {
        return Ok(json!({}));
    }
    let text = fs::read_to_string(&path).map_err(|_| TypedError::vault_io("profile read failed"))?;
    if json_has_absolute_host_paths(&text) {
        return Err(TypedError::da2());
    }
    let v: Value =
        serde_json::from_str(&text).map_err(|_| TypedError::vault_io("profile parse failed"))?;
    let raw = serde_json::to_string(&v).map_err(|_| TypedError::da2())?;
    if json_has_absolute_host_paths(&raw) {
        return Err(TypedError::da2());
    }
    Ok(v)
}

fn profile_rel(repo: &Path, pointer: &str) -> Result<String, TypedError> {
    let cfg = load_paths_config(repo).map_err(|_| TypedError::vault_io("cumulo paths unreadable"))?;
    cfg.pointer(pointer)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| TypedError::vault_io("missing path key in cumulo"))
}

fn readable_env_value(key: &str, merged: &HashMap<String, String>) -> Result<Value, TypedError> {
    if let Ok(v) = env::var(key) {
        if v.is_empty() {
            return Ok(Value::Null);
        }
        return sanitize_scalar(&v);
    }
    if let Some(v) = merged.get(key) {
        if v.is_empty() {
            return Ok(Value::Null);
        }
        return sanitize_scalar(v);
    }
    Ok(Value::Null)
}

pub fn collect_snapshot(repo: &Path) -> Result<Value, TypedError> {
    let merged = load_vault_merged(repo)?;
    let mut write_only = BTreeMap::new();
    for key in WRITE_ONLY {
        let (configured, source) = write_only_status(key, &merged);
        write_only.insert(
            (*key).to_string(),
            json!({ "configured": configured, "source": source }),
        );
    }
    let mut readable = BTreeMap::new();
    for key in READABLE_ENV {
        readable.insert((*key).to_string(), readable_env_value(key, &merged)?);
    }
    let runtime_rel = profile_rel(repo, "/instance/llm_runtime_local")?;
    let registry_rel = profile_rel(repo, "/instance/llm_registry")?;
    readable.insert(
        "llm_runtime_local".to_string(),
        read_profile(repo, &runtime_rel)?,
    );
    readable.insert(
        "llm_registry".to_string(),
        read_profile(repo, &registry_rel)?,
    );
    Ok(json!({
        "schema_version": SCHEMA_VERSION,
        "success": true,
        "error": null,
        "output_schema": { "$id": SCHEMA_ID },
        "write_only": write_only,
        "readable_mutable": readable,
    }))
}

pub fn collect_get(repo: &Path, key: &str) -> Result<Value, TypedError> {
    let class = classify_key(key);
    let mut err = TypedError::forbidden(key, "");
    err.op = "get";
    match class {
        KeyClass::Forbidden => {
            err.code = error_code_for_forbidden(key, class);
            Err(err)
        }
        KeyClass::WriteOnly => {
            let merged = load_vault_merged(repo)?;
            let (configured, source) = write_only_status(key, &merged);
            Ok(json!({
                "schema_version": SCHEMA_VERSION,
                "success": true,
                "error": null,
                "output_schema": { "$id": SCHEMA_ID },
                "op": "get",
                "key": key,
                "class": class_label(class),
                "configured": configured,
                "source": source,
            }))
        }
        KeyClass::ReadableMutable => {
            if PROFILE_KEYS.contains(&key) {
                let rel = match key {
                    "llm_runtime_local" => profile_rel(repo, "/instance/llm_runtime_local")?,
                    "llm_registry" => profile_rel(repo, "/instance/llm_registry")?,
                    _ => return Err(TypedError::invalid_args("invalid profile key")),
                };
                let value = read_profile(repo, &rel)?;
                return Ok(json!({
                    "schema_version": SCHEMA_VERSION,
                    "success": true,
                    "error": null,
                    "output_schema": { "$id": SCHEMA_ID },
                    "op": "get",
                    "key": key,
                    "class": class_label(class),
                    "value": value,
                }));
            }
            let merged = load_vault_merged(repo)?;
            let value = readable_env_value(key, &merged)?;
            Ok(json!({
                "schema_version": SCHEMA_VERSION,
                "success": true,
                "error": null,
                "output_schema": { "$id": SCHEMA_ID },
                "op": "get",
                "key": key,
                "class": class_label(class),
                "value": value,
            }))
        }
    }
}

fn upsert_instance_env(repo: &Path, key: &str, value: &str) -> Result<(), TypedError> {
    let path = instance_env_path(repo);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| TypedError::vault_io("vault mkdir failed"))?;
    }
    let mut lines: Vec<String> = if path.is_file() {
        fs::read_to_string(&path)
            .map_err(|_| TypedError::vault_io("vault read failed"))?
            .lines()
            .map(|l| l.to_string())
            .collect()
    } else {
        Vec::new()
    };
    let mut replaced = false;
    let prefix = format!("{key}=");
    for line in lines.iter_mut() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with(&prefix) || t.starts_with(&format!("export {prefix}")) {
            *line = format!("{key}={value}");
            replaced = true;
            break;
        }
    }
    if !replaced {
        lines.push(format!("{key}={value}"));
    }
    let mut f = fs::File::create(&path).map_err(|_| TypedError::vault_io("vault write failed"))?;
    for line in &lines {
        writeln!(f, "{line}").map_err(|_| TypedError::vault_io("vault write failed"))?;
    }
    Ok(())
}

pub fn collect_set(repo: &Path, key: &str, value: &str) -> Result<Value, TypedError> {
    let class = classify_key(key);
    let mut base_err = TypedError::forbidden(key, "");
    base_err.op = "set";
    match class {
        KeyClass::Forbidden => {
            base_err.code = error_code_for_forbidden(key, class);
            Err(base_err)
        }
        KeyClass::ReadableMutable if PROFILE_KEYS.contains(&key) => Err(TypedError {
            code: "invalid_args",
            message: "profile keys are read-only in v1",
            class: KeyClass::ReadableMutable,
            key: key.to_string(),
            op: "set",
        }),
        KeyClass::WriteOnly | KeyClass::ReadableMutable => {
            if value.is_empty() {
                return Err(TypedError::invalid_args("--set requires non-empty --value"));
            }
            let ser = sanitize_scalar(value)?;
            if class == KeyClass::ReadableMutable {
                let _ = ser;
            }
            upsert_instance_env(repo, key, value)?;
            if class == KeyClass::WriteOnly {
                return Ok(json!({
                    "schema_version": SCHEMA_VERSION,
                    "success": true,
                    "error": null,
                    "output_schema": { "$id": SCHEMA_ID },
                    "op": "set",
                    "key": key,
                    "class": class_label(class),
                    "configured": true,
                    "source": "vault",
                }));
            }
            Ok(json!({
                "schema_version": SCHEMA_VERSION,
                "success": true,
                "error": null,
                "output_schema": { "$id": SCHEMA_ID },
                "op": "set",
                "key": key,
                "class": class_label(class),
                "value": value,
            }))
        }
    }
}

fn emit_error(err: TypedError) -> ! {
    let class = if err.key.is_empty() {
        "forbidden"
    } else {
        class_label(err.class)
    };
    let body = if err.key.is_empty() {
        json!({
            "schema_version": SCHEMA_VERSION,
            "success": false,
            "error": { "code": err.code, "message": err.message },
            "output_schema": { "$id": SCHEMA_ID },
        })
    } else {
        json!({
            "schema_version": SCHEMA_VERSION,
            "success": false,
            "error": { "code": err.code, "message": err.message },
            "output_schema": { "$id": SCHEMA_ID },
            "op": err.op,
            "key": err.key,
            "class": class,
        })
    };
    let raw = serde_json::to_string(&body).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        eprintln!("da2_reject");
        process::exit(1);
    }
    println!("{raw}");
    process::exit(1);
}

fn emit_ok(value: Value) -> i32 {
    let raw = serde_json::to_string(&value).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        emit_error(TypedError::da2());
    }
    println!("{raw}");
    0
}

#[allow(clippy::type_complexity)]
fn parse_args(args: &[String]) -> Result<(bool, Option<String>, Option<(String, String)>), TypedError> {
    if !args.iter().any(|a| a == "--json") {
        return Err(TypedError::invalid_args("sanitized-config requires --json"));
    }
    let get_key = args
        .iter()
        .position(|a| a == "--get")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let set_key = args
        .iter()
        .position(|a| a == "--set")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let set_val = args
        .iter()
        .position(|a| a == "--value")
        .and_then(|i| args.get(i + 1))
        .cloned();
    if get_key.is_some() && set_key.is_some() {
        return Err(TypedError::invalid_args("--get and --set are mutually exclusive"));
    }
    if set_key.is_some() && set_val.is_none() {
        return Err(TypedError::invalid_args("--set requires --value"));
    }
    Ok((true, get_key, set_key.zip(set_val)))
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    let parsed = match parse_args(args) {
        Ok(p) => p,
        Err(e) => emit_error(e),
    };
    let (_json, get_key, set_pair) = parsed;
    if let Some(key) = get_key {
        match collect_get(repo, &key) {
            Ok(v) => return emit_ok(v),
            Err(e) => emit_error(e),
        }
    }
    if let Some((key, value)) = set_pair {
        match collect_set(repo, &key, &value) {
            Ok(v) => return emit_ok(v),
            Err(e) => emit_error(e),
        }
    }
    match collect_snapshot(repo) {
        Ok(v) => emit_ok(v),
        Err(e) => emit_error(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use execute_process::core::paths::load_paths_config;
    use std::fs;
    use tempfile::TempDir;

    fn seed_cumulo(repo: &Path) {
        let ws = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("workspace root");
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::copy(
            ws.join("SddIA/core/cumulo.paths.json"),
            repo.join("SddIA/core/cumulo.paths.json"),
        )
        .unwrap();
    }

    fn vault_dirs(repo: &Path) {
        fs::create_dir_all(repo.join(".dev")).unwrap();
        fs::create_dir_all(repo.join(".SddIA/.dev")).unwrap();
    }

    #[test]
    fn aut293_snapshot_hides_write_only_secrets() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        seed_cumulo(root);
        vault_dirs(root);
        const SECRET: &str = "SYNTH_GEMINI_SECRET_AUT293_X9";
        fs::write(
            root.join(".SddIA/.dev/.env"),
            format!("GEMINI_API_KEY={SECRET}\nSDDIA_LLM_ACTIVE_PROVIDER=synthetic\n"),
        )
        .unwrap();
        let snap = collect_snapshot(root).unwrap();
        let raw = serde_json::to_string(&snap).unwrap();
        assert!(!raw.contains(SECRET));
        assert_eq!(
            snap["write_only"]["GEMINI_API_KEY"]["configured"],
            true
        );
        let wo = snap["write_only"]["GEMINI_API_KEY"].as_object().unwrap();
        assert!(wo.get("source").is_some());
        assert!(wo.get("configured").is_some());
        assert!(snap["write_only"]["GEMINI_API_KEY"].get("value").is_none());
        assert!(!raw.contains("SDDIA_LAB_SIMULATE_IOTA"));
    }

    #[test]
    fn aut293_forbidden_prefix_lab_fail_closed() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        seed_cumulo(root);
        vault_dirs(root);
        let err = collect_get(root, "SDDIA_LAB_SIMULATE_IOTA").unwrap_err();
        assert_eq!(err.code, "forbidden_key");
        assert_eq!(err.class, KeyClass::Forbidden);
    }

    #[test]
    fn aut293_unknown_key_fail_closed() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        seed_cumulo(root);
        vault_dirs(root);
        let err = collect_get(root, "CLAVE_NO_LISTADA_AUT293").unwrap_err();
        assert_eq!(err.code, "unknown_key");
        assert_eq!(err.class, KeyClass::Forbidden);
    }

    #[test]
    fn aut293_readable_mutable_roundtrip_tempfile() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        seed_cumulo(root);
        vault_dirs(root);
        collect_set(root, "SDDIA_LLM_ACTIVE_PROVIDER", "synthetic-roundtrip")
            .unwrap();
        let got = collect_get(root, "SDDIA_LLM_ACTIVE_PROVIDER").unwrap();
        assert_eq!(got["value"], "synthetic-roundtrip");
    }

    #[test]
    fn aut293_json_has_no_absolute_host_paths() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        seed_cumulo(root);
        vault_dirs(root);
        fs::write(
            root.join(".SddIA/.dev/.env"),
            "SDDIA_LLM_ACTIVE_PROVIDER=ok\n",
        )
        .unwrap();
        let snap = collect_snapshot(root).unwrap();
        let raw = serde_json::to_string(&snap).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut293_no_shell_in_loader_path() {
        let src = include_str!("sanitized_config.rs");
        let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert!(!prod.contains("Command::new(\"sh\")"));
        assert!(!prod.contains("Command::new(\"bash\")"));
        assert!(!prod.contains("emit_shell_env("));
        assert!(!prod.contains("load_hierarchical_env("));
        assert!(!prod.contains("apply_env("));
    }

    #[test]
    fn aut293_env_hierarchy_matches_cumulo() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        seed_cumulo(root);
        let cfg = load_paths_config(root).unwrap();
        let g = cfg
            .pointer("/env_hierarchy/global")
            .and_then(|v| v.as_str())
            .unwrap();
        let i = cfg
            .pointer("/env_hierarchy/instance")
            .and_then(|v| v.as_str())
            .unwrap();
        let (eg, ei) = env_hierarchy_paths();
        assert_eq!(g, eg);
        assert_eq!(i, ei);
    }
}