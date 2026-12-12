//! Handlers nativos de acciones EDA (D-P5.1) — sin `execute-action.py` para emit-* registradas.

use super::capsules::invoke_capsule_json;
use chrono::Utc;
use serde_json::{json, Value};
use std::path::Path;
use uuid::Uuid;

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn generate_uuid(repo: &Path) -> Result<String, String> {
    let payload = json!({"operation": "GENERATE_UUID", "target_payload": null});
    if let Ok(result) = invoke_capsule_json(repo, "cryptography-manager", &payload, true) {
        if result.exit_code == 0 {
            if let Some(inner) = result.body.get("result") {
                if let Some(id) = inner.as_str() {
                    return Ok(id.to_string());
                }
                if let Some(id) = inner.get("result").and_then(|v| v.as_str()) {
                    return Ok(id.to_string());
                }
            }
        }
    }
    Ok(Uuid::new_v4().to_string())
}

fn write_pending_event(repo: &Path, event: &Value) -> Result<Value, String> {
    let event_id = event
        .get("event_id")
        .and_then(|v| v.as_str())
        .ok_or("event_id required")?;
    let mut stamped = event.clone();
    sddia_eda_catalog::stamp_published_event(repo, &mut stamped)?;
    let seal = crate::engine::eda_port::publish_ecst(repo, "pending", &stamped)?;
    Ok(json!({
        "event_id": event_id,
        "event_uri": seal.event_uri.to_string(),
    }))
}

fn iso_timestamp() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn emit_work_initiated(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let branch = str_field(inputs, "branch").ok_or("branch es obligatorio")?;
    let persist_ref = str_field(inputs, "persist_ref").ok_or("persist_ref es obligatorio")?;
    let source_process = str_field(inputs, "source_process").ok_or("source_process es obligatorio")?;
    if source_process != "feature"
        && source_process != "bug-fix"
        && source_process != "refactorization"
    {
        return Err(format!("source_process no admitido: {source_process}"));
    }
    let event_id = generate_uuid(repo)?;
    let correlation_id = str_field(inputs, "correlation_id").unwrap_or_else(|| event_id.clone());
    let mut payload = json!({
        "branch": branch,
        "persist_ref": persist_ref,
        "source_process": source_process,
        "occurred_at": iso_timestamp(),
    });
    for key in ["project_slug", "pbi_ref", "tracker_ref"] {
        if let Some(v) = str_field(inputs, key) {
            payload[key] = json!(v);
        }
    }
    let event = json!({
        "event_id": event_id,
        "event_type": "Work_Initiated",
        "timestamp": iso_timestamp(),
        "emitter_agent": "workspace-init",
        "correlation_id": correlation_id,
        "payload": payload,
        "delivery_state": {},
    });
    let seal = write_pending_event(repo, &event)?;
    Ok(json!({
        "success": true,
        "event_id": seal.get("event_id"),
        "event_uri": seal.get("event_uri"),
        "event_type": "Work_Initiated",
    }))
}

fn emit_validation_started(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let persist_ref = str_field(inputs, "persist_ref").ok_or("persist_ref es obligatorio")?;
    let source_process = str_field(inputs, "source_process").ok_or("source_process es obligatorio")?;
    if source_process != "feature"
        && source_process != "bug-fix"
        && source_process != "refactorization"
    {
        return Err(format!("source_process no admitido: {source_process}"));
    }
    let event_id = generate_uuid(repo)?;
    let correlation_id = str_field(inputs, "correlation_id").unwrap_or_else(|| event_id.clone());
    let mut payload = json!({
        "persist_ref": persist_ref,
        "source_process": source_process,
        "occurred_at": iso_timestamp(),
    });
    for key in ["project_slug", "pbi_ref", "tracker_ref", "branch"] {
        if let Some(v) = str_field(inputs, key) {
            payload[key] = json!(v);
        }
    }
    let event = json!({
        "event_id": event_id,
        "event_type": "Validation_Started",
        "timestamp": iso_timestamp(),
        "emitter_agent": "execute-process",
        "correlation_id": correlation_id,
        "payload": payload,
        "delivery_state": {},
    });
    let seal = write_pending_event(repo, &event)?;
    Ok(json!({
        "success": true,
        "event_id": seal.get("event_id"),
        "event_uri": seal.get("event_uri"),
        "event_type": "Validation_Started",
    }))
}

