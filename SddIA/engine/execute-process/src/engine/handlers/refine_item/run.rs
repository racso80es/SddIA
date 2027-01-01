//! Orquestación `refine-item`.
//! AUT-309: allowlist FM depends_on/tracker_ref en gate de erosión.

use super::dor;
use super::tracker_ref::{resolve_remote_tracker_ref, RemoteTrackerRefResolution};
use super::prepare::{
    ensure_canonical_markdown, item_type_from_fm, parse_properties, FetchSnapshot,
};
use crate::engine::project_binding;
use crate::engine::tracker_item_document::TrackerDescriptionDialect;
use crate::engine::tracker_lifecycle_port;
use crate::engine::agent_runtime::invoke_agent_phase;
use crate::engine::item_lifecycle_frontmatter::yaml_patch_refinement_refined;
use crate::core::store_lock_contention;
use crate::engine::route_domain_core::materialize_pending_domain_event;
use crate::engine::execution_telemetry_peaje;
use crate::engine::telemetry_execution_ledger;
use crate::envelope::OrchestratorEnvelope;
use chrono::Utc;
use sddia_io::{LockedEvidenceDto, RefineInputDto, RefineOutputDto};
use serde_json::{json, Value};
use serde_yaml::Value as YamlValue;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const PROCESS: &str = "refine-item";
const PHASE_MAYEUTA: &str = "Refinamiento Mayeuta";
const PHASE_PREP: &str = "Preparación";
const PHASE_DOR: &str = "Validación DoR";
const PHASE_SEAL: &str = "Sellado Argos";

/// Progreso de Mayeuta al construir el informe de fases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MayeutaPhaseReport {
    NotReached,
    Skipped,
    WithStatus(&'static str),
}

fn phase_entry(phase_name: &str, status: &str) -> Value {
    json!({
        "phase_name": phase_name,
        "status": status,
        "handler": PROCESS,
    })
}

fn mayeuta_phase_entry(status: &str, runtime_response: Option<Value>) -> Value {
    let mut entry = phase_entry(PHASE_MAYEUTA, status);
    if let Some(rr) = runtime_response {
        entry["runtime_response"] = rr;
    }
    entry
}

fn sellado_phase_entry() -> Value {
    json!({
        "phase_name": PHASE_SEAL,
        "status": "executed",
        "handler": PROCESS,
        "seal_mode": "handler_deterministic",
    })
}

/// Construye `execution_report.phases` coherente con `data.status` (AUT-135).
pub(crate) fn phases_for_terminal(
    envelope_status: &str,
    mayeuta: MayeutaPhaseReport,
    mayeuta_runtime_response: Option<Value>,
    dor_status: Option<&str>,
    seal_executed: bool,
) -> Vec<Value> {
    let mut phases = vec![phase_entry(PHASE_PREP, "executed")];
    match mayeuta {
        MayeutaPhaseReport::NotReached => {}
        MayeutaPhaseReport::Skipped => {
            phases.push(mayeuta_phase_entry("skipped", None));
        }
        MayeutaPhaseReport::WithStatus(st) => {
            phases.push(mayeuta_phase_entry(st, mayeuta_runtime_response));
        }
    }
    if let Some(dor) = dor_status {
        phases.push(phase_entry(PHASE_DOR, dor));
    }
    if seal_executed {
        phases.push(sellado_phase_entry());
    }
    let _ = envelope_status; // reservado para extensiones / trazabilidad
    phases
}

/// Operaciones de escritura al tracker permitidas ante `needs_clarification` (AUT-175).
/// Vacío = inmutabilidad total (0 `update_issue_description` / `update_issue_state`).
pub(crate) fn clarification_tracker_write_ops() -> &'static [&'static str] {
    &[]
}

fn agent_entry_detail(entry: &Value) -> &str {
    entry
        .get("error")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            entry
                .get("message")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or("sin detalle")
}

fn emit_mayeuta_fracture(repo: &Path, detail: &str) {
    let _ = materialize_pending_domain_event(
        repo,
        "System_Fracture_Detected",
        PROCESS,
        json!({
            "detail": detail,
            "phase": PHASE_MAYEUTA,
            "source_process": PROCESS,
        }),
    );
}

fn is_store_lock_error(err: &str) -> bool {
    store_lock_contention::is_store_lock_contention_message(err)
}

