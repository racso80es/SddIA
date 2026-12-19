//! Memoria soberana de preferencias — ingest/fractal en execute-process; store en `user-preference-core`.

use crate::engine::capsules::invoke_tool_capsule_json;
use crate::engine::memory_evolution_ingest_core::lancedb_uri;
use crate::engine::memory_provider_resolve::{resolve_memory_tool_id, CAP_PREF_VECTOR};
use crate::envelope::OrchestratorEnvelope;
use chrono::Utc;
use serde_json::{json, Value};
use std::path::Path;

pub use user_preference_core::*;

fn prefs_table_exists(repo: &Path) -> bool {
    lancedb_uri(repo).join("user_preferences.lance").is_dir()
}

fn invoke_memory_prefs(repo: &Path, request: Value) -> Result<Value, String> {
    let tool_id = resolve_memory_tool_id(repo, CAP_PREF_VECTOR)?;
    let payload = json!({ "request": request });
    let cap = invoke_tool_capsule_json(repo, &tool_id, &payload, false)?;
    if cap.exit_code != 0 || cap.body.get("success") == Some(&json!(false)) {
        return Err(cap
            .body
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("memory adapter failed")
            .to_string());
    }
    Ok(cap.body.get("result").cloned().unwrap_or_else(|| json!({})))
}

fn replica_put(repo: &Path, pref: &UserPreference) {
    if !prefs_table_exists(repo) {
        return;
    }
    let _ = invoke_memory_prefs(
        repo,
        json!({
            "operation": "preferences.put_revision",
            "repository_path": repo.display().to_string(),
            "revision": pref,
        }),
    );
}

fn replica_purge(repo: &Path, preference_id: &str) {
    if !prefs_table_exists(repo) {
        return;
    }
    let _ = invoke_memory_prefs(
        repo,
        json!({
            "operation": "preferences.purge",
            "repository_path": repo.display().to_string(),
            "preference_id": preference_id,
        }),
    );
}

pub fn put_revision_durable(repo: &Path, pref: UserPreference) -> Result<UserPreference, String> {
    let stored = user_preference_core::put_revision(repo, pref)?;
    replica_put(repo, &stored);
    Ok(stored)
}

pub fn purge_preference_durable(repo: &Path, preference_id: &str) -> Result<(), String> {
    user_preference_core::purge_preference(repo, preference_id)?;
    replica_purge(repo, preference_id);
    Ok(())
}

pub fn build_pref_context_hint(repo: &Path) -> String {
    let pref_ctx = query_context_block_with_capsule_fallback(
        repo,
        &QuerySpec {
            max_results: Some(8),
            ..Default::default()
        },
    );
    if pref_ctx
        .get("preferences")
        .and_then(|v| v.as_array())
        .map(|a| !a.is_empty())
        == Some(true)
    {
        format!(
            "\n[Contexto usuario — preferencias activas: {}]",
            pref_ctx["preferences"]
        )
    } else {
        String::new()
    }
}

pub fn query_context_block_with_capsule_fallback(repo: &Path, spec: &QuerySpec) -> Value {
    if prefs_table_exists(repo) {
        return match invoke_memory_prefs(
            repo,
            json!({
                "operation": "preferences.query_context",
                "repository_path": repo.display().to_string(),
                "spec": spec,
            }),
        ) {
            Ok(res) => res
                .get("context_block")
                .cloned()
                .unwrap_or_else(empty_context_block),
            Err(_) => empty_context_block(),
        };
    }
    let payload = json!({"op": "QUERY_CONTEXT", "spec": spec});
    if let Ok(inv) = crate::engine::capsules::invoke_capsule_json(
        repo,
        "user-preference-store",
        &payload,
        true,
    ) {
        if inv.exit_code == 0 && inv.body.get("success") == Some(&json!(true)) {
            if let Some(block) = inv
                .body
                .get("result")
                .and_then(|r| r.get("schema_version").map(|_| r.clone()))
                .or_else(|| {
                    inv.body
                        .pointer("/result/result")
                        .filter(|v| v.get("schema_version").is_some())
                        .cloned()
                })
            {
                return block;
            }
        }
    }
    user_preference_core::query_context_block(repo, spec)
}