fn emit_tracker_sync_failed(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let issue_ref = str_field(inputs, "issue_ref").ok_or("issue_ref es obligatorio")?;
    let operation = str_field(inputs, "operation").ok_or("operation es obligatorio")?;
    if operation != "update_issue_state" && operation != "create_comment" {
        return Err(format!("operation no admitida: {operation}"));
    }
    let error_code = str_field(inputs, "error_code").ok_or("error_code es obligatorio")?;
    let source_process = str_field(inputs, "source_process").ok_or("source_process es obligatorio")?;
    let target_state = str_field(inputs, "target_state");
    let comment_kind = str_field(inputs, "comment_kind");
    match operation.as_str() {
        "update_issue_state" if target_state.is_none() => {
            return Err("target_state obligatorio para update_issue_state".into());
        }
        "create_comment" if comment_kind.is_none() => {
            return Err("comment_kind obligatorio para create_comment".into());
        }
        _ => {}
    }
    let event_id = generate_uuid(repo)?;
    let correlation_id = str_field(inputs, "correlation_id").unwrap_or_else(|| event_id.clone());
    let mut payload = json!({
        "issue_ref": issue_ref,
        "operation": operation,
        "error_code": error_code,
        "source_process": source_process,
        "occurred_at": iso_timestamp(),
    });
    if let Some(ts) = target_state {
        payload["target_state"] = json!(ts);
    }
    if let Some(ck) = comment_kind {
        payload["comment_kind"] = json!(ck);
    }
    for key in ["project_slug", "pr_url", "commit_sha"] {
        if let Some(v) = str_field(inputs, key) {
            payload[key] = json!(v);
        }
    }
    if let Some(a) = inputs.get("attempt").and_then(|v| v.as_u64()) {
        payload["attempt"] = json!(a);
    }
    let event = json!({
        "event_id": event_id,
        "event_type": "Tracker_Sync_Failed",
        "timestamp": iso_timestamp(),
        "emitter_agent": source_process,
        "correlation_id": correlation_id,
        "payload": payload,
        "delivery_state": {},
    });
    let seal = write_pending_event(repo, &event)?;
    Ok(json!({
        "success": true,
        "event_id": seal.get("event_id"),
        "event_uri": seal.get("event_uri"),
        "event_type": "Tracker_Sync_Failed",
    }))
}

