//! Núcleo orquestador `route-domain-event` nativo (paridad `route_domain_event_core.py`).

use super::actions;
use super::capsules::{invoke_git_manager, invoke_tool_capsule_json};
use super::ecst_validation::{load_event_class_schemas, validate_ecst_instance};
use super::project_binding::plan_route_for_repo;
use super::eda_bus_topology::{
    delegation_meta, dlt_threshold_ok, ensure_event_bus_topology,
    github_pr_merged, inject_domain_entity_topology_defaults, infer_persist_ref_from_branch,
    is_backfill_emitter, is_lab_simulated_pr_url, maybe_purge_processing_header, promote_witness, rel_event_path,
    resolve_origin_topology, resolve_pull_request_lifecycle, subscriber_applies_to_topology,
    subscriber_id, terminal_witness_exists, try_sweep_event, write_json_atomic,
    write_processing_witness, ECST_GATE_SUBSCRIBER, EventBusTopology,
};
use super::dlt_telemetry_anchor::{
    apply_digest_to_delivery_state, digest_is_valid, external_anchor_document,
    is_external_public_interest, is_iota_config_error, is_telemetry_captured,
    local_telemetry_digest, persist_dlt_telemetry_proof, persist_external_dlt_seal,
    telemetry_iota_skip_config, SKIP_STATUS,
};
use super::invoke_orchestrator::{invoke_process_full, resolve_orchestrator_bin};
use super::qa_attestation;
use super::qa_profile::{self, PROFILE_DOCS_ONLY, PROFILE_FULL};
use chrono::Utc;
use crate::engine::eda_port::{self};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use uuid::Uuid;

const ALLOWLIST_KALMA2: &[&str] = &["bug-fix", "feature", "refactorization", "task-queue-manager"];
const SDLC_PROCESS_REQUESTED: &[&str] = &["Kalma2_Process_Requested", "Aiua_Process_Requested"];

/// Carga ECST exclusivamente vía `EventManagerPort` por `event_id`.
fn load_route_ecst_by_id(repo: &Path, event_id: &str) -> Result<Value, String> {
    let clean_id = event_id.trim();
    if clean_id.is_empty() {
        return Err("missing event_id".to_string());
    }
    eda_port::load_dispatched(repo, clean_id, Path::new(""))?
        .ok_or_else(|| format!("event not in store: {clean_id}"))
}

pub(crate) fn sdlc_process_request_inputs(event: &Value) -> Result<Map<String, Value>, String> {
    let payload_obj = event
        .get("payload")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "payload must be object".to_string())?;
    let proc = payload_obj
        .get("process")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    if !ALLOWLIST_KALMA2.contains(&proc) {
        return Err(format!("proceso no permitido: {proc}"));
    }
    let mut process_inputs = Map::new();
    process_inputs.insert(
        "correlation_id".into(),
        json!(event.get("event_id").and_then(|v| v.as_str()).unwrap_or("")),
    );
    process_inputs.insert("process".into(), json!(proc));
    if let Some(pbi) = payload_obj
        .get("pbi_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        process_inputs.insert("pbi_ref".into(), json!(pbi));
    }
    if let Some(raw) = payload_obj
        .get("raw_text")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        process_inputs.insert("task_text".into(), json!(raw));
    }
    if let Some(slug) = payload_obj
        .get("project_slug")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        process_inputs.insert("project_slug".into(), json!(slug));
    }
    if let Some(extra) = payload_obj.get("process_inputs").and_then(|v| v.as_object()) {
        for (k, v) in extra {
            if !process_inputs.contains_key(k) {
                process_inputs.insert(k.clone(), v.clone());
            }
        }
    }
    Ok(process_inputs)
}

/// Acciones de forja documental (Filtro C — L-FRACTURE). No vaciar JSON de suscripciones.
const CONSUMER_SKIP_FORGE_ACTIONS: &[&str] = &[
    "materialize-fracture-pbi",
    "enrich-fracture-pbi-kaizen",
    "materialize-kaizen-alert-doc",
    "materialize-ci-chronic-failure-pbi",
];

fn runtime_profile_is_consumer() -> bool {
    matches!(
        std::env::var("SDDIA_RUNTIME_PROFILE")
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .as_str(),
        "consumer" | "consumidor"
    )
}

fn sync_dispatch_mode() -> bool {
    matches!(
        std::env::var("SDDIA_LAB_ROUTE_SYNC")
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .as_str(),
        "1" | "true" | "yes"
    )
}

fn recover_lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn dispatch_mode_label() -> &'static str {
    if sync_dispatch_mode() {
        "sync"
    } else {
        "async"
    }
}

pub fn input_truthy(inputs: &Value, key: &str) -> bool {
    inputs.get(key).is_some_and(|v| {
        v.as_bool().unwrap_or_else(|| {
            v.as_str()
                .map(|s| matches!(s.trim().to_lowercase().as_str(), "1" | "true" | "yes"))
                .unwrap_or(false)
        })
    })
}

/// Activa `SDDIA_LAB_ROUTE_SYNC=1` durante el scope (modo `--blocking`).
pub struct SyncRouteGuard {
    previous: Option<String>,
}

impl SyncRouteGuard {
    pub fn activate() -> Self {
        let previous = std::env::var("SDDIA_LAB_ROUTE_SYNC").ok();
        std::env::set_var("SDDIA_LAB_ROUTE_SYNC", "1");
        Self { previous }
    }
}

impl Drop for SyncRouteGuard {
    fn drop(&mut self) {
        match &self.previous {
            Some(v) => std::env::set_var("SDDIA_LAB_ROUTE_SYNC", v),
            None => std::env::remove_var("SDDIA_LAB_ROUTE_SYNC"),
        }
    }
}

pub fn git_abbrev_ref_head(repo: &Path) -> String {
    Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(repo)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

pub fn subscribers_for_event_type(repo: &Path, event_type: &str) -> Result<Vec<Value>, String> {
    let bus = ensure_event_bus_topology(repo)?;
    let subs_path = repo.join(&bus.subscriptions);
    let text = fs::read_to_string(&subs_path)
        .map_err(|e| format!("cannot read event-subscriptions.json: {e}"))?;
    let trimmed = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let registry: Value = serde_json::from_str(trimmed)
        .map_err(|e| format!("cannot read event-subscriptions.json: {e}"))?;
    let plan = plan_route_for_repo(repo, &registry, event_type);
    if plan.dead_letter_no_subscriber {
        return Ok(Vec::new());
    }
    Ok(plan.subscribers)
}

fn fracture_event_content_hash(event_type: &str, payload: &Value) -> String {
    let canonical = json!({
        "event_type": event_type,
        "payload": payload,
    });
    let text = serde_json::to_string(&canonical).unwrap_or_else(|_| "{}".into());
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())[..12].to_string()
}

#[cfg(test)]
pub(crate) fn is_runtime_db_event_path(repo: &Path, path: &Path) -> bool {
    sddia_event_manager_host::path_matches_productive_redb(repo, path)
}

fn find_fracture_stored_event_id(repo: &Path, event: &Value) -> Result<Option<String>, String> {
    let event_type = event
        .get("event_type")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let payload = event.get("payload").cloned().unwrap_or(json!({}));
    let hash = fracture_event_content_hash(event_type, &payload);
    Ok(super::fracture_dedup::find_event_id_by_content_hash(
        repo, &hash,
    ))
}

fn write_pending_domain_event_file(
    repo: &Path,
    event_type: &str,
    emitter_agent: &str,
    payload: Value,
) -> Result<sddia_core::ports::event_manager::EventUri, String> {
    let content_hash = if event_type == "System_Fracture_Detected" {
        Some(fracture_event_content_hash(event_type, &payload))
    } else {
        None
    };
    let event_uuid = Uuid::new_v4().to_string();
    let mut event = json!({
        "event_id": event_uuid,
        "event_type": event_type,
        "timestamp": Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "emitter_agent": emitter_agent,
        "payload": payload,
        "delivery_state": {},
    });
    sddia_eda_catalog::stamp_published_event(repo, &mut event)?;
    if let Some(ref hash) = content_hash {
        if let Some(existing_id) = find_fracture_stored_event_id(repo, &event)? {
            return sddia_core::ports::event_manager::EventUri::new(
                sddia_core::ports::event_manager::EventFamily::Domain,
                existing_id,
            );
        }
        let _ = super::fracture_dedup::record_fracture(
            repo,
            hash,
            &event_uuid,
            event_type,
        );
    }
    let seal = eda_port::publish_ecst(repo, "pending", &event).map_err(|e| e.to_string())?;
    Ok(seal.event_uri)
}

pub fn materialize_pending_domain_event(
    repo: &Path,
    event_type: &str,
    emitter_agent: &str,
    payload: Value,
) -> Result<String, String> {
    let _bus = ensure_event_bus_topology(repo)?;
    let uri = write_pending_domain_event_file(repo, event_type, emitter_agent, payload)?;
    Ok(uri.as_canonical())
}

fn validate_blocking_subscribers(
    repo: &Path,
    event_type: &str,
    target_agent: Option<&str>,
) -> Result<(), String> {
    let subscribers = subscribers_for_event_type(repo, event_type)?;
    if subscribers.is_empty() {
        return Err(format!(
            "blocking: event_type '{event_type}' sin suscriptor válido en event-domain-subscriptions.json"
        ));
    }
    if let Some(target) = target_agent.map(str::trim).filter(|s| !s.is_empty()) {
        let has_agent = subscribers.iter().any(|sub| {
            sub.get("agent")
                .and_then(|v| v.as_str())
                .map(str::trim)
                == Some(target)
        });
        if !has_agent {
            return Err(format!(
                "blocking: agente destino '{target}' no suscripto a '{event_type}'"
            ));
        }
    }
    Ok(())
}

/// Resuelve `event_uri` desde inputs del orquestador (modo blocking / CLI hook).
pub fn resolve_route_event_path(
    repo: &Path,
    process_inputs: &Value,
    blocking: bool,
) -> Result<String, String> {
    if let Some(id) = process_inputs
        .get("event_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Ok(format!("eda://domain/{id}"));
    }

    if let Some(rel) = process_inputs
        .get("event_uri")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Ok(rel.to_string());
    }

    let event_type = process_inputs
        .get("event_type")
        .or_else(|| process_inputs.get("event"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("event_uri o event_type requerido")?;

    if blocking {
        let target = process_inputs
            .get("target")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());
        validate_blocking_subscribers(repo, event_type, target)?;
    }

    let emitter = process_inputs
        .get("emitter_agent")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("git-hook-pre-push");

    let mut payload = process_inputs
        .get("payload")
        .cloned()
        .unwrap_or_else(|| json!({}));
    if !payload.is_object() {
        payload = json!({});
    }
    if let Some(obj) = payload.as_object_mut() {
        if !obj.contains_key("branch") {
            obj.insert("branch".into(), json!(git_abbrev_ref_head(repo)));
        }
    }

    let uri = materialize_pending_domain_event(repo, event_type, emitter, payload)?;
    let parsed = sddia_core::ports::event_manager::EventUri::parse(&uri)
        .map_err(|e| format!("event_id ausente en materialización ({uri}): {e}"))?;
    Ok(format!("eda://domain/{}", parsed.event_id))
}

pub fn is_local_qa_event(event: &Value) -> bool {
    event.get("event_type").and_then(|v| v.as_str()) == Some("Local_QA_Requested")
        || event.get("emitter_agent").and_then(|v| v.as_str()) == Some("git-hook-pre-push")
}