pub fn run_capsule(repo: &Path, request: &Value) -> Value {
    let result = user_preference_core::run_capsule(repo, request);
    if result.get("success") == Some(&json!(true)) && prefs_table_exists(repo) {
        let op = request
            .get("op")
            .or_else(|| request.get("operation"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_ascii_uppercase();
        if op == "PURGE" {
            if let Some(pid) = request.get("preference_id").and_then(|v| v.as_str()) {
                replica_purge(repo, pid);
            }
        } else if let Some(rid) = result
            .pointer("/result/revision_id")
            .and_then(|v| v.as_str())
        {
            if let Ok(heads) = list_head_revisions(repo) {
                if let Some(pref) = heads.into_iter().find(|p| p.revision_id == rid) {
                    replica_put(repo, &pref);
                }
            }
        }
    }
    result
}

fn iso_now() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn emit_changed_event(
    repo: &Path,
    pref: &UserPreference,
    operation: &str,
) -> Result<Value, String> {
    use super::super::fractal::{load_fractal_dirs, write_fractal_event};

    let event_id = uuid::Uuid::new_v4().to_string();
    let event = json!({
        "event_id": event_id,
        "event_type": "User_Preference_Changed",
        "timestamp": iso_now(),
        "emitter_agent": "user-preference-ingest",
        "payload": {
            "preference_id": pref.preference_id,
            "revision_id": pref.revision_id,
            "operation": operation,
            "scope_type": format!("{:?}", pref.scope_type).to_lowercase(),
            "status": format!("{:?}", pref.status).to_lowercase(),
            "predicate": pref.predicate,
            "sensitivity": pref.sensitivity,
        }
    });
    let (_, _, domain_dir, _) = load_fractal_dirs(repo);
    write_fractal_event(repo, &event, &domain_dir)
}

pub fn run_ingest(repo: &Path, process_inputs: &Value) -> Result<OrchestratorEnvelope, String> {
    let event = super::super::ecst_input_loader::load_ecst_from_inputs(repo, process_inputs)?;
    let payload = event.get("payload").cloned().unwrap_or(json!({}));
    let operation = payload
        .get("operation")
        .and_then(|v| v.as_str())
        .unwrap_or("activate")
        .to_ascii_lowercase();

    let mut phases = Vec::new();
    if operation == "ignore" {
        phases.push(json!({"phase_name": "Gate", "status": "skipped", "reason": "ignore"}));
        return Ok(ok_ingest_envelope(false, phases, None));
    }
    if operation == "purge" {
        let pid = payload
            .get("preference_id")
            .and_then(|v| v.as_str())
            .ok_or("preference_id requerido para purge")?;
        purge_preference_durable(repo, pid)?;
        phases.push(json!({"phase_name": "Persistir", "status": "executed", "op": "purge"}));
        return Ok(ok_ingest_envelope(true, phases, None));
    }

    phases.push(json!({"phase_name": "Gate", "status": "executed", "operation": operation}));

    let Some(mut pref) = preference_from_event_payload(&payload, &operation)? else {
        phases.push(json!({"phase_name": "Destilar", "status": "skipped"}));
        return Ok(ok_ingest_envelope(false, phases, None));
    };
    phases.push(json!({"phase_name": "Destilar", "status": "executed"}));

    pref = put_revision_durable(repo, pref)?;
    phases.push(json!({
        "phase_name": "Persistir",
        "status": "executed",
        "preference_id": pref.preference_id,
        "revision_id": pref.revision_id,
    }));

    let seal = emit_changed_event(repo, &pref, &operation).ok();
    phases.push(json!({
        "phase_name": "Sellar",
        "status": if seal.is_some() { "executed" } else { "failed" },
    }));

    Ok(ok_ingest_envelope(true, phases, Some(pref)))
}

fn ok_ingest_envelope(
    recorded: bool,
    phases: Vec<Value>,
    pref: Option<UserPreference>,
) -> OrchestratorEnvelope {
    OrchestratorEnvelope {
        success: true,
        status_code: 0,
        data: Some(json!({
            "recorded": recorded,
            "preference_id": pref.as_ref().map(|p| p.preference_id.clone()),
            "revision_id": pref.as_ref().map(|p| p.revision_id.clone()),
        })),
        error: None,
        execution_report: Some(json!({
            "process_name": "user-preference-ingest",
            "phases": phases,
        })),
        exit_code: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn setup_repo(tmp: &Path) {
        fs::create_dir_all(tmp.join("SddIA/core")).unwrap();
        fs::create_dir_all(tmp.join("domain")).unwrap();
        fs::write(
            tmp.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"userPreferencesStore":".SddIA/vector_store/user_preferences"},"eda_fractal":{"domain":"domain"}}"#,
        )
        .unwrap();
    }

    fn write_domain_event(tmp: &Path, event_id: &str, payload: Value) -> PathBuf {
        let path = tmp.join("domain").join(format!("{event_id}.json"));
        crate::engine::eda_port::test_lab::seed_domain_ecst(
            tmp,
            event_id,
            "User_Preference_Change_Requested",
            payload,
        )
        .expect("seed User_Preference_Change_Requested");
        path
    }

    #[test]
    fn cross_channel_activate_query_revoke_via_ingest() {
        let (_fs, tmp) = crate::engine::eda_port::test_lab::fs_lab_tempdir();
        setup_repo(tmp.path());
        let subject = "hash-juan-smoke";

        write_domain_event(
            tmp.path(),
            "evt-activate-1",
            json!({
                "operation": "activate",
                "channel": "kalma2",
                "subject_key": subject,
                "subject_kind": "person",
                "predicate": "priority",
                "priority_level": "max",
                "scope_type": "channel",
                "scope_id": "email",
            }),
        );
        let activate = run_ingest(
            tmp.path(),
            &json!({"event_uri": "domain/evt-activate-1.json"}),
        )
        .unwrap();
        assert!(activate.success);
        assert_eq!(activate.data.as_ref().unwrap()["recorded"], true);

        let ctx = query_context_block(
            tmp.path(),
            &QuerySpec {
                subject_key: Some(subject.into()),
                ..Default::default()
            },
        );
        assert_eq!(ctx["preferences"].as_array().unwrap().len(), 1);
        assert_eq!(ctx["preferences"][0]["value"]["level"], "max");

        write_domain_event(
            tmp.path(),
            "evt-revoke-1",
            json!({
                "operation": "revoke",
                "channel": "kalma2",
                "subject_key": subject,
                "subject_kind": "person",
                "predicate": "priority",
                "scope_type": "channel",
                "scope_id": "email",
            }),
        );
        let revoke = run_ingest(
            tmp.path(),
            &json!({"event_uri": "domain/evt-revoke-1.json"}),
        )
        .unwrap();
        assert!(revoke.success);

        let ctx_after = query_context_block(
            tmp.path(),
            &QuerySpec {
                subject_key: Some(subject.into()),
                ..Default::default()
            },
        );
        assert!(ctx_after["preferences"].as_array().unwrap().is_empty());
    }

    #[test]
    fn ingest_hashes_subject_hint_from_habit() {
        let (_fs, tmp) = crate::engine::eda_port::test_lab::fs_lab_tempdir();
        setup_repo(tmp.path());
        write_domain_event(
            tmp.path(),
            "evt-hint-1",
            json!({
                "operation": "activate",
                "channel": "kalma2",
                "subject_hint": "computrabajo",
                "subject_kind": "person",
                "predicate": "mute",
                "value": {"muted": true},
                "scope_type": "channel",
                "scope_id": "email",
            }),
        );
        let ingest = run_ingest(
            tmp.path(),
            &json!({"event_uri": "domain/evt-hint-1.json"}),
        )
        .unwrap();
        assert!(ingest.success);
        assert_eq!(ingest.data.as_ref().unwrap()["recorded"], true);
        let hashed = canonical_subject_key_from_hint("computrabajo");
        assert_eq!(hashed.len(), 64);
        let ctx = query_context_block(
            tmp.path(),
            &QuerySpec {
                subject_key: Some(hashed.clone()),
                ..Default::default()
            },
        );
        assert_eq!(ctx["preferences"].as_array().unwrap().len(), 1);
        assert_eq!(ctx["preferences"][0]["subject_key"], hashed);
        assert_ne!(ctx["preferences"][0]["subject_key"], "computrabajo");
        assert_eq!(ctx["preferences"][0]["status"], "active");
        assert_eq!(ctx["preferences"][0]["authority"], "explicit_user");
    }
}