fn emit_pr_presented(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let branch = str_field(inputs, "branch").ok_or("branch es obligatorio (string)")?;
    let status = inputs
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("presented");
    // Paridad github-bridge: aduana RBAC_SIGNER_PRESENT exige firmante no nulo.
    let signer = str_field(inputs, "signer_identity_rbac")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Vertice_Biologico_Relay".into());
    let event_id = generate_uuid(repo)?;
    let mut payload = json!({
        "branch": branch,
        "status": status,
        "signer_identity_rbac": signer,
    });
    if let Some(url) = str_field(inputs, "pr_url") {
        payload["pr_url"] = json!(url);
    }
    if let Some(tr) = str_field(inputs, "tracker_ref") {
        payload["tracker_ref"] = json!(tr);
    }
    if let Some(profile) = str_field(inputs, "qa_profile") {
        payload["qa_profile"] = json!(profile);
    }
    let mut event = json!({
        "event_id": event_id,
        "event_type": "PullRequest_Presented",
        "timestamp": iso_timestamp(),
        "emitter_agent": inputs.get("emitter_agent").unwrap_or(&json!("delivery-close-cycle")),
        "payload": payload,
        "delivery_state": {},
    });
    if let Some(corr) = str_field(inputs, "correlation_id") {
        event["correlation_id"] = json!(corr);
    }
    sddia_eda_catalog::stamp_published_event(repo, &mut event)?;
    let seal = crate::engine::eda_port::publish_ecst(repo, "pending", &event)?;
    // AUT-218: prueba soberana durable (el bus purga PullRequest_Presented post-route).
    // AUT-222: sin tracker_ref, clave derivada de rama para correlación reseal por branch.
    let extras = json!({
        "pr_url": inputs.get("pr_url"),
        "diff_digest": inputs.get("diff_digest"),
        "persist_ref": inputs.get("persist_ref"),
        "signer_identity_rbac": signer,
        "qa_profile": inputs.get("qa_profile"),
        "status": status,
    });
    let proof_tracker_ref = str_field(inputs, "tracker_ref").unwrap_or_else(|| {
        format!(
            "branch:{}",
            super::pr_cycle_proofs::safe_tracker_ref(&branch)
        )
    });
    let _ = super::pr_cycle_proofs::write_pr_presented_proof(
        repo,
        &proof_tracker_ref,
        &branch,
        &event_id,
        &extras,
    );
    if let Some(url) = str_field(inputs, "pr_url") {
        let tr_for_bridge = str_field(inputs, "tracker_ref");
        let _ = super::pr_cycle_proofs::upsert_bridge_pr_lifecycle(
            repo,
            &url,
            Some(branch.as_str()),
            tr_for_bridge.as_deref(),
            "presented",
            &event_id,
        );
    }
    Ok(json!({
        "success": true,
        "event_id": json!(event_id),
        "event_uri": json!(seal.event_uri.to_string()),
        "event_type": "PullRequest_Presented",
    }))
}

fn emit_pr_resealed(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let correlation_id = str_field(inputs, "correlation_id")
        .filter(|s| !s.is_empty())
        .ok_or("correlation_id es obligatorio (string)")?;
    let validated_head_sha = str_field(inputs, "validated_head_sha")
        .filter(|s| !s.is_empty())
        .ok_or("validated_head_sha es obligatorio (string)")?;
    let diff_digest = str_field(inputs, "diff_digest")
        .filter(|s| !s.is_empty())
        .ok_or("diff_digest es obligatorio (string)")?;
    let event_id = generate_uuid(repo)?;
    let mut payload = json!({
        "correlation_id": correlation_id,
        "validated_head_sha": validated_head_sha,
        "diff_digest": diff_digest,
    });
    if let Some(branch) = str_field(inputs, "branch") {
        payload["branch"] = json!(branch);
    }
    let event = json!({
        "event_id": event_id,
        "event_type": "PullRequest_Resealed",
        "timestamp": iso_timestamp(),
        "emitter_agent": inputs.get("emitter_agent").unwrap_or(&json!("emit-pr-resealed-event")),
        "correlation_id": correlation_id,
        "payload": payload,
        "delivery_state": {},
    });
    let seal = write_pending_event(repo, &event)?;
    Ok(json!({
        "success": true,
        "event_id": seal.get("event_id"),
        "event_uri": seal.get("event_uri"),
        "event_type": "PullRequest_Resealed",
    }))
}

/// AUT-43: emite `PullRequest_Resealed` correlacionado al `PullRequest_Presented` de la rama.
pub fn emit_pr_resealed_after_branch_reseal(
    repo: &Path,
    branch: &str,
    validated_head_sha: &str,
    diff_digest: &str,
    persist_ref: Option<&str>,
) -> Result<Value, String> {
    let correlation_id = super::tracker_pbi_meta::presented_event_id_for_branch(repo, branch)
        .or_else(|| {
            persist_ref
                .and_then(|p| super::tracker_pbi_meta::presented_event_id_from_validacion(repo, p))
        })
        .ok_or_else(|| format!("PullRequest_Presented ausente para rama {branch}"))?;
    emit_pr_resealed(
        repo,
        &json!({
            "correlation_id": correlation_id,
            "validated_head_sha": validated_head_sha,
            "diff_digest": diff_digest,
            "branch": branch,
            "emitter_agent": "git-hook-pre-push",
        }),
    )
}

