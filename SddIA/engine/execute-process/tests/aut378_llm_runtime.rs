//! Vacunas AUT-378 (matriz LLM 2.0.0) — integración execute-process.

use execute_process::engine::agent_runtime::{
    invoke_agent_phase, switch_llm_provider, AgentRuntimeDiFactory, ERR_PROVIDER_TIMEOUT,
    ThinkingProfile,
};
use serde_json::{json, Value};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

fn mock_script(dir: &Path, body: &str) -> PathBuf {
    let p = dir.join(format!("mock-{}.sh", uuid::Uuid::new_v4()));
    fs::write(&p, body).unwrap();
    let mut perms = fs::metadata(&p).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&p, perms).unwrap();
    p
}

fn seed_runtime_config(dir: &Path, cfg: &Value) {
    fs::create_dir_all(dir.join(".SddIA")).unwrap();
    fs::write(
        dir.join(".SddIA/llm-runtime.local.json"),
        serde_json::to_string_pretty(cfg).unwrap(),
    )
    .unwrap();
}

#[test]
fn aut378_factory_uses_matrix_not_only_active_provider() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = json!({
        "schema_version": "2.0.0",
        "active_provider": "cursor",
        "providers": {
            "cursor": { "models": { "reasoning": "rc" } },
            "antigravity": { "models": { "reasoning": "ra" } }
        },
        "by_agent": { "dedalo": { "provider": "antigravity" } }
    });
    seed_runtime_config(dir.path(), &cfg);
    let agents = vec!["dedalo".to_string()];
    let ctx = AgentRuntimeDiFactory::resolve(
        dir.path(),
        &json!({}),
        ThinkingProfile::Reasoning,
        "feature",
        &agents,
    )
    .expect("resolve");
    assert_eq!(ctx.provider_id, "antigravity");
}

#[test]
fn aut378_legacy_local_without_schema_keeps_active_provider() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = json!({
        "active_provider": "test",
        "providers": { "test": { "models": { "execution": "legacy-exec" } } }
    });
    seed_runtime_config(dir.path(), &cfg);
    let ctx = AgentRuntimeDiFactory::resolve(
        dir.path(),
        &json!({}),
        ThinkingProfile::Execution,
        "feature",
        &[],
    )
    .unwrap();
    assert_eq!(ctx.provider_id, "test");
    assert_eq!(ctx.resolved_model.as_deref(), Some("legacy-exec"));
}

#[test]
fn aut378_effort_propagates_to_cli_payload() {
    let dir = tempfile::tempdir().unwrap();
    let capture = dir.path().join("stdin-capture.json");
    let script = mock_script(
        dir.path(),
        &format!(
            "#!/bin/sh\ncat > '{}'\necho '{{\"success\":true,\"data\":{{\"status\":\"executed\"}}}}'\n",
            capture.display()
        ),
    );
    let cfg = json!({
        "schema_version": "2.0.0",
        "active_provider": "cursor",
        "providers": {
            "cursor": {
                "command": script.display().to_string(),
                "models": { "execution": "exec-model" }
            }
        },
        "by_profile": { "execution": { "provider": "cursor", "effort": "high" } }
    });
    seed_runtime_config(dir.path(), &cfg);
    std::env::set_var("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS", "30");
    let res = invoke_agent_phase(
        dir.path(),
        "feature",
        "Ejecución",
        &[json!("agent:tekton")],
        &json!({}),
        &json!({}),
        None,
    );
    std::env::remove_var("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS");
    assert_eq!(res["status"], "executed", "{res}");
    let stdin_body: Value =
        serde_json::from_str(&fs::read_to_string(&capture).expect("stdin capture")).unwrap();
    assert_eq!(stdin_body["effort"], json!("high"));
}