fn iota_timeout_seconds() -> u64 {
    std::env::var("SDDIA_IOTA_TIMEOUT_SECONDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(45)
}

fn status_is_terminal_ok(status: &str) -> bool {
    status == "success" || status.starts_with("skipped")
}

fn process_dispatch_terminal(status: &str) -> bool {
    status == "success" || status.starts_with("skipped")
}


pub(crate) fn should_skip_merged_retroactive(lifecycle_merged: bool, github_merged: bool) -> bool {
    lifecycle_merged || github_merged
}


/// TG-CA1/CA2: silencio selectivo PEC — solo `process_name` + `status` del payload.
fn pec_telegram_silent(process_name: &str, status: &str) -> bool {
    (process_name == "accept-pr" && status == "success")
        || (process_name == "pull-request-review" && status == "failed")
}

fn build_telegram_message_from_event(event: &Value) -> Option<String> {
    let event_type = event.get("event_type").and_then(|v| v.as_str())?;
    let payload = event.get("payload").and_then(|v| v.as_object());
    match event_type {
        "PullRequest_Presented" => {
            let branch = payload
                .and_then(|p| p.get("branch"))
                .and_then(|v| v.as_str())
                .unwrap_or("?");
            let mut lines = vec![format!("PR presentado: {branch}")];
            if let Some(url) = payload
                .and_then(|p| p.get("pr_url"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                lines.push(url.to_string());
            }
            Some(lines.join("\n"))
        }
        "System_Fracture_Detected" => {
            let proc = payload
                .and_then(|p| p.get("process_name"))
                .and_then(|v| v.as_str())
                .unwrap_or("?");
            let trace = payload
                .and_then(|p| p.get("trace_hash"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .or_else(|| {
                    payload
                        .and_then(|p| p.get("error_trace"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().chars().take(120).collect::<String>())
                        .filter(|s| !s.is_empty())
                })
                .unwrap_or_else(|| "sin-traza".into());
            Some(format!("Fractura detectada: {proc}\n{trace}"))
        }
        "Process_Execution_Completed" => {
            let pname = payload
                .and_then(|p| p.get("process_name"))
                .and_then(|v| v.as_str())
                .unwrap_or("?");
            let cid = payload
                .and_then(|p| p.get("correlation_id"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("sin-correlation_id");
            let st = payload
                .and_then(|p| p.get("status"))
                .and_then(|v| v.as_str())
                .unwrap_or("success");
            if pec_telegram_silent(pname, st) {
                return None;
            }
            let cycle = payload
                .and_then(|p| p.get("cycle_phase"))
                .and_then(|v| v.as_str());
            // ADU-CA11/CA12: titular sin failed/failed; cycle solo si aporta.
            let mut title = format!("PEC {st}: {pname}");
            if let Some(c) = cycle {
                if c != "completed" && c != "failed" && c != st {
                    title.push_str(&format!(" ({c})"));
                }
            }
            let mut lines = vec![title];
            if let Some(fp) = payload
                .and_then(|p| p.get("failed_phase"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                lines.push(format!("fase: {fp}"));
            }
            if let Some(err) = payload
                .and_then(|p| p.get("failed_phase_error"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let truncated: String = err.chars().take(120).collect();
                lines.push(format!("motivo: {truncated}"));
            }
            if let Some(branch) = payload
                .and_then(|p| p.get("branch"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                lines.push(format!("rama: {branch}"));
            } else if let Some(pref) = payload
                .and_then(|p| p.get("persist_ref"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                lines.push(format!("persist_ref: {pref}"));
            }
            if let Some(url) = payload
                .and_then(|p| p.get("pr_url"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                lines.push(url.to_string());
            }
            if let Some(notice) = payload
                .and_then(|p| p.get("notice"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let truncated: String = notice.chars().take(120).collect();
                lines.push(format!("aviso: {truncated}"));
            }
            lines.push(format!("correlation_id={cid}"));
            Some(lines.join("\n"))
        }
        "Email_Triaged" => {
            let verdict = payload
                .and_then(|p| p.get("verdict"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if verdict != "actionable" {
                return None;
            }
            let uid = payload
                .and_then(|p| p.get("message_uid"))
                .and_then(|v| v.as_str())
                .unwrap_or("?");
            let from = payload
                .and_then(|p| p.get("from"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("?");
            let subject = payload
                .and_then(|p| p.get("subject"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("(sin asunto)");
            Some(format!(
                "Correo accionable\nfrom={from}\nsubject={subject}\nuid={uid}"
            ))
        }
        "PullRequest_Merged" => super::notify_humanized_pr_merged::pr_merged_static_message(event),
        _ => None,
    }
}

fn invoke_send_telegram_notification(repo: &Path, message: &str) -> Result<(bool, Value), String> {
    let req = json!({"message": message});
    match invoke_tool_capsule_json(repo, "send-telegram-notification", &req, false) {
        Ok(result)
            if result.exit_code == 0 && result.body.get("success") == Some(&json!(true)) =>
        {
            Ok((true, result.body))
        }
        Ok(result) => {
            let err = result
                .body
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("send-telegram-notification failed");
            Ok((false, json!({"error": err})))
        }
        Err(e) => Ok((false, json!({"error": e}))),
    }
}

fn simulate_iota_enabled() -> bool {
    matches!(
        std::env::var("SDDIA_LAB_SIMULATE_IOTA")
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .as_str(),
        "1" | "true" | "yes"
    )
}

/// Extrae traza humana del envelope cápsula (`error` | `feedback` | `message`).
/// Paridad capsule-json-io / sddia-io::emit_error (campo `error`).
fn capsule_error_trace(body: &Value, ok: bool) -> String {
    body.get("error")
        .or_else(|| body.get("feedback"))
        .or_else(|| body.get("message"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(if ok { "ok" } else { "iota publish failed" })
        .to_string()
}

fn is_valid_iota_anchor(ds: &Map<String, Value>) -> bool {
    // AUT-197 / AC-1: solo digest real. Nunca contains_key(cumulo*) ni merkle sin digest.
    let digest_ok = ds
        .get("transaction_digest")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .map(digest_is_valid)
        .unwrap_or(false);
    if ds.get("merkle_anchored").and_then(|v| v.as_bool()) == Some(true) {
        return digest_ok;
    }
    digest_ok
}

fn resolve_eda_proofs_dir(repo: &Path) -> PathBuf {
    if let Ok(cfg) = super::workspace::load_paths_config(repo) {
        if let Some(p) = cfg
            .get("eda_instance")
            .and_then(|e| e.get("proofs"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let pb = PathBuf::from(p);
            return if pb.is_absolute() {
                pb
            } else {
                repo.join(pb)
            };
        }
    }
    repo.join(".SddIA").join("proofs")
}

fn resolve_dlt_reanchor_dir(repo: &Path) -> PathBuf {
    if let Ok(cfg) = super::workspace::load_paths_config(repo) {
        if let Some(p) = cfg
            .get("eda_instance")
            .and_then(|e| e.get("dlt_reanchor"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let pb = PathBuf::from(p);
            return if pb.is_absolute() {
                pb
            } else {
                repo.join(pb)
            };
        }
    }
    repo.join(".SddIA").join("dlt").join("reanchor-queue")
}

fn iota_relay_health_url() -> String {
    if let Ok(url) = std::env::var("IOTA_PUBLISH_RELAY_URL") {
        let t = url.trim();
        if !t.is_empty() {
            if let Some(base) = t.strip_suffix("/v1/publish") {
                return format!("{base}/health");
            }
        }
    }
    let host = std::env::var("IOTA_PUBLISH_RELAY_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = std::env::var("IOTA_PUBLISH_RELAY_PORT").unwrap_or_else(|_| "8787".into());
    format!("http://{host}:{port}/health")
}

fn iota_relay_health_ok() -> bool {
    let url = iota_relay_health_url();
    let out = Command::new("curl")
        .args(["-sf", "--max-time", "2", &url])
        .output();
    matches!(out, Ok(o) if o.status.success())
}

fn enqueue_dlt_reanchor(repo: &Path, event_uuid: &str, path: &Path, error_trace: &str) {
    let dir = resolve_dlt_reanchor_dir(repo);
    let _ = fs::create_dir_all(&dir);
    let entry = json!({
        "event_uuid": event_uuid,
        "path": path.to_string_lossy(),
        "error_trace": error_trace,
        "queued_at": Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
    });
    let target = dir.join(format!("{event_uuid}.json"));
    let _ = write_json_atomic(&target, &entry);
}

fn classify_batch_anchor_friction(causa: &str) -> (&'static str, String) {
    let lower = causa.to_lowercase();
    if causa.contains("capsule-stale-hash") || causa.contains("capsule-stale:") {
        (
            "F-CAPSULA-BINARIO-FOSIL",
            format!("merkle-batch-preseal failed: {causa}"),
        )
    } else if lower.contains("iota-relay-publish-error") {
        (
            "F-DLT-PUBLISH-ERROR",
            format!("merkle-batch-preseal failed: {causa}"),
        )
    } else if lower.contains("iota-relay-unreachable")
        || lower.contains("relay-unreachable")
        || (lower.contains("relay") && lower.contains("health"))
    {
        (
            "F-DLT-RELAY-SIN-SUPERVISOR",
            format!("merkle-batch-preseal failed: {causa}"),
        )
    } else if lower.contains("campo obligatorio") || lower.contains("payload") {
        (
            "F-CAPSULA-CONTRATO-ENTRADA",
            format!("merkle-batch-preseal failed: {causa}"),
        )
    } else {
        (
            "F-DLT-BATCH-ANCHOR",
            format!("merkle-batch-preseal failed: {causa}"),
        )
    }
}

fn dlt_transient_network_trace(causa: &str) -> bool {
    let t = causa.to_lowercase();
    t.contains("enetunreach")
        || t.contains("etimedout")
        || t.contains("enotfound")
        || t.contains("network is unreachable")
        || t.contains("connection timed out")
}

fn dlt_transient_gas_version_trace(causa: &str) -> bool {
    let t = causa.to_lowercase();
    t.contains("is not available for consumption") && t.contains("current version:")
}

/// Quórum IOTA: objeto propio bloqueado por otra transacción. Hermano de la
/// colisión de gas; otra cadena. No cubre «issues with transaction inputs» a secas.
fn dlt_transient_object_lock_trace(causa: &str) -> bool {
    causa
        .to_lowercase()
        .contains("reserved for another transaction")
}

fn dlt_transient_error_trace(causa: &str) -> bool {
    dlt_transient_network_trace(causa)
        || dlt_transient_gas_version_trace(causa)
        || dlt_transient_object_lock_trace(causa)
}

fn emit_dlt_batch_fracture(repo: &Path, causa: &str) {
    if dlt_transient_error_trace(causa) {
        return;
    }
    let (friction_id, error_trace) = classify_batch_anchor_friction(causa);
    let payload = json!({
        "process_name": "route-domain-event",
        "error_trace": error_trace,
        "agent_emitter": "execute-process",
        "attempted_action": "merkle-batch-preseal",
        "friction_id": friction_id,
    });
    let _ = write_pending_domain_event_file(
        repo,
        "System_Fracture_Detected",
        "execute-process",
        payload,
    );
}

fn stamp_batch_anchor_error(
    repo: &Path,
    bus: &EventBusTopology,
    event_paths_by_uuid: &HashMap<String, PathBuf>,
    uuids: &[String],
    causa: &str,
) {
    for uuid in uuids {
        let pending_rel = event_paths_by_uuid
            .get(uuid)
            .cloned()
            .or_else(|| resolve_batch_pending_event_path(bus, uuid));
        if let Some(rel) = pending_rel.filter(|_| bus_pending_fs_active(bus)) {
            let event_path = if rel.is_absolute() {
                rel
            } else {
                repo.join(&rel)
            };
            // Defensa: no sintetizar ni escribir `<repo_root>/<uuid>.json`.
            let leak = repo.join(format!("{uuid}.json"));
            if event_path == leak {
                upsert_batch_iota_preseal_attestation(
                    repo,
                    uuid,
                    &json!({ "last_batch_anchor_error": causa }),
                );
                let proofs_path = resolve_eda_proofs_dir(repo).join(format!("{uuid}.json"));
                enqueue_dlt_reanchor(repo, uuid, &proofs_path, causa);
                continue;
            }
            #[cfg(test)]
            {
                if let Ok(text) = fs::read_to_string(&event_path) {
                    if let Ok(mut event) = serde_json::from_str::<Value>(&text) {
                        if let Some(obj) = event.as_object_mut() {
                            if !obj.contains_key("delivery_state") {
                                obj.insert("delivery_state".to_string(), json!({}));
                            }
                            if let Some(ds) =
                                obj.get_mut("delivery_state").and_then(|v| v.as_object_mut())
                            {
                                ds.insert(
                                    "last_batch_anchor_error".to_string(),
                                    json!(causa),
                                );
                            }
                        }
                        let _ = write_json_atomic(&event_path, &event);
                    }
                }
            }
            enqueue_dlt_reanchor(repo, uuid, &event_path, causa);
        } else {
            // Modo EventManagerPort: error en proofs; reanchor apunta a proofs (no raíz).
            upsert_batch_iota_preseal_attestation(
                repo,
                uuid,
                &json!({ "last_batch_anchor_error": causa }),
            );
            let proofs_path = resolve_eda_proofs_dir(repo).join(format!("{uuid}.json"));
            enqueue_dlt_reanchor(repo, uuid, &proofs_path, causa);
        }
    }
}

#[cfg(test)]
fn bus_dir_abs(repo: &Path, dir: &str) -> PathBuf {
    let p = Path::new(dir);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        repo.join(dir)
    }
}

/// Localiza el JSON del evento: path grabado, luego pending → processed → dead-letter por UUID.
fn resolve_reanchor_event_path(
    repo: &Path,
    bus: &EventBusTopology,
    uuid: &str,
    stored_path: &Path,
) -> Option<PathBuf> {
    let stored = if stored_path.is_absolute() {
        stored_path.to_path_buf()
    } else {
        repo.join(stored_path)
    };
    #[cfg(not(test))]
    {
        let _ = (bus, uuid);
        if stored.is_file() {
            return None;
        }
        Some(stored)
    }
    #[cfg(test)]
    {
        if stored.is_file() {
            return Some(stored);
        }
        let fname = format!("{uuid}.json");
        for dir in [&bus.pending, &bus.processed, &bus.dead_letter] {
            let p = bus_dir_abs(repo, dir).join(&fname);
            if p.is_file() {
                return Some(p);
            }
        }
        None
    }
}

fn try_drain_dlt_reanchor_queue(repo: &Path, bus: &EventBusTopology) {
    if simulate_iota_enabled() || !iota_relay_health_ok() {
        return;
    }
    let dir = resolve_dlt_reanchor_dir(repo);
    if !dir.is_dir() {
        return;
    }
    let mut queue_files = vec![];
    let mut payloads = vec![];
    let mut uuids = vec![];
    let mut paths_by_uuid: HashMap<String, PathBuf> = HashMap::new();

    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    for ent in entries.flatten() {
        let p = ent.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&p) else {
            continue;
        };
        let Ok(body) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let Some(uuid) = body.get("event_uuid").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(path_str) = body.get("path").and_then(|v| v.as_str()) else {
            continue;
        };
        let stored = PathBuf::from(path_str);
        let Some(event_path) = resolve_reanchor_event_path(repo, bus, uuid, &stored) else {
            continue;
        };
        let Ok(Some(event)) = eda_port::load_dispatched(repo, uuid, &event_path) else {
            continue;
        };
        if let Some(ds) = event.get("delivery_state").and_then(|v| v.as_object()) {
            if is_valid_iota_anchor(ds) {
                let _ = fs::remove_file(&p);
                continue;
            }
        }
        let payload = event.get("payload").cloned().unwrap_or(json!({}));
        let mut buf = Vec::new();
        let formatter = serde_json::ser::CompactFormatter;
        let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
        if serde::Serialize::serialize(&payload, &mut ser).is_err() {
            continue;
        }
        payloads.push(String::from_utf8(buf).unwrap_or_default());
        uuids.push(uuid.to_string());
        paths_by_uuid.insert(uuid.to_string(), event_path);
        queue_files.push(p);
    }

    if payloads.is_empty() {
        return;
    }

    let payload = json!({
        "action": "publish_immutable_data",
        "network": "testnet",
        "payload": payloads,
    });
    let repo_buf = repo.to_path_buf();
    let handle = thread::spawn(move || {
        invoke_tool_capsule_json(&repo_buf, "iota-immutable-publisher", &payload, false)
    });

    let ok = match handle.join() {
        Ok(Ok(result)) => {
            let body = result.body;
            if body.get("success").and_then(|v| v.as_bool()).unwrap_or(false) {
                let digest_ok = body
                    .get("result")
                    .and_then(|r| r.get("transaction_digest"))
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .map(digest_is_valid)
                    .unwrap_or(false);
                if digest_ok {
                    apply_merkle_batch_success(repo, bus, &uuids, &paths_by_uuid, &body);
                    true
                } else {
                    let causa = "batch-preseal-missing-digest";
                    stamp_batch_anchor_error(repo, bus, &paths_by_uuid, &uuids, causa);
                    emit_dlt_batch_fracture(repo, causa);
                    false
                }
            } else {
                let causa = capsule_error_trace(&body, false);
                stamp_batch_anchor_error(repo, bus, &paths_by_uuid, &uuids, &causa);
                emit_dlt_batch_fracture(repo, &causa);
                false
            }
        }
        Ok(Err(e)) => {
            let causa = format!("iota-invoke: {e}");
            stamp_batch_anchor_error(repo, bus, &paths_by_uuid, &uuids, &causa);
            emit_dlt_batch_fracture(repo, &causa);
            false
        }
        Err(_) => {
            let causa = "iota-thread-panicked";
            stamp_batch_anchor_error(repo, bus, &paths_by_uuid, &uuids, causa);
            emit_dlt_batch_fracture(repo, causa);
            false
        }
    };

    if ok {
        for q in queue_files {
            let _ = fs::remove_file(&q);
        }
    }
}

fn apply_merkle_batch_success(
    repo: &Path,
    _bus: &EventBusTopology,
    uuids: &[String],
    paths_by_uuid: &HashMap<String, PathBuf>,
    body: &Value,
) {
    let digest = body
        .get("result")
        .and_then(|r| r.get("transaction_digest"))
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let merkle_root = body
        .get("result")
        .and_then(|r| r.get("merkle_root"))
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let proofs = body
        .get("result")
        .and_then(|r| r.get("merkle_proofs"))
        .and_then(|v| v.as_array());
    let proofs_dir = resolve_eda_proofs_dir(repo);
    let _ = fs::create_dir_all(&proofs_dir);

    for (i, uuid) in uuids.iter().enumerate() {
        if let Some(proofs) = proofs {
            if let Some(proof) = proofs.get(i) {
                let proof_path = proofs_dir.join(format!("{uuid}.json"));
                let _ = fs::write(
                    &proof_path,
                    serde_json::to_string_pretty(proof).unwrap_or_default(),
                );
            }
        }
        if let Some(event_path) = paths_by_uuid.get(uuid) {
            if let Ok(text) = fs::read_to_string(event_path) {
                if let Ok(mut event) = serde_json::from_str::<Value>(&text) {
                    if let Some(obj) = event.as_object_mut() {
                        if !obj.contains_key("delivery_state") {
                            obj.insert("delivery_state".to_string(), json!({}));
                        }
                        if let Some(ds) = obj.get_mut("delivery_state").and_then(|v| v.as_object_mut()) {
                            ds.insert("cumulo".to_string(), json!("success"));
                            ds.insert("merkle_anchored".to_string(), json!(true));
                            ds.remove("last_batch_anchor_error");
                            if let Some(ref d) = digest {
                                ds.insert("transaction_digest".to_string(), json!(d));
                            }
                            if let Some(ref root) = merkle_root {
                                ds.insert("merkle_root".to_string(), json!(root));
                            }
                        }
                    }
                    let _ = write_json_atomic(event_path, &event);
                }
            }
        }
    }
}

fn batch_anchor_error_trace(event: &Value) -> String {
    let causa = event
        .get("delivery_state")
        .and_then(|ds| ds.get("last_batch_anchor_error"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("batch-missing-merkle-anchor");
    format!("batch-anchor-failed: {causa}")
}

fn lab_sim_iota_digest() -> String {
    format!("lab-sim-{}", &Uuid::new_v4().simple().to_string()[..24])
}

/// AUT-216 / D1: pending FS legacy activo (no modo EventManagerPort).
fn bus_pending_fs_active(bus: &EventBusTopology) -> bool {
    let pending = bus.pending.trim();
    !pending.is_empty() && eda_port::is_filesystem_rel(pending)
}

/// AUT-216 / D1: `Some(pending/{uuid}.json)` solo si FS pending activo; `None` en modo puerto.
fn resolve_batch_pending_event_path(bus: &EventBusTopology, uuid: &str) -> Option<PathBuf> {
    if !bus_pending_fs_active(bus) {
        return None;
    }
    Some(PathBuf::from(bus.pending.trim()).join(format!("{uuid}.json")))
}

/// Upsert no destructivo de atestación preseal bajo `.SddIA/proofs/<uuid>.json`.
fn upsert_batch_iota_preseal_attestation(repo: &Path, uuid: &str, attestation: &Value) {
    let proofs_dir = resolve_eda_proofs_dir(repo);
    let _ = fs::create_dir_all(&proofs_dir);
    let proof_path = proofs_dir.join(format!("{uuid}.json"));
    let existing = if proof_path.is_file() {
        fs::read_to_string(&proof_path)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    } else {
        None
    };
    let root = match existing {
        Some(Value::Object(mut map)) => {
            if let Some(prev) = map.get("batch_iota_preseal").and_then(|v| v.as_object()) {
                let mut merged = prev.clone();
                if let Some(att) = attestation.as_object() {
                    for (k, v) in att {
                        merged.insert(k.clone(), v.clone());
                    }
                } else {
                    map.insert("batch_iota_preseal".to_string(), attestation.clone());
                    let body = Value::Object(map);
                    let _ = write_json_atomic(&proof_path, &body);
                    return;
                }
                map.insert("batch_iota_preseal".to_string(), Value::Object(merged));
            } else {
                map.insert("batch_iota_preseal".to_string(), attestation.clone());
            }
            Value::Object(map)
        }
        Some(other) => json!({
            "merkle_proof": other,
            "batch_iota_preseal": attestation,
        }),
        None => json!({
            "batch_iota_preseal": attestation,
        }),
    };
    let _ = write_json_atomic(&proof_path, &root);
}

fn stamp_batch_iota_preseal(
    repo: &Path,
    bus: &EventBusTopology,
    event_paths_by_uuid: &HashMap<String, PathBuf>,
    uuids: &[String],
    digest: Option<&str>,
    merkle_root: Option<&str>,
    proofs: Option<&[Value]>,
) {
    let proofs_dir = resolve_eda_proofs_dir(repo);
    if proofs.is_some() {
        let _ = fs::create_dir_all(&proofs_dir);
    }
    let fs_active = bus_pending_fs_active(bus);
    for (i, uuid) in uuids.iter().enumerate() {
        if let Some(proofs) = proofs {
            if let Some(proof) = proofs.get(i) {
                let proof_path = proofs_dir.join(format!("{uuid}.json"));
                let _ = fs::write(
                    &proof_path,
                    serde_json::to_string_pretty(proof).unwrap_or_default(),
                );
            }
        }

        let pending_rel = event_paths_by_uuid
            .get(uuid)
            .cloned()
            .or_else(|| resolve_batch_pending_event_path(bus, uuid));
        let pending_abs = pending_rel.map(|p| {
            if p.is_absolute() {
                p
            } else {
                repo.join(p)
            }
        });

        let mut event = if fs_active {
            pending_abs
                .as_ref()
                .and_then(|event_path| {
                    fs::read_to_string(event_path)
                        .ok()
                        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                })
        } else {
            None
        };
        if event.is_none() {
            event = eda_port::load_dispatched(repo, uuid, Path::new(""))
                .ok()
                .flatten();
        }
        let Some(mut event) = event else {
            continue;
        };
        if let Some(obj) = event.as_object_mut() {
            if !obj.contains_key("delivery_state") {
                obj.insert("delivery_state".to_string(), json!({}));
            }
            if let Some(ds) = obj
                .get_mut("delivery_state")
                .and_then(|v| v.as_object_mut())
            {
                ds.insert("cumulo".to_string(), json!("success"));
                ds.insert("merkle_anchored".to_string(), json!(true));
                ds.remove("last_batch_anchor_error");
                if let Some(d) = digest {
                    ds.insert("transaction_digest".to_string(), json!(d));
                }
                if let Some(root) = merkle_root {
                    ds.insert("merkle_root".to_string(), json!(root));
                }
            }
        }

        let attestation = event
            .get("delivery_state")
            .cloned()
            .unwrap_or_else(|| json!({}));

        if fs_active {
            if let Some(ref event_path) = pending_abs {
                // Defensa: nunca materializar `<repo_root>/<uuid>.json`.
                let leak = repo.join(format!("{uuid}.json"));
                if event_path == &leak {
                    upsert_batch_iota_preseal_attestation(repo, uuid, &attestation);
                } else {
                    if let Some(parent) = event_path.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    let _ = write_json_atomic(event_path, &event);
                }
            }
        } else {
            // Modo EventManagerPort: atestación en proofs (+ seal_dlt); sin JSON en raíz.
            upsert_batch_iota_preseal_attestation(repo, uuid, &attestation);
            if let Some(d) = digest.filter(|s| digest_is_valid(s)) {
                if let Err(e) = persist_external_dlt_seal(repo, uuid, d) {
                    eprintln!("[stamp_batch_iota_preseal] seal_dlt fail-soft uuid={uuid}: {e}");
                }
            }
        }
    }
}

/// Tras pre-sellado Merkle, fusiona ancla en el ECST cargado desde store
/// (`publish_ecst` es no-op si el `event_id` ya existe).
/// AUT-216: FS pending → lee `{pending}/{uuid}.json`; modo puerto → `.SddIA/proofs/{uuid}.json`.
fn merge_batch_preseal_from_pending_file(
    repo: &Path,
    bus: &EventBusTopology,
    event_uuid: &str,
    event: &mut Value,
) {
    let src_val = if bus_pending_fs_active(bus) {
        let path = repo
            .join(bus.pending.trim())
            .join(format!("{event_uuid}.json"));
        let Ok(text) = fs::read_to_string(&path) else {
            return;
        };
        let Ok(stored) = serde_json::from_str::<Value>(&text) else {
            return;
        };
        stored.get("delivery_state").cloned()
    } else {
        let proof_path = resolve_eda_proofs_dir(repo).join(format!("{event_uuid}.json"));
        let Ok(text) = fs::read_to_string(&proof_path) else {
            return;
        };
        let Ok(stored) = serde_json::from_str::<Value>(&text) else {
            return;
        };
        stored
            .get("batch_iota_preseal")
            .cloned()
            .or_else(|| stored.get("delivery_state").cloned())
    };
    let Some(src_val) = src_val else {
        return;
    };
    let Some(src) = src_val.as_object() else {
        return;
    };
    if !is_valid_iota_anchor(src) {
        return;
    }
    if let Some(ds) = event.get_mut("delivery_state").and_then(|v| v.as_object_mut()) {
        for key in [
            "transaction_digest",
            "merkle_anchored",
            "merkle_root",
            "cumulo",
        ] {
            if let Some(v) = src.get(key) {
                ds.insert(key.to_string(), v.clone());
            }
        }
        ds.remove("last_batch_anchor_error");
    } else if let Some(obj) = event.as_object_mut() {
        obj.insert("delivery_state".to_string(), src_val);
    }
}

/// Pre-sellado Merkle del lote. En lab (`SDDIA_LAB_SIMULATE_IOTA`) no invoca la cápsula.
fn apply_batch_iota_preseal(
    repo: &Path,
    bus: &EventBusTopology,
    payloads_to_anchor: Vec<String>,
    uuids_to_anchor: Vec<String>,
    event_paths_by_uuid: &HashMap<String, PathBuf>,
) {
    if payloads_to_anchor.is_empty() {
        return;
    }
    if simulate_iota_enabled() {
        let digest = lab_sim_iota_digest();
        stamp_batch_iota_preseal(
            repo,
            bus,
            event_paths_by_uuid,
            &uuids_to_anchor,
            Some(&digest),
            None,
            None,
        );
        return;
    }

    let payload = json!({
        "action": "publish_immutable_data",
        "network": "testnet",
        "payload": payloads_to_anchor,
    });

    let repo_buf = repo.to_path_buf();
    let handle = std::thread::spawn(move || {
        invoke_tool_capsule_json(&repo_buf, "iota-immutable-publisher", &payload, false)
    });

    match handle.join() {
        Ok(Ok(result)) => {
            let body = result.body;
            if body
                .get("success")
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false)
            {
                let digest = body
                    .get("result")
                    .and_then(|r| r.get("transaction_digest"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                let merkle_root = body
                    .get("result")
                    .and_then(|r| r.get("merkle_root"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                let proofs = body
                    .get("result")
                    .and_then(|r| r.get("merkle_proofs"))
                    .and_then(|v| v.as_array())
                    .cloned();
                // AUT-197 / AC-2: success de cápsula sin digest válido → fail-closed (no stamp merkle).
                if digest.as_deref().map(digest_is_valid).unwrap_or(false) {
                    stamp_batch_iota_preseal(
                        repo,
                        bus,
                        event_paths_by_uuid,
                        &uuids_to_anchor,
                        digest.as_deref(),
                        merkle_root.as_deref(),
                        proofs.as_deref(),
                    );
                } else {
                    let causa = match digest.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                        Some(d) => format!("batch-preseal-invalid-digest:{d}"),
                        None => "batch-preseal-missing-digest".to_string(),
                    };
                    eprintln!("[route_domain_batch] pre-sellado Merkle sin digest válido: {causa}");
                    stamp_batch_anchor_error(
                        repo,
                        bus,
                        event_paths_by_uuid,
                        &uuids_to_anchor,
                        &causa,
                    );
                    emit_dlt_batch_fracture(repo, &causa);
                }
            } else {
                let causa = capsule_error_trace(&body, false);
                eprintln!("[route_domain_batch] pre-sellado Merkle falló: {causa}");
                stamp_batch_anchor_error(
                    repo,
                    bus,
                    event_paths_by_uuid,
                    &uuids_to_anchor,
                    &causa,
                );
                emit_dlt_batch_fracture(repo, &causa);
            }
        }
        Ok(Err(e)) => {
            let causa = e;
            eprintln!("[route_domain_batch] invoke cápsula: {causa}");
            stamp_batch_anchor_error(
                repo,
                bus,
                event_paths_by_uuid,
                &uuids_to_anchor,
                &causa,
            );
            emit_dlt_batch_fracture(repo, &causa);
        }
        Err(_) => {
            let causa = "iota-thread-panicked".to_string();
            eprintln!("[route_domain_batch] {causa}");
            stamp_batch_anchor_error(
                repo,
                bus,
                event_paths_by_uuid,
                &uuids_to_anchor,
                &causa,
            );
            emit_dlt_batch_fracture(repo, &causa);
        }
    }
}

fn invoke_iota_publisher(repo: &Path, event: &Value) -> (bool, String, i32, Option<String>) {
    if simulate_iota_enabled() {
        return (true, "lab-simulated".into(), 0, Some(lab_sim_iota_digest()));
    }
    let payload = json!({
        "action": "publish_immutable_data",
        "network": "testnet",
        "payload": serde_json::to_string(&external_anchor_document(event)).unwrap_or_default(),
    });
    let _timeout = iota_timeout_seconds();
    let repo = repo.to_path_buf();
    let handle = thread::spawn(move || {
        invoke_tool_capsule_json(&repo, "iota-immutable-publisher", &payload, false)
    });
    let result = match handle.join() {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => {
            return (false, e, 1, None);
        }
        Err(_) => return (false, "iota thread panicked".into(), 1, None),
    };
    let body = &result.body;
    let ok = body.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
    let digest = body
        .get("result")
        .and_then(|r| r.get("transaction_digest"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let feedback = capsule_error_trace(body, ok);
    (ok, feedback, if ok { 0 } else { result.exit_code }, digest)
}

fn invoke_execute_action(repo: &Path, action: &str, payload: &Value) -> Result<(bool, String, i32), String> {
    match super::capsules::invoke_action(repo, action, payload) {
        Ok(data) => {
            let ok = data.get("success").and_then(|v| v.as_bool()).unwrap_or(true);
            let exit_code = data
                .get("exitCode")
                .and_then(|v| v.as_i64())
                .unwrap_or(if ok { 0 } else { 1 }) as i32;
            let err = data
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("action failed")
                .to_string();
            Ok((ok, err, exit_code))
        }
        Err(e) => Ok((false, e, 1)),
    }
}

fn pull_request_review_precheck(
    repo: &Path,
    branch: &str,
    pr_url: Option<&str>,
    payload: &Value,
) -> (bool, Option<String>, Value) {
    let target = payload
        .get("target_branch")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("main");
    let lifecycle = resolve_pull_request_lifecycle(repo, branch, pr_url, target);
    let merged = lifecycle.get("merged");
    let on_remote = lifecycle.get("branch_on_remote").and_then(|v| v.as_bool()) == Some(true);
    if merged == Some(&json!(true)) {
        return (true, None, lifecycle);
    }
    if merged == Some(&json!(false)) && !on_remote {
        let pr_num = lifecycle.get("pr_number");
        return (
            false,
            Some(format!(
                "pull-request-review: rama ausente en origin y PR no mergeado (branch={branch}, pr={pr_num:?})"
            )),
            lifecycle,
        );
    }
    if merged.is_none() && !on_remote {
        if is_lab_simulated_pr_url(pr_url) {
            let mut lifecycle_obj = lifecycle.clone();
            if let Some(obj) = lifecycle_obj.as_object_mut() {
                obj.insert("lab_simulated".into(), json!(true));
                let diag = obj
                    .entry("diagnostics")
                    .or_insert_with(|| json!([]));
                if let Some(arr) = diag.as_array_mut() {
                    if !arr.iter().any(|v| v.as_str() == Some("lab:simulated-url")) {
                        arr.push(json!("lab:simulated-url"));
                    }
                }
            }
            return (true, None, lifecycle_obj);
        }
        let diag = lifecycle.get("diagnostics").cloned().unwrap_or(json!([]));
        return (
            false,
            Some(format!(
                "pull-request-review: no se pudo resolver ciclo de vida del PR (branch={branch}; diagnostics={diag})"
            )),
            lifecycle,
        );
    }
    (true, None, lifecycle)
}

fn dispatch_process_subscriber(
    repo: &Path,
    process_key: &str,
    process_inputs: Value,
) -> (String, i32) {
    match invoke_process_full(repo, process_key, &process_inputs) {
        Ok(envelope) => {
            let exit_code = envelope
                .get("status_code")
                .or_else(|| envelope.get("exit_code"))
                .and_then(|v| v.as_i64())
                .unwrap_or(if envelope.get("success").and_then(|v| v.as_bool()) == Some(true) {
                    0
                } else {
                    1
                }) as i32;
            if let Some(ds) = envelope
                .get("data")
                .and_then(|d| d.get("delivery_status"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return (ds.to_string(), exit_code);
            }
            let ok = envelope.get("success").and_then(|v| v.as_bool()) == Some(true) && exit_code == 0;
            if ok {
                ("success".into(), 0)
            } else {
                let err = envelope
                    .get("error")
                    .or_else(|| envelope.get("message"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("process failed")
                    .to_string();
                (err, exit_code)
            }
        }
        Err(e) => (e, 1),
    }
}

const PPR_DEDUPE_NS: &str = "ppr-presented-dedupe";

pub(crate) fn ppr_dedupe_hex(branch: &str, head_commit: &str) -> String {
    let mut h = Sha256::new();
    h.update(branch.as_bytes());
    h.update(b"|");
    h.update(head_commit.as_bytes());
    format!("{:x}", h.finalize())
}

fn resolve_ppr_head_commit(repo: &Path, branch: &str) -> Option<String> {
    for r in [branch.to_string(), format!("refs/heads/{branch}")] {
        if let Ok(data) = invoke_git_manager(repo, "get_last_commit", &json!({ "ref": r })) {
            if let Some(h) = data
                .get("commitHash")
                .or_else(|| data.get("commit_hash"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return Some(h.to_string());
            }
        }
    }
    None
}

fn persist_ppr_dedupe_proof(
    repo: &Path,
    branch: &str,
    head_commit: &str,
    hex: &str,
    kind: &str,
    event: &Value,
    holder_event_id: Option<&str>,
) -> Result<PathBuf, String> {
    let dir = resolve_eda_proofs_dir(repo).join(PPR_DEDUPE_NS);
    fs::create_dir_all(&dir).map_err(|e| format!("ppr-dedupe mkdir: {e}"))?;
    let suffix = if kind == "hit" {
        let discarded = event
            .get("event_id")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        format!("{hex}-discard-{discarded}.json")
    } else {
        format!("{hex}.json")
    };
    let path = dir.join(suffix);
    let payload = json!({
        "kind": format!("ppr-presented-dedupe-{kind}"),
        "timestamp": Utc::now().to_rfc3339(),
        "branch": branch,
        "head_commit": head_commit,
        "lock_hex": hex,
        "holder_event_id": holder_event_id.filter(|s| !s.is_empty()),
        "discarded_event_id": event.get("event_id").and_then(|v| v.as_str()).filter(|s| !s.is_empty()),
        "event_type": event.get("event_type").and_then(|v| v.as_str()),
        "reason": "ppr_dedupe_branch_commit",
    });
    fs::write(
        &path,
        serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("ppr-dedupe proof write: {e}"))?;
    Ok(path)
}


/// AUT-194: cobertura de `qa-attestation/1.0` para auto-sanado de lápidas en Local_QA.
/// No fuerza `delta_class=active` (peaje accept-pr); si `tree_sha` falla → no cubre.
fn ppr_dedupe_attestation_covers(
    repo: &Path,
    branch: &str,
    head_commit: &str,
    event: &Value,
) -> bool {
    let Ok(tree_sha) = qa_attestation::tree_sha_for_commit(repo, head_commit) else {
        return false;
    };
    let path = qa_attestation::attestation_path_for_branch(repo, branch);
    let delta_class = event
        .get("payload")
        .and_then(|p| p.get("delta_class"))
        .and_then(|v| v.as_str());
    let Ok(hit) = qa_attestation::validate_attestation_file(&path, &tree_sha, delta_class) else {
        return false;
    };
    let requested = qa_profile::qa_profile_from_event_payload(event)
        .unwrap_or_else(|| PROFILE_FULL.to_string());
    if requested == PROFILE_DOCS_ONLY {
        hit.qa_profile == PROFILE_DOCS_ONLY || hit.qa_profile == PROFILE_FULL
    } else {
        hit.qa_profile == PROFILE_FULL
    }
}

/// ADU-CA3/CA4: gate pre-dispatch. `Ok(Some(hex))` = acquired; `Ok(None)` = fail-open;
/// `Err((status, reason, code))` = skip durable.
/// AUT-194: lock en vuelo siempre skip; Local_QA puede auto-sanar `{hex}.json` sin atestación vigente.
pub(crate) fn try_acquire_ppr_dedupe(
    repo: &Path,
    branch: &str,
    head_commit: &str,
    event: &Value,
) -> Result<Option<String>, (String, Option<String>, i32)> {
    let hex = ppr_dedupe_hex(branch, head_commit);
    let dir = resolve_eda_proofs_dir(repo).join(PPR_DEDUPE_NS);
    let _ = fs::create_dir_all(&dir);
    let proof_path = dir.join(format!("{hex}.json"));
    let lock_path = dir.join(format!("{hex}.lock"));

    // AC-3: lock en vuelo → skip determinista (sin sanar).
    if lock_path.is_file() {
        let holder = fs::read_to_string(&lock_path).ok();
        let _ = persist_ppr_dedupe_proof(
            repo,
            branch,
            head_commit,
            &hex,
            "hit",
            event,
            holder.as_deref(),
        );
        return Err((
            "skipped-ppr-dedupe".into(),
            Some("ppr_dedupe_branch_commit".into()),
            0,
        ));
    }

    // AC-2: lápida presente — Local_QA sin atestación que cubra → auto-sanar.
    if proof_path.is_file() {
        let should_sanitize = is_local_qa_event(event)
            && !ppr_dedupe_attestation_covers(repo, branch, head_commit, event);
        if should_sanitize {
            let _ = fs::remove_file(&proof_path);
        } else {
            let holder = fs::read_to_string(&proof_path)
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .and_then(|v| {
                    v.get("holder_event_id")
                        .and_then(|x| x.as_str())
                        .map(str::to_string)
                });
            let _ = persist_ppr_dedupe_proof(
                repo,
                branch,
                head_commit,
                &hex,
                "hit",
                event,
                holder.as_deref(),
            );
            return Err((
                "skipped-ppr-dedupe".into(),
                Some("ppr_dedupe_branch_commit".into()),
                0,
            ));
        }
    }

    match OpenOptions::new().write(true).create_new(true).open(&lock_path) {
        Ok(mut f) => {
            let eid = event.get("event_id").and_then(|v| v.as_str()).unwrap_or("");
            let _ = writeln!(f, "{eid}");
            Ok(Some(hex))
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let _ = persist_ppr_dedupe_proof(repo, branch, head_commit, &hex, "hit", event, None);
            Err((
                "skipped-ppr-dedupe".into(),
                Some("ppr_dedupe_branch_commit".into()),
                0,
            ))
        }
        Err(_) => Ok(None), // fail-open
    }
}

/// AUT-194 AC-1: sella `{hex}.json` solo si dispatch terminal OK + exit 0; siempre limpia lock.
pub(crate) fn release_ppr_dedupe(
    repo: &Path,
    branch: &str,
    head_commit: &str,
    hex: &str,
    event: &Value,
    status: &str,
    exit_code: i32,
) {
    let dir = resolve_eda_proofs_dir(repo).join(PPR_DEDUPE_NS);
    let lock_path = dir.join(format!("{hex}.lock"));
    if process_dispatch_terminal(status) && exit_code == 0 {
        let holder = event.get("event_id").and_then(|v| v.as_str());
        let _ = persist_ppr_dedupe_proof(repo, branch, head_commit, hex, "complete", event, holder);
    }
    let _ = fs::remove_file(&lock_path);
}

pub(crate) fn build_ecst_subscriber_inputs(
    repo: &Path,
    event: &Value,
    event_path: Option<&Path>,
) -> Map<String, Value> {
    let mut process_inputs = Map::new();
    process_inputs.insert("event".into(), event.clone());
    if let Some(eid) = event.get("event_id").and_then(|v| v.as_str()) {
        process_inputs.insert("event_id".into(), json!(eid));
    }
    if let Some(path) = event_path {
        let rel = rel_event_path(repo, path);
        process_inputs.insert("event_uri".into(), json!(rel));
    }
    process_inputs
}

/// Resultado del ensamblado de inputs antes de `dispatch_process_subscriber` (AUT-58).
#[derive(Debug)]
pub(crate) enum AssembleProcessInputs {
    Invoke(Map<String, Value>),
    Skip { status: String, exit_code: i32 },
    Fail { reason: String, exit_code: i32 },
}

/// Inputs de despacho por clave de proceso del catálogo de dominio (AUT-57 + AUT-58).
pub(crate) fn assemble_domain_process_subscriber_inputs(
    repo: &Path,
    process_key: &str,
    event: &Value,
    event_path: Option<&Path>,
    payload: &Value,
) -> AssembleProcessInputs {
    let Some(payload_obj) = payload.as_object() else {
        return AssembleProcessInputs::Fail {
            reason: "payload must be object".into(),
            exit_code: 1,
        };
    };

    if event
        .get("event_type")
        .and_then(|v| v.as_str())
        .map(|t| SDLC_PROCESS_REQUESTED.contains(&t))
        .unwrap_or(false)
    {
        match sdlc_process_request_inputs(event) {
            Ok(mut process_inputs) => {
                for (k, v) in build_ecst_subscriber_inputs(repo, event, event_path) {
                    process_inputs.insert(k, v);
                }
                return AssembleProcessInputs::Invoke(process_inputs);
            }
            Err(e) => {
                return AssembleProcessInputs::Fail {
                    reason: e,
                    exit_code: 1,
                };
            }
        }
    }

    match process_key {
        "telegram-fallback-responder" => {
            let text = payload_obj.get("text").and_then(|v| v.as_str()).map(str::trim);
            if text.is_none() || text == Some("") {
                return AssembleProcessInputs::Skip {
                    status: "skipped-empty-text".into(),
                    exit_code: 0,
                };
            }
            let mut process_inputs = build_ecst_subscriber_inputs(repo, event, event_path);
            process_inputs.insert("text".into(), json!(text.unwrap()));
            if let Some(chat) = payload_obj
                .get("chat_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                process_inputs.insert("chat_id".into(), json!(chat));
            }
            AssembleProcessInputs::Invoke(process_inputs)
        }
        "tracker-stamp"
        | "compile-ecosystem-map-snapshot"
        | "memory-evolution-ingest"
        | "tracker-markdown-apply"
        | "cerbero-governance-react"
        | "fix-tool-process"
        | "email-triage-gateway"
        | "email-quick-action-ingest"
        | "user-preference-ingest"
        | "email-digest-preference-reply" => AssembleProcessInputs::Invoke(build_ecst_subscriber_inputs(
            repo,
            event,
            event_path,
        )),
        "tracker-sync-replay" => {
            let mut process_inputs = build_ecst_subscriber_inputs(repo, event, event_path);
            for key in [
                "issue_ref",
                "operation",
                "error_code",
                "target_state",
                "comment_kind",
                "project_slug",
                "pr_url",
                "commit_sha",
                "attempt",
                "source_process",
            ] {
                if let Some(v) = payload_obj.get(key) {
                    process_inputs.insert(key.to_string(), v.clone());
                }
            }
            AssembleProcessInputs::Invoke(process_inputs)
        }
        "execute-suite" => {
            let suite_id = payload_obj
                .get("suite_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let Some(suite_id) = suite_id else {
                return AssembleProcessInputs::Fail {
                    reason: "suite_id missing in payload".into(),
                    exit_code: 1,
                };
            };
            let mut process_inputs = build_ecst_subscriber_inputs(repo, event, event_path);
            process_inputs.insert("suite_id".into(), json!(suite_id));
            if let Some(strategy) = payload_obj
                .get("execution_strategy")
                .and_then(|v| v.as_str())
            {
                if strategy == "fail_fast" || strategy == "run_all" {
                    process_inputs.insert("execution_strategy".into(), json!(strategy));
                }
            }
            if let Some(asset_id) = payload_obj
                .get("asset_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                process_inputs.insert("asset_id".into(), json!(asset_id));
            }
            AssembleProcessInputs::Invoke(process_inputs)
        }
        "pull-request-review" => {
            let branch = payload_obj.get("branch").and_then(|v| v.as_str()).map(str::trim);
            let Some(branch) = branch.filter(|s| !s.is_empty()) else {
                return AssembleProcessInputs::Fail {
                    reason: "branch missing in payload".into(),
                    exit_code: 1,
                };
            };
            let mut process_inputs = build_ecst_subscriber_inputs(repo, event, event_path);
            process_inputs.insert("pr_branch".into(), json!(branch));
            process_inputs.insert("branch_name".into(), json!(branch));
            process_inputs.insert(
                "pr_id_or_path".into(),
                json!(payload_obj
                    .get("pr_url")
                    .and_then(|v| v.as_str())
                    .unwrap_or(branch)),
            );
            process_inputs.insert(
                "correlation_id".into(),
                json!(event.get("event_id").and_then(|v| v.as_str()).unwrap_or("")),
            );
            process_inputs.insert("author".into(), json!("eda-bus-watcher"));
            let payload_profile = super::qa_profile::qa_profile_from_event_payload(event);
            let resolved = super::qa_profile::resolve_dispatch_qa_profile(
                repo,
                branch,
                payload_profile.as_deref(),
            );
            process_inputs.insert("qa_profile".into(), json!(resolved));
            let pr_url = payload_obj.get("pr_url").and_then(|v| v.as_str());
            if let Some(url) = pr_url.map(str::trim).filter(|s| !s.is_empty()) {
                process_inputs.insert("pr_url".into(), json!(url));
            }
            if is_local_qa_event(event) {
                process_inputs.insert("local_qa".into(), json!(true));
            }
            if let Some(inferred) = infer_persist_ref_from_branch(repo, branch) {
                process_inputs.insert("persist_ref".into(), json!(inferred));
            }
            process_inputs.insert("code_diff".into(), json!("origin/main...HEAD"));
            process_inputs.insert("tasks_path".into(), json!("docs/todos"));
            let doc_ctx = process_inputs
                .get("persist_ref")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(super::cycle_persist::PersistKind::Feature.canonical_root());
            process_inputs.insert("document_context".into(), json!(doc_ctx));
            AssembleProcessInputs::Invoke(process_inputs)
        }
        "task-queue-manager" => AssembleProcessInputs::Fail {
            reason: format!("process sin despacho ECST: {process_key}"),
            exit_code: 1,
        },
        _ => AssembleProcessInputs::Fail {
            reason: format!("process sin despacho ECST: {process_key}"),
            exit_code: 1,
        },
    }
}

pub(crate) trait SubscriberDispatchPort {
    fn has_orchestrator_bin(&self, repo: &Path) -> bool;
    fn dispatch_cognitive(
        &self,
        repo: &Path,
        sid: &str,
        agent_name: &str,
        event: &Value,
    ) -> (String, String, Option<String>, i32);
    fn dispatch_process(
        &self,
        repo: &Path,
        process_key: &str,
        inputs: Value,
    ) -> (String, i32);
    fn run_notify_humanized_pr_merged(
        &self,
        repo: &Path,
        event: &Value,
    ) -> Result<super::notify_humanized_pr_merged::NotifyOutcome, String>;
}

struct ProdSubscriberDispatchPort;

impl SubscriberDispatchPort for ProdSubscriberDispatchPort {
    fn has_orchestrator_bin(&self, repo: &Path) -> bool {
        resolve_orchestrator_bin(repo).is_ok()
    }

    fn dispatch_cognitive(
        &self,
        repo: &Path,
        sid: &str,
        agent_name: &str,
        event: &Value,
    ) -> (String, String, Option<String>, i32) {
        dispatch_cognitive_subscriber(repo, sid, agent_name, event)
    }

    fn dispatch_process(
        &self,
        repo: &Path,
        process_key: &str,
        inputs: Value,
    ) -> (String, i32) {
        dispatch_process_subscriber(repo, process_key, inputs)
    }

    fn run_notify_humanized_pr_merged(
        &self,
        repo: &Path,
        event: &Value,
    ) -> Result<super::notify_humanized_pr_merged::NotifyOutcome, String> {
        super::notify_humanized_pr_merged::run_from_event(repo, event)
    }
}

pub(crate) enum FractureTelegramGuard {
    SkippedAlready,
    Sent,
    Failed(String),
}

pub(crate) fn dispatch_fracture_telegram_with_guard<F>(
    repo: &Path,
    event: &Value,
    mut send_fn: F,
) -> FractureTelegramGuard
where
    F: FnMut(&str) -> Result<(bool, Value), String>,
{
    let payload = event.get("payload").cloned().unwrap_or_else(|| json!({}));
    let Some(fp) = super::materialize_fracture_pbi::system_fracture_fingerprint(&payload) else {
        return FractureTelegramGuard::Failed("fingerprint de fractura no resoluble".into());
    };
    let store = match sddia_telemetry_rollup::FsAnomalyStore::from_repo_cumulo(repo) {
        Ok(store) => store,
        Err(err) => return FractureTelegramGuard::Failed(err.to_string()),
    };
    match sddia_telemetry_rollup::AnomalyStorePort::load_by_fingerprint(&store, &fp) {
        Ok(Some(rec)) if rec.telegram_notified_at_utc.is_some() => {
            return FractureTelegramGuard::SkippedAlready;
        }
        Ok(Some(_)) => {}
        Ok(None) => {
            let observed = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
            let input = match super::materialize_fracture_pbi::system_fracture_anomaly_observation(
                &payload,
                observed,
            ) {
                Ok(input) => input,
                Err(err) => return FractureTelegramGuard::Failed(err),
            };
            if let Err(err) =
                sddia_telemetry_rollup::AnomalyStorePort::record_pending_triage(&store, &input)
            {
                return FractureTelegramGuard::Failed(err.to_string());
            }
        }
        Err(err) => return FractureTelegramGuard::Failed(err.to_string()),
    }
    let Some(message) = build_telegram_message_from_event(event) else {
        return FractureTelegramGuard::Failed("mensaje Telegram vacio".into());
    };
    match send_fn(&message) {
        Ok((true, _)) => {
            let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
            match sddia_telemetry_rollup::AnomalyStorePort::mark_telegram_notified(&store, &fp, &now)
            {
                Ok(_) => FractureTelegramGuard::Sent,
                Err(err) => FractureTelegramGuard::Failed(err.to_string()),
            }
        }
        Ok((false, body)) => {
            let err = body
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("send-telegram-notification failed")
                .to_string();
            FractureTelegramGuard::Failed(err)
        }
        Err(err) => FractureTelegramGuard::Failed(err),
    }
}

pub(crate) fn dispatch_subscriber(
    repo: &Path,
    subscriber: &Value,
    event: &mut Value,
    batch_mode_iota: bool,
) -> (String, String, Option<String>, i32) {
    dispatch_subscriber_with_ports(
        repo,
        subscriber,
        event,
        batch_mode_iota,
        &ProdSubscriberDispatchPort,
    )
}

pub(crate) fn dispatch_subscriber_with_ports(
    repo: &Path,
    subscriber: &Value,
    event: &mut Value,
    batch_mode_iota: bool,
    ports: &dyn SubscriberDispatchPort,
) -> (String, String, Option<String>, i32) {
    let sid = subscriber_id(subscriber);
    let agent = subscriber.get("agent").and_then(|v| v.as_str()).map(str::trim);
    if agent.is_none() || agent == Some("") {
        return (sid, "failed".into(), Some("missing agent".into()), 1);
    }

    let payload = event.get("payload").cloned().unwrap_or(json!({}));
    let origin_topology = resolve_origin_topology(&payload);
    if event
        .get("event_type")
        .and_then(|v| v.as_str())
        .map(|et| et.starts_with("Domain_Entity_"))
        == Some(true)
        && !subscriber_applies_to_topology(subscriber, &origin_topology)
    {
        return (sid, "skipped-topology".into(), None, 0);
    }

    let agent_name = agent.unwrap();
    let declares_native = subscriber_declares_native(subscriber);
    if agent_tier_is_cognitive(repo, agent_name) && !declares_native {
        return ports.dispatch_cognitive(repo, &sid, agent_name, event);
    }

    if let Some(process_name) = subscriber.get("process").and_then(|v| v.as_str()) {
        let process_key = process_name.trim();
        if process_key.is_empty() {
            return (sid, "failed".into(), Some("empty process".into()), 1);
        }
        let Some(payload_obj) = payload.as_object() else {
            return (sid, "failed".into(), Some("payload must be object".into()), 1);
        };

        match assemble_domain_process_subscriber_inputs(
            repo,
            process_key,
            event,
            None,
            &payload,
        ) {
            AssembleProcessInputs::Skip { status, exit_code } => {
                return (sid, status, None, exit_code);
            }
            AssembleProcessInputs::Fail { reason, exit_code } => {
                return (sid, "failed".into(), Some(reason), exit_code);
            }
            AssembleProcessInputs::Invoke(process_inputs) => {
                if !ports.has_orchestrator_bin(repo) {
                    return (
                        sid,
                        "failed".into(),
                        Some("orquestador execute-process no encontrado".into()),
                        1,
                    );
                }
                if process_key == "pull-request-review" {
                    let pr_url = payload_obj.get("pr_url").and_then(|v| v.as_str());
                    let branch = payload_obj
                        .get("branch")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or("");
                    let mut lifecycle_merged = false;
                    if !is_local_qa_event(event) {
                        let (ok, err, lifecycle) =
                            pull_request_review_precheck(repo, branch, pr_url, &payload);
                        if !ok {
                            if is_lab_simulated_pr_url(pr_url) {
                                return (sid, "skipped-lab-simulated".into(), None, 0);
                            }
                            return (sid, "failed".into(), err, 1);
                        }
                        lifecycle_merged = lifecycle.get("merged") == Some(&json!(true));
                    }
                    let github_merged = pr_url
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .is_some_and(github_pr_merged);
                    let payload_merge_flag = process_inputs.get("merge_already_done").is_some_and(|v| {
                        matches!(v, Value::Bool(true))
                            || v.as_str().is_some_and(|s| {
                                matches!(s.to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on")
                            })
                    }) || payload_obj.get("merge_already_done").is_some_and(|v| {
                        matches!(v, Value::Bool(true))
                            || v.as_str().is_some_and(|s| {
                                matches!(s.to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on")
                            })
                    });
                    if should_skip_merged_retroactive(lifecycle_merged, github_merged)
                        || payload_merge_flag
                    {
                        return (sid, "skipped-merged-retroactive".into(), None, 0);
                    }

                    if let Some(head) = resolve_ppr_head_commit(repo, branch) {
                        match try_acquire_ppr_dedupe(repo, branch, &head, event) {
                            Ok(Some(hex)) => {
                                let (status, exit_code) = ports.dispatch_process(
                                    repo,
                                    process_key,
                                    Value::Object(process_inputs),
                                );
                                release_ppr_dedupe(repo, branch, &head, &hex, event, &status, exit_code);
                                if process_dispatch_terminal(&status) {
                                    return (sid, status, None, exit_code);
                                }
                                return (sid, "failed".into(), Some(status), exit_code);
                            }
                            Ok(None) => {}
                            Err((status, reason, code)) => {
                                return (sid, status, reason, code);
                            }
                        }
                    }
                }

                let (status, exit_code) = ports.dispatch_process(
                    repo,
                    process_key,
                    Value::Object(process_inputs),
                );
                if process_dispatch_terminal(&status) {
                    return (sid, status, None, exit_code);
                }
                return (sid, "failed".into(), Some(status), exit_code);
            }
        }
    }

    if subscriber.get("tool").and_then(|v| v.as_str()) == Some("send-telegram-notification") {
        let event_type = event
            .get("event_type")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if event_type == "System_Fracture_Detected" {
            match dispatch_fracture_telegram_with_guard(repo, event, |message| {
                invoke_send_telegram_notification(repo, message)
            }) {
                FractureTelegramGuard::SkippedAlready => {
                    return (sid, "skipped-telegram-already-notified".into(), None, 0);
                }
                FractureTelegramGuard::Sent => return (sid, "success".into(), None, 0),
                FractureTelegramGuard::Failed(err) => {
                    return (sid, "failed".into(), Some(err), 1);
                }
            }
        }
        let message = build_telegram_message_from_event(event);
        let Some(message) = message else {
            return (sid, "skipped-empty-message".into(), None, 0);
        };
        match invoke_send_telegram_notification(repo, &message) {
            Ok((true, _)) => return (sid, "success".into(), None, 0),
            Ok((false, body)) => {
                let err = body
                    .get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("send-telegram-notification failed")
                    .to_string();
                return (sid, "failed".into(), Some(err), 1);
            }
            Err(e) => return (sid, "failed".into(), Some(e), 1),
        }
    }

    if subscriber.get("tool").and_then(|v| v.as_str()) == Some("iota-immutable-publisher") {
        let emitter = event.get("emitter_agent").and_then(|v| v.as_str());
        if is_backfill_emitter(emitter) {
            return (sid, "skipped-backfill".into(), None, 0);
        }
        let event_type = event
            .get("event_type")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if is_telemetry_captured(event) {
            let digest = local_telemetry_digest(event);
            apply_digest_to_delivery_state(event, &digest);
            if let Err(e) = persist_dlt_telemetry_proof(repo, event, &digest) {
                return (sid, "failed".into(), Some(e), 1);
            }
            return (sid, "success".into(), None, 0);
        }
        if !is_external_public_interest(&event_type) {
            return (sid, "skipped-local-only".into(), None, 0);
        }
        if payload
            .get("dlt_anchor_address")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_some()
        {
            return (sid, "skipped-pre-anchored".into(), None, 0);
        }
        let (ok_thresh, reason) = dlt_threshold_ok(event);
        if !ok_thresh {
            return (sid, "skipped-dlt-threshold".into(), Some(reason), 0);
        }
        if is_telemetry_captured(event) {
            if let Some(reason) = telemetry_iota_skip_config(repo) {
                return (sid, SKIP_STATUS.into(), Some(reason), 0);
            }
        }
        let (ok, feedback, code, digest) = if batch_mode_iota {
            if let Some(ds) = event.get("delivery_state").and_then(|v| v.as_object()) {
                if is_valid_iota_anchor(ds) {
                    // AC-1 garantiza digest válido; batched-preanchored solo con Some(digest).
                    let d = ds
                        .get("transaction_digest")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| digest_is_valid(s))
                        .map(str::to_string);
                    match d {
                        Some(digest) => (true, "batched-preanchored".into(), 0, Some(digest)),
                        None => (
                            false,
                            batch_anchor_error_trace(event),
                            1,
                            None,
                        ),
                    }
                } else {
                    (
                        false,
                        batch_anchor_error_trace(event),
                        1,
                        None,
                    )
                }
            } else {
                (
                    false,
                    batch_anchor_error_trace(event),
                    1,
                    None,
                )
            }
        } else {
            invoke_iota_publisher(repo, event)
        };
        if is_telemetry_captured(event) && !ok && is_iota_config_error(&feedback) {
            return (sid, SKIP_STATUS.into(), Some(feedback), 0);
        }
        if ok {
            let digest = digest.filter(|d| digest_is_valid(d));
            // AUT-197 / AC-2: jamás success ni cumulo=success sin digest real.
            if digest.is_none() {
                let causa = if is_telemetry_captured(event) {
                    "invalid-digest".to_string()
                } else if batch_mode_iota {
                    batch_anchor_error_trace(event)
                } else {
                    "invalid-digest".to_string()
                };
                if !is_telemetry_captured(event) {
                    emit_dlt_batch_fracture(repo, &causa);
                }
                return (sid, "failed".into(), Some(causa), 1);
            }
            let d = digest.as_deref().expect("digest checked");
            apply_digest_to_delivery_state(event, d);
            if is_telemetry_captured(event) {
                if let Err(e) = persist_dlt_telemetry_proof(repo, event, d) {
                    return (sid, "failed".into(), Some(e), 1);
                }
            }
            if is_external_public_interest(&event_type) {
                if let Some(id) = event.get("event_id").and_then(|v| v.as_str()) {
                    if let Err(e) = persist_external_dlt_seal(repo, id, d) {
                        return (sid, "failed".into(), Some(e), 1);
                    }
                }
            }
            return (sid, "success".into(), None, code);
        }
        if batch_mode_iota {
            emit_dlt_batch_fracture(repo, &feedback);
        }
        return (sid, "failed".into(), Some(feedback), code);
    }

    if subscriber.get("action").and_then(|v| v.as_str()).map(str::trim)
        == Some(super::notify_humanized_pr_merged::ACTION_NAME)
    {
        match ports.run_notify_humanized_pr_merged(repo, event) {
            Ok(super::notify_humanized_pr_merged::NotifyOutcome::Sent { .. }) => {
                return (sid, "success".into(), None, 0);
            }
            Ok(super::notify_humanized_pr_merged::NotifyOutcome::SkippedEmpty) => {
                return (sid, "skipped-empty-message".into(), None, 0);
            }
            Err(e) => return (sid, "failed".into(), Some(e), 1),
        }
    }

    if subscriber.get("action").and_then(|v| v.as_str()).map(str::trim)
        == Some("persist-pec-correlation-proof")
    {
        match super::persist_pec_correlation_proof::run_from_event(repo, event) {
            Ok(super::persist_pec_correlation_proof::PersistOutcome::Wrote(_)) => {
                return (sid, "success".into(), None, 0);
            }
            Ok(super::persist_pec_correlation_proof::PersistOutcome::SkippedNoCid) => {
                return (sid, "skipped-no-correlation".into(), None, 0);
            }
            Err(e) => return (sid, "failed".into(), Some(e), 1),
        }
    }

    if let Some(action) = subscriber.get("action").and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
        if runtime_profile_is_consumer() && CONSUMER_SKIP_FORGE_ACTIONS.contains(&action) {
            return (sid, "skipped-consumer-profile".into(), None, 0);
        }
        if action == "sync-entity-index"
            && matches!(
                std::env::var("SDDIA_LAB_SIMULATE_SYNC_INDEX")
                    .unwrap_or_default()
                    .trim()
                    .to_lowercase()
                    .as_str(),
                "1" | "true" | "yes"
            )
        {
            return (sid, "success".into(), None, 0);
        }
        let Some(payload_obj) = payload.as_object() else {
            return (sid, "failed".into(), Some("payload must be object".into()), 1);
        };
        let inputs = Value::Object(payload_obj.clone());
        match actions::try_run_native(repo, action, &inputs) {
            Ok(Some(data)) => {
                let ok = data.get("success").and_then(|v| v.as_bool()).unwrap_or(true);
                if ok {
                    return (sid, "success".into(), None, 0);
                }
                let err = data
                    .get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("action failed")
                    .to_string();
                return (sid, "failed".into(), Some(err), 1);
            }
            Ok(None) => {}
            Err(e) => return (sid, "failed".into(), Some(e), 1),
        }
        match invoke_execute_action(repo, action, &inputs) {
            Ok((true, _, _)) => return (sid, "success".into(), None, 0),
            Ok((false, err, code)) => return (sid, "failed".into(), Some(err), code),
            Err(e) => return (sid, "failed".into(), Some(e), 1),
        }
    }

    (
        sid,
        "failed".into(),
        Some("no process/action/tool configured".into()),
        1,
    )
}

fn subscriber_declares_native(subscriber: &Value) -> bool {
    for key in ["process", "action", "tool"] {
        if subscriber
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .is_some_and(|s| !s.is_empty())
        {
            return true;
        }
    }
    false
}

fn agent_tier_is_cognitive(repo: &Path, agent: &str) -> bool {
    matches!(
        agent_llm_tier(repo, agent).as_str(),
        "high" | "medium" | "low"
    )
}

/// Tier declarado en `SddIA/agents/{agent}.md`. Sin bloque, no se inventa uno cognitivo.
fn agent_llm_tier(repo: &Path, agent: &str) -> String {
    let path = repo.join("SddIA/agents").join(format!("{agent}.md"));
    let Ok(text) = fs::read_to_string(&path) else {
        return "none".into();
    };
    let front = text
        .strip_prefix("---")
        .and_then(|rest| rest.split_once("\n---"))
        .map(|(yaml, _)| yaml)
        .unwrap_or("");
    let mut in_profile = false;
    for line in front.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("llm_profile:") {
            in_profile = true;
            continue;
        }
        if in_profile {
            if !line.starts_with([' ', '\t']) && !trimmed.is_empty() {
                break;
            }
            if let Some(rest) = trimmed.strip_prefix("tier:") {
                let tier = rest.trim().trim_matches(|c| c == '"' || c == '\'');
                return match tier {
                    "high" | "medium" | "low" | "none" => tier.to_string(),
                    _ => "none".into(),
                };
            }
        }
    }
    "none".into()
}

fn dispatch_cognitive_subscriber(
    repo: &Path,
    sid: &str,
    agent: &str,
    event: &Value,
) -> (String, String, Option<String>, i32) {
    let event_id = event
        .get("event_id")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let workspace = match super::cerbero_di_rbac::authorize_dispatch_workspace(repo, agent, event_id)
    {
        Ok(path) => path,
        Err(e) => return (sid.to_string(), "failed".into(), Some(e), 1),
    };
    let cmd = match std::env::var("SDDIA_AGENT_RUNTIME_COMMAND") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            return (
                sid.to_string(),
                "failed".into(),
                Some("runtime cognitivo ausente".into()),
                1,
            );
        }
    };
    let payload = json!({
        "operation": "AGENT_PHASE",
        "agents": [format!("agent:{agent}")],
        "ecst": event,
        "workspace_path": workspace,
    });
    let mut child = match Command::new(&cmd)
        .current_dir(repo)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => return (sid.to_string(), "failed".into(), Some(e.to_string()), 1),
    };
    if let Some(stdin) = child.stdin.as_mut() {
        let _ = stdin.write_all(payload.to_string().as_bytes());
    }
    drop(child.stdin.take());
    match child.wait_with_output() {
        Ok(out) if out.status.success() => (sid.to_string(), "success".into(), None, 0),
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            (
                sid.to_string(),
                "failed".into(),
                Some(err),
                out.status.code().unwrap_or(1),
            )
        }
        Err(e) => (sid.to_string(), "failed".into(), Some(e.to_string()), 1),
    }
}

fn write_dead_letter_fallback(
    repo: &Path,
    event_uuid: &str,
    sid: &str,
    event_type: &str,
    error_trace: &str,
    delegation_status: &str,
) {
    let reason = format!("{delegation_status}: {error_trace} ({event_type})");
    let _ = super::eda_bus_topology::nack_subscriber_dead_letter_via_port(
        repo, event_uuid, sid, &reason,
    );
}

fn handle_subscriber(
    repo: &Path,
    bus: &EventBusTopology,
    subscriber: &Value,
    event: &mut Value,
    event_uuid: &str,
    event_type: &str,
    registry: &Value,
    origin_topology: &str,
    dispatch_mode: &str,
    batch_mode_iota: bool,
) -> (String, String) {
    let sid = subscriber_id(subscriber);
    if terminal_witness_exists(repo, bus, event_uuid, &sid) {
        let existing = super::eda_bus_topology::list_witnesses(
            repo,
            bus,
            "processed_subscribers",
            event_uuid,
        );
        for p in &existing {
            if p.file_name().and_then(|n| n.to_str()) == Some(&format!("{event_uuid}.{sid}.json")) {
                return (sid, "skipped-already-processed".into());
            }
        }
        return (sid, "skipped-already-terminal".into());
    }

    let _ = write_processing_witness(
        repo,
        bus,
        event_uuid,
        &sid,
        event_type,
        dispatch_mode,
    );

    let (_, status, err, exit_code) =
        dispatch_subscriber(repo, subscriber, event, batch_mode_iota);
    let delegation = delegation_meta(subscriber, exit_code);

    let promote_result = if status_is_terminal_ok(&status) {
        promote_witness(
            repo,
            bus,
            event_uuid,
            &sid,
            "processed",
            Some(&json!({
                "result_status": status,
                "delegation": delegation,
            })),
            None,
        )
    } else {
        let err_trace = err.as_deref().unwrap_or(&status);
        super::dlq_kaizen_alert::notify_dlq_failure_fail_soft(
            repo,
            event_uuid,
            event_type,
            &sid,
            err_trace,
        );
        promote_witness(
            repo,
            bus,
            event_uuid,
            &sid,
            "dead-letter",
            Some(&json!({
                "error_trace": err_trace,
                "delegation": delegation,
            })),
            None,
        )
    };

    let (sid, status) = if let Err(promote_err) = promote_result {
        write_dead_letter_fallback(
            repo,
            event_uuid,
            &sid,
            event_type,
            &promote_err,
            &status,
        );
        (sid, status)
    } else {
        (sid, status)
    };

    let _ = maybe_purge_processing_header(
        repo,
        bus,
        event_uuid,
        registry,
        event_type,
        origin_topology,
    );
    (sid, status)
}

fn domain_event_uri_token(event_id: &str) -> String {
    format!("eda://domain/{event_id}")
}

fn merge_route_result_identity(data: &mut Map<String, Value>, event_uuid: &str) {
    data.insert("event_uri".into(), json!(domain_event_uri_token(event_uuid)));
}

/// Ejecuta enrutamiento ECST/fan-out de un evento de dominio.
pub fn route_domain_event(repo: &Path, event_uri: &str, batch_mode_iota: bool) -> Value {
    let bus = match ensure_event_bus_topology(repo) {
        Ok(b) => b,
        Err(e) => {
            return json!({
                "success": false,
                "exitCode": 1,
                "data": null,
                "error": e,
            });
        }
    };

    let parsed_uri = match sddia_core::ports::event_manager::EventUri::parse(event_uri) {
        Ok(uri) => uri,
        Err(e) => {
            return json!({
                "success": false,
                "exitCode": 1,
                "data": null,
                "error": e,
            });
        }
    };

    let mut event: Value = match load_route_ecst_by_id(repo, &parsed_uri.event_id) {
        Ok(v) => v,
        Err(e) => {
            return json!({
                "success": false,
                "exitCode": 1,
                "data": null,
                "error": e,
            });
        }
    };

    if batch_mode_iota {
        merge_batch_preseal_from_pending_file(repo, &bus, &parsed_uri.event_id, &mut event);
    }

    if let Err(err) = sddia_eda_catalog::stamp_published_event(repo, &mut event) {
        return json!({
            "success": false,
            "exitCode": 1,
            "data": null,
            "error": err,
        });
    }
    if let Err(err) = eda_port::publish_ecst(repo, "pending", &event) {
        return json!({
            "success": false,
            "exitCode": 1,
            "data": null,
            "error": format!("publish_ecst: {err}"),
        });
    }

    let event_type = match event.get("event_type").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        Some(et) => et.to_string(),
        None => {
            return json!({
                "success": false,
                "exitCode": 1,
                "data": null,
                "error": "event_type missing",
            });
        }
    };

    let event_uuid = match event.get("event_id").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        Some(id) => id.to_string(),
        None => {
            return json!({
                "success": false,
                "exitCode": 1,
                "data": null,
                "error": "event_id missing",
            });
        }
    };

    inject_domain_entity_topology_defaults(&mut event);
    let payload = event.get("payload").cloned().unwrap_or(json!({}));
    let origin_topology = resolve_origin_topology(&payload);

    let schemas = load_event_class_schemas(repo);
    let schema = schemas.get(&event_type);
    let (ecst_ok, ecst_errors) = validate_ecst_instance(&event, schema);
    if !ecst_ok {
        let _ = write_processing_witness(
            repo,
            &bus,
            &event_uuid,
            ECST_GATE_SUBSCRIBER,
            &event_type,
            "sync",
        );
        let _ = promote_witness(
            repo,
            &bus,
            &event_uuid,
            ECST_GATE_SUBSCRIBER,
            "dead-letter",
            Some(&json!({
                "error_trace": ecst_errors.join("; "),
                "ecst_errors": ecst_errors,
            })),
            None,
        );
        let mut data = Map::from_iter([
            ("success".into(), json!(false)),
            (
                "delivery_status".into(),
                json!({ ECST_GATE_SUBSCRIBER: "failed" }),
            ),
        ]);
        merge_route_result_identity(&mut data, &event_uuid);
        return json!({
            "success": false,
            "exitCode": 1,
            "data": Value::Object(data),
            "error": ecst_errors.join("; "),
        });
    }

    let subs_path = repo.join(&bus.subscriptions);
    let registry: Value = match fs::read_to_string(&subs_path) {
        Ok(text) => {
            let trimmed = text.strip_prefix('\u{feff}').unwrap_or(&text);
            match serde_json::from_str(trimmed) {
                Ok(v) => v,
                Err(e) => {
                    return json!({
                        "success": false,
                        "exitCode": 1,
                        "data": null,
                        "error": format!("cannot read event-subscriptions.json: {e}"),
                    });
                }
            }
        }
        Err(e) => {
            return json!({
                "success": false,
                "exitCode": 1,
                "data": null,
                "error": format!("cannot read event-subscriptions.json: {e}"),
            });
        }
    };

    let planned = plan_route_for_repo(repo, &registry, &event_type);
    if planned.dead_letter_no_subscriber {
        let _ = super::eda_port::move_to_dlq(repo, &event_uuid, "no_subscriber");
        let mut data = Map::from_iter([
            ("success".into(), json!(true)),
            ("disposition".into(), json!("dead-letter")),
            ("reason".into(), json!("no_subscriber")),
            ("dead_letter_event_id".into(), json!(event_uuid)),
        ]);
        merge_route_result_identity(&mut data, &event_uuid);
        return json!({
            "success": true,
            "exitCode": 0,
            "data": Value::Object(data),
        });
    }

    let subscribers: Vec<Value> = planned
        .subscribers
        .into_iter()
        .filter(|sub| subscriber_applies_to_topology(sub, &origin_topology))
        .collect();

    let dispatch_mode = dispatch_mode_label();
    let mut delivery_status: HashMap<String, String> = HashMap::new();

    if subscribers.is_empty() {
        let sweep = try_sweep_event(repo, &bus, &event_uuid, Some(&registry));
        let mut data = Map::from_iter([
            ("success".into(), json!(true)),
            ("delivery_status".into(), json!({})),
            ("dispatch_mode".into(), json!(dispatch_mode)),
            ("sweep".into(), sweep),
        ]);
        merge_route_result_identity(&mut data, &event_uuid);
        return json!({
            "success": true,
            "exitCode": 0,
            "data": Value::Object(data),
        });
    }

    let event_arc = Arc::new(Mutex::new(event));
    let repo_path = repo.to_path_buf();
    let bus_clone = EventBusTopology {
        pending: bus.pending.clone(),
        processing: bus.processing.clone(),
        processing_subscribers: bus.processing_subscribers.clone(),
        processed: bus.processed.clone(),
        processed_subscribers: bus.processed_subscribers.clone(),
        dead_letter: bus.dead_letter.clone(),
        dead_letter_subscribers: bus.dead_letter_subscribers.clone(),
        subscriptions: bus.subscriptions.clone(),
    };

    if sync_dispatch_mode() {
        for sub in &subscribers {
            let (sid, status) = handle_subscriber(
                repo,
                &bus,
                sub,
                &mut recover_lock(&event_arc),
                &event_uuid,
                &event_type,
                &registry,
                &origin_topology,
                dispatch_mode,
                batch_mode_iota,
            );
            delivery_status.insert(sid, status);
        }
    } else {
        let results: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
        let handles: Vec<_> = subscribers
            .iter()
            .map(|sub| {
                let repo = repo_path.clone();
                let bus = EventBusTopology {
                    pending: bus_clone.pending.clone(),
                    processing: bus_clone.processing.clone(),
                    processing_subscribers: bus_clone.processing_subscribers.clone(),
                    processed: bus_clone.processed.clone(),
                    processed_subscribers: bus_clone.processed_subscribers.clone(),
                    dead_letter: bus_clone.dead_letter.clone(),
                    dead_letter_subscribers: bus_clone.dead_letter_subscribers.clone(),
                    subscriptions: bus_clone.subscriptions.clone(),
                };
                let sub = sub.clone();
                let event = Arc::clone(&event_arc);
                let event_uuid = event_uuid.clone();
                let event_type = event_type.clone();
                let registry = registry.clone();
                let origin = origin_topology.clone();
                let results = Arc::clone(&results);
                let sid_fallback = subscriber_id(&sub);
                thread::spawn(move || {
                    let outcome = catch_unwind(AssertUnwindSafe(|| {
                        let mut ev = recover_lock(&event);
                        handle_subscriber(
                            &repo,
                            &bus,
                            &sub,
                            &mut ev,
                            &event_uuid,
                            &event_type,
                            &registry,
                            &origin,
                            "async",
                            batch_mode_iota,
                        )
                    }));
                    let mut results = recover_lock(&results);
                    match outcome {
                        Ok((sid, status)) => {
                            results.insert(sid, status);
                        }
                        Err(_) => {
                            results.insert(sid_fallback, "failed: subscriber panicked".into());
                        }
                    }
                })
            })
            .collect();
        for h in handles {
            let _ = h.join();
        }
        delivery_status = recover_lock(&results).clone();
    }

    let skip_only = !delivery_status.is_empty()
        && delivery_status.values().all(|v| v.starts_with("skipped"));
    let all_success = delivery_status.is_empty()
        || delivery_status.values().all(|v| status_is_terminal_ok(v));

    let mut result_data = Map::from_iter([
        ("success".into(), json!(all_success || skip_only)),
        (
            "delivery_status".into(),
            json!(delivery_status),
        ),
        ("dispatch_mode".into(), json!(dispatch_mode)),
    ]);
    merge_route_result_identity(&mut result_data, &event_uuid);

    {
        let ev = recover_lock(&event_arc);
        if let Some(ds) = ev.get("delivery_state").and_then(|v| v.as_object()) {
            if let Some(d) = ds.get("transaction_digest").and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
                result_data.insert("transaction_digest".into(), json!(d));
            }
        }
    }

    let mut result = json!({
        "success": all_success || skip_only,
        "exitCode": if all_success || skip_only { 0 } else { 1 },
        "data": Value::Object(result_data),
    });

    if !all_success && !skip_only {
        result["error"] = json!("one or more subscribers failed");
    }

    let sweep = try_sweep_event(repo, &bus, &event_uuid, Some(&registry));
    if let Some(data) = result.get_mut("data").and_then(|v| v.as_object_mut()) {
        data.insert("sweep".to_string(), sweep);
    }

    result
}

#[cfg(test)]
mod blocking_tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn kaizen_persist_ref() -> String {
        super::super::cycle_persist::PersistRef::canonical(
            super::super::cycle_persist::PersistKind::Fix,
            "kaizen-pr-aduana-friction-20261012",
        )
        .unwrap()
        .as_relative_path()
        .to_string()
    }

    fn lab_filesystem_eda() -> crate::engine::eda_port::test_lab::FilesystemEdaGuard {
        crate::engine::eda_port::test_lab::filesystem_eda()
    }

    fn repo_root() -> PathBuf {
        let mut here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        here.pop();
        here.pop();
        here.pop();
        here
    }

    #[test]
    fn aut63_kaizen_idea_captured_l_a4_intentional_sink_routes() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join(".SddIA/runtime")).unwrap();
        let _redb = eda_port::test_lab::redb_eda_for(repo);
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/event-domain-subscriptions.json"),
            include_str!("../../../../core/event-domain-subscriptions.json"),
        )
        .unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"lab-bus/pending","processed":"lab-bus/processed","dead_letter":"lab-bus/dead-letter"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("SddIA/events/domain")).unwrap();
        fs::write(
            repo.join("SddIA/events/domain/kaizen-idea-captured.md"),
            include_str!("../../../../events/domain/kaizen-idea-captured.md"),
        )
        .unwrap();
        let event_id = "a4630000-0000-4000-8000-000000000004";
        let rel = format!("lab-bus/pending/{event_id}.json");
        let abs = repo.join(&rel);
        let mut body = json!({
            "event_id": event_id,
            "event_type": "Kaizen_Idea_Captured",
            "timestamp": "2026-01-01T00:00:00Z",
            "emitter_agent": "lab",
            "payload": {
                "idea_text": "revisar auditorias",
                "source": "telegram",
                "raw_text": "TODO: revisar auditorias"
            },
            "delivery_state": {}
        });
        sddia_eda_catalog::stamp_published_event(repo, &mut body).expect("stamp");
        eda_port::publish_ecst(repo, "pending", &body).expect("publish");
        assert!(!abs.is_file());
        let out = route_domain_event(repo, &format!("eda://domain/{event_id}"), false);
        assert_eq!(out.get("success"), Some(&json!(true)), "{out}");
        assert_eq!(out.get("exitCode"), Some(&json!(0)));
        let delivery = out
            .pointer("/data/delivery_status")
            .and_then(|v| v.as_object())
            .map(|m| m.is_empty())
            .unwrap_or(false);
        assert!(delivery, "expected empty delivery_status (sink), got {out}");
        let data = out.get("data").and_then(|v| v.as_object()).expect("data");
        assert_eq!(
            data.get("event_uri"),
            Some(&json!(format!("eda://domain/{event_id}")))
        );
        assert!(
            !data.contains_key("processing_header_path"),
            "store mode must not fabricate processing_header_path: {out}"
        );
    }

    #[test]
    fn aiua_process_requested_maps_like_kalma2() {
        let event = json!({
            "event_id": "11111111-1111-4111-8111-111111111111",
            "event_type": "Aiua_Process_Requested",
            "payload": {
                "process": "feature",
                "raw_text": "goal motor\n\ntarget_component: aiua",
                "pbi_ref": "docs/todos/pending/x.md"
            }
        });
        let mapped = sdlc_process_request_inputs(&event).unwrap();
        assert_eq!(mapped.get("process").unwrap(), "feature");
        assert_eq!(mapped.get("task_text").unwrap(), "goal motor\n\ntarget_component: aiua");
        assert_eq!(mapped.get("pbi_ref").unwrap(), "docs/todos/pending/x.md");
        assert_eq!(
            mapped.get("correlation_id").unwrap(),
            "11111111-1111-4111-8111-111111111111"
        );
        let with_slug = json!({
            "event_id": "11111111-1111-4111-8111-111111111111",
            "event_type": "Kalma2_Process_Requested",
            "payload": {
                "process": "bug-fix",
                "raw_text": "inicia fix",
                "project_slug": "barcelonaxplorer"
            }
        });
        let mapped_slug = sdlc_process_request_inputs(&with_slug).unwrap();
        assert_eq!(
            mapped_slug.get("project_slug").and_then(|v| v.as_str()),
            Some("barcelonaxplorer")
        );
        let bad = json!({
            "event_id": "11111111-1111-4111-8111-111111111111",
            "event_type": "Aiua_Process_Requested",
            "payload": {"process": "not-a-cycle", "raw_text": "x"}
        });
        assert!(sdlc_process_request_inputs(&bad).unwrap_err().contains("no permitido"));
    }

    #[test]
    fn capsule_error_trace_prefers_error_field() {
        let body = json!({
            "success": false,
            "error": "iota-publish-unavailable: configure relay",
            "feedback": "ignored-when-error-present"
        });
        let trace = capsule_error_trace(&body, false);
        assert!(trace.starts_with("iota-publish-unavailable"));
        assert_ne!(trace, "iota publish failed");
    }

    #[test]
    fn capsule_error_trace_falls_back_to_feedback() {
        let body = json!({"success": false, "feedback": "config-missing: IOTA_WALLET_SECRET"});
        assert_eq!(
            capsule_error_trace(&body, false),
            "config-missing: IOTA_WALLET_SECRET"
        );
    }

    #[test]
    fn capsule_error_trace_opaque_only_when_empty() {
        let body = json!({"success": false});
        assert_eq!(capsule_error_trace(&body, false), "iota publish failed");
    }

    #[test]
    fn batch_anchor_error_prefers_last_causa() {
        let ev = json!({
            "delivery_state": {
                "last_batch_anchor_error": "iota-relay-unreachable: Connection refused"
            }
        });
        let trace = batch_anchor_error_trace(&ev);
        assert!(trace.starts_with("batch-anchor-failed:"));
        assert!(trace.contains("iota-relay-unreachable"));
        assert!(!trace.ends_with("batch-missing-merkle-anchor"));
    }

    #[test]
    fn batch_anchor_error_fallback_prefixed() {
        let ev = json!({});
        assert_eq!(
            batch_anchor_error_trace(&ev),
            "batch-anchor-failed: batch-missing-merkle-anchor"
        );
    }

    #[test]
    fn simulate_batch_preseal_stamps_lab_sim_without_capsule() {
        let _iota = super::super::dlt_telemetry_anchor::IOTA_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let uuid = "eeeeeeee-5555-4555-8555-eeeeeeeeeeee";
        let pending = repo.join("lab-bus/pending");
        fs::create_dir_all(&pending).unwrap();
        let event_path = pending.join(format!("{uuid}.json"));
        fs::write(
            &event_path,
            r#"{"event_id":"eeeeeeee-5555-4555-8555-eeeeeeeeeeee","event_type":"PullRequest_Merged","delivery_state":{}}"#,
        )
        .unwrap();
        let bus = test_reanchor_bus();
        let mut paths = HashMap::new();
        paths.insert(uuid.to_string(), event_path.clone());
        let prev = std::env::var("SDDIA_LAB_SIMULATE_IOTA").ok();
        std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", "1");
        apply_batch_iota_preseal(
            repo,
            &bus,
            vec!["{}".into()],
            vec![uuid.to_string()],
            &paths,
        );
        match prev {
            Some(v) => std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", v),
            None => std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA"),
        }
        let body: Value = serde_json::from_str(&fs::read_to_string(&event_path).unwrap()).unwrap();
        let ds = body["delivery_state"].as_object().expect("delivery_state");
        assert_eq!(ds.get("merkle_anchored"), Some(&json!(true)));
        assert_eq!(ds.get("cumulo"), Some(&json!("success")));
        let digest = ds
            .get("transaction_digest")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        assert!(digest.starts_with("lab-sim-"), "digest={digest}");
        assert!(is_valid_iota_anchor(ds));
    }

    // --- AUT-197 vacunas T1–T7 ---

    #[test]
    fn aut197_t1_pending_failed_or_key_only_are_invalid_anchors() {
        let pending = json!({"cumulo.iota-immutable-publisher": "pending"}).as_object().cloned().unwrap();
        assert!(!is_valid_iota_anchor(&pending));
        let failed = json!({"cumulo": "failed"}).as_object().cloned().unwrap();
        assert!(!is_valid_iota_anchor(&failed));
        let empty = json!({"cumulo": "success"}).as_object().cloned().unwrap();
        assert!(!is_valid_iota_anchor(&empty));
        let no_digest = json!({"merkle_anchored": true}).as_object().cloned().unwrap();
        assert!(!is_valid_iota_anchor(&no_digest));
    }

    #[test]
    fn aut197_t2_digest_and_merkle_rules() {
        let ok = json!({"transaction_digest": "8TaP3rFM27J76NDzKoGRPd72ysAr7TWSkJdKnk5HpAdG"})
            .as_object()
            .cloned()
            .unwrap();
        assert!(is_valid_iota_anchor(&ok));
        let merkle = json!({
            "merkle_anchored": true,
            "transaction_digest": "lab-sim-deadbeef000000000001"
        })
        .as_object()
        .cloned()
        .unwrap();
        assert!(is_valid_iota_anchor(&merkle));
        let batched = json!({"transaction_digest": "batched-digest"})
            .as_object()
            .cloned()
            .unwrap();
        assert!(!is_valid_iota_anchor(&batched));
        let blank = json!({"transaction_digest": "   "}).as_object().cloned().unwrap();
        assert!(!is_valid_iota_anchor(&blank));
    }

    #[test]
    fn aut197_t3_ecst_pending_keeps_needs_anchor() {
        // Spec: siembra pending ⇒ is_valid=false ⇒ needs_anchor no se apaga.
        let ds = json!({
            "cumulo.iota-immutable-publisher": "pending"
        })
        .as_object()
        .cloned()
        .unwrap();
        let mut needs_anchor = true;
        if is_valid_iota_anchor(&ds) {
            needs_anchor = false;
        }
        assert!(needs_anchor, "pending must not skip preseal");
    }

    #[test]
    fn aut197_t4_batch_mode_invalid_anchor_fail_closed_with_fracture() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        let mut event = json!({
            "event_id": "a1970000-0000-4000-8000-000000000004",
            "event_type": "PullRequest_Merged",
            "emitter_agent": "lab",
            "payload": {
                "pr_url": "https://github.com/example/repo/pull/197",
                "branch_name": "fix/aut-197",
                "merge_commit_hash": "a1b2c3d4e5f6789012345678901234567890abcd"
            },
            "delivery_state": {
                "cumulo.iota-immutable-publisher": "pending"
            }
        });
        let sub = json!({
            "agent": "cumulo",
            "tool": "iota-immutable-publisher"
        });
        let (_sid, status, err, code) = dispatch_subscriber(repo, &sub, &mut event, true);
        assert_eq!(status, "failed", "err={err:?}");
        assert_eq!(code, 1);
        assert!(err.as_deref().unwrap_or("").contains("batch-anchor-failed"));
        let cumulo = event
            .pointer("/delivery_state/cumulo")
            .and_then(|v| v.as_str());
        assert_ne!(cumulo, Some("success"));
        let fracture = crate::engine::eda_port::test_lab::find_pending_by_event_type(
            repo,
            "System_Fracture_Detected",
        );
        assert!(fracture.is_some(), "expected emit_dlt_batch_fracture");
    }

    #[test]
    fn aut197_t5_seal_roundtrip_via_event_manager_port() {
        let _iota = super::super::dlt_telemetry_anchor::IOTA_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _h = crate::engine::eda_port::EventManagerTestHarness::new();
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let prev = std::env::var("SDDIA_LAB_SIMULATE_IOTA").ok();
        std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA");
        let digest = "8TaP3rFM27J76NDzKoGRPd72ysAr7TWSkJdKnk5HpAdG";
        persist_external_dlt_seal(repo, "aut197-seal-evt", digest).expect("seal_dlt");
        let seal = crate::engine::eda_port::get_dlt_seal(repo, "aut197-seal-evt").expect("get_dlt_seal");
        assert_eq!(seal.digest, digest);
        assert_eq!(seal.tx_hash, digest);
        assert_eq!(seal.scope, "external_public_interest");
        match prev {
            Some(v) => std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", v),
            None => std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA"),
        }
    }

    #[test]
    fn aut197_t6_lab_sim_digest_coherent_with_valid_anchor() {
        let _iota = super::super::dlt_telemetry_anchor::IOTA_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let uuid = "a1970000-0000-4000-8000-000000000006";
        let pending = repo.join("lab-bus/pending");
        fs::create_dir_all(&pending).unwrap();
        let event_path = pending.join(format!("{uuid}.json"));
        fs::write(
            &event_path,
            r#"{"event_id":"a1970000-0000-4000-8000-000000000006","event_type":"PullRequest_Merged","delivery_state":{}}"#,
        )
        .unwrap();
        let bus = test_reanchor_bus();
        let mut paths = HashMap::new();
        paths.insert(uuid.to_string(), event_path.clone());
        let prev = std::env::var("SDDIA_LAB_SIMULATE_IOTA").ok();
        std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", "1");
        apply_batch_iota_preseal(
            repo,
            &bus,
            vec!["{}".into()],
            vec![uuid.to_string()],
            &paths,
        );
        match prev {
            Some(v) => std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", v),
            None => std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA"),
        }
        let body: Value = serde_json::from_str(&fs::read_to_string(&event_path).unwrap()).unwrap();
        let ds = body["delivery_state"].as_object().expect("delivery_state");
        let digest = ds.get("transaction_digest").and_then(|v| v.as_str()).unwrap_or("");
        assert!(digest.starts_with("lab-sim-"), "digest={digest}");
        assert!(is_valid_iota_anchor(ds));
        assert_eq!(ds.get("cumulo"), Some(&json!("success")));
    }

    #[test]
    fn aut197_t8_preseal_ecst_sync_enables_batch_iota_lab_sim() {
        let _g = super::super::dlt_telemetry_anchor::IOTA_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let prev_sim = std::env::var("SDDIA_LAB_SIMULATE_IOTA").ok();
        std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", "1");

        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join(".SddIA/runtime")).unwrap();
        let _redb = eda_port::test_lab::redb_eda_for(repo);
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"store":".SddIA/runtime/eda-store.redb","pending":"lab-bus/pending","subscriptions":"SddIA/core/event-domain-subscriptions.json"}}"#,
        )
        .unwrap();

        let event_id = "a1970000-0000-4000-8000-000000000008";
        let uuid = event_id.to_string();
        let pending = repo.join("lab-bus/pending");
        fs::create_dir_all(&pending).unwrap();
        let event_path = pending.join(format!("{uuid}.json"));
        let event = json!({
            "event_id": event_id,
            "event_type": "PullRequest_Merged",
            "emitter_agent": "iota-ci-smoke",
            "payload": {
                "source_branch": "feat/e1-iota-ci-smoke",
                "target_branch": "main",
                "merge_commit_hash": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "author": "iota-ci-smoke@sddia.local",
                "security_clearance": "lab-smoke"
            },
            "delivery_state": {
                "cumulo.iota-immutable-publisher": "pending"
            }
        });
        eda_port::record_ecst(repo, "domain", &event).expect("domain ecst");
        fs::write(&event_path, serde_json::to_string(&event).unwrap()).unwrap();

        let bus = test_reanchor_bus();
        let mut paths = HashMap::new();
        paths.insert(uuid.clone(), event_path.clone());
        super::apply_batch_iota_preseal(
            repo,
            &bus,
            vec!["{}".into()],
            vec![uuid],
            &paths,
        );

        let mut loaded = super::load_route_ecst_by_id(repo, event_id).expect("ecst load");
        super::merge_batch_preseal_from_pending_file(repo, &bus, event_id, &mut loaded);
        let ds = loaded["delivery_state"].as_object().expect("delivery_state");
        let digest = ds
            .get("transaction_digest")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        assert!(digest.starts_with("lab-sim-"), "digest={digest}");
        assert!(super::is_valid_iota_anchor(ds));

        let sub = json!({"agent": "cumulo", "tool": "iota-immutable-publisher"});
        let mut routed = loaded;
        let (_sid, status, err, code) =
            super::dispatch_subscriber(repo, &sub, &mut routed, true);
        assert_eq!(status, "success", "{err:?}");
        assert_eq!(code, 0);
        eda_port::clear_port();
        match prev_sim {
            Some(v) => std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", v),
            None => std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA"),
        }
    }

    #[test]
    fn aut197_t7_transient_enetunreach_still_suppressed() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        let causa =
            "iota-relay-publish-error: status=500 fetch failed | cause: ENETUNREACH";
        assert!(dlt_transient_error_trace(causa));
        emit_dlt_batch_fracture(repo, causa);
        let pending = repo.join("lab-bus/pending");
        if pending.is_dir() {
            for ent in fs::read_dir(&pending).unwrap() {
                let p = ent.unwrap().path();
                if p.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                let body: Value = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
                assert_ne!(
                    body.get("event_type").and_then(|v| v.as_str()),
                    Some("System_Fracture_Detected"),
                    "ENETUNREACH must remain suppressed"
                );
            }
        }
    }

    // --- AUT-216 vacunas T-ROOT / T-MERGE / T-FS / T-BATCH ---

    fn test_port_mode_bus() -> EventBusTopology {
        EventBusTopology {
            pending: String::new(),
            processing: String::new(),
            processing_subscribers: String::new(),
            processed: String::new(),
            processed_subscribers: String::new(),
            dead_letter: String::new(),
            dead_letter_subscribers: String::new(),
            subscriptions: "SddIA/core/event-domain-subscriptions.json".into(),
        }
    }

    #[test]
    fn aut216_t_root_1_stamp_port_mode_no_repo_root_json() {
        let _h = crate::engine::eda_port::EventManagerTestHarness::new();
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let uuid = "c2160000-0000-4000-8000-000000000001";
        let event = json!({
            "event_id": uuid,
            "event_type": "PullRequest_Merged",
            "emitter_agent": "lab",
            "payload": {},
            "delivery_state": {}
        });
        eda_port::record_ecst(repo, "domain", &event).expect("record_ecst");

        let bus = test_port_mode_bus();
        let paths = HashMap::new();
        let digest = "8TaP3rFM27J76NDzKoGRPd72ysAr7TWSkJdKnk5HpAdG";
        let merkle_proof = json!({"leaf_index": 0, "siblings": ["ab"]});
        stamp_batch_iota_preseal(
            repo,
            &bus,
            &paths,
            &[uuid.to_string()],
            Some(digest),
            Some("merkle-root-aut216"),
            Some(std::slice::from_ref(&merkle_proof)),
        );

        assert!(
            !repo.join(format!("{uuid}.json")).exists(),
            "AC-3: no <repo_root>/<uuid>.json"
        );
        let proof_path = repo.join(".SddIA/proofs").join(format!("{uuid}.json"));
        assert!(proof_path.is_file(), "proof under .SddIA/proofs/");
        let body: Value =
            serde_json::from_str(&fs::read_to_string(&proof_path).unwrap()).unwrap();
        let preseal = body
            .get("batch_iota_preseal")
            .and_then(|v| v.as_object())
            .expect("batch_iota_preseal");
        assert_eq!(
            preseal.get("transaction_digest").and_then(|v| v.as_str()),
            Some(digest)
        );
        assert_eq!(preseal.get("merkle_anchored"), Some(&json!(true)));
        // Cuerpo merkle preservado (objeto → clave en raíz; no destructivo).
        assert!(
            body.get("leaf_index").is_some() || body.get("merkle_proof").is_some(),
            "merkle proof body retained: {body}"
        );
        let seal = eda_port::get_dlt_seal(repo, uuid).expect("seal_dlt");
        assert_eq!(seal.digest, digest);
    }

    #[test]
    fn aut216_t_merge_1_port_mode_merges_from_proofs() {
        let _h = crate::engine::eda_port::EventManagerTestHarness::new();
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let uuid = "c2160000-0000-4000-8000-000000000002";
        let event = json!({
            "event_id": uuid,
            "event_type": "PullRequest_Merged",
            "emitter_agent": "lab",
            "payload": {},
            "delivery_state": {
                "cumulo.iota-immutable-publisher": "pending"
            }
        });
        eda_port::record_ecst(repo, "domain", &event).expect("record_ecst");

        let bus = test_port_mode_bus();
        let paths = HashMap::new();
        let digest = "8TaP3rFM27J76NDzKoGRPd72ysAr7TWSkJdKnk5HpAdG";
        stamp_batch_iota_preseal(
            repo,
            &bus,
            &paths,
            &[uuid.to_string()],
            Some(digest),
            None,
            None,
        );

        assert!(!repo.join(format!("{uuid}.json")).exists());
        let mut loaded = event.clone();
        merge_batch_preseal_from_pending_file(repo, &bus, uuid, &mut loaded);
        let ds = loaded["delivery_state"].as_object().expect("delivery_state");
        assert_eq!(
            ds.get("transaction_digest").and_then(|v| v.as_str()),
            Some(digest)
        );
        assert!(is_valid_iota_anchor(ds));
        assert!(!repo.join(format!("{uuid}.json")).exists());
    }

    #[test]
    fn aut216_t_fs_1_legacy_pending_still_writes_under_pending() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let uuid = "c2160000-0000-4000-8000-000000000003";
        let pending = repo.join("lab-bus/pending");
        fs::create_dir_all(&pending).unwrap();
        let event_path = pending.join(format!("{uuid}.json"));
        fs::write(
            &event_path,
            r#"{"event_id":"c2160000-0000-4000-8000-000000000003","event_type":"PullRequest_Merged","delivery_state":{}}"#,
        )
        .unwrap();
        let bus = test_reanchor_bus();
        let mut paths = HashMap::new();
        paths.insert(uuid.to_string(), event_path.clone());
        let digest = "8TaP3rFM27J76NDzKoGRPd72ysAr7TWSkJdKnk5HpAdG";
        stamp_batch_iota_preseal(
            repo,
            &bus,
            &paths,
            &[uuid.to_string()],
            Some(digest),
            None,
            None,
        );
        assert!(event_path.is_file(), "legacy pending path written");
        assert!(
            !repo.join(format!("{uuid}.json")).exists(),
            "no root leak in FS mode"
        );
        let body: Value =
            serde_json::from_str(&fs::read_to_string(&event_path).unwrap()).unwrap();
        assert_eq!(
            body["delivery_state"]["transaction_digest"].as_str(),
            Some(digest)
        );
    }

    #[test]
    fn aut216_t_batch_1_resolve_path_none_when_pending_empty() {
        let bus = test_port_mode_bus();
        assert!(!bus_pending_fs_active(&bus));
        assert!(resolve_batch_pending_event_path(&bus, "c2160000-0000-4000-8000-000000000004").is_none());
        let fs_bus = test_reanchor_bus();
        assert!(bus_pending_fs_active(&fs_bus));
        let p = resolve_batch_pending_event_path(&fs_bus, "c2160000-0000-4000-8000-000000000004")
            .expect("fs path");
        assert_eq!(
            p,
            PathBuf::from("lab-bus/pending/c2160000-0000-4000-8000-000000000004.json")
        );
    }

    #[test]
    fn resolve_dlt_reanchor_respects_cumulo() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"dlt_reanchor":".SddIA/dlt/reanchor-queue"}}"#,
        )
        .unwrap();
        let dir = resolve_dlt_reanchor_dir(repo);
        assert!(dir.ends_with(".SddIA/dlt/reanchor-queue"));
    }

    #[test]
    fn enqueue_dlt_reanchor_writes_queue_file() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"dlt_reanchor":".SddIA/dlt/reanchor-queue"}}"#,
        )
        .unwrap();
        let ev_path = repo.join("evt.json");
        fs::write(&ev_path, "{}").unwrap();
        enqueue_dlt_reanchor(repo, "uuid-1", &ev_path, "iota-relay-unreachable: x");
        let q = repo.join(".SddIA/dlt/reanchor-queue/uuid-1.json");
        assert!(q.is_file());
        let body: Value = serde_json::from_str(&fs::read_to_string(&q).unwrap()).unwrap();
        assert_eq!(body["event_uuid"], "uuid-1");
        assert!(body["error_trace"]
            .as_str()
            .unwrap()
            .contains("iota-relay-unreachable"));
    }

    fn test_reanchor_bus() -> EventBusTopology {
        EventBusTopology {
            pending: "lab-bus/pending".into(),
            processing: "lab-bus/processing".into(),
            processing_subscribers: "lab-bus/processing/subscribers".into(),
            processed: "lab-bus/processed".into(),
            processed_subscribers: "lab-bus/processed/subscribers".into(),
            dead_letter: "lab-bus/dead-letter".into(),
            dead_letter_subscribers: "lab-bus/dead-letter/subscribers".into(),
            subscriptions: "SddIA/core/event-domain-subscriptions.json".into(),
        }
    }

    #[test]
    fn resolve_reanchor_keeps_live_pending_path() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let uuid = "aaaaaaaa-1111-4111-8111-aaaaaaaaaaaa";
        let pending = repo.join("lab-bus/pending");
        fs::create_dir_all(&pending).unwrap();
        let live = pending.join(format!("{uuid}.json"));
        fs::write(&live, "{}").unwrap();
        let bus = test_reanchor_bus();
        let got = resolve_reanchor_event_path(repo, &bus, uuid, &live).unwrap();
        assert_eq!(got, live);
    }

    #[test]
    fn resolve_reanchor_finds_processed_when_pending_gone() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let uuid = "bbbbbbbb-2222-4222-8222-bbbbbbbbbbbb";
        let pending = repo.join("lab-bus/pending");
        let processed = repo.join("lab-bus/processed");
        fs::create_dir_all(&pending).unwrap();
        fs::create_dir_all(&processed).unwrap();
        let ghost = pending.join(format!("{uuid}.json"));
        let live = processed.join(format!("{uuid}.json"));
        fs::write(&live, r#"{"payload":{"k":1}}"#).unwrap();
        let bus = test_reanchor_bus();
        let got = resolve_reanchor_event_path(repo, &bus, uuid, &ghost).unwrap();
        assert_eq!(got, live);
    }

    #[test]
    fn resolve_reanchor_finds_dead_letter_when_pending_gone() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let uuid = "cccccccc-3333-4333-8333-cccccccccccc";
        let pending = repo.join("lab-bus/pending");
        let dl = repo.join("lab-bus/dead-letter");
        fs::create_dir_all(&pending).unwrap();
        fs::create_dir_all(&dl).unwrap();
        let ghost = pending.join(format!("{uuid}.json"));
        let live = dl.join(format!("{uuid}.json"));
        fs::write(&live, r#"{"payload":{"k":2}}"#).unwrap();
        let bus = test_reanchor_bus();
        let got = resolve_reanchor_event_path(repo, &bus, uuid, &ghost).unwrap();
        assert_eq!(got, live);
    }

    #[test]
    fn resolve_reanchor_none_when_all_buckets_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let uuid = "dddddddd-4444-4444-8444-dddddddddddd";
        let ghost = repo.join("lab-bus/pending").join(format!("{uuid}.json"));
        let bus = test_reanchor_bus();
        assert!(resolve_reanchor_event_path(repo, &bus, uuid, &ghost).is_none());
    }

    #[test]
    fn classify_publish_error_vs_unreachable() {
        let (publish, _) = classify_batch_anchor_friction(
            "iota-relay-publish-error: status=500 config-missing: IOTA_WALLET_SECRET",
        );
        assert_eq!(publish, "F-DLT-PUBLISH-ERROR");
        let (unreachable, _) =
            classify_batch_anchor_friction("iota-relay-unreachable: Connection refused");
        assert_eq!(unreachable, "F-DLT-RELAY-SIN-SUPERVISOR");
    }

    #[test]
    fn emit_dlt_batch_fracture_publish_error_friction() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        emit_dlt_batch_fracture(
            repo,
            "iota-relay-publish-error: status=500 config-missing: IOTA_WALLET_SECRET",
        );
        let body = crate::engine::eda_port::test_lab::find_pending_by_event_type(
            repo,
            "System_Fracture_Detected",
        )
        .expect("fracture pending");
        assert_eq!(body["payload"]["friction_id"], "F-DLT-PUBLISH-ERROR");
    }

    #[test]
    fn dlt_transient_network_trace_positives_and_opaque_negative() {
        assert!(dlt_transient_network_trace(
            "iota-relay-publish-error: status=500 fetch failed | cause: ENETUNREACH"
        ));
        assert!(dlt_transient_network_trace("cause: ETIMEDOUT"));
        assert!(dlt_transient_network_trace("ENOTFOUND getaddrinfo"));
        assert!(dlt_transient_network_trace("Network is unreachable"));
        assert!(dlt_transient_network_trace("Connection timed out"));
        assert!(!dlt_transient_network_trace(
            "iota-relay-publish-error: status=500 config-missing: IOTA_WALLET_SECRET"
        ));
        assert!(!dlt_transient_network_trace(
            "iota-relay-unreachable: Connection refused"
        ));
        assert!(dlt_transient_gas_version_trace(
            "is not available for consumption, current version: 850727116"
        ));
        assert!(!dlt_transient_gas_version_trace(
            "Transaction execution failed due to issues with transaction inputs, please review"
        ));
        assert!(dlt_transient_error_trace(
            "iota-relay-publish-error: status=500 fetch failed | cause: ENETUNREACH"
        ));
        assert!(dlt_transient_error_trace(
            "Object ID 0x93e4 is not available for consumption, current version: 1"
        ));
        assert!(dlt_transient_object_lock_trace(
            "Failed to sign transaction by a quorum of validators because one or more of its objects is reserved for another transaction"
        ));
        assert!(!dlt_transient_object_lock_trace(
            "Transaction execution failed due to issues with transaction inputs, please review"
        ));
        assert!(dlt_transient_error_trace(
            "iota-relay-publish-error: status=500 reserved for another transaction"
        ));
    }

    #[test]
    fn emit_dlt_batch_fracture_suppressed_on_enetunreach() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"lab-bus/pending"},"eda_instance":{"dlt_reanchor":".SddIA/dlt/reanchor-queue"}}"#,
        )
        .unwrap();
        let causa =
            "iota-relay-publish-error: status=500 fetch failed | cause: ENETUNREACH";
        emit_dlt_batch_fracture(repo, causa);
        let pending = repo.join("lab-bus/pending");
        if pending.is_dir() {
            for ent in fs::read_dir(&pending).unwrap() {
                let p = ent.unwrap().path();
                if p.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                let body: Value = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
                assert_ne!(
                    body.get("event_type").and_then(|v| v.as_str()),
                    Some("System_Fracture_Detected"),
                    "ENETUNREACH must not emit Kintsugi"
                );
            }
        }
        let ev_path = repo.join("evt.json");
        fs::write(&ev_path, "{}").unwrap();
        enqueue_dlt_reanchor(repo, "863d1511-202f-4c11-87d7-747c1b4c25e8", &ev_path, causa);
        let q = repo.join(".SddIA/dlt/reanchor-queue/863d1511-202f-4c11-87d7-747c1b4c25e8.json");
        assert!(q.is_file());
    }

    #[test]
    fn emit_dlt_batch_fracture_suppressed_on_gas_version_mismatch() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        let causa = "iota-relay-publish-error: status=500 Transaction execution failed due to issues with transaction inputs, please review the errors and try again:\n- Object ID 0x93e4c1ee3a81aa2815b2f23485885a37f6c97eb20d7e58458d8dcc4dce6ff880 Version 850727115 Digest 5fX2xzFeULF5XhHLu3iLNotiKiR5bu8CVwJC9j5X6GBa is not available for consumption, current version: 850727116";
        emit_dlt_batch_fracture(repo, causa);
        let pending = repo.join("lab-bus/pending");
        if pending.is_dir() {
            for ent in fs::read_dir(&pending).unwrap() {
                let p = ent.unwrap().path();
                if p.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                let body: Value = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
                assert_ne!(
                    body.get("event_type").and_then(|v| v.as_str()),
                    Some("System_Fracture_Detected"),
                    "gas version mismatch must not emit Kintsugi"
                );
            }
        }
    }

    #[test]
    fn emit_dlt_batch_fracture_suppressed_on_object_lock() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"lab-bus/pending"},"eda_instance":{"dlt_reanchor":".SddIA/dlt/reanchor-queue"}}"#,
        )
        .unwrap();
        let causa = "merkle-batch-preseal failed: iota-relay-publish-error: status=500 Failed to sign transaction by a quorum of validators because one or more of its objects is reserved for another transaction. Other transactions locking these objects:\n- 7R6vWf14dsfmfGtQKJXAcjagG5G5phFMYwTKtvUCKfTX (stake 35.14)";
        emit_dlt_batch_fracture(repo, causa);
        let pending = repo.join("lab-bus/pending");
        if pending.is_dir() {
            for ent in fs::read_dir(&pending).unwrap() {
                let p = ent.unwrap().path();
                if p.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                let body: Value = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
                assert_ne!(
                    body.get("event_type").and_then(|v| v.as_str()),
                    Some("System_Fracture_Detected"),
                    "object lock must not emit Kintsugi"
                );
            }
        }
        let ev_path = repo.join("evt.json");
        fs::write(&ev_path, "{}").unwrap();
        enqueue_dlt_reanchor(repo, "89b7c8b1-05ec-4000-8000-000000000001", &ev_path, causa);
        let q = repo
            .join(".SddIA/dlt/reanchor-queue/89b7c8b1-05ec-4000-8000-000000000001.json");
        assert!(q.is_file());
    }

    #[test]
    fn emit_dlt_batch_fracture_issues_inputs_without_version_still_emits() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        emit_dlt_batch_fracture(
            repo,
            "iota-relay-publish-error: status=500 Transaction execution failed due to issues with transaction inputs, please review the errors and try again:\n- Invalid object type",
        );
        let body = crate::engine::eda_port::test_lab::find_pending_by_event_type(
            repo,
            "System_Fracture_Detected",
        )
        .expect("fracture pending");
        assert_eq!(body["payload"]["friction_id"], "F-DLT-PUBLISH-ERROR");
    }

    #[test]
    fn emit_dlt_batch_fracture_writes_pending() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        emit_dlt_batch_fracture(repo, "iota-relay-unreachable: Connection refused");
        let body = crate::engine::eda_port::test_lab::find_pending_by_event_type(
            repo,
            "System_Fracture_Detected",
        )
        .expect("fracture pending");
        assert_eq!(
            body["payload"]["friction_id"],
            "F-DLT-RELAY-SIN-SUPERVISOR"
        );
        assert_eq!(body["payload"]["attempted_action"], "merkle-batch-preseal");
    }

    #[test]
    fn sync_route_guard_sets_and_restores_env() {
        std::env::remove_var("SDDIA_LAB_ROUTE_SYNC");
        {
            let _g = SyncRouteGuard::activate();
            assert_eq!(
                std::env::var("SDDIA_LAB_ROUTE_SYNC").unwrap_or_default(),
                "1"
            );
        }
        assert!(std::env::var("SDDIA_LAB_ROUTE_SYNC").is_err());
    }

    #[test]
    fn validate_blocking_rejects_unknown_event() {
        let repo = repo_root();
        let err = validate_blocking_subscribers(&repo, "Evento_Inexistente_XYZ", None)
            .expect_err("must fail");
        assert!(err.contains("sin suscriptor"));
    }

    #[test]
    fn validate_blocking_rejects_wrong_target_agent() {
        let repo = repo_root();
        let err = validate_blocking_subscribers(&repo, "Local_QA_Requested", Some("agente-fantasma"))
            .expect_err("must fail");
        assert!(err.contains("agente destino"));
    }

    #[test]
    fn witness_local_qa_a55f1d12_subscriber_exit_one() {
        let repo = repo_root();
        let path = repo.join(
            "lab-bus/dead-letter/subscribers/a55f1d12-003b-40d3-ae21-6e69d575c257.argos.pull-request-review.json",
        );
        if !path.is_file() {
            return;
        }
        let witness: Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).expect("witness json");
        assert_eq!(
            witness.get("dispatch_mode").and_then(|v| v.as_str()),
            Some("sync")
        );
        assert_eq!(
            witness.pointer("/delegation/exit_code").and_then(|v| v.as_i64()),
            Some(1)
        );
        assert_eq!(
            witness.pointer("/delegation/target").and_then(|v| v.as_str()),
            Some("pull-request-review")
        );
        let trace = witness
            .get("error_trace")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        assert!(trace.contains("failed"), "trace: {trace}");
    }

    #[test]
    fn local_qa_event_detection() {
        let ev = json!({
            "event_type": "Local_QA_Requested",
            "emitter_agent": "git-hook-pre-push",
        });
        assert!(is_local_qa_event(&ev));
    }

    #[test]
    fn telegram_message_for_pr_merged_canonical_without_pr_url() {
        let ev = json!({
            "event_type": "PullRequest_Merged",
            "correlation_id": "7f3a9c2e-1111-4222-8333-444444444444",
            "payload": {
                "source_branch": "feat/accept-pr-telegram-notify",
                "target_branch": "main",
                "merge_commit_hash": "a1b2c3d4e5f6789012345678901234567890abcd",
                "author": "integration-operator",
                "security_clearance": {
                    "auditor": "Argos",
                    "policy_applied": "pr-acceptance-protocol"
                },
                "traceability_anomaly": "merge_huérfano",
                "traceability_note": "Fusión física sin PullRequest_Presented previo en bus local"
            }
        });
        let msg = build_telegram_message_from_event(&ev).expect("msg");
        assert!(msg.contains("feat/accept-pr-telegram-notify"));
        assert!(msg.contains("a1b2c3d"));
        assert!(msg.contains("(main)"));
        assert!(msg.contains("integration-operator"));
        assert!(msg.contains("Argos"));
        assert!(msg.contains("pr-acceptance-protocol"));
        assert!(msg.contains("7f3a9c2e…"));
        assert!(!msg.contains("github.com"));
        assert!(!msg.contains("merge_huérfano"));
        assert!(!msg.contains("PullRequest_Presented previo"));
        assert!(!msg.contains("2026-"));
    }

    #[test]
    fn telegram_message_for_pr_merged_includes_pr_url() {
        let ev = json!({
            "event_type": "PullRequest_Merged",
            "correlation_id": "abcdef01-2222-4333-8444-555555555555",
            "payload": {
                "source_branch": "fix/x",
                "target_branch": "main",
                "merge_commit_hash": "deadbeefcafebabe000000000000000000000000",
                "author": "tekton",
                "security_clearance": {
                    "auditor": "Argos",
                    "policy_applied": "pr-acceptance-protocol"
                },
                "pr_url": "https://github.com/user/repo/pull/42"
            }
        });
        let msg = build_telegram_message_from_event(&ev).expect("msg");
        assert!(msg.contains("deadbee"));
        assert!(msg.contains("https://github.com/user/repo/pull/42"));
        assert!(msg.contains("abcdef01…"));
    }

    #[test]
    fn telegram_message_for_pr_merged_uses_payload_target_branch() {
        let ev = json!({
            "event_type": "PullRequest_Merged",
            "payload": {
                "source_branch": "feat/y",
                "target_branch": "release",
                "merge_commit_hash": "0123456789abcdef0123456789abcdef01234567",
                "author": "ops"
            }
        });
        let msg = build_telegram_message_from_event(&ev).expect("msg");
        assert!(msg.contains("(release)"));
        assert!(!msg.contains("(main)"));
    }

    #[test]
    fn pull_request_merged_subscription_is_humanized_action_not_telegram_tool() {
        let repo = repo_root();
        for rel in [
            "SddIA/core/event-domain-subscriptions.json",
            "SddIA/core/event-subscriptions.json",
        ] {
            let raw = fs::read_to_string(repo.join(rel)).expect(rel);
            let v: Value = serde_json::from_str(&raw).expect(rel);
            let subs = v["PullRequest_Merged"].as_array().expect("arr");
            let iota = subs.iter().any(|s| {
                s.get("tool").and_then(|t| t.as_str()) == Some("iota-immutable-publisher")
            });
            let telegram_tool = subs.iter().any(|s| {
                s.get("tool").and_then(|t| t.as_str()) == Some("send-telegram-notification")
            });
            let action = subs.iter().any(|s| {
                s.get("agent").and_then(|t| t.as_str()) == Some("argos")
                    && s.get("action").and_then(|t| t.as_str())
                        == Some("notify-humanized-pr-merged")
            });
            assert!(iota, "IOTA intacto en {rel}");
            assert!(!telegram_tool, "sin tool Telegram directa en {rel}");
            assert!(action, "action humanizada en {rel}");
        }
    }

    #[test]
    fn telegram_message_for_pec_includes_correlation() {
        let ev = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "feature",
                "correlation_id": "e273713c-dd91-487b-8716-1bdc8c5da741",
                "status": "success",
                "cycle_phase": "completed"
            }
        });
        let msg = build_telegram_message_from_event(&ev).expect("msg");
        assert!(msg.contains("feature"));
        assert!(msg.contains("e273713c-dd91-487b-8716-1bdc8c5da741"));
        assert!(msg.contains("success"));
        assert!(msg.starts_with("PEC success: feature"));
        assert!(!msg.contains("success/completed"));
    }

    #[test]
    fn tg_ca1_pec_accept_pr_success_silent() {
        let ev = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "accept-pr",
                "correlation_id": "cid-2",
                "status": "success",
                "cycle_phase": "completed",
                "branch": "fix/x",
                "notice": "merge ya materializado"
            }
        });
        assert!(build_telegram_message_from_event(&ev).is_none());
    }

    #[test]
    fn tg_ca2_pec_ppr_failed_silent() {
        let ev = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "pull-request-review",
                "correlation_id": "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
                "status": "failed",
                "cycle_phase": "failed",
                "failed_phase": "Triaje documental",
                "failed_phase_error": "FAIL_F2_DOC: faltan artefactos",
                "branch": "docs/merge-thermo-hu-f2-close"
            }
        });
        assert!(build_telegram_message_from_event(&ev).is_none());
    }

    #[test]
    fn tg_ca3_pec_non_silent_adu_contract() {
        // accept-pr failed — ADU-CA11
        let failed_accept = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "accept-pr",
                "correlation_id": "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
                "status": "failed",
                "cycle_phase": "failed",
                "failed_phase": "Fusión soberana",
                "failed_phase_error": "CI rojo",
                "branch": "fix/x"
            }
        });
        let msg = build_telegram_message_from_event(&failed_accept).expect("msg");
        assert!(msg.starts_with("PEC failed: accept-pr"));
        assert!(!msg.contains("failed/failed"));
        assert!(msg.contains("fase: Fusión soberana"));
        assert!(msg.contains("motivo: CI rojo"));
        assert!(msg.contains("rama: fix/x"));
        assert!(msg.contains("correlation_id=aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee"));

        // PPR success — no silencio
        let ppr_ok = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "pull-request-review",
                "correlation_id": "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
                "status": "success",
                "cycle_phase": "completed"
            }
        });
        let msg_ppr = build_telegram_message_from_event(&ppr_ok).expect("msg");
        assert!(msg_ppr.starts_with("PEC success: pull-request-review"));
        assert!(msg_ppr.contains("correlation_id=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"));

        // otro proceso — ADU-CA12/13
        let other = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "feature",
                "correlation_id": "cid-n",
                "status": "success",
                "cycle_phase": "completed",
                "branch": "feat/x",
                "pr_url": "https://github.com/o/r/pull/1",
                "notice": "merge ya materializado",
                "persist_ref": kaizen_persist_ref()
            }
        });
        let msg_o = build_telegram_message_from_event(&other).expect("msg");
        assert!(msg_o.starts_with("PEC success: feature\n"));
        assert!(!msg_o.contains("(completed)"));
        assert!(msg_o.contains("aviso: merge ya materializado"));
        assert!(msg_o.contains("rama: feat/x"));
        assert!(msg_o.contains("https://github.com/o/r/pull/1"));
    }

    #[test]
    fn adu_ca11_pec_failed_has_fase_motivo_no_failed_slash() {
        // Proceso no silenciado (TG-CA2 silencia PPR failed).
        let ev = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "bug-fix",
                "correlation_id": "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
                "status": "failed",
                "cycle_phase": "failed",
                "failed_phase": "Triaje documental",
                "failed_phase_error": "FAIL_F2_DOC: faltan artefactos",
                "branch": "docs/merge-thermo-hu-f2-close"
            }
        });
        let msg = build_telegram_message_from_event(&ev).expect("msg");
        assert!(msg.starts_with("PEC failed: bug-fix"));
        assert!(!msg.contains("failed/failed"));
        assert!(msg.contains("fase: Triaje documental"));
        assert!(msg.contains("motivo: FAIL_F2_DOC"));
        assert!(msg.contains("rama: docs/merge-thermo-hu-f2-close"));
        assert!(msg.contains("correlation_id=aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee"));
    }

    #[test]
    fn adu_ca12_awaiting_agents_shown_completed_hidden() {
        let awaiting = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "feature",
                "correlation_id": "cid-1",
                "status": "success",
                "cycle_phase": "awaiting_agents"
            }
        });
        let msg = build_telegram_message_from_event(&awaiting).expect("msg");
        assert!(msg.contains("PEC success: feature (awaiting_agents)"));

        let completed = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "feature",
                "correlation_id": "cid-2",
                "status": "success",
                "cycle_phase": "completed"
            }
        });
        let msg2 = build_telegram_message_from_event(&completed).expect("msg");
        assert!(msg2.starts_with("PEC success: feature\n"));
        assert!(!msg2.contains("(completed)"));
    }

    #[test]
    fn adu_ca13_notice_and_without_notice() {
        // accept-pr success silenciado (TG-CA1); contrato notice en proceso no silenciado.
        let with_notice = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "delivery-close-cycle",
                "correlation_id": "cid-n",
                "status": "success",
                "cycle_phase": "completed",
                "branch": "fix/x",
                "pr_url": "https://github.com/o/r/pull/1",
                "notice": "merge ya materializado"
            }
        });
        let msg = build_telegram_message_from_event(&with_notice).expect("msg");
        assert!(msg.contains("aviso: merge ya materializado"));
        assert!(msg.contains("rama: fix/x"));
        assert!(msg.contains("https://github.com/o/r/pull/1"));

        let no_notice = json!({
            "event_type": "Process_Execution_Completed",
            "payload": {
                "process_name": "delivery-close-cycle",
                "correlation_id": "cid-0",
                "status": "success",
                "cycle_phase": "completed",
                "persist_ref": kaizen_persist_ref()
            }
        });
        let msg2 = build_telegram_message_from_event(&no_notice).expect("msg");
        assert!(!msg2.contains("aviso:"));
        assert!(msg2.contains(&format!("persist_ref: {}", kaizen_persist_ref())));
    }

    #[test]
    fn adu_ca3_dedupe_same_key_skips_second() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        let branch = "docs/x";
        let commit = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let ev1 = json!({
            "event_id": "11111111-1111-4111-8111-111111111111",
            "event_type": "PullRequest_Presented",
        });
        let hex = try_acquire_ppr_dedupe(repo, branch, commit, &ev1)
            .expect("acquire")
            .expect("lock");
        release_ppr_dedupe(repo, branch, commit, &hex, &ev1, "success", 0);
        let ev2 = json!({
            "event_id": "22222222-2222-4222-8222-222222222222",
            "event_type": "PullRequest_Presented",
        });
        let skip = try_acquire_ppr_dedupe(repo, branch, commit, &ev2).expect_err("dedupe");
        assert_eq!(skip.0, "skipped-ppr-dedupe");
        assert_eq!(skip.1.as_deref(), Some("ppr_dedupe_branch_commit"));
        assert_eq!(skip.2, 0);
        let discard = resolve_eda_proofs_dir(repo)
            .join("ppr-presented-dedupe")
            .join(format!(
                "{}-discard-22222222-2222-4222-8222-222222222222.json",
                ppr_dedupe_hex(branch, commit)
            ));
        assert!(discard.is_file(), "proof durable del descarte");
    }

    #[test]
    fn adu_ca4_different_commit_not_suppressed() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        let branch = "docs/x";
        let ev1 = json!({"event_id": "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"});
        let hex1 = try_acquire_ppr_dedupe(
            repo,
            branch,
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            &ev1,
        )
        .unwrap()
        .unwrap();
        release_ppr_dedupe(
            repo,
            branch,
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            &hex1,
            &ev1,
            "success",
            0,
        );
        let ev2 = json!({"event_id": "cccccccc-cccc-4ccc-8ccc-cccccccccccc"});
        let hex2 = try_acquire_ppr_dedupe(
            repo,
            branch,
            "dddddddddddddddddddddddddddddddddddddddd",
            &ev2,
        )
        .unwrap()
        .unwrap();
        assert_ne!(hex1, hex2);
        release_ppr_dedupe(
            repo,
            branch,
            "dddddddddddddddddddddddddddddddddddddddd",
            &hex2,
            &ev2,
            "success",
            0,
        );
    }

    fn ppr_dedupe_lab_repo(branch: &str) -> (tempfile::TempDir, String, String) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo)
            .status()
            .expect("git init");
        let _ = std::process::Command::new("git")
            .args(["config", "user.email", "t@t"])
            .current_dir(repo)
            .status();
        let _ = std::process::Command::new("git")
            .args(["config", "user.name", "t"])
            .current_dir(repo)
            .status();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        fs::write(repo.join("seed.txt"), "seed\n").unwrap();
        std::process::Command::new("git")
            .args(["add", "seed.txt"])
            .current_dir(repo)
            .status()
            .expect("add");
        std::process::Command::new("git")
            .args(["commit", "-qm", "seed"])
            .current_dir(repo)
            .status()
            .expect("commit");
        let _ = std::process::Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(repo)
            .status();
        let _ = std::process::Command::new("git")
            .args(["checkout", "-qb", branch])
            .current_dir(repo)
            .status();
        let head = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(repo)
            .output()
            .expect("rev-parse");
        let head = String::from_utf8_lossy(&head.stdout).trim().to_string();
        let tree = qa_attestation::tree_sha_for_commit(repo, &head).expect("tree");
        (tmp, head, tree)
    }

    fn write_ppr_attestation(repo: &std::path::Path, branch: &str, tree: &str, profile: &str, issued_at: &str) {
        let path = qa_attestation::attestation_path_for_branch(repo, branch);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let doc = json!({
            "schema": qa_attestation::SCHEMA,
            "branch": branch,
            "head_sha": "unused",
            "tree_sha": tree,
            "verdict": "aprobado",
            "qa_profile": profile,
            "issued_at": issued_at,
            "ttl_secs": qa_attestation::TTL_SECS,
            "correlation_id": "c",
            "execution_id": "e-aut194",
            "issuer_process": qa_attestation::ISSUER_PROCESS,
        });
        fs::write(&path, serde_json::to_string_pretty(&doc).unwrap()).unwrap();
    }

    fn ppr_dedupe_proofs_dir(repo: &std::path::Path) -> std::path::PathBuf {
        resolve_eda_proofs_dir(repo).join("ppr-presented-dedupe")
    }

    #[test]
    fn ppr_dedupe_t1_failed_release_leaves_no_tombstone() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        let branch = "fix/aut194-t1";
        let commit = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let ev = json!({
            "event_id": "a1940001-0001-4001-8001-000000000001",
            "event_type": "PullRequest_Presented",
        });
        let hex = try_acquire_ppr_dedupe(repo, branch, commit, &ev)
            .expect("acquire")
            .expect("lock");
        let dir = ppr_dedupe_proofs_dir(repo);
        assert!(dir.join(format!("{hex}.lock")).is_file());
        release_ppr_dedupe(repo, branch, commit, &hex, &ev, "failed", 1);
        assert!(!dir.join(format!("{hex}.json")).is_file(), "no tombstone on fail");
        assert!(!dir.join(format!("{hex}.lock")).is_file(), "lock cleaned");
        // blocked / non-terminal
        let hex2 = try_acquire_ppr_dedupe(repo, branch, commit, &ev)
            .expect("re-acquire")
            .expect("lock");
        release_ppr_dedupe(repo, branch, commit, &hex2, &ev, "blocked", 0);
        assert!(!dir.join(format!("{hex2}.json")).is_file(), "no tombstone on blocked");
        assert!(!dir.join(format!("{hex2}.lock")).is_file());
    }

    #[test]
    fn ppr_dedupe_t2_success_release_seals_tombstone() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        let branch = "fix/aut194-t2";
        let commit = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let ev = json!({
            "event_id": "a1940002-0002-4002-8002-000000000002",
            "event_type": "PullRequest_Presented",
        });
        let hex = try_acquire_ppr_dedupe(repo, branch, commit, &ev)
            .expect("acquire")
            .expect("lock");
        release_ppr_dedupe(repo, branch, commit, &hex, &ev, "success", 0);
        let proof = ppr_dedupe_proofs_dir(repo).join(format!("{hex}.json"));
        assert!(proof.is_file(), "tombstone sealed on success");
        let body: Value = serde_json::from_str(&fs::read_to_string(&proof).unwrap()).unwrap();
        assert_eq!(
            body.get("kind").and_then(|v| v.as_str()),
            Some("ppr-presented-dedupe-complete")
        );
        assert!(!ppr_dedupe_proofs_dir(repo).join(format!("{hex}.lock")).is_file());
    }

    #[test]
    fn ppr_dedupe_t3_local_qa_without_attestation_sanitizes() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        let branch = "fix/aut194-t3";
        let commit = "cccccccccccccccccccccccccccccccccccccccc";
        let poison = json!({
            "event_id": "a1940003-0003-4003-8003-000000000003",
            "event_type": "PullRequest_Presented",
        });
        let hex = try_acquire_ppr_dedupe(repo, branch, commit, &poison)
            .unwrap()
            .unwrap();
        release_ppr_dedupe(repo, branch, commit, &hex, &poison, "success", 0);
        assert!(ppr_dedupe_proofs_dir(repo).join(format!("{hex}.json")).is_file());
        let local_qa = json!({
            "event_id": "a1940003-1111-4111-8111-000000000003",
            "event_type": "Local_QA_Requested",
            "payload": {"qa_profile": "full"}
        });
        let got = try_acquire_ppr_dedupe(repo, branch, commit, &local_qa)
            .expect("sanitize acquire")
            .expect("lock after sanitize");
        assert_eq!(got, hex);
        assert!(!ppr_dedupe_proofs_dir(repo).join(format!("{hex}.json")).is_file());
        assert!(ppr_dedupe_proofs_dir(repo).join(format!("{hex}.lock")).is_file());
        let _ = fs::remove_file(ppr_dedupe_proofs_dir(repo).join(format!("{hex}.lock")));
    }

    #[test]
    fn ppr_dedupe_t4_expired_attestation_sanitizes() {
        let branch = "fix/aut194-t4";
        let (tmp, head, tree) = ppr_dedupe_lab_repo(branch);
        let repo = tmp.path();
        let poison = json!({
            "event_id": "a1940004-0004-4004-8004-000000000004",
            "event_type": "PullRequest_Presented",
        });
        let hex = try_acquire_ppr_dedupe(repo, branch, &head, &poison)
            .unwrap()
            .unwrap();
        release_ppr_dedupe(repo, branch, &head, &hex, &poison, "success", 0);
        let old = (chrono::Utc::now()
            - std::time::Duration::from_secs(qa_attestation::TTL_SECS + 30))
            .to_rfc3339();
        write_ppr_attestation(repo, branch, &tree, PROFILE_FULL, &old);
        let local_qa = json!({
            "event_id": "a1940004-1111-4111-8111-000000000004",
            "event_type": "Local_QA_Requested",
            "payload": {"qa_profile": "full"}
        });
        let got = try_acquire_ppr_dedupe(repo, branch, &head, &local_qa)
            .expect("expired sanitize")
            .expect("lock");
        assert_eq!(got, hex);
        let _ = fs::remove_file(ppr_dedupe_proofs_dir(repo).join(format!("{hex}.lock")));
    }

    #[test]
    fn ppr_dedupe_t5_docs_only_to_full_upgrade_sanitizes() {
        let branch = "fix/aut194-t5";
        let (tmp, head, tree) = ppr_dedupe_lab_repo(branch);
        let repo = tmp.path();
        let poison = json!({
            "event_id": "a1940005-0005-4005-8005-000000000005",
            "event_type": "PullRequest_Presented",
        });
        let hex = try_acquire_ppr_dedupe(repo, branch, &head, &poison)
            .unwrap()
            .unwrap();
        release_ppr_dedupe(repo, branch, &head, &hex, &poison, "success", 0);
        write_ppr_attestation(
            repo,
            branch,
            &tree,
            PROFILE_DOCS_ONLY,
            &chrono::Utc::now().to_rfc3339(),
        );
        let local_qa = json!({
            "event_id": "a1940005-1111-4111-8111-000000000005",
            "event_type": "Local_QA_Requested",
            "payload": {"qa_profile": "full"}
        });
        let got = try_acquire_ppr_dedupe(repo, branch, &head, &local_qa)
            .expect("upgrade sanitize")
            .expect("lock");
        assert_eq!(got, hex);
        let _ = fs::remove_file(ppr_dedupe_proofs_dir(repo).join(format!("{hex}.lock")));
    }

    #[test]
    fn ppr_dedupe_t6_local_qa_with_valid_attestation_skips() {
        let branch = "fix/aut194-t6";
        let (tmp, head, tree) = ppr_dedupe_lab_repo(branch);
        let repo = tmp.path();
        let first = json!({
            "event_id": "a1940006-0006-4006-8006-000000000006",
            "event_type": "PullRequest_Presented",
        });
        let hex = try_acquire_ppr_dedupe(repo, branch, &head, &first)
            .unwrap()
            .unwrap();
        release_ppr_dedupe(repo, branch, &head, &hex, &first, "success", 0);
        write_ppr_attestation(
            repo,
            branch,
            &tree,
            PROFILE_FULL,
            &chrono::Utc::now().to_rfc3339(),
        );
        let local_qa = json!({
            "event_id": "a1940006-1111-4111-8111-000000000006",
            "event_type": "Local_QA_Requested",
            "payload": {"qa_profile": "full"}
        });
        let skip = try_acquire_ppr_dedupe(repo, branch, &head, &local_qa).expect_err("dedupe");
        assert_eq!(skip.0, "skipped-ppr-dedupe");
        assert!(ppr_dedupe_proofs_dir(repo).join(format!("{hex}.json")).is_file());
    }

    #[test]
    fn ppr_dedupe_t7_inflight_lock_skips_without_sanitize() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        let branch = "fix/aut194-t7";
        let commit = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
        let holder = json!({
            "event_id": "a1940007-0007-4007-8007-000000000007",
            "event_type": "PullRequest_Presented",
        });
        let hex = try_acquire_ppr_dedupe(repo, branch, commit, &holder)
            .unwrap()
            .unwrap();
        let lock = ppr_dedupe_proofs_dir(repo).join(format!("{hex}.lock"));
        assert!(lock.is_file());
        let local_qa = json!({
            "event_id": "a1940007-1111-4111-8111-000000000007",
            "event_type": "Local_QA_Requested",
            "payload": {"qa_profile": "full"}
        });
        let skip = try_acquire_ppr_dedupe(repo, branch, commit, &local_qa).expect_err("lock");
        assert_eq!(skip.0, "skipped-ppr-dedupe");
        assert!(lock.is_file(), "lock must remain");
    }

    #[test]
    fn email_triaged_noise_yields_no_telegram() {
        let ev = json!({
            "event_type": "Email_Triaged",
            "payload": {
                "message_uid": "9",
                "verdict": "noise",
                "from": "list@ex",
                "subject": "newsletter"
            }
        });
        assert!(build_telegram_message_from_event(&ev).is_none());
    }

    #[test]
    fn email_triaged_actionable_builds_poke() {
        let ev = json!({
            "event_type": "Email_Triaged",
            "payload": {
                "message_uid": "42",
                "verdict": "actionable",
                "from": "jefe@corp",
                "subject": "Firma hoy"
            }
        });
        let msg = build_telegram_message_from_event(&ev).expect("msg");
        assert!(msg.contains("Correo accionable"));
        assert!(msg.contains("jefe@corp"));
        assert!(msg.contains("Firma hoy"));
        assert!(msg.contains("uid=42"));
        assert!(!msg.contains("newsletter"));
    }

    #[test]
    fn dispatch_persist_pec_proof_writes_file() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        let cid = "e273713c-dd91-487b-8716-1bdc8c5da741";
        let mut event = json!({
            "event_id": "9ff24776-26c7-4596-8b08-7b6fc4531641",
            "event_type": "Process_Execution_Completed",
            "timestamp": "2026-08-15T12:00:00Z",
            "payload": {
                "correlation_id": cid,
                "process_name": "feature",
                "status": "success",
                "cycle_phase": "completed"
            }
        });
        let sub = json!({
            "agent": "cumulo",
            "action": "persist-pec-correlation-proof"
        });
        let (sid, status, err, code) = dispatch_subscriber(repo, &sub, &mut event, false);
        assert_eq!(sid, "cumulo.persist-pec-correlation-proof");
        assert_eq!(status, "success");
        assert!(err.is_none());
        assert_eq!(code, 0);
        assert!(repo
            .join(".SddIA/proofs/pec-correlation")
            .join(format!("{cid}.json"))
            .is_file());
    }

    #[test]
    fn consumer_profile_skips_forge_actions() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        std::env::set_var("SDDIA_RUNTIME_PROFILE", "consumer");
        let mut event = json!({
            "event_id": "00000000-0000-4000-8000-000000000001",
            "event_type": "System_Fracture_Detected",
            "payload": { "process_name": "x", "error_trace": "t" }
        });
        let sub = json!({
            "agent": "cumulo",
            "action": "materialize-fracture-pbi"
        });
        let (_sid, status, err, code) = dispatch_subscriber(repo, &sub, &mut event, false);
        std::env::remove_var("SDDIA_RUNTIME_PROFILE");
        assert_eq!(status, "skipped-consumer-profile");
        assert!(err.is_none());
        assert_eq!(code, 0);
    }

    #[test]
    fn dlt_telemetry_skip_config_missing_does_not_fail() {
        let _g = super::super::dlt_telemetry_anchor::IOTA_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let prev_sim = std::env::var("SDDIA_LAB_SIMULATE_IOTA").ok();
        let prev_out = std::env::var("SDDIA_LAB_MOCK_OUTBOUND").ok();
        let prev_mock = std::env::var("SDDIA_LAB_MOCK_IOTA_URL").ok();
        let prev_sec = std::env::var("IOTA_WALLET_SECRET").ok();
        let prev_rel = std::env::var("IOTA_PUBLISH_RELAY_URL").ok();
        std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA");
        std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        std::env::remove_var("SDDIA_LAB_MOCK_IOTA_URL");
        std::env::remove_var("IOTA_WALLET_SECRET");
        std::env::remove_var("IOTA_PUBLISH_RELAY_URL");
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let mut event = json!({
            "event_id": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
            "event_type": "Domain_Entity_Telemetry_Captured",
            "payload": {
                "entity_id": "feature",
                "entity_type": "process",
                "execution_metrics": {"duration_ms": 1, "exit_code": 0, "success_status": true},
                "origin_stimulus": {"event_type": "Raw_Execution_Finished", "event_id": "11111111-2222-3333-4444-555555555555"}
            },
            "delivery_state": {}
        });
        let sub = json!({
            "agent": "cumulo",
            "tool": "iota-immutable-publisher"
        });
        let (_sid, status, err, code) = dispatch_subscriber(repo, &sub, &mut event, false);
        match prev_sim { Some(v) => std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", v), None => std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA") }
        match prev_out { Some(v) => std::env::set_var("SDDIA_LAB_MOCK_OUTBOUND", v), None => std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND") }
        match prev_mock { Some(v) => std::env::set_var("SDDIA_LAB_MOCK_IOTA_URL", v), None => std::env::remove_var("SDDIA_LAB_MOCK_IOTA_URL") }
        match prev_sec { Some(v) => std::env::set_var("IOTA_WALLET_SECRET", v), None => std::env::remove_var("IOTA_WALLET_SECRET") }
        match prev_rel { Some(v) => std::env::set_var("IOTA_PUBLISH_RELAY_URL", v), None => std::env::remove_var("IOTA_PUBLISH_RELAY_URL") }
        assert_eq!(status, "success", "{err:?}");
        assert_eq!(code, 0);
        let digest = event["delivery_state"]["transaction_digest"].as_str().unwrap_or("");
        assert!(digest.starts_with("local-"), "{digest}");
        assert!(repo.join(".SddIA/proofs/dlt-telemetry/aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee.json").is_file());
    }

    #[test]
    fn dlt_telemetry_simulate_writes_proof() {
        let _g = super::super::dlt_telemetry_anchor::IOTA_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let prev_sim = std::env::var("SDDIA_LAB_SIMULATE_IOTA").ok();
        std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", "1");
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        let mut event = json!({
            "event_id": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
            "event_type": "Domain_Entity_Telemetry_Captured",
            "payload": {
                "entity_id": "mayeuta-llm",
                "entity_type": "skill",
                "execution_metrics": {"duration_ms": 1, "exit_code": 0, "success_status": true},
                "origin_stimulus": {"event_type": "Raw_Execution_Finished", "event_id": "11111111-2222-3333-4444-555555555555"}
            },
            "delivery_state": {}
        });
        let sub = json!({
            "agent": "cumulo",
            "tool": "iota-immutable-publisher"
        });
        let (_sid, status, err, code) = dispatch_subscriber(repo, &sub, &mut event, false);
        match prev_sim { Some(v) => std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", v), None => std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA") }
        assert_eq!(status, "success", "{err:?}");
        assert_eq!(code, 0);
        let digest = event["delivery_state"]["transaction_digest"].as_str().unwrap_or("");
        assert!(digest.starts_with("local-"), "{digest}");
        assert_ne!(digest, "batched-digest");
        let proof: Value = serde_json::from_str(
            &fs::read_to_string(
                repo.join(".SddIA/proofs/dlt-telemetry/aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(proof["transaction_digest"].as_str().unwrap(), digest);
        assert_eq!(proof["entity_id"], "mayeuta-llm");
    }

    #[test]
    fn pull_request_iota_config_missing_still_fails() {
        let _g = super::super::dlt_telemetry_anchor::IOTA_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let prev_sim = std::env::var("SDDIA_LAB_SIMULATE_IOTA").ok();
        let prev_out = std::env::var("SDDIA_LAB_MOCK_OUTBOUND").ok();
        let prev_mock = std::env::var("SDDIA_LAB_MOCK_IOTA_URL").ok();
        let prev_sec = std::env::var("IOTA_WALLET_SECRET").ok();
        let prev_rel = std::env::var("IOTA_PUBLISH_RELAY_URL").ok();
        std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA");
        std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        std::env::remove_var("SDDIA_LAB_MOCK_IOTA_URL");
        std::env::remove_var("IOTA_WALLET_SECRET");
        std::env::remove_var("IOTA_PUBLISH_RELAY_URL");
        let tmp = tempfile::tempdir().unwrap();
        let mut event = json!({
            "event_id": "bbbbbbbb-bbbb-cccc-dddd-eeeeeeeeeeee",
            "event_type": "PullRequest_Merged",
            "payload": {"source_branch": "feat/x"},
            "delivery_state": {}
        });
        let sub = json!({
            "agent": "cumulo",
            "tool": "iota-immutable-publisher"
        });
        let (_sid, status, _err, code) = dispatch_subscriber(tmp.path(), &sub, &mut event, false);
        match prev_sim { Some(v) => std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", v), None => std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA") }
        match prev_out { Some(v) => std::env::set_var("SDDIA_LAB_MOCK_OUTBOUND", v), None => std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND") }
        match prev_mock { Some(v) => std::env::set_var("SDDIA_LAB_MOCK_IOTA_URL", v), None => std::env::remove_var("SDDIA_LAB_MOCK_IOTA_URL") }
        match prev_sec { Some(v) => std::env::set_var("IOTA_WALLET_SECRET", v), None => std::env::remove_var("IOTA_WALLET_SECRET") }
        match prev_rel { Some(v) => std::env::set_var("IOTA_PUBLISH_RELAY_URL", v), None => std::env::remove_var("IOTA_PUBLISH_RELAY_URL") }
        assert_eq!(status, "failed");
        assert_ne!(code, 0);
        assert_ne!(status, "skipped-config-missing");
    }

    #[test]
    fn local_only_events_do_not_invoke_iota_and_external_seals_the_store() {
        let _g = super::super::dlt_telemetry_anchor::IOTA_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let prev_sim = std::env::var("SDDIA_LAB_SIMULATE_IOTA").ok();
        std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", "1");
        let sub = json!({"agent":"cumulo","tool":"iota-immutable-publisher"});
        for event_type in [
            "Raw_Execution_Finished",
            "PullRequest_Presented",
            "Domain_Entity_Created",
            "Domain_Entity_Updated",
            "Domain_Entity_Deleted",
            "Domain_Entity_Degraded",
            "Domain_Entity_Restored",
            "Domain_Entity_Deprecated",
            "TelegramMessage_Received",
            "Manual_Task_Requested",
            "Kalma2_Process_Requested",
            "Kaizen_Idea_Captured",
            "Thought_Persisted",
            "Vector_Memory_Indexed",
            "Instance_Deployed",
            "Instance_Torn_Down",
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let mut event = json!({
                "event_id": "cccccccc-bbbb-4ccc-8ddd-eeeeeeeeeeee",
                "event_type": event_type,
                "payload": {"source_branch": "feat/x"},
                "delivery_state": {}
            });
            let (_sid, status, err, code) =
                dispatch_subscriber(tmp.path(), &sub, &mut event, false);
            assert_eq!(status, "skipped-local-only", "{event_type} {err:?}");
            assert_eq!(code, 0);
            assert!(event["delivery_state"].get("transaction_digest").is_none());
        }
        let tele_tmp = tempfile::tempdir().unwrap();
        let mut tele = json!({
            "event_id": "ffffffff-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            "event_type": "Domain_Entity_Telemetry_Captured",
            "payload": {"entity_type": "tool", "entity_id": "x"},
            "delivery_state": {}
        });
        let (_sid, status, err, code) =
            dispatch_subscriber(tele_tmp.path(), &sub, &mut tele, false);
        assert_eq!(status, "success", "{err:?}");
        assert_eq!(code, 0);
        let tele_digest = tele["delivery_state"]["transaction_digest"].as_str().unwrap();
        assert!(tele_digest.starts_with("local-"), "{tele_digest}");
        assert!(!tele_digest.starts_with("lab-sim-"));

        {
            let _mock = lab_filesystem_eda();
            let fs_tmp = tempfile::tempdir().unwrap();
            let mut fs_event = json!({
                "event_id": "eeeeeeee-bbbb-4ccc-8ddd-eeeeeeeeeeee",
                "event_type": "PullRequest_Merged",
                "payload": {
                    "source_branch": "feat/x",
                    "target_branch": "main",
                    "merge_commit_hash": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                    "author": "racso",
                    "security_clearance": "core"
                },
                "delivery_state": {}
            });
            let (_sid, status, err, code) =
                dispatch_subscriber(fs_tmp.path(), &sub, &mut fs_event, false);
            assert_eq!(status, "success", "{err:?}");
            assert_eq!(code, 0);
            assert!(fs_event["delivery_state"]["transaction_digest"]
                .as_str()
                .unwrap()
                .starts_with("lab-sim-"));
        }

        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"store":".SddIA/runtime/eda-store.redb","pending":"lab-bus/pending","subscriptions":"SddIA/core/event-domain-subscriptions.json"}}"#,
        )
        .unwrap();
        fs::write(repo.join("SddIA/core/event-domain-subscriptions.json"), "{}\n").unwrap();
        fs::create_dir_all(repo.join(".SddIA/runtime")).unwrap();
        let _redb = eda_port::test_lab::redb_eda_for(repo);
        let event_id = "dddddddd-bbbb-4ccc-8ddd-eeeeeeeeeeee";
        let mut stored = json!({
            "event_id": event_id,
            "event_type": "PullRequest_Merged",
            "payload": {
                "source_branch": "feat/x",
                "target_branch": "main",
                "merge_commit_hash": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "author": "racso",
                "security_clearance": "core"
            },
        });
        let _ = sddia_eda_catalog::stamp_published_event(repo, &mut stored);
        eda_port::record_ecst(repo, "domain", &stored).expect("seed domain");
        let mut event = json!({
            "event_id": event_id,
            "event_type": "PullRequest_Merged",
            "payload": {
                "source_branch": "feat/x",
                "target_branch": "main",
                "merge_commit_hash": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "author": "racso",
                "security_clearance": "core",
                "participating_agents": [{"uuid": "u", "name": "tekton", "version": "1.0.0", "role": "executor"}],
                "authorizer": "racso"
            },
            "delivery_state": {}
        });
        let (_sid, status, err, code) = dispatch_subscriber(repo, &sub, &mut event, false);
        assert_eq!(status, "success", "{err:?}");
        assert_eq!(code, 0);
        let digest = event["delivery_state"]["transaction_digest"].as_str().unwrap();
        assert!(digest.starts_with("lab-sim-"), "{digest}");
        let seal = eda_port::get_dlt_seal(repo, event_id).expect("sello");
        assert_eq!(seal.tx_hash, digest);
        assert_eq!(seal.scope, "external_public_interest");
        eda_port::clear_port();
        match prev_sim {
            Some(v) => std::env::set_var("SDDIA_LAB_SIMULATE_IOTA", v),
            None => std::env::remove_var("SDDIA_LAB_SIMULATE_IOTA"),
        }
    }

    #[test]
    fn promote_failure_keeps_delegation_status() {
        let _fs = lab_filesystem_eda();
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let bus = EventBusTopology {
            pending: "lab-bus/pending".into(),
            processing: "lab-bus/processing".into(),
            processing_subscribers: "lab-bus/processing/subscribers".into(),
            processed: "lab-bus/processed".into(),
            processed_subscribers: "lab-bus/processed/subscribers".into(),
            dead_letter: "lab-bus/dead-letter".into(),
            dead_letter_subscribers: "lab-bus/dead-letter/subscribers".into(),
            subscriptions: "SddIA/core/event-domain-subscriptions.json".into(),
        };
        let event_uuid = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
        let mut event = json!({
            "event_id": event_uuid,
            "event_type": "Domain_Entity_Created",
            "payload": {"origin_topology": "core"},
            "delivery_state": {}
        });
        let subscriber = json!({
            "agent": "tekton",
            "applies_to_origin_topology": ["nowhere"]
        });
        let (sid, status) = handle_subscriber(
            repo,
            &bus,
            &subscriber,
            &mut event,
            event_uuid,
            "Domain_Entity_Created",
            &json!({}),
            "core",
            "sync",
            false,
        );
        assert_eq!(sid, "tekton");
        assert_eq!(status, "skipped-topology");
        use sddia_core::ports::event_manager::{DeliveryStatus, ListDeliveriesRequest};
        let rows = crate::engine::eda_port::with_event_port(repo, "promote_witness_lab", |port| {
            port.list_deliveries(ListDeliveriesRequest {
                event_id: Some(event_uuid.to_string()),
                subscriber_id: Some("tekton".into()),
                status: None,
                limit: Some(10),
                cursor: None,
            })
            .map_err(|e| e.to_string())
        })
        .expect("list deliveries");
        assert!(
            rows.deliveries.iter().any(|d| {
                matches!(d.status, DeliveryStatus::Ack | DeliveryStatus::Nack)
            }),
            "witness delivery missing"
        );
    }

    #[test]
    fn domain_process_catalog_inputs_include_ecst() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let path = repo.join("lab-bus/pending/11111111-1111-4111-8111-111111111111.json");
        const KEYS: &[&str] = &[
            "pull-request-review",
            "tracker-stamp",
            "compile-ecosystem-map-snapshot",
            "memory-evolution-ingest",
            "cerbero-governance-react",
            "fix-tool-process",
            "execute-suite",
            "email-triage-gateway",
            "email-quick-action-ingest",
            "user-preference-ingest",
            "email-digest-preference-reply",
            "telegram-fallback-responder",
            "task-queue-manager",
            "tracker-sync-replay",
            "tracker-markdown-apply",
        ];
        for key in KEYS {
            let (event, payload) = catalog_success_event_and_payload(key);
            let out = assemble_domain_process_subscriber_inputs(
                repo,
                key,
                &event,
                Some(&path),
                &payload,
            );
            let AssembleProcessInputs::Invoke(inputs) = out else {
                panic!("process={key} expected Invoke, got {out:?}");
            };
            assert_eq!(inputs.get("event"), Some(&event), "process={key}");
            assert_eq!(
                inputs.get("event_id").and_then(|v| v.as_str()),
                event.get("event_id").and_then(|v| v.as_str()),
                "process={key}"
            );
            assert!(inputs.get("event_uri").is_some(), "process={key}");
        }
    }

    fn catalog_success_event_and_payload(process_key: &str) -> (Value, Value) {
        let base_id = "11111111-1111-4111-8111-111111111111";
        match process_key {
            "task-queue-manager" => (
                json!({
                    "event_id": base_id,
                    "event_type": "Kalma2_Process_Requested",
                    "payload": { "process": "bug-fix", "project_slug": "core" },
                }),
                json!({ "process": "bug-fix", "project_slug": "core" }),
            ),
            "telegram-fallback-responder" => (
                json!({
                    "event_id": base_id,
                    "event_type": "TelegramMessage_Received",
                    "payload": { "text": "hola", "chat_id": "1" },
                }),
                json!({ "text": "hola", "chat_id": "1" }),
            ),
            "execute-suite" => (
                json!({
                    "event_id": base_id,
                    "event_type": "Work_Initiated",
                    "payload": { "suite_id": "smoke" },
                }),
                json!({ "suite_id": "smoke" }),
            ),
            "pull-request-review" => (
                json!({
                    "event_id": base_id,
                    "event_type": "PullRequest_Opened",
                    "payload": { "branch": "feat/x" },
                }),
                json!({ "branch": "feat/x" }),
            ),
            _ => (
                json!({
                    "event_id": base_id,
                    "event_type": "Work_Initiated",
                    "payload": {},
                }),
                json!({}),
            ),
        }
    }

    #[test]
    fn assemble_telegram_empty_text_skips() {
        let tmp = tempfile::tempdir().unwrap();
        let event = json!({
            "event_id": "22222222-2222-4222-8222-222222222222",
            "event_type": "TelegramMessage_Received",
            "payload": { "text": "  " },
        });
        let out = assemble_domain_process_subscriber_inputs(
            tmp.path(),
            "telegram-fallback-responder",
            &event,
            None,
            &json!({ "text": "  " }),
        );
        assert!(matches!(out, AssembleProcessInputs::Skip { .. }));
    }

    #[test]
    fn assemble_sdlc_forbidden_process_fails() {
        let tmp = tempfile::tempdir().unwrap();
        let event = json!({
            "event_id": "33333333-3333-4333-8333-333333333333",
            "event_type": "Kalma2_Process_Requested",
            "payload": { "process": "no-permitido" },
        });
        let out = assemble_domain_process_subscriber_inputs(
            tmp.path(),
            "task-queue-manager",
            &event,
            None,
            &json!({ "process": "no-permitido" }),
        );
        let AssembleProcessInputs::Fail { reason, .. } = out else {
            panic!("expected Fail, got {out:?}");
        };
        assert!(reason.contains("proceso no permitido"));
    }
}