fn emit_pr_merged(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let merge_hash = str_field(inputs, "merge_commit_hash")
        .or_else(|| str_field(inputs, "hash_signature"))
        .ok_or("merge_commit_hash o hash_signature es obligatorio")?;
    let source_branch = str_field(inputs, "source_branch").unwrap_or_else(|| {
        str_field(inputs, "pr_url")
            .and_then(|u| u.rsplit('/').next().map(str::to_string))
            .filter(|_| inputs.get("pr_url").and_then(|v| v.as_str()).unwrap_or("").contains("feature/"))
            .unwrap_or_else(|| "feature/eda-bus-v1".into())
    });
    let correlation_id = match str_field(inputs, "correlation_id") {
        Some(c) => c,
        None => generate_uuid(repo)?,
    };
    let event_id = generate_uuid(repo)?;
    let mut payload = json!({
        "source_branch": source_branch,
        "target_branch": "main",
        "merge_commit_hash": merge_hash,
        "author": inputs.get("author").unwrap_or(&json!("integration-operator")),
        "security_clearance": {
            "auditor": "Argos",
            "audit_event_reference": inputs.get("audit_event_reference").unwrap_or(&json!(correlation_id)),
            "policy_applied": "pr-acceptance-protocol",
        },
    });
    for key in ["pr_url", "repository_name", "hash_signature", "traceability_anomaly", "traceability_note"] {
        if let Some(v) = inputs.get(key) {
            if !v.is_null() {
                payload[key] = v.clone();
            }
        }
    }
    if let Some(tr) = str_field(inputs, "tracker_ref") {
        payload["tracker_ref"] = json!(tr);
    }
    let event = json!({
        "event_id": event_id,
        "event_type": "PullRequest_Merged",
        "timestamp": iso_timestamp(),
        "emitter_agent": inputs.get("emitter_agent").unwrap_or(&json!("emit-pr-merged-event")),
        "correlation_id": correlation_id,
        "payload": payload,
        "delivery_state": {},
    });
    let seal = write_pending_event(repo, &event)?;
    // AUT-218: prueba soberana `pr-merged` (idempotencia accept-pr sin store histórico).
    if let Some(tr) = str_field(inputs, "tracker_ref") {
        let extras = json!({ "pr_url": inputs.get("pr_url") });
        let _ = super::pr_cycle_proofs::write_pr_merged_proof(
            repo,
            &tr,
            &source_branch,
            &merge_hash,
            &event_id,
            &extras,
        );
    } else if let Some(url) = str_field(inputs, "pr_url") {
        let _ = super::pr_cycle_proofs::upsert_bridge_pr_lifecycle(
            repo,
            &url,
            Some(source_branch.as_str()),
            None,
            "merged",
            &event_id,
        );
    }
    Ok(json!({
        "success": true,
        "event_id": seal.get("event_id"),
        "event_uri": seal.get("event_uri"),
        "event_type": "PullRequest_Merged",
        "merge_commit_hash": merge_hash,
    }))
}

