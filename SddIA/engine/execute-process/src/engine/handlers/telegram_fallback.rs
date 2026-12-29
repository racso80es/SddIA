//! Handler nativo `telegram-fallback-responder` (P4).

use super::mayeuta::{filter_c_should_abort, synthesize_mayeuta_response};
use super::user_preference::build_pref_context_hint;
use super::super::capsules::unwrap_tool_body;
use super::super::process_invoke_scope;
use super::super::ports_orchestrator;
use sddia_aduana::engine::cerbero_di_rbac::read_capsule_context_policies;
use sddia_aduana::{invoke_capability, CapabilityKind, InvokeCapabilityRequest};
use crate::envelope::OrchestratorEnvelope;
use serde_json::{json, Value};
use std::path::Path;

fn policies_for_telegram(repo: &Path) -> Vec<String> {
    let from_scope = process_invoke_scope::requester_policies_from_scope();
    let from_capsule =
        read_capsule_context_policies(repo, CapabilityKind::Tool.entity_label(), "send-telegram-notification");
    let mut out = from_scope;
    for item in from_capsule {
        if !out.contains(&item) {
            out.push(item);
        }
    }
    out
}

fn invoke_send_telegram_notification(
    repo: &Path,
    message: &str,
) -> Result<(bool, Value), String> {
    ports_orchestrator::boot_aduana_ports();
    let payload = json!({"message": message});
    let policies = policies_for_telegram(repo);
    let empty_inputs = json!({});
    let process_name = process_invoke_scope::active_process_name();
    let req = InvokeCapabilityRequest {
        repo,
        kind: CapabilityKind::Tool,
        name: "send-telegram-notification",
        payload: &payload,
        process_name: process_name
            .as_deref()
            .or(Some("telegram-fallback-responder")),
        process_inputs: &empty_inputs,
        requester_policies: &policies,
        workspace_path: None,
        execution_id: None,
        prefer_wasm: false,
    };
    let res = match invoke_capability(&req) {
        Ok(r) => r,
        Err(e) if e.contains("send-telegram-notification") && e.contains("no encontrada") => {
            return Ok((
                false,
                json!({"error": "cápsula send-telegram-notification no encontrada"}),
            ));
        }
        Err(e) => return Err(e),
    };
    Ok(map_telegram_facade_result(res.exit_code, res.body))
}

pub(crate) fn map_telegram_facade_result(exit_code: i32, body: Value) -> (bool, Value) {
    let body = unwrap_tool_body(&body);
    let ok = exit_code == 0
        && body.get("success").and_then(|v| v.as_bool()) != Some(false);
    (ok, body)
}

fn build_phases(filtered: bool, _synthesized: bool, notified: bool) -> Value {
    json!([
        {
            "phase_name": "Filtro C",
            "status": "executed",
            "handler": "telegram-fallback-responder-core",
            "filtered": filtered,
        },
        {
            "phase_name": "Síntesis",
            "status": if filtered { "skipped" } else { "executed" },
            "handler": "telegram-fallback-responder-core",
        },
        {
            "phase_name": "Materialización",
            "status": if filtered {
                "skipped"
            } else if notified {
                "executed"
            } else {
                "failed"
            },
            "handler": "telegram-fallback-responder-core",
            "notified": notified,
        }
    ])
}