#[test]
fn aut378_quota_fallback_one_hop() {
    let dir = tempfile::tempdir().unwrap();
    let quota_script = mock_script(
        dir.path(),
        "#!/bin/sh\ncat >/dev/null\necho '{\"success\":false,\"data\":{\"status\":\"failed\",\"error_code\":\"rate_limited\"}}'\n",
    );
    let ok_script = mock_script(
        dir.path(),
        "#!/bin/sh\ncat >/dev/null\necho '{\"success\":true,\"data\":{\"status\":\"executed\"}}'\n",
    );
    let cfg = json!({
        "schema_version": "2.0.0",
        "active_provider": "cursor",
        "on_quota_exceeded": "fallback",
        "fallback_provider": "antigravity",
        "providers": {
            "cursor": {
                "command": quota_script.display().to_string(),
                "models": { "execution": "c1" }
            },
            "antigravity": {
                "command": ok_script.display().to_string(),
                "models": { "execution": "a1" }
            }
        }
    });
    seed_runtime_config(dir.path(), &cfg);
    std::env::set_var("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS", "30");
    let res = invoke_agent_phase(
        dir.path(),
        "bug-fix",
        "Ejecución",
        &[json!("agent:tekton")],
        &json!({}),
        &json!({}),
        None,
    );
    std::env::remove_var("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS");
    assert_eq!(res["status"], "executed", "{res}");
    assert_eq!(res["llm_provider"], "antigravity", "{res}");
}

#[test]
fn aut378_quota_timeout_does_not_fallback() {
    let dir = tempfile::tempdir().unwrap();
    let slow_script = mock_script(dir.path(), "#!/bin/sh\ncat >/dev/null\nexec tail -f /dev/null\n");
    let cfg = json!({
        "schema_version": "2.0.0",
        "active_provider": "cursor",
        "on_quota_exceeded": "fallback",
        "fallback_provider": "antigravity",
        "providers": {
            "cursor": {
                "command": slow_script.display().to_string(),
                "models": { "execution": "c1" }
            },
            "antigravity": { "models": { "execution": "a1" } }
        }
    });
    seed_runtime_config(dir.path(), &cfg);
    std::env::set_var("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS", "1");
    let res = invoke_agent_phase(
        dir.path(),
        "bug-fix",
        "Diseño del fix",
        &[json!("agent:tekton")],
        &json!({}),
        &json!({}),
        None,
    );
    std::env::remove_var("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS");
    assert!(
        res["status"] == "interrupted" || res["status"] == "failed",
        "{res}"
    );
    assert_eq!(res["error_code"], ERR_PROVIDER_TIMEOUT, "{res}");
    assert_eq!(res["llm_provider"], "cursor", "{res}");
}

#[test]
fn aut378_no_silent_cursor_fallback() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".SddIA")).unwrap();
    fs::write(dir.path().join(".SddIA/llm-runtime.local.json"), "{}").unwrap();
    std::env::remove_var("SDDIA_LLM_ACTIVE_PROVIDER");
    std::env::remove_var("SDDIA_AGENT_RUNTIME_COMMAND");
    let res = invoke_agent_phase(
        dir.path(),
        "feature",
        "Ejecución",
        &[json!("agent:tekton")],
        &json!({}),
        &json!({}),
        None,
    );
    assert_eq!(res["status"], "failed", "{res}");
    assert_ne!(res["llm_provider"], "cursor", "{res}");
    assert!(
        res["llm_provider"] == "unresolved" || res["llm_provider"] == "unconfigured",
        "{res}"
    );
}

#[test]
fn aut378_switch_preserves_schema_2_0_0() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = json!({
        "schema_version": "2.0.0",
        "active_provider": "cursor",
        "by_agent": { "dedalo": { "provider": "antigravity" } },
        "providers": {
            "cursor": { "models": { "reasoning": "r" } },
            "antigravity": { "models": { "reasoning": "r2", "deep_audit": "d2" } }
        }
    });
    seed_runtime_config(dir.path(), &cfg);
    switch_llm_provider(&dir.path(), &json!({ "provider": "cursor" })).unwrap();
    let saved: Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join(".SddIA/llm-runtime.local.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(saved["schema_version"], "2.0.0");
    assert_eq!(saved["by_agent"]["dedalo"]["provider"], "antigravity");
    assert_eq!(
        saved["providers"]["antigravity"]["models"]["deep_audit"],
        "d2"
    );
}

#[test]
fn aut378_switch_v1_still_stamps_1_0_0() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".SddIA")).unwrap();
    switch_llm_provider(&dir.path(), &json!({ "provider": "cursor" })).unwrap();
    let saved: Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join(".SddIA/llm-runtime.local.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(saved["schema_version"], "1.0.0");
}