pub fn route_domain_batch(repo: &std::path::Path, event_uris: Vec<String>) -> Value {
    let bus = match ensure_event_bus_topology(repo) {
        Ok(b) => b,
        Err(e) => return json!({ "success": false, "exitCode": 1, "error": e }),
    };

    // L-QUEUE: re-anclaje de cola si /health OK (sin reinyectar a pending/).
    try_drain_dlt_reanchor_queue(repo, &bus);

    let subs_path = repo.join(&bus.subscriptions);
    let registry: Value = fs::read_to_string(&subs_path)
        .ok()
        .and_then(|t| serde_json::from_str(t.strip_prefix('\u{feff}').unwrap_or(&t)).ok())
        .unwrap_or(json!({}));

    let mut payloads_to_anchor = vec![];
    let mut uuids_to_anchor = vec![];
    let mut event_paths_by_uuid: HashMap<String, PathBuf> = HashMap::new();
    let mut results = vec![];
    let mut batch_errors: Vec<String> = vec![];

    for path_str in &event_uris {
        let parsed_uri = match sddia_core::ports::event_manager::EventUri::parse(path_str) {
            Ok(uri) => uri,
            Err(e) => {
                batch_errors.push(e);
                continue;
            }
        };

        let event = match load_route_ecst_by_id(repo, &parsed_uri.event_id) {
            Ok(v) => v,
            Err(e) => {
                batch_errors.push(format!("{path_str}: {e}"));
                continue;
            }
        };

        let Some(event_type) = event.get("event_type").and_then(|v| v.as_str()) else {
            batch_errors.push(format!("missing event_type: {path_str}"));
            continue;
        };
        let Some(event_uuid) = event.get("event_id").and_then(|v| v.as_str()) else {
            batch_errors.push(format!("missing event_id: {path_str}"));
            continue;
        };
        // AUT-216 / D4: solo mapear path FS cuando pending legacy está activo.
        if let Some(path) = resolve_batch_pending_event_path(&bus, event_uuid) {
            event_paths_by_uuid.insert(event_uuid.to_string(), path);
        }
        let payload = event.get("payload").cloned().unwrap_or(json!({}));
        let origin_topology = resolve_origin_topology(&payload);

        let mut needs_anchor = false;
        let subscribers = registry
            .get(event_type)
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        for sub in subscribers {
            if subscriber_applies_to_topology(&sub, &origin_topology)
                && sub.get("tool").and_then(|v| v.as_str()) == Some("iota-immutable-publisher")
                && is_external_public_interest(event_type)
            {
                needs_anchor = true;
                break;
            }
        }

        if needs_anchor {
            if let Some(ds) = event.get("delivery_state").and_then(|v| v.as_object()) {
                if is_valid_iota_anchor(ds) {
                    needs_anchor = false;
                }
            }
        }

        if needs_anchor {
            let mut buf = Vec::new();
            let formatter = serde_json::ser::CompactFormatter;
            let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
            let _ = serde::Serialize::serialize(&payload, &mut ser);
            let payload_str = String::from_utf8(buf).unwrap_or_default();
            payloads_to_anchor.push(payload_str);
            uuids_to_anchor.push(event_uuid.to_string());
        }
    }

    apply_batch_iota_preseal(
        repo,
        &bus,
        payloads_to_anchor,
        uuids_to_anchor,
        &event_paths_by_uuid,
    );

    for path_str in &event_uris {
        let out = route_domain_event(repo, path_str, true);
        let ok = out.get("success").and_then(|v| v.as_bool()) == Some(true)
            && out.get("exitCode").and_then(|v| v.as_i64()).unwrap_or(1) == 0;
        if !ok {
            if let Some(err) = out.get("error").and_then(|v| v.as_str()) {
                batch_errors.push(err.to_string());
            } else {
                batch_errors.push(format!("route failed: {path_str}"));
            }
        }
        results.push(out);

        let raw_path = PathBuf::from(path_str);
        let event_uuid = raw_path.file_stem().unwrap_or_default().to_string_lossy();
        let _sweep = try_sweep_event(repo, &bus, &event_uuid, Some(&registry));
    }

    if !batch_errors.is_empty() {
        return json!({
            "success": false,
            "exitCode": 1,
            "error": batch_errors.join("; "),
            "data": results,
        });
    }

    json!({ "success": true, "exitCode": 0, "data": results })
}

