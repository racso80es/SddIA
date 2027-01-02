//! Canal 1 RO `llm-runtime-status --json` (AUT-380).
//! Proyección de matriz LLM y disponibilidad pasiva de proveedores; 0 tokens LLM.

use crate::repo_baseline_status::json_has_absolute_host_paths;
use execute_process::core::parser::load_frontmatter_yaml;
use execute_process::core::resolver::process_search_roots;
use execute_process::engine::agent_runtime::{
    allowed_agent_runtime_roles, is_configured_for, local_runtime_config_path,
};
use sddia_aduana::{
    parse_quota_policy, resolve_llm_runtime, EffortLevel, LlmResolveError, LlmResolveQuery,
    LlmRuntimeResolution, LlmSchemaKind, QuotaPolicy,
};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};
use std::env;
use std::fs;
use std::path::Path;

pub const SCHEMA_ID: &str = "sddia.qa.llm-runtime-status.output/1.0.0";
const SCHEMA_VERSION: &str = "1.0.0";

const PROFILES: &[&str] = &["execution", "audit", "reasoning"];
const DEEP_AUDIT_PROCESSES: &[&str] = &["wave-zero-probe", "system-deep-audit"];

fn env_truthy(key: &str) -> bool {
    env::var(key)
        .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

fn rel_posix(repo: &Path, abs: &Path) -> Option<String> {
    let rel = abs.strip_prefix(repo).ok()?.to_string_lossy().replace('\\', "/");
    if json_has_absolute_host_paths(&rel) {
        return None;
    }
    Some(rel)
}

fn load_runtime_value(repo: &Path) -> (bool, Option<String>, Value) {
    let path = local_runtime_config_path(repo);
    let rel = rel_posix(repo, &path);
    if !path.is_file() {
        return (false, rel, json!({}));
    }
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => return (false, rel, json!({})),
    };
    let val: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return (false, rel, json!({})),
    };
    (true, rel, val)
}

fn runtime_schema_token(cfg: &Value) -> String {
    match cfg.get("schema_version").and_then(|v| v.as_str()) {
        Some(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => "1.0.0".into(),
    }
}

fn effort_str(e: Option<EffortLevel>) -> Option<&'static str> {
    e.map(EffortLevel::as_str)
}

fn schema_token(res: &LlmRuntimeResolution) -> &'static str {
    match res.schema {
        LlmSchemaKind::V1 => "1.0.0",
        LlmSchemaKind::V2 => "2.0.0",
    }
}

fn quota_json(q: &QuotaPolicy) -> Value {
    match q {
        QuotaPolicy::FailClosed => json!({ "mode": "fail_closed" }),
        QuotaPolicy::Fallback { provider, model } => json!({
            "mode": "fallback",
            "provider": provider,
            "model": model,
        }),
    }
}

fn resolution_json(res: &LlmRuntimeResolution) -> Value {
    json!({
        "schema": schema_token(res),
        "provider_id": res.provider_id,
        "model": res.model,
        "effort": effort_str(res.effort),
        "model_slot": res.model_slot,
        "matched_level": res.matched_level,
        "quota": quota_json(&res.quota),
    })
}

fn resolve_err_json(err: &LlmResolveError) -> Value {
    json!({
        "code": err.code,
        "message": err.message,
    })
}