fn emit_pr_audited(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let target_entity_id = str_field(inputs, "target_entity_id")
        .ok_or("target_entity_id es obligatorio (string)")?;
    let resolution = str_field(inputs, "resolution").ok_or("resolution es obligatorio")?;
    if !matches!(resolution.as_str(), "PASS" | "REJECT" | "FLAG") {
        return Err("resolution debe ser PASS, REJECT o FLAG".into());
    }
    let audit_event_reference = str_field(inputs, "audit_event_reference")
        .or_else(|| str_field(inputs, "correlation_id"))
        .unwrap_or_else(|| generate_uuid(repo).unwrap_or_default());
    let event_id = generate_uuid(repo)?;
    let violated_rules = inputs
        .get("violated_rules")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut payload = json!({
        "audit_event_reference": audit_event_reference,
        "target_entity_id": target_entity_id,
        "resolution": resolution,
        "violated_rules": violated_rules,
    });
    if let Some(tr) = str_field(inputs, "tracker_ref") {
        payload["tracker_ref"] = json!(tr);
    }
    let mut event = json!({
        "event_id": event_id,
        "event_type": "PullRequest_Audited",
        "timestamp": iso_timestamp(),
        "emitter_agent": inputs.get("emitter_agent").unwrap_or(&json!("argos")),
        "payload": payload,
        "delivery_state": {},
    });
    if let Some(corr) = str_field(inputs, "correlation_id") {
        event["correlation_id"] = json!(corr);
    } else if !audit_event_reference.is_empty() {
        event["correlation_id"] = json!(audit_event_reference);
    }
    let seal = write_pending_event(repo, &event)?;
    Ok(json!({
        "success": true,
        "event_id": seal.get("event_id"),
        "event_uri": seal.get("event_uri"),
        "event_type": "PullRequest_Audited",
        "audit_event_reference": audit_event_reference,
    }))
}