fn lab_simulate_store_lock() -> bool {
    std::env::var("SDDIA_LAB_SIMULATE_STORE_LOCK")
        .map(|v| {
            matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(false)
}

fn mayeuta_failure(
    repo: &Path,
    status: &str,
    entry: &Value,
    execution_id: &str,
    ws: &Path,
) -> OrchestratorEnvelope {
    let detail = format!(
        "refine-item: fase Mayeuta {status}: {}",
        agent_entry_detail(entry)
    );
    emit_mayeuta_fracture(repo, &detail);
    let questions = load_open_questions(ws);
    let mayeuta_runtime_response = entry.get("runtime_response").cloned();
    refine_error_envelope(
        repo,
        execution_id,
        Some(ws),
        &detail,
        &questions,
        mayeuta_runtime_response,
    )
}

fn strings_from_questions_value(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn load_open_questions(ws: &Path) -> Vec<String> {
    let verdict_path = ws.join("verdict.json");
    if verdict_path.is_file() {
        if let Ok(raw) = fs::read_to_string(&verdict_path) {
            if let Ok(value) = serde_json::from_str::<Value>(&raw) {
                if let Some(q) = value.get("open_questions") {
                    return strings_from_questions_value(q);
                }
            }
        }
    }
    if let Some(dto) = load_refine_output(ws) {
        return dto
            .open_questions
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    let out_path = ws.join("refine_output.json");
    if out_path.is_file() {
        if let Ok(raw) = fs::read_to_string(&out_path) {
            if let Ok(value) = serde_json::from_str::<Value>(&raw) {
                let payload = value.get("data").cloned().unwrap_or(value);
                if let Some(q) = payload.get("open_questions") {
                    return strings_from_questions_value(q);
                }
            }
        }
    }
    Vec::new()
}

fn refine_ws_rel(repo: &Path, ws: &Path, execution_id: &str) -> String {
    crate::engine::diff_seal::path_for_json(repo, ws).unwrap_or_else(|| {
        format!(".SddIA/workspaces/refine-item/{execution_id}")
    })
}

fn flush_refine_index(
    repo: &Path,
    inputs: &Value,
    execution_id: &str,
    ws: &Path,
    status: &str,
) {
    let rel = refine_ws_rel(repo, ws, execution_id);
    crate::engine::execution_registry::flush_active_execution(
        repo,
        PROCESS,
        Some(execution_id),
        Some(&rel),
        inputs,
        status,
        &[],
    );
}

fn persist_refine_reports(ws: &Path, envelope: &OrchestratorEnvelope) {
    let phases = envelope
        .execution_report
        .as_ref()
        .and_then(|r| r.get("phases"))
        .and_then(|p| p.as_array())
        .cloned()
        .unwrap_or_default();
    let _ = crate::engine::execution_registry::persist_phase_reports_atomic(
        &ws.to_string_lossy(),
        &phases,
    );
    let doc = json!({
        "process_name": PROCESS,
        "phases": phases,
        "success": envelope.success,
        "error": envelope.error,
    });
    if let Ok(body) = serde_json::to_vec_pretty(&doc) {
        let _ = fs::write(ws.join("execution_report.json"), body);
    }
}

fn refine_f1_status(envelope: &OrchestratorEnvelope) -> &'static str {
    if !envelope.success {
        return "failed";
    }
    match envelope
        .data
        .as_ref()
        .and_then(|d| d.get("status"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
    {
        "refined" => "completed",
        "awaiting_agents" => "awaiting_agents",
        "needs_clarification" | "conflict" | "blocked" => "blocked",
        _ => "completed",
    }
}


#[derive(Debug, Clone, PartialEq, Eq)]
enum RefineLedgerOutcome {
    Skipped,
    Written,
    Error(String),
}

fn relativize_ledger_error(repo: &Path, err: &str) -> String {
    if let Ok(root) = repo.canonicalize() {
        if let Some(suffix) = err.strip_prefix("ledger mkdir ") {
            let path = Path::new(suffix.trim());
            if let Ok(rel) = path.strip_prefix(&root) {
                return format!("ledger mkdir {}", rel.display());
            }
        }
        let prefix = format!("{}/", root.display());
        if let Some(stripped) = err.strip_prefix(&prefix) {
            return stripped.to_string();
        }
    }
    let prefix = format!("{}/", repo.display());
    err.strip_prefix(&prefix).unwrap_or(err).to_string()
}

fn phase_reports_from_envelope(envelope: &OrchestratorEnvelope) -> Vec<Value> {
    envelope
        .execution_report
        .as_ref()
        .and_then(|r| r.get("phases"))
        .and_then(|p| p.as_array())
        .cloned()
        .unwrap_or_default()
}

fn emit_refine_ledger(
    repo: &Path,
    inputs: &Value,
    execution_id: &str,
    ws: &Path,
    envelope: &OrchestratorEnvelope,
    final_status: &str,
    duration_ms: i64,
) -> RefineLedgerOutcome {
    if !matches!(final_status, "completed" | "blocked" | "failed") {
        return RefineLedgerOutcome::Skipped;
    }
    let workspace_path = refine_ws_rel(repo, ws, execution_id);
    let state = json!({
        "execution_id": execution_id,
        "workspace_path": workspace_path,
        "phase_reports": phase_reports_from_envelope(envelope),
    });
    let finished_at = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let event_id = Uuid::new_v4().to_string();
    let Some(dto) = execution_telemetry_peaje::build_peaje_execution_telemetry(
        repo,
        &event_id,
        PROCESS,
        &state,
        inputs,
        envelope.exit_code,
        duration_ms,
        &finished_at,
    ) else {
        return RefineLedgerOutcome::Skipped;
    };
    match telemetry_execution_ledger::persist_execution_telemetry(repo, execution_id, &dto) {
        Some(err) => RefineLedgerOutcome::Error(err),
        None => RefineLedgerOutcome::Written,
    }
}

fn project_refine_ledger_error(repo: &Path, envelope: &mut OrchestratorEnvelope, err: String) {
    let rel = relativize_ledger_error(repo, &err);
    if let Some(data) = envelope.data.as_mut() {
        if let Some(obj) = data.as_object_mut() {
            obj.insert(
                "execution_telemetry_ledger_error".into(),
                json!(rel),
            );
        }
    }
}

fn refine_error_envelope(
    repo: &Path,
    execution_id: &str,
    ws: Option<&Path>,
    detail: &str,
    open_questions: &[String],
    mayeuta_runtime_response: Option<Value>,
) -> OrchestratorEnvelope {
    let ws_json = ws
        .map(|w| refine_ws_rel(repo, w, execution_id))
        .unwrap_or_else(|| format!(".SddIA/workspaces/refine-item/{execution_id}"));
    OrchestratorEnvelope {
        success: false,
        status_code: 1,
        data: Some(json!({
            "execution_id": execution_id,
            "workspace_path": ws_json,
            "open_questions": open_questions,
            "status": "failed",
        })),
        error: Some(detail.to_string()),
        execution_report: Some(json!({
            "process_name": PROCESS,
            "phases": phases_for_terminal(
                "failed",
                MayeutaPhaseReport::WithStatus("failed"),
                mayeuta_runtime_response,
                None,
                false,
            ),
        })),
        exit_code: 1,
    }
}

fn str_field(inputs: &Value, key: &str) -> Option<String> {
    inputs
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn workspace_dir(repo: &Path, execution_id: &str) -> PathBuf {
    repo.join(".SddIA/workspaces/refine-item").join(execution_id)
}

fn read_verdict(ws: &Path) -> Result<Value, String> {
    let path = ws.join("verdict.json");
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| format!("verdict.json ilegible: {e}"))
}

fn body_sha256(body: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(body.as_bytes());
    hex::encode(hasher.finalize())
}

fn to_locked_dto(locked: &dor::LockedEvidence) -> LockedEvidenceDto {
    LockedEvidenceDto {
        paths: locked.paths.clone(),
        line_refs: locked.line_refs.clone(),
        shas: locked.shas.clone(),
        symbols: locked.symbols.clone(),
        tracker_refs: locked.tracker_refs.clone(),
    }
}

fn load_refine_output(ws: &Path) -> Option<RefineOutputDto> {
    let path = ws.join("refine_output.json");
    if !path.is_file() {
        return None;
    }
    let raw = fs::read_to_string(&path).ok()?;
    let value: Value = serde_json::from_str(&raw).ok()?;
    let payload = value.get("data").cloned().unwrap_or(value);
    RefineOutputDto::from_value(&payload).ok()
}

fn split_frontmatter(raw: &str) -> Result<(String, String), String> {
    let mut lines = raw.lines();
    if lines.next() != Some("---") {
        return Err("REFINE_INVALID: sin frontmatter".into());
    }
    let mut fm = String::new();
    for line in lines.by_ref() {
        if line == "---" {
            let body: String = lines.collect::<Vec<_>>().join("\n");
            return Ok((fm, body));
        }
        fm.push_str(line);
        fm.push('\n');
    }
    Err("REFINE_INVALID: frontmatter sin cierre".into())
}

fn fm_str(fm: &YamlValue, key: &str) -> Option<String> {
    fm.get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Refs AUT/MAN declaradas en FM (tracker_ref propio + depends_on escalar/lista).
fn tracker_refs_declared_in_frontmatter(fm: &YamlValue) -> Vec<String> {
    let mut raw: Vec<String> = Vec::new();
    if let Some(tr) = fm_str(fm, "tracker_ref") {
        raw.push(tr);
    }
    if let Some(dep) = fm.get("depends_on") {
        match dep {
            YamlValue::String(s) => raw.push(s.clone()),
            YamlValue::Sequence(seq) => {
                for item in seq {
                    if let Some(s) = item.as_str() {
                        raw.push(s.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    dor::normalize_tracker_ref_tokens(raw)
}

fn emit_refined(
    repo: &Path,
    event_type: &str,
    ref_value: &str,
    project_slug: &str,
    tracker_ref: Option<&str>,
) -> Result<String, String> {
    let event_id = Uuid::new_v4().to_string();
    let occurred_at = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let ref_field = if event_type == "HU_Refined" {
        "hu_ref"
    } else {
        "pbi_ref"
    };
    let mut payload = json!({
        "event_id": event_id,
        "correlation_id": event_id,
        "source_process": PROCESS,
        ref_field: ref_value,
        "occurred_at": occurred_at,
        "project_slug": project_slug,
    });
    if let Some(tr) = tracker_ref.filter(|s| !s.is_empty()) {
        payload["tracker_ref"] = json!(tr);
    }
    materialize_pending_domain_event(repo, event_type, PROCESS, payload)
}

fn fetch_issue(
    repo: &Path,
    inputs: &Value,
    item_ref: &str,
    project_slug: &str,
) -> Result<Value, String> {
    tracker_lifecycle_port::invoke(
        repo,
        inputs,
        json!({
            "operation": "fetch_issue",
            "issue_ref": item_ref,
            "project_slug": project_slug,
        }),
        PROCESS,
    )
}

fn snapshot_from_fetch(body: &Value) -> Result<FetchSnapshot, String> {
    let description = body
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let identifier = body
        .get("identifier")
        .or_else(|| body.get("issue_ref"))
        .and_then(|v| v.as_str())
        .ok_or("fetch sin identifier")?
        .to_string();
    let state_name = body
        .pointer("/state")
        .and_then(|v| v.as_str())
        .or_else(|| body.get("state_name").and_then(|v| v.as_str()))
        .unwrap_or("Backlog")
        .to_string();
    let labels: Vec<String> = body
        .get("labels")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let updated_at = body
        .get("updated_at")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let native_title = body
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Ok(FetchSnapshot {
        description: description.to_string(),
        identifier,
        state_name,
        labels,
        updated_at,
        native_title,
    })
}

pub fn run(repo: &Path, inputs: &Value) -> Result<OrchestratorEnvelope, String> {
    let started = std::time::Instant::now();
    let execution_id =
        str_field(inputs, "execution_id").unwrap_or_else(|| Uuid::new_v4().to_string());
    if str_field(inputs, "item_ref").is_none() {
        return Ok(refine_error_envelope(
            repo,
            &execution_id,
            None,
            "item_ref requerido",
            &[],
            None,
        ));
    }
    match project_binding::bind(repo, inputs) {
        Ok(Some(_)) => {}
        Ok(None) => {
            return Ok(refine_error_envelope(
                repo,
                &execution_id,
                None,
                "project_slug requerido para refine-item",
                &[],
                None,
            ));
        }
        Err(e) => {
            return Ok(refine_error_envelope(repo, &execution_id, None, &e, &[], None));
        }
    }

    let ws = workspace_dir(repo, &execution_id);
    if let Err(e) = fs::create_dir_all(&ws) {
        return Ok(refine_error_envelope(
            repo,
            &execution_id,
            Some(&ws),
            &e.to_string(),
            &[],
            None,
        ));
    }
    let mut inputs_mut = inputs.clone();
    if let Some(obj) = inputs_mut.as_object_mut() {
        obj.insert("execution_id".into(), json!(execution_id.clone()));
    }
    flush_refine_index(repo, &inputs_mut, &execution_id, &ws, "running");

    let outcome = run_refine_body(repo, &inputs_mut);
    let mut envelope = match outcome {
        Ok(env) => env,
        Err(detail) => {
            let qs = load_open_questions(&ws);
            refine_error_envelope(repo, &execution_id, Some(&ws), &detail, &qs, None)
        }
    };
    persist_refine_reports(&ws, &envelope);
    let final_status = refine_f1_status(&envelope);
    flush_refine_index(
        repo,
        &inputs_mut,
        &execution_id,
        &ws,
        final_status,
    );
    let duration_ms = started.elapsed().as_millis() as i64;
    match emit_refine_ledger(
        repo,
        &inputs_mut,
        &execution_id,
        &ws,
        &envelope,
        final_status,
        duration_ms,
    ) {
        RefineLedgerOutcome::Error(e) => project_refine_ledger_error(repo, &mut envelope, e),
        RefineLedgerOutcome::Skipped | RefineLedgerOutcome::Written => {}
    }
    Ok(envelope)
}

fn run_refine_body(repo: &Path, inputs: &Value) -> Result<OrchestratorEnvelope, String> {
    let item_ref = str_field(inputs, "item_ref").ok_or("item_ref requerido")?;
    let bound = project_binding::bind(repo, inputs)?
        .ok_or("project_slug requerido para refine-item")?;
    let execution_id = str_field(inputs, "execution_id").unwrap_or_else(|| Uuid::new_v4().to_string());
    let ws = workspace_dir(repo, &execution_id);
    fs::create_dir_all(&ws).map_err(|e| e.to_string())?;

    let tracker_cfg = project_binding::tracker_config_for_inputs(repo, inputs)?;
    let target = tracker_lifecycle_port::resolve_target(repo, inputs)?;
    let remote = matches!(
        target,
        tracker_lifecycle_port::LifecycleTarget::Remote { .. }
    );

    let item_path = ws.join("item.md");
    let brief_path = ws.join("brief.json");
    let reentry = item_path.is_file();
    let tracker_type_labels =
        project_binding::tracker_dor_type_labels_for_slug(repo, &bound.slug).ok();

    let (canonical, snap, initial_updated_at) = if reentry {
        let raw = fs::read_to_string(&item_path).map_err(|e| e.to_string())?;
        let brief: Value = serde_json::from_str(
            &fs::read_to_string(&brief_path).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let updated = brief
            .get("updated_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let snap = FetchSnapshot {
            description: raw.clone(),
            identifier: brief
                .get("tracker_ref")
                .and_then(|v| v.as_str())
                .unwrap_or(&item_ref)
                .to_string(),
            state_name: String::new(),
            labels: brief
                .get("labels")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            updated_at: updated.clone(),
            native_title: brief
                .get("title")
                .and_then(|v| v.as_str())
                .map(str::to_string),
        };
        (raw, snap, updated)
    } else {
        let fetched = fetch_issue(repo, inputs, &item_ref, &bound.slug)?;
        let snap = snapshot_from_fetch(&fetched)?;
        let canonical = ensure_canonical_markdown(
            &snap.description,
            &snap,
            &bound.slug,
            tracker_cfg.as_ref(),
            tracker_type_labels.as_ref(),
        )?;
        fs::write(&item_path, &canonical).map_err(|e| e.to_string())?;
        let (fm, _) = parse_properties(&canonical)?;
        let item_type =
            item_type_from_fm(&fm, &snap.labels, tracker_type_labels.as_ref());
        let brief = json!({
            "item_type": item_type,
            "tracker_ref": snap.identifier,
            "updated_at": snap.updated_at,
            "labels": snap.labels,
            "item_ref": item_ref,
        });
        fs::write(&brief_path, serde_json::to_string_pretty(&brief).unwrap())
            .map_err(|e| e.to_string())?;
        let at = snap.updated_at.clone();
        (canonical, snap, at)
    };

    let (fm, body) = parse_properties(&canonical)?;
    let item_type = item_type_from_fm(&fm, &snap.labels, tracker_type_labels.as_ref());
    let mut tracker_ref = fm_str(&fm, "tracker_ref");
    if remote {
        match resolve_remote_tracker_ref(tracker_ref.as_deref(), &snap.identifier) {
            RemoteTrackerRefResolution::Conflict => {
                return Ok(envelope_status(
                repo,
                    &item_ref,
                    &item_type,
                    tracker_ref.as_deref(),
                    &execution_id,
                    &ws,
                    "conflict",
                    &[],
                    None,
                    false,
                    phases_for_terminal(
                        "conflict",
                        MayeutaPhaseReport::NotReached,
                        None,
                        None,
                        false,
                    ),
                    None,
                    None,
                ));
            }
            RemoteTrackerRefResolution::Seal(tr) => tracker_ref = Some(tr),
        }
    }
    let issue_target = tracker_ref
        .clone()
        .or_else(|| Some(item_ref.clone()))
        .unwrap_or_else(|| snap.identifier.clone());

    let verdict_path = ws.join("verdict.json");
    let skip_mayeuta = verdict_path.is_file();
    let mut mayeuta_runtime_response: Option<Value> = None;

    // Evidencia locked del cuerpo origen: siempre, también con skip_mayeuta.
    // Body-locked para `missing`; FM allowlist solo para inyección (AUT-309).
    let locked_body = dor::extract_locked_evidence(&body);
    let fm_declared_refs = tracker_refs_declared_in_frontmatter(&fm);
    // DTO/materialize: body-locked ∪ refs FM (visibilidad Mayeuta; AUT-309 D3).
    let locked = dor::with_additional_tracker_refs(&locked_body, &fm_declared_refs);

    if !skip_mayeuta {
        let dor_sections: Vec<String> = dor::required_sections(&item_type)
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let refine_input = RefineInputDto {
            schema: RefineInputDto::SCHEMA_ID.to_string(),
            version: RefineInputDto::SCHEMA_VERSION.to_string(),
            item_type: item_type.clone(),
            dor_sections: dor_sections.clone(),
            tracker_ref: tracker_ref.clone(),
            item_ref: Some(item_ref.clone()),
            source_body_sha256: body_sha256(&body),
            locked_evidence: to_locked_dto(&locked),
            source_excerpt: None,
        };
        let refine_input_path = ws.join("refine_input.json");
        fs::write(
            &refine_input_path,
            serde_json::to_string_pretty(&refine_input).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;

        let ws_json = crate::engine::diff_seal::path_for_json(repo, &ws)
            .unwrap_or_else(|| ".SddIA/workspaces/refine-item".to_string());
        let project_root_json = crate::engine::diff_seal::path_for_json(repo, &bound.project_root)
            .unwrap_or_else(|| ".".to_string());
        let refine_input_json = crate::engine::diff_seal::path_for_json(repo, &refine_input_path)
            .unwrap_or_else(|| refine_input_path.to_string_lossy().into_owned());
        let state = json!({
            "execution_id": execution_id,
            "workspace_path": ws_json,
            "project_root": project_root_json,
            "item_type": item_type.clone(),
            "dor_sections": dor_sections,
            "refine_input_path": refine_input_json,
            "dor_profile": item_type.clone(),
        });
        let agent_entry = invoke_agent_phase(
            repo,
            PROCESS,
            PHASE_MAYEUTA,
            &[json!("agent:mayeuta")],
            inputs,
            &state,
            None,
        );
        mayeuta_runtime_response = agent_entry.get("runtime_response").cloned();
        let status = agent_entry
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("failed");
        if status == "simulated" || status == "awaiting_agents" {
            let mayeuta_st = if status == "simulated" {
                "simulated"
            } else {
                "awaiting_agents"
            };
            return Ok(envelope_status(
                repo,
                &item_ref,
                &item_type,
                tracker_ref.as_deref(),
                &execution_id,
                &ws,
                "awaiting_agents",
                &[],
                None,
                false,
                phases_for_terminal(
                    "awaiting_agents",
                    MayeutaPhaseReport::WithStatus(mayeuta_st),
                    mayeuta_runtime_response.clone(),
                    None,
                    false,
                ),
                None,
                None,
            ));
        }
        if status == "blocked" || status == "failed" {
            return Ok(mayeuta_failure(
                repo,
                status,
                &agent_entry,
                &execution_id,
                &ws,
            ));
        }
        if status == "executed" && !verdict_path.is_file() {
            return Ok(mayeuta_failure(
                repo,
                "failed",
                &json!({
                    "error": "executed sin verdict.json",
                    "message": agent_entry.get("message"),
                }),
                &execution_id,
                &ws,
            ));
        }
        if !verdict_path.is_file() {
            return Ok(envelope_status(
                repo,
                &item_ref,
                &item_type,
                tracker_ref.as_deref(),
                &execution_id,
                &ws,
                "awaiting_agents",
                &[],
                None,
                false,
                phases_for_terminal(
                    "awaiting_agents",
                    MayeutaPhaseReport::WithStatus("awaiting_agents"),
                    mayeuta_runtime_response.clone(),
                    None,
                    false,
                ),
                None,
                None,
            ));
        }
    }

    let mayeuta_for_terminal = if skip_mayeuta {
        MayeutaPhaseReport::Skipped
    } else {
        MayeutaPhaseReport::WithStatus("executed")
    };

    if remote && !reentry {
        let fresh = fetch_issue(repo, inputs, &item_ref, &bound.slug)?;
        let fresh_snap = snapshot_from_fetch(&fresh)?;
        if !initial_updated_at.is_empty()
            && !fresh_snap.updated_at.is_empty()
            && fresh_snap.updated_at != initial_updated_at
        {
            return Ok(envelope_status(
                repo,
                &item_ref,
                &item_type,
                tracker_ref.as_deref(),
                &execution_id,
                &ws,
                "conflict",
                &[],
                None,
                false,
                phases_for_terminal(
                    "conflict",
                    mayeuta_for_terminal,
                    mayeuta_runtime_response.clone(),
                    None,
                    false,
                ),
                None,
                None,
            ));
        }
    }

    let verdict = read_verdict(&ws)?;
    let mut open_questions: Vec<String> = verdict
        .get("open_questions")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let (mut verdict_kind, verdict_diag) = normalize_refine_verdict_literal(
        verdict
            .get("verdict")
            .and_then(|v| v.as_str())
            .unwrap_or("needs_clarification"),
    );
    if let Some(d) = verdict_diag {
        push_unique_open_question(&mut open_questions, d);
    }

    let refined_md_path = ws.join("item.refined.md");
    let mut refined_body = if refined_md_path.is_file() {
        let raw = fs::read_to_string(&refined_md_path).map_err(|e| e.to_string())?;
        if let Ok((_, b)) = split_frontmatter(&raw) {
            b
        } else {
            raw
        }
    } else {
        body.clone()
    };

    // Preferir refine_output.json tipado si existe (AUT-140 H3).
    // AUT-175: comparar perfiles DoR canónicos (bug ≡ fix).
    if let Some(dto) = load_refine_output(&ws) {
        if dor::canonicalize_item_type(&dto.dor_profile) != dor::canonicalize_item_type(&item_type)
        {
            verdict_kind = "needs_clarification".to_string();
            let msg = format!(
                "dor_profile '{}' no coincide con item_type '{}'",
                dto.dor_profile, item_type
            );
            if !open_questions.iter().any(|q| q == &msg) {
                open_questions.push(msg);
            }
        } else {
            refined_body = dor::materialize_refined_body(&item_type, &dto.sections, &locked);
            fs::write(&refined_md_path, &refined_body).map_err(|e| e.to_string())?;
            if !dto.verdict.trim().is_empty() {
                open_questions = dto.open_questions.clone();
                let (norm, diag) = normalize_refine_verdict_literal(&dto.verdict);
                verdict_kind = norm;
                if let Some(d) = diag {
                    push_unique_open_question(&mut open_questions, d);
                }
            }
        }
    }

    // Gate de evidencia locked: no sellar cuerpo erosionado.
    if let Err(erosion) = dor::assert_evidence_preserved(&locked_body, &refined_body, &fm_declared_refs) {
        if remote {
            let comment = format!(
                "refine-item: erosión de evidencia técnica ({})\n\nmissing: {}\ninjected_tracker_refs: {}",
                dor::FRICTION_EVIDENCE_EROSION,
                if erosion.missing.is_empty() {
                    "(ninguno)".to_string()
                } else {
                    erosion.missing.join("; ")
                },
                if erosion.injected_tracker_refs.is_empty() {
                    "(ninguno)".to_string()
                } else {
                    erosion.injected_tracker_refs.join("; ")
                }
            );
            tracker_lifecycle_port::invoke(
                repo,
                inputs,
                json!({
                    "operation": "create_comment",
                    "project_slug": bound.slug,
                    "issue_ref": &issue_target,
                    "body": comment,
                }),
                PROCESS,
            )?;
        }
        return Ok(envelope_status(
                repo,
            &item_ref,
            &item_type,
            tracker_ref.as_deref(),
            &execution_id,
            &ws,
            "blocked",
            &open_questions,
            None,
            false,
            phases_for_terminal(
                "blocked",
                mayeuta_for_terminal,
                mayeuta_runtime_response.clone(),
                Some("blocked"),
                false,
            ),
            Some(&erosion),
            None,
        ));
    }

    let dor_ok = dor::dor_ok(&item_type, &refined_body);
    let wants_refined = verdict_kind == "refined" && dor_ok && open_questions.is_empty();

    if !wants_refined {
        // AUT-175: inmutabilidad del tracker ante needs_clarification.
        // Cero update_issue_description / update_issue_state / create_comment de resellado.
        debug_assert!(
            clarification_tracker_write_ops().is_empty(),
            "clarification debe ser inmutable"
        );
        let oq_len = open_questions.len();
        let refine_gate = refine_gate_diagnostic_json(&verdict_kind, dor_ok, oq_len);
        push_unique_open_question(
            &mut open_questions,
            format!(
                "refine_gate: verdict_kind={verdict_kind} dor_ok={dor_ok} open_questions_len={oq_len}"
            ),
        );
        return Ok(envelope_status(
            repo,
            &item_ref,
            &item_type,
            tracker_ref.as_deref(),
            &execution_id,
            &ws,
            "needs_clarification",
            &open_questions,
            None,
            false,
            phases_for_terminal(
                "needs_clarification",
                mayeuta_for_terminal,
                mayeuta_runtime_response.clone(),
                Some("needs_clarification"),
                false,
            ),
            None,
            Some(refine_gate),
        ));
    }

    let refined_date = Utc::now().format("%Y-%m-%d").to_string();
    let mut patch = yaml_patch_refinement_refined(&refined_date);
    if let Some(map) = patch.as_mapping_mut() {
        map.insert(
            YamlValue::String("refined_by".into()),
            YamlValue::String("mayeuta".into()),
        );
        map.insert(
            YamlValue::String("refinement_execution_id".into()),
            YamlValue::String(execution_id.clone()),
        );
        if let Some(tr) = &tracker_ref {
            map.insert(
                YamlValue::String("tracker_ref".into()),
                YamlValue::String(tr.clone()),
            );
        }
    }
    let body_clean = refined_body
        .replace("<!-- refined:mayeuta -->", "")
        .trim()
        .to_string();
    let dialect = if remote {
        TrackerDescriptionDialect::LinearDescription
    } else {
        TrackerDescriptionDialect::FileMarkdown
    };
    let sealed = crate::engine::tracker_item_document::seal_with_refined_body(
        &canonical,
        &patch,
        &body_clean,
        snap.native_title.as_deref(),
        dialect,
    )?;
    let sealed_workspace = crate::engine::tracker_item_document::seal_with_refined_body(
        &canonical,
        &patch,
        &body_clean,
        snap.native_title.as_deref(),
        TrackerDescriptionDialect::FileMarkdown,
    )?;
    fs::write(&refined_md_path, &sealed_workspace).map_err(|e| e.to_string())?;
    let (fm_text, _) = split_frontmatter(&sealed)?;

    if remote {
        tracker_lifecycle_port::invoke(
            repo,
            inputs,
            json!({
                "operation": "update_issue_description",
                "project_slug": bound.slug,
                "issue_ref": &issue_target,
                "description": sealed,
            }),
            PROCESS,
        )?;
        let fm_yaml: YamlValue =
            serde_yaml::from_str(&fm_text).map_err(|e| format!("frontmatter ilegible: {e}"))?;
        let doc_id = fm_str(&fm_yaml, "document_id").unwrap_or_else(|| item_ref.clone());
        let ver = fm_str(&fm_yaml, "version").unwrap_or_else(|| "1.0.0".into());
        let comment = if item_type == "hu" {
            format!("HU refinada: {doc_id} v{ver}")
        } else {
            format!("PBI refinado: {doc_id} v{ver}")
        };
        let mut seal_payload = json!({
            "project_slug": bound.slug,
            "tracker_ref": issue_target,
        });
        if item_type == "hu" {
            seal_payload["hu_ref"] = json!(item_ref);
        } else {
            seal_payload["pbi_ref"] = json!(item_ref);
        }
        // AUT-204: description ya es SSOT (`sealed` con tracker_column:todo + refined + locked).
        // `seal_refined_todo_at_origin` solo muta estado/comentario (DescriptionSync::Skip);
        // no re-fetch→patch description para evitar clobber de `refinement: pending`.
        if let Err(e) = super::super::tracker_stamp::seal_refined_todo_at_origin(
            repo,
            inputs,
            &issue_target,
            &seal_payload,
            &comment,
            PROCESS,
        ) {
            if !e.starts_with("warn:") {
                return Err(e);
            }
        }
    }

    let event_type = if item_type == "hu" {
        "HU_Refined"
    } else {
        "PBI_Refined"
    };
    let (event_path, refined_event_pending) = if lab_simulate_store_lock() {
        (None, true)
    } else {
        match emit_refined(
            repo,
            event_type,
            &item_ref,
            &bound.slug,
            tracker_ref.as_deref(),
        ) {
            Ok(path) => (Some(path), false),
            Err(e) if is_store_lock_error(&e) => (None, true),
            Err(e) => return Err(e),
        }
    };

    Ok(envelope_status(
        repo,
        &item_ref,
        &item_type,
        tracker_ref.as_deref(),
        &execution_id,
        &ws,
        "refined",
        &[],
        event_path,
        refined_event_pending,
        phases_for_terminal(
            "refined",
            mayeuta_for_terminal,
            mayeuta_runtime_response.clone(),
            Some("executed"),
            remote,
        ),
        None,
        None,
    ))
}

const REFINE_VERDICT_REFINED: &str = "refined";
const REFINE_VERDICT_NEEDS: &str = "needs_clarification";

/// Solo el literal `refined` habilita sellado; alias agente (`ok`, etc.) → needs_clarification + diagnóstico.
fn normalize_refine_verdict_literal(raw: &str) -> (String, Option<String>) {
    let t = raw.trim();
    if t.is_empty() {
        return (REFINE_VERDICT_NEEDS.to_string(), None);
    }
    if t == REFINE_VERDICT_REFINED || t == REFINE_VERDICT_NEEDS {
        return (t.to_string(), None);
    }
    let diag = format!(
        "refine_gate: verdict literal debe ser \"refined\" o \"needs_clarification\"; recibido: {t:?}"
    );
    (REFINE_VERDICT_NEEDS.to_string(), Some(diag))
}

fn push_unique_open_question(open_questions: &mut Vec<String>, msg: String) {
    if !open_questions.iter().any(|q| q == &msg) {
        open_questions.push(msg);
    }
}

fn refine_gate_diagnostic_json(verdict_kind: &str, dor_ok: bool, open_questions_len: usize) -> Value {
    json!({
        "verdict_kind": verdict_kind,
        "dor_ok": dor_ok,
        "open_questions_len": open_questions_len,
    })
}

fn envelope_status(
    repo: &Path,
    item_ref: &str,
    item_type: &str,
    tracker_ref: Option<&str>,
    execution_id: &str,
    ws: &Path,
    status: &str,
    open_questions: &[String],
    event_path: Option<String>,
    refined_event_pending: bool,
    phases: Vec<Value>,
    evidence_erosion: Option<&dor::EvidenceErosion>,
    refine_gate: Option<Value>,
) -> OrchestratorEnvelope {
    let ws_json = crate::engine::diff_seal::path_for_json(repo, ws)
        .unwrap_or_else(|| ws.to_string_lossy().into_owned());
    let mut data = json!({
        "item_ref": item_ref,
        "item_type": item_type,
        "tracker_ref": tracker_ref,
        "execution_id": execution_id,
        "workspace_path": ws_json,
        "status": status,
        "open_questions": open_questions,
        "event_uri": event_path,
    });
    if refined_event_pending {
        data["refined_event_pending"] = json!(true);
    }
    if let Some(erosion) = evidence_erosion {
        data["friction_id"] = json!(dor::FRICTION_EVIDENCE_EROSION);
        data["evidence_missing"] = json!(erosion.missing);
        data["evidence_injected_tracker_refs"] = json!(erosion.injected_tracker_refs);
    }
    if let Some(gate) = refine_gate {
        data["refine_gate"] = gate;
    }
    OrchestratorEnvelope {
        success: true,
        status_code: 0,
        data: Some(data),
        error: None,
        execution_report: Some(json!({ "phases": phases })),
        exit_code: 0,
    }
}

#[cfg(test)]
mod envelope_phases_tests {
    use super::*;

    fn phase_names(phases: &[Value]) -> Vec<&str> {
        phases
            .iter()
            .filter_map(|p| p.get("phase_name").and_then(|v| v.as_str()))
            .collect()
    }

    fn phase_status<'a>(phases: &'a [Value], name: &str) -> Option<&'a str> {
        phases
            .iter()
            .find(|p| p.get("phase_name") == Some(&json!(name)))
            .and_then(|p| p.get("status").and_then(|v| v.as_str()))
    }

    #[test]
    fn awaiting_agents_mayeuta_simulated_omits_dor_and_seal() {
        let phases = phases_for_terminal(
            "awaiting_agents",
            MayeutaPhaseReport::WithStatus("simulated"),
            None,
            None,
            false,
        );
        assert_eq!(phase_names(&phases), vec![PHASE_PREP, PHASE_MAYEUTA]);
        assert_eq!(phase_status(&phases, PHASE_MAYEUTA), Some("simulated"));
        assert!(phase_status(&phases, PHASE_DOR).is_none());
    }

    #[test]
    fn conflict_early_only_preparation() {
        let phases = phases_for_terminal(
            "conflict",
            MayeutaPhaseReport::NotReached,
            None,
            None,
            false,
        );
        assert_eq!(phase_names(&phases), vec![PHASE_PREP]);
    }

    #[test]
    fn needs_clarification_no_sellado() {
        let phases = phases_for_terminal(
            "needs_clarification",
            MayeutaPhaseReport::WithStatus("executed"),
            None,
            Some("needs_clarification"),
            false,
        );
        assert_eq!(phase_status(&phases, PHASE_DOR), Some("needs_clarification"));
        assert!(phase_status(&phases, PHASE_SEAL).is_none());
    }

    #[test]
    fn refined_remote_includes_handler_deterministic_seal() {
        let phases = phases_for_terminal(
            "refined",
            MayeutaPhaseReport::WithStatus("executed"),
            None,
            Some("executed"),
            true,
        );
        let seal = phases
            .iter()
            .find(|p| p.get("phase_name") == Some(&json!(PHASE_SEAL)))
            .expect("sellado");
        assert_eq!(seal.get("seal_mode").and_then(|v| v.as_str()), Some("handler_deterministic"));
    }

    #[test]
    fn refined_local_omits_sellado() {
        let phases = phases_for_terminal(
            "refined",
            MayeutaPhaseReport::Skipped,
            None,
            Some("executed"),
            false,
        );
        assert_eq!(phase_status(&phases, PHASE_MAYEUTA), Some("skipped"));
        assert!(phase_status(&phases, PHASE_SEAL).is_none());
    }

    #[test]
    fn aut175_clarification_zero_tracker_write_ops() {
        let ops = clarification_tracker_write_ops();
        assert!(
            ops.is_empty(),
            "AC-2: 0 escrituras update_issue_description/update_issue_state ante needs_clarification; got {ops:?}"
        );
        assert!(!ops.iter().any(|op| *op == "update_issue_description"));
        assert!(!ops.iter().any(|op| *op == "update_issue_state"));
    }

    #[test]
    fn aut175_dor_profile_bug_equals_canonical_fix() {
        assert_eq!(
            dor::canonicalize_item_type("bug"),
            dor::canonicalize_item_type("fix")
        );
    }

    #[test]
    fn aut363_normalize_verdict_ok_to_needs_with_diagnostic() {
        let (kind, diag) = super::normalize_refine_verdict_literal("ok");
        assert_eq!(kind, "needs_clarification");
        let d = diag.expect("diag");
        assert!(d.contains("refined"));
        assert!(d.contains("ok"));
    }

    #[test]
    fn aut363_refine_gate_diagnostic_json_shape() {
        let gate = super::refine_gate_diagnostic_json("needs_clarification", false, 2);
        assert_eq!(gate.get("verdict_kind").and_then(|v| v.as_str()), Some("needs_clarification"));
        assert_eq!(gate.get("dor_ok").and_then(|v| v.as_bool()), Some(false));
        assert_eq!(
            gate.get("open_questions_len").and_then(|v| v.as_u64()),
            Some(2)
        );
    }

    #[test]
    fn aut269_envelope_workspace_path_relative_to_repo() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let eid = "aut269-eid";
        let ws = repo.join(".SddIA/workspaces/refine-item").join(eid);
        std::fs::create_dir_all(&ws).unwrap();
        let env = envelope_status(
            repo,
            "ITEM-1",
            "bug",
            Some("AUT-269"),
            eid,
            &ws,
            "needs_clarification",
            &[],
            None,
            false,
            phases_for_terminal(
                "needs_clarification",
                MayeutaPhaseReport::Skipped,
                None,
                Some("needs_clarification"),
                false,

            ),
            None,
            None,
        );
        let wp = env
            .data
            .as_ref()
            .and_then(|d| d.get("workspace_path"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        assert_eq!(
            wp,
            format!(".SddIA/workspaces/refine-item/{eid}"),
            "workspace_path debe ser relativo al repo"
        );
        assert!(!wp.starts_with('/'), "no path de host: {wp}");
    }

    #[test]
    fn aut269_path_for_json_project_root_dot_when_equals_repo() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let rel = crate::engine::diff_seal::path_for_json(repo, repo);
        assert_eq!(rel.as_deref(), Some("."));
        let outside = Path::new("/tmp/aut269-outside-host");
        assert!(
            crate::engine::diff_seal::path_for_json(repo, outside).is_none(),
            "fuera del repo no debe serializar host"
        );
    }
}

#[cfg(test)]
mod aut351_refine_f1_red {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn seed_core_file_tracker(repo: &std::path::Path) {
        fs::create_dir_all(repo.join(".git")).unwrap();
        fs::create_dir_all(repo.join(".SddIA/projects")).unwrap();
        let uuid = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
        fs::write(
            repo.join(".SddIA/projects/core.md"),
            format!(
                "---\nid: core\nuuid: \"{uuid}\"\nproject_root: .\nmanifest_ref: .SddIA/project.md\ncodex_slug: codex-software-engineering\nstatus: active\n---\n\n# core\n"
            ),
        )
        .unwrap();
        fs::write(
            repo.join(".SddIA/project.md"),
            format!(
                "---\nid: core\nuuid: \"{uuid}\"\ngit_remote: https://example.invalid/core.git\ndefault_branch: main\ndelivery_mode: branch_pr\ncontract_version: \"1.3.0\"\ncodex_slug: codex-software-engineering\ntracker:\n  provider: file\ndocs_layout:\n  features: docs/features\n  fixes: docs/fixes\n  todos_pending: docs/todos/pending\n  todos_done: docs/todos/done\n---\n\n# core\n"
            ),
        )
        .unwrap();
    }

    fn seed_reentry(repo: &std::path::Path, eid: &str) {
        let ws = repo.join(".SddIA/workspaces/refine-item").join(eid);
        fs::create_dir_all(&ws).unwrap();
        fs::write(
            ws.join("item.md"),
            "---\ndocument_id: PBI-AUT351\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\ntracker_column: backlog\nrefinement: pending\ntype: fix\ntracker_ref: AUT-351\nproject_slug: core\n---\n\n# AUT-351\n\nCuerpo de laboratorio.\n",
        )
        .unwrap();
        fs::write(
            ws.join("brief.json"),
            r#"{"item_type":"fix","tracker_ref":"AUT-351","updated_at":"","labels":[],"item_ref":"AUT-351"}"#,
        )
        .unwrap();
    }

    #[test]
    fn aut351_refine_item_indexes_f1() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        seed_core_file_tracker(repo);
        let eid = "aut351-refine-f1";
        seed_reentry(repo, eid);
        let inputs = json!({
            "item_ref": "AUT-351",
            "project_slug": "core",
            "execution_id": eid,
        });
        let _ = run(repo, &inputs);
        let got = crate::engine::execution_registry::lookup_active_execution(repo, eid)
            .expect("lookup");
        assert!(
            got.is_some(),
            "AC-1: refine-item con workspace materializado debe indexar F1"
        );
        let entry = got.unwrap();
        assert_eq!(entry["process_name"], "refine-item");
        let wp = entry["workspace_path"].as_str().unwrap_or("");
        assert!(!wp.is_empty(), "workspace_path requerido");
        assert!(!wp.starts_with('/'), "workspace_path relativo: {wp}");
        assert!(
            wp.contains("refine-item"),
            "workspace_path debe apuntar al workspace refine-item: {wp}"
        );
    }

    fn seed_mayeuta_agent(repo: &std::path::Path) {
        let dir = repo.join("SddIA/agents");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("mayeuta.md"),
            "---\nname: mayeuta\nuuid: \"db1acdb5-23b9-490e-a339-dc511091e959\"\nllm_profile:\n  thinking_profile: reasoning\n  tier: high\n---\n\n# mayeuta\n",
        )
        .unwrap();
    }

    #[test]
    fn aut351_mayeuta_failure_keeps_execution_id_and_questions() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        seed_core_file_tracker(repo);
        seed_mayeuta_agent(repo);
        let eid = "aut351-mayeuta-qs";
        seed_reentry(repo, eid);
        let ws = repo.join(".SddIA/workspaces/refine-item").join(eid);
        fs::write(
            ws.join("verdict.json"),
            r#"{"verdict":"needs_clarification","open_questions":["q1","q2"]}"#,
        )
        .unwrap();
        let env = mayeuta_failure(
            repo,
            "failed",
            &json!({"error": "mayeuta lab failed"}),
            eid,
            &ws,
        );
        assert!(!env.success);
        assert_eq!(env.status_code, 1);
        assert_eq!(env.exit_code, 1);
        let data = env.data.expect("data");
        assert_eq!(data["execution_id"], eid);
        assert_eq!(data["open_questions"], json!(["q1", "q2"]));
        let wp = data["workspace_path"].as_str().unwrap_or("");
        assert!(!wp.starts_with('/'), "{wp}");
    }

    #[test]
    fn aut351_refine_error_without_verdict_questions_empty() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        seed_core_file_tracker(repo);
        seed_mayeuta_agent(repo);
        let eid = "aut351-mayeuta-empty";
        seed_reentry(repo, eid);
        let inputs = json!({
            "item_ref": "AUT-351",
            "project_slug": "core",
            "execution_id": eid,
        });
        let env = run(repo, &inputs).expect("envelope");
        assert!(!env.success, "Mayeuta sin runtime debe fallar: {env:?}");
        let data = env.data.expect("data");
        assert_eq!(data["execution_id"], eid);
        assert_eq!(data["open_questions"], json!([]));
        let got = crate::engine::execution_registry::lookup_active_execution(repo, eid)
            .unwrap()
            .expect("F1");
        assert_eq!(got["status"], "failed");
    }
}

#[cfg(test)]
mod aut366_refine_ledger {
    use super::*;
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;

    fn boot_ports() {
        crate::engine::ports_orchestrator::boot_aduana_ports();
    }

    fn seed_cumulo_telemetry(repo: &std::path::Path) {
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry/"}}"#,
        )
        .unwrap();
    }

    fn find_ledger_file(repo: &std::path::Path, eid: &str) -> Option<PathBuf> {
        let root = repo.join(".SddIA/telemetry/executions");
        if !root.is_dir() {
            return None;
        }
        for day in fs::read_dir(&root).ok()? {
            let day = day.ok()?.path();
            for name in [format!("{eid}.json"), format!("{eid}-refine-item.json")] {
                let p = day.join(&name);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    }

    #[test]
    fn aut366_refine_ledger_completed_seam() {
        boot_ports();
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        seed_cumulo_telemetry(repo);
        let eid = "aut366-ledger-done";
        let ws = workspace_dir(repo, eid);
        fs::create_dir_all(&ws).unwrap();
        let phases = phases_for_terminal(
            "refined",
            MayeutaPhaseReport::WithStatus("executed"),
            None,
            Some("executed"),
            false,
        );
        let envelope = envelope_status(
            repo,
            "AUT-366",
            "kaizen",
            Some("AUT-366"),
            eid,
            &ws,
            "refined",
            &[],
            None,
            false,
            phases,
            None,
            None,
        );
        let inputs = json!({"item_ref": "AUT-366", "execution_id": eid});
        match emit_refine_ledger(repo, &inputs, eid, &ws, &envelope, "completed", 1) {
            RefineLedgerOutcome::Written => {}
            other => panic!("expected Written, got {other:?}"),
        }
        let path = find_ledger_file(repo, eid).expect("ledger file");
        let disk: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(disk["process_name"], "refine-item");
        assert_eq!(disk["tracker_ref"], "AUT-366");
        assert_eq!(disk["status"], "completed");
        assert!(disk["duration_ms"].as_i64().unwrap_or(-1) >= 0);
    }

    #[test]
    fn aut366_refine_ledger_failed_via_run() {
        boot_ports();
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        seed_cumulo_telemetry(repo);
        let eid = "aut366-fail-run";
        let ws = workspace_dir(repo, eid);
        fs::create_dir_all(&ws).unwrap();
        let env = refine_error_envelope(repo, eid, Some(&ws), "mayeuta lab failed", &[], None);
        assert_eq!(env.success, false);
        assert_eq!(env.exit_code, 1);
        let inputs = json!({"item_ref": "AUT-366", "execution_id": eid});
        let final_status = refine_f1_status(&env);
        assert_eq!(final_status, "failed");
        match emit_refine_ledger(repo, &inputs, eid, &ws, &env, final_status, 3) {
            RefineLedgerOutcome::Written => {}
            other => panic!("expected Written, got {other:?}"),
        }
        let path = find_ledger_file(repo, eid).expect("ledger");
        let disk: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(disk["status"], "failed");
        assert_eq!(disk["exit_code"], 1);
        assert!(env.data.as_ref().and_then(|d| d.get("execution_telemetry_ledger_error")).is_none());
    }

    #[test]
    fn aut366_refine_ledger_skips_awaiting() {
        boot_ports();
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        seed_cumulo_telemetry(repo);
        let eid = "aut366-await";
        let ws = workspace_dir(repo, eid);
        fs::create_dir_all(&ws).unwrap();
        let envelope = envelope_status(
            repo,
            "AUT-366",
            "kaizen",
            Some("AUT-366"),
            eid,
            &ws,
            "awaiting_agents",
            &[],
            None,
            false,
            phases_for_terminal(
                "awaiting_agents",
                MayeutaPhaseReport::WithStatus("awaiting_agents"),
                None,
                None,
                false,

            ),
            None,
            None,
        );
        let inputs = json!({"item_ref": "AUT-366", "execution_id": eid});
        assert_eq!(
            emit_refine_ledger(repo, &inputs, eid, &ws, &envelope, "awaiting_agents", 0),
            RefineLedgerOutcome::Skipped
        );
        assert!(find_ledger_file(repo, eid).is_none());
    }

    #[test]
    fn aut366_refine_ledger_error_fail_soft() {
        boot_ports();
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join(".SddIA")).unwrap();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        let bogus = repo.join(".SddIA/telemetry-root-file");
        fs::write(&bogus, "not-a-dir").unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry-root-file"}}"#,
        )
        .unwrap();
        let eid = "aut366-ledger-err";
        let ws = workspace_dir(repo, eid);
        fs::create_dir_all(&ws).unwrap();
        let mut env = refine_error_envelope(repo, eid, Some(&ws), "mayeuta lab failed", &[], None);
        let before_code = env.exit_code;
        let before_success = env.success;
        let inputs = json!({"item_ref": "AUT-366", "execution_id": eid});
        let final_status = refine_f1_status(&env);
        match emit_refine_ledger(repo, &inputs, eid, &ws, &env, final_status, 0) {
            RefineLedgerOutcome::Error(e) => project_refine_ledger_error(repo, &mut env, e),
            other => panic!("expected ledger Error, got {other:?}"),
        }
        assert_eq!(env.success, before_success);
        assert_eq!(env.exit_code, before_code);
        let err = env
            .data
            .as_ref()
            .and_then(|d| d.get("execution_telemetry_ledger_error"))
            .and_then(|v| v.as_str())
            .expect("ledger error key");
        assert!(!err.contains(repo.to_string_lossy().as_ref()));
        assert!(!err.starts_with('/'));
    }
}

#[cfg(test)]
mod aut377_refine_mayeuta_runtime_usage {
    use super::*;
    use sddia_io::LlmUsageSourceDto;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn boot_ports() {
        crate::engine::ports_orchestrator::boot_aduana_ports();
    }

    fn seed_cumulo_telemetry(repo: &Path) {
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry/"}}"#,
        )
        .unwrap();
    }

    fn find_ledger_file(repo: &Path, eid: &str) -> Option<PathBuf> {
        let root = repo.join(".SddIA/telemetry/executions");
        if !root.is_dir() {
            return None;
        }
        for day in fs::read_dir(&root).ok()? {
            let day = day.ok()?.path();
            for name in [format!("{eid}.json"), format!("{eid}-refine-item.json")] {
                let p = day.join(&name);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    }

    fn persist_ledger_from_mayeuta_rr(repo: &Path, eid: &str, rr: Value) -> Value {
        let ws = workspace_dir(repo, eid);
        fs::create_dir_all(&ws).unwrap();
        let phases = phases_for_terminal(
            "refined",
            MayeutaPhaseReport::WithStatus("executed"),
            Some(rr),
            Some("executed"),
            false,
        );
        let envelope = OrchestratorEnvelope {
            success: true,
            status_code: 0,
            data: Some(json!({
                "execution_id": eid,
                "status": "refined",
            })),
            error: None,
            execution_report: Some(json!({ "phases": phases })),
            exit_code: 0,
        };
        let inputs = json!({"tracker_ref": "AUT-377", "execution_id": eid});
        match emit_refine_ledger(repo, &inputs, eid, &ws, &envelope, "completed", 1) {
            RefineLedgerOutcome::Written => {}
            other => panic!("expected Written, got {other:?}"),
        }
        let path = find_ledger_file(repo, eid).expect("ledger file");
        let fname = path.file_name().unwrap().to_string_lossy();
        assert!(
            fname.len() <= 128,
            "ecryptfs filename limit: {} bytes in {fname}",
            fname.len()
        );
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap()
    }

    fn llm_source(disk: &Value) -> String {
        disk["llm_usage"]["source"]
            .as_str()
            .unwrap_or("")
            .to_string()
    }

    #[test]
    fn aut377_data_usage_provider_reported() {
        boot_ports();
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        seed_cumulo_telemetry(repo);
        let disk = persist_ledger_from_mayeuta_rr(
            repo,
            "aut377-data-usage",
            json!({
                "data": {
                    "usage": {
                        "input_tokens": 12,
                        "output_tokens": 3,
                        "provider": "cursor",
                        "model": "grok-4.7"
                    }
                }
            }),
        );
        assert_eq!(llm_source(&disk), "provider_reported");
        assert_eq!(disk["llm_usage"]["input_tokens"], 12);
        assert_eq!(disk["llm_usage"]["provider"], "cursor");
    }

    #[test]
    fn aut377_result_usage_provider_reported() {
        boot_ports();
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        seed_cumulo_telemetry(repo);
        let disk = persist_ledger_from_mayeuta_rr(
            repo,
            "aut377-result-usage",
            json!({
                "result": {
                    "usage": {
                        "input_tokens": 5,
                        "output_tokens": 1,
                        "provider": "openai",
                        "model": "gpt-6"
                    }
                }
            }),
        );
        assert_eq!(llm_source(&disk), "provider_reported");
        assert_eq!(disk["llm_usage"]["input_tokens"], 5);
    }

    #[test]
    fn aut377_no_usage_stays_unavailable() {
        boot_ports();
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        seed_cumulo_telemetry(repo);
        let disk = persist_ledger_from_mayeuta_rr(
            repo,
            "aut377-no-usage",
            json!({"data": {"status": "executed"}}),
        );
        assert_eq!(llm_source(&disk), "unavailable");
        let dto = execution_telemetry_peaje::build_peaje_execution_telemetry(
            repo,
            "ev-aut377",
            PROCESS,
            &json!({
                "execution_id": "aut377-no-usage",
                "phase_reports": phase_reports_from_envelope(&OrchestratorEnvelope {
                    success: true,
                    status_code: 0,
                    data: None,
                    error: None,
                    execution_report: Some(json!({
                        "phases": phases_for_terminal(
                            "refined",
                            MayeutaPhaseReport::WithStatus("executed"),
                            Some(json!({"data": {"status": "executed"}})),
                            Some("executed"),
                            false,
                        )
                    })),
                    exit_code: 0,
                })
            }),
            &json!({}),
            0,
            1,
            "2026-01-01T00:00:00Z",
        )
        .expect("dto");
        assert_eq!(dto.llm_usage.source, LlmUsageSourceDto::Unavailable);
    }
}