fn active_provider_env() -> Option<String> {
    env::var("SDDIA_LLM_ACTIVE_PROVIDER")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn provider_command_configured(provider_id: &str, block: Option<&Value>) -> bool {
    let explicit = block
        .and_then(|p| p.get("command"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .is_some_and(|s| !s.is_empty());
    if explicit {
        return true;
    }
    if provider_id == "cursor" {
        return env::var("SDDIA_AGENT_RUNTIME_COMMAND")
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);
    }
    false
}

fn provider_endpoint_configured(block: Option<&Value>) -> bool {
    block
        .and_then(|p| p.get("endpoint"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .is_some_and(|s| !s.is_empty())
        || env::var("SDDIA_LOCAL_LLM_ENDPOINT")
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false)
}

fn transport_mode(provider_id: &str, block: Option<&Value>) -> &'static str {
    if let Some(tm) = block
        .and_then(|p| p.get("transport_mode"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return match tm {
            "headless_cli" => "headless_cli",
            "interactive_relay" => "interactive_relay",
            "headless_api" => "headless_api",
            _ => "unknown",
        };
    }
    match provider_id {
        "antigravity" => "interactive_relay",
        "local-llm" => "headless_api",
        _ => "headless_cli",
    }
}

fn effective_transport_mode(provider_id: &str, block: Option<&Value>, cmd: bool) -> &'static str {
    let base = transport_mode(provider_id, block);
    match base {
        "interactive_relay" if cmd => "headless_cli",
        "headless_api" if cmd => "headless_cli",
        other => other,
    }
}

fn list_process_names(repo: &Path) -> Vec<String> {
    let Ok(roots) = process_search_roots(repo) else {
        return Vec::new();
    };
    let mut seen = BTreeSet::new();
    let mut names = Vec::new();
    for root in roots {
        if !root.is_dir() {
            continue;
        }
        let Ok(rd) = fs::read_dir(&root) else {
            continue;
        };
        let mut files: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        files.sort();
        for path in files {
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            if stem.is_empty() || stem == "index" || stem == "process-contract" {
                continue;
            }
            let Ok(fm) = load_frontmatter_yaml(&path) else {
                continue;
            };
            let name = fm
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.contains('/') && !s.contains('\\'))
                .unwrap_or(stem)
                .to_string();
            if seen.insert(name.clone()) {
                names.push(name);
            }
        }
    }
    names.sort();
    names
}

fn projection_key(process: &str, agents: &[String], profile: &str) -> String {
    format!("{process}\0{profile}\0{}", agents.join(","))
}

fn push_projection(
    out: &mut Vec<Value>,
    seen: &mut BTreeSet<String>,
    cfg: &Value,
    process: &str,
    agents: &[String],
    profile: &str,
) {
    let key = projection_key(process, agents, profile);
    if !seen.insert(key) {
        return;
    }
    let active_env = active_provider_env();
    let query = LlmResolveQuery {
        process_name: process,
        agent_ids: agents,
        thinking_profile: profile,
        active_provider_env: active_env.as_deref(),
    };
    let row = match resolve_llm_runtime(cfg, &query) {
        Ok(res) => json!({
            "process": process,
            "agent_ids": agents,
            "thinking_profile": profile,
            "resolution": resolution_json(&res),
            "error": Value::Null,
        }),
        Err(err) => json!({
            "process": process,
            "agent_ids": agents,
            "thinking_profile": profile,
            "resolution": Value::Null,
            "error": resolve_err_json(&err),
        }),
    };
    out.push(row);
}

fn build_providers(cfg: &Value, allowed: &HashSet<String>) -> Vec<Value> {
    let mut ids: BTreeSet<String> = allowed.iter().cloned().collect();
    if let Some(obj) = cfg.get("providers").and_then(|v| v.as_object()) {
        for k in obj.keys() {
            ids.insert(k.clone());
        }
    }
    if let Some(ap) = cfg.get("active_provider").and_then(|v| v.as_str()) {
        let t = ap.trim();
        if !t.is_empty() {
            ids.insert(t.to_string());
        }
    }
    let mut rows = Vec::new();
    for id in ids {
        let block = cfg.get("providers").and_then(|p| p.get(&id));
        let cmd = provider_command_configured(&id, block);
        let endpoint = provider_endpoint_configured(block);
        let enabled = allowed.contains(&id);
        let tm = effective_transport_mode(&id, block, cmd);
        let availability = match (enabled, tm, cmd, endpoint) {
            (false, _, _, _) => "binding_missing",
            (_, "headless_cli", true, _) => "headless_ready",
            (_, "headless_api", _, true) => "headless_ready",
            (_, "interactive_relay", _, _) => "relay",
            (_, "headless_api", _, false) => "endpoint_missing",
            (_, "headless_cli", false, _) => "command_missing",
            _ => "unknown",
        };
        rows.push(json!({
            "provider_id": id,
            "enabled_in_bindings": enabled,
            "transport_mode": tm,
            "command_configured": cmd,
            "endpoint_configured": endpoint,
            "availability": availability,
        }));
    }
    rows
}

pub fn collect_report(repo: &Path) -> Value {
    let (present, config_rel, cfg) = load_runtime_value(repo);
    let allowed = allowed_agent_runtime_roles(repo);
    let on_quota = cfg
        .get("on_quota_exceeded")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("fail_closed");
    let quota_top = parse_quota_policy(&cfg, cfg.get("active_provider").and_then(|v| v.as_str()))
        .map(|q| quota_json(&q))
        .unwrap_or_else(|e| resolve_err_json(&e));

    let mut projections = Vec::new();
    let mut seen = BTreeSet::new();
    let agents: Vec<String> = {
        let mut v: Vec<_> = allowed.iter().cloned().collect();
        v.sort();
        if v.is_empty() {
            vec!["tekton".into()]
        } else {
            vec![v[0].clone()]
        }
    };

    for profile in PROFILES {
        push_projection(
            &mut projections,
            &mut seen,
            &cfg,
            "feature",
            &agents,
            profile,
        );
    }

    if let Some(bp) = cfg.get("by_process").and_then(|v| v.as_object()) {
        let mut keys: Vec<_> = bp.keys().map(|k| k.as_str()).collect();
        keys.sort_unstable();
        for process in keys {
            for profile in PROFILES {
                push_projection(
                    &mut projections,
                    &mut seen,
                    &cfg,
                    process,
                    &[],
                    profile,
                );
            }
        }
    }

    for process in DEEP_AUDIT_PROCESSES {
        push_projection(
            &mut projections,
            &mut seen,
            &cfg,
            process,
            &agents,
            "reasoning",
        );
    }

    let sovereign = list_process_names(repo);
    for process in sovereign.iter().take(8) {
        push_projection(
            &mut projections,
            &mut seen,
            &cfg,
            process,
            &agents,
            "execution",
        );
    }

    let providers = build_providers(&cfg, &allowed);
    let inputs = json!({});

    json!({
        "schema_version": SCHEMA_VERSION,
        "success": true,
        "error": null,
        "output_schema": { "$id": SCHEMA_ID },
        "config": {
            "present": present,
            "config_rel": config_rel,
            "runtime_schema_version": if present {
                Value::String(runtime_schema_token(&cfg))
            } else {
                Value::Null
            },
            "on_quota_exceeded": on_quota,
            "unattended_policy": cfg.get("unattended_policy").cloned().unwrap_or(Value::Null),
            "active_provider": cfg.get("active_provider").cloned().unwrap_or(Value::Null),
            "quota_policy": quota_top,
        },
        "agent_runtime": {
            "relay_ide_active": env_truthy("SDDIA_AGENT_RELAY_IDE"),
            "global_cli_configured": env::var("SDDIA_AGENT_RUNTIME_COMMAND")
                .map(|v| !v.trim().is_empty())
                .unwrap_or(false),
            "configured_for_invocation": is_configured_for(repo, &inputs),
        },
        "providers": providers,
        "projections": projections,
    })
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    if !args.iter().any(|a| a == "--json") {
        eprintln!("llm-runtime-status requiere --json");
        return 1;
    }
    let body = collect_report(repo);
    let raw = serde_json::to_string(&body).unwrap_or_else(|_| "{}".into());
    if json_has_absolute_host_paths(&raw) {
        eprintln!("da2_reject");
        return 1;
    }
    println!("{raw}");
    if body.get("success").and_then(|v| v.as_bool()) == Some(true) {
        0
    } else {
        1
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
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        let bindings = ws.join("SddIA/core/capability-bindings.md");
        if bindings.is_file() {
            fs::copy(bindings, repo.join("SddIA/core/capability-bindings.md")).unwrap();
        }
    }

    fn write_runtime(repo: &Path, body: &str) {
        let cfg = load_paths_config(repo).unwrap();
        let rel = cfg
            .pointer("/instance/llm_runtime_local")
            .and_then(|v| v.as_str())
            .unwrap_or(".SddIA/llm-runtime.local.json");
        let path = repo.join(rel.trim_start_matches("./"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    #[test]
    fn aut380_v1_matrix_without_schema_version() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        seed_cumulo(repo);
        write_runtime(
            repo,
            r#"{"active_provider":"cursor","providers":{"cursor":{"models":{"execution":"e-1"}}}}"#,
        );
        let body = collect_report(repo);
        assert_eq!(body["success"], true);
        assert_eq!(body["config"]["runtime_schema_version"], "1.0.0");
        let rows = body["projections"].as_array().unwrap();
        assert!(!rows.is_empty());
        let feature_exec = rows
            .iter()
            .find(|r| r["process"] == "feature" && r["thinking_profile"] == "execution")
            .expect("feature/execution");
        assert!(feature_exec["error"].is_null());
        let res = &feature_exec["resolution"];
        assert_eq!(res["schema"], "1.0.0");
        assert_eq!(res["provider_id"], "cursor");
    }

    #[test]
    fn aut380_v2_multi_provider_matrix() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        seed_cumulo(repo);
        write_runtime(
            repo,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../.SddIA/llm-runtime.example.json"
            )),
        );
        let body = collect_report(repo);
        assert_eq!(body["config"]["runtime_schema_version"], "2.0.0");
        let providers = body["providers"].as_array().unwrap();
        assert!(providers.len() >= 3);
        let audit = body["projections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["thinking_profile"] == "audit" && r["process"] == "feature")
            .unwrap();
        assert_eq!(audit["resolution"]["matched_level"], "by_profile");
        assert_eq!(audit["resolution"]["effort"], "medium");
    }

    #[test]
    fn aut380_da2_rejects_absolute_paths_in_config() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        seed_cumulo(repo);
        write_runtime(
            repo,
            r#"{"schema_version":"2.0.0","active_provider":"cursor","providers":{"cursor":{"command":"/tmp/evil-bin","models":{"execution":"e"}}}}"#,
        );
        let body = collect_report(repo);
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
        assert!(!raw.contains("/tmp/evil-bin"));
        let cursor = body["providers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["provider_id"] == "cursor")
            .unwrap();
        assert_eq!(cursor["command_configured"], true);
    }

    #[test]
    fn aut380_output_has_no_secret_values() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        seed_cumulo(repo);
        const SECRET: &str = "SYNTH_GEMINI_SECRET_AUT380_X9";
        write_runtime(
            repo,
            &format!(
                r#"{{
                  "schema_version":"2.0.0",
                  "active_provider":"cursor",
                  "providers":{{"cursor":{{"api_key":"{SECRET}","models":{{"execution":"e"}}}}}}
                }}"#
            ),
        );
        let body = collect_report(repo);
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!raw.contains(SECRET));
        assert_eq!(body["output_schema"]["$id"], SCHEMA_ID);
    }

    #[test]
    fn aut380_manifest_slug_registered() {
        assert!(
            crate::capabilities_manifest::qa_command_slugs().contains(&"llm-runtime-status")
        );
    }
}