pub fn run(repo: &Path, process_inputs: &Value) -> Result<OrchestratorEnvelope, String> {
    let text = process_inputs
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "text requerido".to_string())?;

    if filter_c_should_abort(text) {
        return Ok(OrchestratorEnvelope {
            success: true,
            status_code: 0,
            data: Some(json!({
                "ok": true,
                "filtered": true,
                "synthesized": false,
                "notified": false,
                "reason": "filtro_c_abort",
            })),
            error: None,
            execution_report: Some(json!({
                "process_name": "telegram-fallback-responder",
                "phases": build_phases(true, false, false),
            })),
            exit_code: 0,
        });
    }

    let context_hint = build_pref_context_hint(repo);
    let synthesized = synthesize_mayeuta_response(&format!("{text}{context_hint}"));
    let chat_id = process_inputs
        .get("chat_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            std::env::var("TELEGRAM_ALLOWED_CHAT_ID")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        });

    if chat_id.is_none() {
        return Ok(OrchestratorEnvelope {
            success: false,
            status_code: 1,
            data: Some(json!({
                "ok": false,
                "filtered": false,
                "synthesized": true,
                "notified": false,
                "error": "chat_id ausente",
            })),
            error: Some("chat_id ausente".into()),
            execution_report: Some(json!({
                "process_name": "telegram-fallback-responder",
                "phases": build_phases(false, true, false),
            })),
            exit_code: 1,
        });
    }

    let (notified, tool_result) = invoke_send_telegram_notification(repo, &synthesized)?;
    let preview = synthesized
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(80)
        .collect::<String>();
    let ok = notified;

    Ok(OrchestratorEnvelope {
        success: ok,
        status_code: if ok { 0 } else { 1 },
        data: Some(json!({
            "ok": ok,
            "filtered": false,
            "synthesized": true,
            "notified": notified,
            "chat_id": chat_id,
            "message_preview": preview,
            "tool_result": tool_result,
            "error": if ok { Value::Null } else { tool_result.get("error").cloned().unwrap_or(json!("notify failed")) },
        })),
        error: if ok {
            None
        } else {
            tool_result
                .get("error")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .or_else(|| Some("notify failed".into()))
        },
        execution_report: Some(json!({
            "process_name": "telegram-fallback-responder",
            "phases": build_phases(false, true, notified),
        })),
        exit_code: if ok { 0 } else { 1 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::handlers::user_preference::{
        put_revision, PreferenceAuthority, PreferenceStatus, ScopeType, UserPreference,
    };
    use serde_json::json;
    use std::fs;

    fn setup_repo(tmp: &std::path::Path) {
        fs::create_dir_all(tmp.join("SddIA/core")).unwrap();
        fs::write(
            tmp.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"userPreferencesStore":".SddIA/vector_store/user_preferences"}}"#,
        )
        .unwrap();
    }

    #[test]
    fn pref_context_hint_populated_when_store_has_active_pref() {
        let tmp = tempfile::tempdir().unwrap();
        setup_repo(tmp.path());
        let pref = UserPreference {
            preference_id: String::new(),
            revision_id: String::new(),
            subject_kind: "person".into(),
            subject_key: "telegram-user".into(),
            predicate: "priority".into(),
            value: json!({"level": "high"}),
            scope_type: ScopeType::Channel,
            scope_id: Some("telegram".into()),
            status: PreferenceStatus::Active,
            authority: PreferenceAuthority::ExplicitUser,
            sensitivity: "personal".into(),
            valid_from: None,
            valid_until: None,
            supersedes: None,
            provenance: json!({}),
            recorded_at: String::new(),
            embedding: None,
        };
        put_revision(tmp.path(), pref).unwrap();
        let hint = build_pref_context_hint(tmp.path());
        assert!(hint.contains("preferencias activas"));
        assert!(hint.contains("high"));
    }

    #[test]
    fn run_synthesized_with_pref_context_smoke_without_chat_id() {
        let tmp = tempfile::tempdir().unwrap();
        setup_repo(tmp.path());
        let pref = UserPreference {
            preference_id: String::new(),
            revision_id: String::new(),
            subject_kind: "person".into(),
            subject_key: "smoke".into(),
            predicate: "priority".into(),
            value: json!({"level": "max"}),
            scope_type: ScopeType::Global,
            scope_id: None,
            status: PreferenceStatus::Active,
            authority: PreferenceAuthority::ExplicitUser,
            sensitivity: "internal".into(),
            valid_from: None,
            valid_until: None,
            supersedes: None,
            provenance: json!({}),
            recorded_at: String::new(),
            embedding: None,
        };
        put_revision(tmp.path(), pref).unwrap();
        let env = std::env::var("TELEGRAM_ALLOWED_CHAT_ID").ok();
        std::env::remove_var("TELEGRAM_ALLOWED_CHAT_ID");
        let result = run(tmp.path(), &json!({"text": "hola mundo"})).unwrap();
        if let Some(v) = env {
            std::env::set_var("TELEGRAM_ALLOWED_CHAT_ID", v);
        }
        assert_eq!(result.data.as_ref().unwrap()["synthesized"], true);
        assert_eq!(result.data.as_ref().unwrap()["filtered"], false);
        assert_eq!(result.exit_code, 1);
        assert_eq!(result.error.as_deref(), Some("chat_id ausente"));
    }

    #[test]
    fn aut354_telegram_facade_success_and_failure() {
        let (ok, body) = map_telegram_facade_result(
            0,
            json!({"success": true, "message": "sent"}),
        );
        assert!(ok);
        assert_eq!(body["success"], true);

        let (ok_fail, body_fail) = map_telegram_facade_result(
            1,
            json!({"success": false, "error": "rate limit"}),
        );
        assert!(!ok_fail);
        assert_eq!(body_fail["error"], "rate limit");

        let (ok_soft, _) = map_telegram_facade_result(0, json!({"success": false}));
        assert!(!ok_soft);
    }

    #[test]
    fn aut354_telegram_missing_capsule_fail_soft() {
        let tmp = tempfile::tempdir().unwrap();
        setup_repo(tmp.path());
        std::env::set_var("TELEGRAM_ALLOWED_CHAT_ID", "123");
        let (ok, body) =
            invoke_send_telegram_notification(tmp.path(), "hola").expect("fail-soft");
        std::env::remove_var("TELEGRAM_ALLOWED_CHAT_ID");
        assert!(!ok);
        assert_eq!(
            body.get("error").and_then(|v| v.as_str()),
            Some("cápsula send-telegram-notification no encontrada")
        );
    }
}