/// Ejecuta handler nativo si la acción está registrada. `None` = delegar a cápsula/bridge.
pub fn try_run_native(repo: &Path, action_name: &str, inputs: &Value) -> Result<Option<Value>, String> {
    if let Some(data) = super::handlers::aiua_stimulus::try_action(repo, action_name, inputs)? {
        return Ok(Some(data));
    }
    let data = match action_name {
        "emit-pr-presented-event" => emit_pr_presented(repo, inputs)?,
        "emit-pr-resealed-event" => emit_pr_resealed(repo, inputs)?,
        "emit-work-initiated-event" => emit_work_initiated(repo, inputs)?,
        "emit-validation-started-event" => emit_validation_started(repo, inputs)?,
        "emit-tracker-sync-failed" => emit_tracker_sync_failed(repo, inputs)?,
        "emit-pr-merged-event" => emit_pr_merged(repo, inputs)?,
        "emit-pr-audited-event" => emit_pr_audited(repo, inputs)?,
        "emit-domain-mutation" => super::domain_mutation::run(repo, inputs)?,
        "crypto-broker" => super::crypto_broker::run(repo, inputs)?,
        "emit-suite-execution-requested" => super::suite_execution_requested::run(repo, inputs)?,
        "dispatch-aiua-intent" => super::aiua_intent::run(repo, inputs)?,
        "emit-user-preference-change-requested" => {
            super::user_preference_change_requested::run(repo, inputs)?
        }
        "policy-validator" => super::policy_validator::run(repo, inputs)?,
        "purge-sandbox-cache" => super::purge_sandbox_cache::run(repo, inputs)?,
        "purge-repo-retention" => super::purge_repo_retention::run(repo, inputs)?,
        "sync-entity-index" => super::sync_entity_index::run(repo, inputs)?,
        "materialize-fracture-pbi" => super::materialize_fracture_pbi::run(repo, inputs)?,
        "materialize-kaizen-alert-doc" => super::materialize_kaizen_alert_doc::run(repo, inputs)?,
        "materialize-ci-chronic-failure-pbi" => {
            super::materialize_ci_chronic_failure_pbi::run(repo, inputs)?
        }
        "enrich-fracture-pbi-kaizen" => super::enrich_fracture_pbi_kaizen::run(repo, inputs)?,
        "append-mayeuta-hypothesis" => super::append_mayeuta_hypothesis::run(repo, inputs)?,
        "persist-pec-correlation-proof" => super::persist_pec_correlation_proof::run(repo, inputs)?,
        "notify-humanized-pr-merged" => super::notify_humanized_pr_merged::run(repo, inputs)?,
        "emit-session-closed-event" => super::telemetry_reactive::emit_session_closed_event(repo, inputs)?,
        "materialize-telemetry-item-card" => {
            super::telemetry_reactive::materialize_telemetry_item_card(repo, inputs)?
        }
        "materialize-telemetry-session-rollup" => {
            super::telemetry_reactive::materialize_telemetry_session_rollup(repo, inputs)?
        }
        "evaluate-telemetry-friction-cluster" => {
            super::telemetry_reactive::evaluate_telemetry_friction_cluster(repo, inputs)?
        }
        "observe-kaizen-friction-cluster" => {
            super::telemetry_reactive::observe_kaizen_friction_cluster(repo, inputs)?
        }
        "switch-llm-provider" => super::agent_runtime::switch_llm_provider(repo, inputs)?,
        _ => return Ok(None),
    };
    Ok(Some(data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::repo::find_repo_root;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use std::fs;

    fn feat(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Feature, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    #[test]
    fn emit_work_initiated_writes_pending_without_provider_fields() {
        let _guard = port_harness();
        let repo = find_repo_root().unwrap();
        let out = emit_work_initiated(
            &repo,
            &json!({
                "branch": "feat/demo",
                "persist_ref": feat("demo"),
                "source_process": "feature",
                "tracker_ref": "BX-1",
            }),
        )
        .expect("emit");
        assert_eq!(out.get("event_type"), Some(&json!("Work_Initiated")));
        let event_id = out.get("event_id").and_then(|v| v.as_str()).unwrap();
        let raw = emitted_body(&repo, event_id);
        assert!(!raw.contains("team_key"));
        assert!(!raw.contains("linear.app"));
    }

    #[test]
    fn emit_validation_started_writes_pending() {
        let _guard = port_harness();
        let repo = find_repo_root().unwrap();
        let out = emit_validation_started(
            &repo,
            &json!({
                "persist_ref": feat("demo"),
                "source_process": "feature",
                "tracker_ref": "AUT-66",
            }),
        )
        .expect("emit");
        assert_eq!(out.get("event_type"), Some(&json!("Validation_Started")));
    }

    #[test]
    fn emit_work_initiated_fail_soft_invalid_source() {
        let repo = find_repo_root().unwrap();
        let err = emit_work_initiated(
            &repo,
            &json!({
                "branch": "feat/demo",
                "persist_ref": feat("demo"),
                "source_process": "delivery-close-cycle",
            }),
        )
        .unwrap_err();
        assert!(err.contains("source_process"));
    }

    #[test]
    fn pr_emits_carry_tracker_ref_when_provided() {
        let _guard = port_harness();
        let repo = find_repo_root().unwrap();
        let presented = emit_pr_presented(
            &repo,
            &json!({
                "branch": "feat/tracker-ref",
                "status": "presented",
                "pr_url": "https://github.com/o/r/pull/99",
                "tracker_ref": "OSC-8",
            }),
        )
        .expect("presented");
        let pid = presented.get("event_id").and_then(|v| v.as_str()).unwrap();
        let raw_p = emitted_body(&repo, pid);
        assert!(raw_p.contains("\"tracker_ref\":\"OSC-8\"") || raw_p.contains("\"tracker_ref\": \"OSC-8\""));

        let merged = emit_pr_merged(
            &repo,
            &json!({
                "source_branch": "feat/tracker-ref",
                "merge_commit_hash": "a".repeat(40),
                "tracker_ref": "OSC-8",
            }),
        )
        .expect("merged");
        let mid = merged.get("event_id").and_then(|v| v.as_str()).unwrap();
        let raw_m = emitted_body(&repo, mid);
        assert!(raw_m.contains("OSC-8"));
    }

    #[test]
    fn emit_resealed_links_presented_event_id() {
        let _guard = port_harness();
        let repo = find_repo_root().unwrap();
        let presented = emit_pr_presented(
            &repo,
            &json!({
                "branch": "feat/reseal-ev",
                "status": "presented",
            }),
        )
        .expect("presented");
        let pid = presented
            .get("event_id")
            .and_then(|v| v.as_str())
            .unwrap()
            .to_string();
        let resealed = emit_pr_resealed(
            &repo,
            &json!({
                "correlation_id": pid.clone(),
                "validated_head_sha": "abc123",
                "diff_digest": "sha256:deadbeef",
                "branch": "feat/reseal-ev",
            }),
        )
        .expect("resealed");
        let rid = resealed.get("event_id").and_then(|v| v.as_str()).unwrap();
        let raw = emitted_body(&repo, rid);
        assert!(raw.contains("PullRequest_Resealed"));
        assert!(raw.contains(&pid));
        assert!(raw.contains("sha256:deadbeef"));

        let via_branch = super::emit_pr_resealed_after_branch_reseal(
            &repo,
            "feat/reseal-ev",
            "def456",
            "sha256:cafe",
            None,
        )
        .expect("after branch");
        let rid2 = via_branch.get("event_id").and_then(|v| v.as_str()).unwrap();
        let raw2 = emitted_body(&repo, rid2);
        assert!(raw2.contains("def456"));
        assert!(raw2.contains(&pid));
    }

    #[test]
    fn emit_tracker_sync_failed_no_secrets_in_pending() {
        let _guard = port_harness();
        let repo = find_repo_root().unwrap();
        let out = emit_tracker_sync_failed(
            &repo,
            &json!({
                "issue_ref": "BX-1",
                "operation": "update_issue_state",
                "target_state": "in_progress",
                "error_code": "LINEAR_TRANSPORT",
                "source_process": "tracker-stamp",
            }),
        )
        .expect("emit");
        assert_eq!(out.get("event_type"), Some(&json!("Tracker_Sync_Failed")));
        let event_id = out.get("event_id").and_then(|v| v.as_str()).unwrap();
        let raw = emitted_body(&repo, event_id);
        assert!(!raw.contains("LINEAR_API"));
        assert!(raw.contains("LINEAR_TRANSPORT"));
    }

    fn emitted_body(repo: &Path, event_id: &str) -> String {
        let row = crate::engine::eda_port::with_event_port(repo, "test_emitted_body", |port| {
            use sddia_core::ports::event_manager::GetEventRequest;
            port.get_event(GetEventRequest {
                event_id: event_id.to_string(),
            })
            .map_err(|e| e.to_string())
        })
        .expect("get_event");
        serde_json::to_string(&row.ecst).unwrap()
    }

    fn port_harness() -> crate::engine::eda_port::EventManagerTestHarness {
        crate::engine::eda_port::EventManagerTestHarness::new()
    }

    fn temp_repo() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "sddia-alta-{}-{}",
            std::process::id(),
            Uuid::new_v4()
        ));
        fs::create_dir_all(path.join("SddIA/core")).unwrap();
        fs::write(
            path.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"pending"}}"#,
        )
        .unwrap();
        path
    }

    #[test]
    fn merged_alta_inserts_store_row_before_route() {
        let repo = temp_repo();
        std::fs::create_dir_all(repo.join(".SddIA/runtime")).unwrap();
        let _redb = crate::engine::eda_port::test_lab::redb_eda_for(&repo);
        let merged = emit_pr_merged(
            &repo,
            &json!({
                "source_branch": "fix/pr-merged-witness-store",
                "merge_commit_hash": "b".repeat(40),
                "tracker_ref": "MAN-23",
            }),
        )
        .expect("merged");
        let id = merged.get("event_id").and_then(|v| v.as_str()).unwrap();
        assert!(!repo.join("pending").join(format!("{id}.json")).is_file());
        use sddia_core::ports::event_manager::GetEventRequest;
        let row = crate::engine::eda_port::with_event_port(&repo, "test_merged_get", |port| {
            port.get_event(GetEventRequest {
                event_id: id.to_string(),
            })
            .map_err(|e| e.to_string())
        })
        .expect("fila antes de enrutar");
        assert_eq!(
            row.ecst.get("event_type").and_then(|v| v.as_str()),
            Some("PullRequest_Merged")
        );
        assert!(row.ecst.to_string().contains("MAN-23"));
        crate::engine::eda_port::clear_port();
        let _ = fs::remove_dir_all(&repo);
    }

}