#[cfg(test)]
mod tier_dispatch {
    use super::dispatch_subscriber;
    use serde_json::json;
    use std::fs;
    use std::path::Path;

    fn write_exec(path: &Path, body: &str) {
        fs::write(path, body).unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn agent_md(root: &Path, name: &str, tier: &str) {
        let dir = root.join("SddIA/agents");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(format!("{name}.md")),
            format!("---\nname: {name}\nllm_profile:\n  tier: \"{tier}\"\n---\n"),
        )
        .unwrap();
    }

    #[test]
    fn tier_none_does_not_spawn_and_cognitive_receives_ecst_and_workspace() {
        let _guard = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let root = std::env::temp_dir().join(format!(
            "sddia-tier-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&root).unwrap();
        agent_md(&root, "cerbero", "none");
        agent_md(&root, "argos", "high");
        let event_id = "22222222-2222-4222-8222-222222222222";
        let mut event = json!({
            "event_id": event_id,
            "event_type": "Domain_Probe",
            "payload": { "note": "ecst-desde-store" }
        });
        let marker = root.join("spawned");
        let stdin_path = root.join("stdin.json");
        let none_bin = root.join("none.sh");
        write_exec(
            &none_bin,
            "#!/bin/sh\ntouch \"$SDDIA_TIER_MARKER\"\nexit 0\n",
        );
        let prev_cmd = std::env::var("SDDIA_AGENT_RUNTIME_COMMAND").ok();
        let prev_marker = std::env::var("SDDIA_TIER_MARKER").ok();
        std::env::set_var("SDDIA_AGENT_RUNTIME_COMMAND", &none_bin);
        std::env::set_var("SDDIA_TIER_MARKER", &marker);
        let none_sub = json!({"agent": "cerbero"});
        let (_sid, status, _err, _code) =
            dispatch_subscriber(&root, &none_sub, &mut event, false);
        assert_eq!(status, "failed");
        assert!(!marker.exists(), "tier none spawneó el runtime");
        assert!(!root
            .join(".SddIA/workspaces/eda-dispatch")
            .join(event_id)
            .join("cerbero")
            .is_dir());

        let high_bin = root.join("high.sh");
        write_exec(&high_bin, "#!/bin/sh\ncat > \"$SDDIA_TIER_STDIN\"\nexit 0\n");
        std::env::set_var("SDDIA_AGENT_RUNTIME_COMMAND", &high_bin);
        std::env::set_var("SDDIA_TIER_STDIN", &stdin_path);
        let high_sub = json!({"agent": "argos"});
        let (_sid, status, err, code) =
            dispatch_subscriber(&root, &high_sub, &mut event, false);
        assert_eq!(status, "success", "{err:?} code={code}");
        let body = fs::read_to_string(&stdin_path).unwrap();
        assert!(body.contains("AGENT_PHASE"));
        assert!(body.contains(event_id));
        assert!(body.contains("ecst-desde-store"));
        let workspace = root
            .join(".SddIA/workspaces/eda-dispatch")
            .join(event_id)
            .join("argos");
        assert!(workspace.is_dir());
        assert!(body.contains(&workspace.to_string_lossy().to_string()));
        match prev_cmd {
            Some(v) => std::env::set_var("SDDIA_AGENT_RUNTIME_COMMAND", v),
            None => std::env::remove_var("SDDIA_AGENT_RUNTIME_COMMAND"),
        }
        match prev_marker {
            Some(v) => std::env::set_var("SDDIA_TIER_MARKER", v),
            None => std::env::remove_var("SDDIA_TIER_MARKER"),
        }
        std::env::remove_var("SDDIA_TIER_STDIN");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn aut151_skip_merged_retroactive_predicate() {
        assert!(super::should_skip_merged_retroactive(true, false));
        assert!(super::should_skip_merged_retroactive(false, true));
        assert!(!super::should_skip_merged_retroactive(false, false));
    }

    #[test]
    fn aut151_dispatch_skips_ppr_when_merge_already_done() {
        use serde_json::Value;
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct SpyDispatchPort {
            process_calls: AtomicUsize,
        }

        impl super::SubscriberDispatchPort for SpyDispatchPort {
            fn has_orchestrator_bin(&self, _repo: &Path) -> bool {
                true
            }
            fn dispatch_cognitive(
                &self,
                _repo: &Path,
                sid: &str,
                _agent_name: &str,
                _event: &Value,
            ) -> (String, String, Option<String>, i32) {
                (sid.to_string(), "success".into(), None, 0)
            }
            fn dispatch_process(
                &self,
                _repo: &Path,
                _process_key: &str,
                _inputs: Value,
            ) -> (String, i32) {
                self.process_calls.fetch_add(1, Ordering::SeqCst);
                ("success".into(), 0)
            }
            fn run_notify_humanized_pr_merged(
                &self,
                _repo: &Path,
                _event: &Value,
            ) -> Result<crate::engine::notify_humanized_pr_merged::NotifyOutcome, String> {
                Ok(crate::engine::notify_humanized_pr_merged::NotifyOutcome::Sent {
                    synthesized: false,
                })
            }
        }

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        agent_md(root, "tekton", "low");
        let mut event = json!({
            "event_id": "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            "event_type": "PullRequest_Presented",
            "emitter_agent": "git-hook-pre-push",
            "payload": {
                "branch": "fix/aut-151",
                "pr_url": "https://github.com/lab-simulated/SddIA/pull/0-aut-151",
                "merge_already_done": true
            }
        });
        let spy = SpyDispatchPort {
            process_calls: AtomicUsize::new(0),
        };
        let sub = json!({"agent": "tekton", "process": "pull-request-review"});
        let (_sid, status, err, code) = super::dispatch_subscriber_with_ports(
            root,
            &sub,
            &mut event,
            false,
            &spy,
        );
        assert_eq!(status, "skipped-merged-retroactive", "{err:?}");
        assert_eq!(code, 0);
        assert_eq!(spy.process_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn native_action_subscriber_executes_without_cognitive_runtime() {
        use serde_json::Value;
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct SpyDispatchPort {
            cognitive_calls: AtomicUsize,
            process_calls: AtomicUsize,
            notify_calls: AtomicUsize,
        }

        impl super::SubscriberDispatchPort for SpyDispatchPort {
            fn has_orchestrator_bin(&self, _repo: &Path) -> bool {
                true
            }
            fn dispatch_cognitive(
                &self,
                _repo: &Path,
                sid: &str,
                _agent_name: &str,
                _event: &Value,
            ) -> (String, String, Option<String>, i32) {
                self.cognitive_calls.fetch_add(1, Ordering::SeqCst);
                (sid.to_string(), "success".into(), None, 0)
            }
            fn dispatch_process(
                &self,
                _repo: &Path,
                _process_key: &str,
                _inputs: Value,
            ) -> (String, i32) {
                self.process_calls.fetch_add(1, Ordering::SeqCst);
                ("success".into(), 0)
            }
            fn run_notify_humanized_pr_merged(
                &self,
                _repo: &Path,
                _event: &Value,
            ) -> Result<crate::engine::notify_humanized_pr_merged::NotifyOutcome, String> {
                self.notify_calls.fetch_add(1, Ordering::SeqCst);
                Ok(crate::engine::notify_humanized_pr_merged::NotifyOutcome::Sent {
                    synthesized: false,
                })
            }
        }

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        agent_md(root, "tekton", "low");
        agent_md(root, "argos", "medium");
        agent_md(root, "cumulo", "none");
        let mut event = json!({
            "event_id": "33333333-3333-4333-8333-333333333333",
            "event_type": "PullRequest_Merged",
            "payload": {
                "source_branch": "feat/test",
                "merge_commit_hash": "0123456789abcdef0123456789abcdef01234567",
                "author": "tester"
            }
        });
        let spy = SpyDispatchPort {
            cognitive_calls: AtomicUsize::new(0),
            process_calls: AtomicUsize::new(0),
            notify_calls: AtomicUsize::new(0),
        };

        let action_sub = json!({
            "agent": "argos",
            "action": "notify-humanized-pr-merged"
        });
        let (_sid, status, err, code) = super::dispatch_subscriber_with_ports(
            root,
            &action_sub,
            &mut event,
            false,
            &spy,
        );
        assert_eq!(status, "success", "{err:?} code={code}");
        assert_eq!(code, 0);
        assert_eq!(spy.notify_calls.load(Ordering::SeqCst), 1);
        assert_eq!(spy.cognitive_calls.load(Ordering::SeqCst), 0);

        let process_sub = json!({"agent": "tekton", "process": "tracker-stamp"});
        let (_sid, status, err, code) = super::dispatch_subscriber_with_ports(
            root,
            &process_sub,
            &mut event,
            false,
            &spy,
        );
        assert_eq!(status, "success", "{err:?} code={code}");
        assert_eq!(code, 0);
        assert_eq!(spy.process_calls.load(Ordering::SeqCst), 1);
        assert_eq!(spy.cognitive_calls.load(Ordering::SeqCst), 0);

        let none_process_sub = json!({"agent": "cumulo", "process": "tracker-stamp"});
        let (_sid, status, err, code) = super::dispatch_subscriber_with_ports(
            root,
            &none_process_sub,
            &mut event,
            false,
            &spy,
        );
        assert_eq!(status, "success", "{err:?} code={code}");
        assert_eq!(code, 0);
        assert_eq!(spy.process_calls.load(Ordering::SeqCst), 2);
        assert_eq!(spy.cognitive_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn aut70_native_action_err_surfaces_without_fallback() {
        let _lock = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("SddIA/core")).unwrap();
        fs::write(
            root.join("SddIA/core/cumulo.paths.json"),
            r#"{"directories":{"documentation":"docs"}}"#,
        )
        .unwrap();
        let sub = json!({
            "agent": "execute-process",
            "action": "emit-work-initiated-event"
        });
        let mut event = json!({
            "event_type": "Test_Native_Err",
            "payload": {
                "branch": "feat/x",
                "persist_ref": "docs/x",
                "source_process": "not-a-process"
            }
        });
        let (_sid, status, err, code) =
            dispatch_subscriber(root, &sub, &mut event, false);
        assert_eq!(status, "failed");
        assert_eq!(code, 1);
        assert!(
            err.as_deref()
                .is_some_and(|e| e.contains("source_process")),
            "{err:?}"
        );
    }

    #[test]
    fn aut114_pull_request_merged_from_store_invokes_notify_humanized() {
        use crate::engine::notify_humanized_pr_merged::{
            run_from_event_with_port, HumanizedNotifyPort, NotifyOutcome, SynthesisOutcome,
        };
        use serde_json::Value;
        use std::sync::Mutex;

        struct MockNotifyPort {
            sent: Mutex<Vec<String>>,
        }

        impl HumanizedNotifyPort for MockNotifyPort {
            fn infer_synthesis(&self, _repo: &Path, _event: &Value) -> SynthesisOutcome {
                SynthesisOutcome::Ready("Síntesis hermética DI".into())
            }
            fn send_telegram(&self, _repo: &Path, message: &str) -> Result<(), String> {
                self.sent.lock().unwrap().push(message.to_string());
                Ok(())
            }
        }

        struct DiNotifyDispatchPort {
            notify: MockNotifyPort,
        }

        impl super::SubscriberDispatchPort for DiNotifyDispatchPort {
            fn has_orchestrator_bin(&self, _repo: &Path) -> bool {
                false
            }
            fn dispatch_cognitive(
                &self,
                _repo: &Path,
                sid: &str,
                _agent_name: &str,
                _event: &Value,
            ) -> (String, String, Option<String>, i32) {
                (sid.to_string(), "failed".into(), Some("unexpected".into()), 1)
            }
            fn dispatch_process(
                &self,
                _repo: &Path,
                _process_key: &str,
                _inputs: Value,
            ) -> (String, i32) {
                ("failed".into(), 1)
            }
            fn run_notify_humanized_pr_merged(
                &self,
                repo: &Path,
                event: &Value,
            ) -> Result<NotifyOutcome, String> {
                run_from_event_with_port(repo, event, &self.notify)
            }
        }

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("SddIA/core")).unwrap();
        fs::write(
            root.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"store":".SddIA/runtime/eda-store.redb","pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        let event_id = "44444444-4444-4444-8444-444444444444";
        let ecst = json!({
            "event_id": event_id,
            "event_type": "PullRequest_Merged",
            "correlation_id": "7f3a9c2e-1111-4222-8333-444444444444",
            "payload": {
                "source_branch": "feat/aut-114-oracle",
                "target_branch": "main",
                "merge_commit_hash": "a1b2c3d4e5f6789012345678901234567890abcd",
                "author": "integration-operator",
                "security_clearance": {
                    "auditor": "Argos",
                    "policy_applied": "pr-acceptance-protocol"
                }
            }
        });
        crate::engine::eda_port::publish_ecst(root, "pending", &ecst).unwrap();
        let mut loaded = crate::engine::eda_port::load_dispatched(root, event_id, Path::new(""))
            .unwrap()
            .expect("evento cargado desde EventManagerPort");
        let port = DiNotifyDispatchPort {
            notify: MockNotifyPort {
                sent: Mutex::new(Vec::new()),
            },
        };
        let sub = json!({
            "agent": "argos",
            "action": "notify-humanized-pr-merged"
        });
        let (_sid, status, err, code) =
            super::dispatch_subscriber_with_ports(root, &sub, &mut loaded, false, &port);
        assert_eq!(status, "success", "err={err:?} code={code}");
        assert_eq!(code, 0);
        let sent = port.notify.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert!(sent[0].contains("feat/aut-114-oracle"));
        assert!(sent[0].contains("Síntesis hermética DI"));
    }
}

#[cfg(test)]
mod aut52_route_redb {
    use super::is_runtime_db_event_path;
    use sddia_event_manager_host::{productive_store_present, resolved_redb_path};
    use serde_json::json;
    use std::fs;
    use std::path::Path;

    #[test]
    fn aut52_runtime_db_path_is_detected() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"store":".SddIA/runtime/eda-store.redb","pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join(".SddIA/runtime")).unwrap();
        let db = resolved_redb_path(repo).unwrap();
        fs::write(&db, b"").unwrap();
        assert!(productive_store_present(repo));
        assert!(is_runtime_db_event_path(repo, &db));
        assert!(!is_runtime_db_event_path(
            repo,
            Path::new("lab-bus/pending/aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee.json")
        ));
    }

    #[test]
    fn aut52_route_domain_batch_rejects_redb_path() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"store":".SddIA/runtime/eda-store.redb","pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("lab-bus/pending")).unwrap();
        fs::create_dir_all(repo.join(".SddIA/runtime")).unwrap();
        let db = resolved_redb_path(repo).unwrap();
        fs::write(&db, b"").unwrap();
        let rel = db.strip_prefix(repo).unwrap().to_string_lossy().to_string();
        let out = super::route_domain_batch(repo, vec![rel]);
        assert_eq!(out.get("success"), Some(&json!(false)));
        assert_eq!(out.get("exitCode"), Some(&json!(1)));
    }
}

#[cfg(test)]
mod aut263_fracture_telegram_guard {
    use super::{dispatch_fracture_telegram_with_guard, FractureTelegramGuard};
    use sddia_telemetry_rollup::AnomalyStorePort;
    use serde_json::json;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn lab() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("SddIA/core")).unwrap();
        fs::write(
            tmp.path().join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry/","telemetryAnomaliesRel":"anomalies/"}}"#,
        )
        .unwrap();
        tmp
    }

    fn event() -> serde_json::Value {
        json!({
            "event_type": "System_Fracture_Detected",
            "payload": {
                "process_name": "event-watcher",
                "error_trace": "colapso controlado",
                "agent_emitter": "argos",
                "attempted_action": "route-domain-event"
            }
        })
    }

    #[test]
    fn aut263_fracture_telegram_sends_once_and_retries_after_failure() {
        let tmp = lab();
        let repo = tmp.path();
        let ev = event();
        let sends = AtomicUsize::new(0);
        let first = dispatch_fracture_telegram_with_guard(repo, &ev, |_msg| {
            sends.fetch_add(1, Ordering::SeqCst);
            Err("red caida".into())
        });
        assert!(matches!(first, FractureTelegramGuard::Failed(_)));
        assert_eq!(sends.load(Ordering::SeqCst), 1);
        let fp = super::super::materialize_fracture_pbi::system_fracture_fingerprint(
            ev.get("payload").unwrap(),
        )
        .unwrap();
        let store = sddia_telemetry_rollup::FsAnomalyStore::from_repo_cumulo(repo).unwrap();
        let rec = store.load_by_fingerprint(&fp).unwrap().unwrap();
        assert!(rec.telegram_notified_at_utc.is_none());
        assert_eq!(rec.status, sddia_io::AnomalyStatus::PendingTriage);
        let name = sddia_telemetry_rollup::anomaly_json_filename(&fp);
        assert!(name.len() <= 128);
        assert!(format!("{name}.tmp").len() <= 128);

        let second = dispatch_fracture_telegram_with_guard(repo, &ev, |_msg| {
            sends.fetch_add(1, Ordering::SeqCst);
            Ok((true, json!({"success": true})))
        });
        assert!(matches!(second, FractureTelegramGuard::Sent));
        assert_eq!(sends.load(Ordering::SeqCst), 2);
        let sealed = store.load_by_fingerprint(&fp).unwrap().unwrap();
        assert!(sealed.telegram_notified_at_utc.is_some());

        let third = dispatch_fracture_telegram_with_guard(repo, &ev, |_msg| {
            sends.fetch_add(1, Ordering::SeqCst);
            Ok((true, json!({"success": true})))
        });
        assert!(matches!(third, FractureTelegramGuard::SkippedAlready));
        assert_eq!(sends.load(Ordering::SeqCst), 2);
    }
}
