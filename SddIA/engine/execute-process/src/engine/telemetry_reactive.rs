//! Handlers nativos AUT-165 — telemetría reactiva (cards, rollups, clúster sin Linear).

use super::capsules::invoke_capsule_json;
use chrono::Utc;
use serde_json::{json, Map, Value};
use sddia_telemetry_rollup::adapters::memory_queries_fs::load_memory_query_samples_from_repo;
use sddia_telemetry_rollup::adapters::session_evidence_fs::build_session_evidence_index_from_repo;
use sddia_telemetry_rollup::aggregate_memory_samples_with_evidence;
use std::collections::BTreeSet;
use sddia_telemetry_rollup::adapters::card_fs::{CardFsRollupOutput, TrackerCardRollupOutput};
use sddia_telemetry_rollup::adapters::daily_rollup_fs::{
    DailyRollupFsOutput, SessionRollupEnvelopeDto,
};
use sddia_telemetry_rollup::adapters::friction_dedupe_fs::FsFrictionClusterDedupe;
use sddia_telemetry_rollup::adapters::ledger_fs::LedgerFsTelemetrySource;
use sddia_telemetry_rollup::adapters::system_clock::SystemClock;
use sddia_telemetry_rollup::ports::kaizen_signal_sink::{
    KaizenRollupSignalDto, KaizenSignalError, KaizenSignalSinkPort,
};
use sddia_telemetry_rollup::testing::fake_kaizen_signal_sink::FakeKaizenSignalSink;
use sddia_io::{map_friction_code, FrictionCodeDto, FrictionOrigin, FrictionSeverity};
use sddia_telemetry_rollup::types::friction_cluster::{FrictionClusterConfig, FrictionClusterHitDto};
use sddia_telemetry_rollup::{
    AnomalyStorePort, FsAnomalyStore, PromoteAnomalyInput, RecordAnomalyObservation,
};
use sddia_telemetry_rollup::types::query::RollupQuery;
use sddia_telemetry_rollup::types::report::RollupReportDto;
use sddia_telemetry_rollup::TelemetryRollupEngine;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn payload_obj(inputs: &Value) -> Option<&Map<String, Value>> {
    inputs.get("payload").and_then(|p| p.as_object())
}

/// Resuelve el mapa del clúster para `observe_kaizen_friction_cluster`.
/// Precedencia fail-closed (AUT-208 / D2):
/// 1) clave `payload` presente y no-objeto → error;
/// 2) `payload` objeto → usarlo (invocación envuelta);
/// 3) sin clave `payload` y `inputs` objeto → forma plana de `route_domain_core`;
/// 4) resto → error.
fn resolve_cluster_payload(inputs: &Value) -> Result<&Map<String, Value>, String> {
    match inputs.get("payload") {
        Some(Value::Object(m)) => Ok(m),
        Some(_) => Err("payload debe ser objeto".into()),
        None => inputs
            .as_object()
            .ok_or_else(|| "payload debe ser objeto".into()),
    }
}

fn field_from_inputs(inputs: &Value, key: &str) -> Option<String> {
    str_field(inputs, key).or_else(|| {
        payload_obj(inputs)
            .and_then(|p| p.get(key))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    })
}

fn iso_timestamp() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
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

fn publish_domain_event(
    repo: &Path,
    event_type: &str,
    emitter_agent: &str,
    payload: Value,
    correlation_id: Option<String>,
) -> Result<Value, String> {
    let event_id = generate_uuid(repo)?;
    let correlation_id = correlation_id.unwrap_or_else(|| event_id.clone());
    let event = json!({
        "event_id": event_id,
        "event_type": event_type,
        "timestamp": iso_timestamp(),
        "emitter_agent": emitter_agent,
        "correlation_id": correlation_id,
        "payload": payload,
        "delivery_state": {},
    });
    let mut stamped = event.clone();
    sddia_eda_catalog::stamp_published_event(repo, &mut stamped)?;
    let seal = super::eda_port::publish_ecst(repo, "pending", &stamped)?;
    Ok(json!({
        "success": true,
        "event_id": seal.event_id,
        "event_uri": seal.event_uri.to_string(),
        "event_type": event_type,
    }))
}

struct PendingDomainKaizenSink<'a> {
    repo: &'a Path,
    emitter: &'a str,
    correlation_id: Option<String>,
}

impl KaizenSignalSinkPort for PendingDomainKaizenSink<'_> {
    fn emit_signal(&self, signal: &KaizenRollupSignalDto) -> Result<(), KaizenSignalError> {
        if signal.kind != "Kaizen_Friction_Cluster_Detected" {
            return Err(KaizenSignalError::Message(format!(
                "señal no admitida: {}",
                signal.kind
            )));
        }
        publish_domain_event(
            self.repo,
            "Kaizen_Friction_Cluster_Detected",
            self.emitter,
            signal.payload.clone(),
            self.correlation_id.clone(),
        )
        .map_err(|e| KaizenSignalError::Message(e))?;
        Ok(())
    }
}

pub fn emit_session_closed_event(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let session_id =
        field_from_inputs(inputs, "session_id").ok_or("session_id es obligatorio")?;
    let closed_at_utc =
        field_from_inputs(inputs, "closed_at_utc").ok_or("closed_at_utc es obligatorio")?;
    let since_utc = field_from_inputs(inputs, "since_utc").ok_or("since_utc es obligatorio")?;
    if since_utc > closed_at_utc {
        return Err("since_utc debe ser <= closed_at_utc".into());
    }
    let mut payload = json!({
        "session_id": session_id,
        "closed_at_utc": closed_at_utc,
        "since_utc": since_utc,
    });
    if let Some(ch) = field_from_inputs(inputs, "emitter_channel") {
        payload["emitter_channel"] = json!(ch);
    }
    let correlation_id = field_from_inputs(inputs, "correlation_id");
    publish_domain_event(
        repo,
        "Session_Closed",
        "emit-session-closed-event",
        payload,
        correlation_id,
    )
}

pub fn materialize_telemetry_item_card(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let tracker_ref = match field_from_inputs(inputs, "tracker_ref") {
        Some(t) => t,
        None => {
            return Ok(json!({"success": true, "skipped": true, "reason": "tracker_ref vacío"}));
        }
    };
    if CardFsRollupOutput::sanitize_item(&tracker_ref).is_none() {
        return Ok(json!({"success": true, "skipped": true, "reason": "tracker_ref inválido"}));
    }

    let source = LedgerFsTelemetrySource::from_repo_cumulo(repo)
        .map_err(|e| e.to_string())?
        .quiet();
    let card = CardFsRollupOutput::from_repo_cumulo(repo).map_err(|e| e.to_string())?;
    let output = TrackerCardRollupOutput::new(card, tracker_ref.clone());
    let clock = SystemClock;
    let kaizen = FakeKaizenSignalSink::new();
    let engine = TelemetryRollupEngine::new(source, output, clock, kaizen);
    let _report = engine
        .run(RollupQuery::ByTrackerRef {
            tracker_ref: tracker_ref.clone(),
        })
        .map_err(|e| e.to_string())?;

    let root = sddia_telemetry_rollup::adapters::ledger_fs::telemetry_root_from_cumulo(repo)
        .ok_or_else(|| "telemetryRoot ausente".to_string())?;
    let rel = std::fs::read_to_string(repo.join("SddIA/core/cumulo.paths.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|v| {
            v.get("paths")
                .and_then(|p| p.get("telemetryCardsRel"))
                .and_then(|t| t.as_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "cards/".into());
    let card_path = root
        .join(rel.trim_end_matches('/'))
        .join(format!("{tracker_ref}.json"));
    Ok(json!({
        "success": true,
        "skipped": false,
        "card_path": card_path.display().to_string(),
    }))
}

pub fn materialize_telemetry_session_rollup(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let session_id =
        field_from_inputs(inputs, "session_id").ok_or("session_id es obligatorio")?;
    let closed_at_utc =
        field_from_inputs(inputs, "closed_at_utc").ok_or("closed_at_utc es obligatorio")?;
    let since_utc = field_from_inputs(inputs, "since_utc").ok_or("since_utc es obligatorio")?;
    if since_utc > closed_at_utc {
        return Err("since_utc debe ser <= closed_at_utc".into());
    }

    let source = LedgerFsTelemetrySource::from_repo_cumulo(repo)
        .map_err(|e| e.to_string())?
        .quiet();
    let clock = SystemClock;
    let kaizen = FakeKaizenSignalSink::new();
    let noop = sddia_telemetry_rollup::adapters::stdout_json::NoopRollupOutput;
    let engine = TelemetryRollupEngine::new(source, noop, clock, kaizen);
    let report = engine
        .run(RollupQuery::ByWindow {
            since_utc: since_utc.clone(),
            until_utc: closed_at_utc.clone(),
        })
        .map_err(|e| e.to_string())?;
    let RollupReportDto::Window(window_report) = report else {
        return Err("rollup ventana esperado".into());
    };

    let samples = load_memory_query_samples_from_repo(repo, &since_utc, &closed_at_utc)
        .map_err(|e| e.to_string())?;
    let execution_ids: BTreeSet<String> = samples
        .iter()
        .filter_map(|s| s.execution_id.as_ref().cloned())
        .collect();
    let evidence = build_session_evidence_index_from_repo(repo, &execution_ids)
        .map_err(|e| e.to_string())?;
    let memory_usage = aggregate_memory_samples_with_evidence(&samples, &evidence);

    let envelope = SessionRollupEnvelopeDto {
        session_id,
        since_utc,
        closed_at_utc: closed_at_utc.clone(),
        report: window_report,
        memory_usage: Some(memory_usage),
    };
    let daily = DailyRollupFsOutput::from_repo_cumulo(repo).map_err(|e| e.to_string())?;
    let rollup_path = daily
        .write_session(&envelope)
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "success": true,
        "rollup_path": rollup_path.display().to_string(),
    }))
}

pub fn evaluate_telemetry_friction_cluster(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let anchor = execution_finished_at_utc(inputs)
        .ok_or("finished_at_utc no resoluble en execution_telemetry")?;
    let correlation_id = field_from_inputs(inputs, "correlation_id");

    let source = LedgerFsTelemetrySource::from_repo_cumulo(repo)
        .map_err(|e| e.to_string())?
        .quiet();
    let dedupe = FsFrictionClusterDedupe::from_repo_cumulo(repo).map_err(|e| e.to_string())?;
    let sink = PendingDomainKaizenSink {
        repo,
        emitter: "evaluate-telemetry-friction-cluster",
        correlation_id,
    };
    let noop = sddia_telemetry_rollup::adapters::stdout_json::NoopRollupOutput;
    let clock = SystemClock;
    let engine = TelemetryRollupEngine::new(source, noop, clock, sink);
    let cfg = resolve_friction_cluster_config(inputs);
    let hits = engine
        .evaluate_friction_clusters(&anchor, &cfg, &dedupe)
        .map_err(|e| e.to_string())?;
    let store = FsAnomalyStore::from_repo_cumulo(repo).map_err(|e| e.to_string())?;
    let mut promoted_anomalies = Vec::new();
    for hit in &hits {
        let (code, raw_code) = resolve_cluster_hit_code(hit)?;
        let promote_input = PromoteAnomalyInput {
            observation: RecordAnomalyObservation {
                code,
                raw_code,
                severity: FrictionSeverity::Friction,
                origin: FrictionOrigin::Engine,
                context: format!("friction_cluster:{}", hit.friction_code),
                duration_ms_impacted: hit.duration_ms_impacted,
                execution_id: hit.execution_ids.first().cloned(),
                tracker_ref: hit.tracker_refs.first().cloned(),
                observed_at_utc: hit.window_ended_at_utc.clone(),
            },
            occurrences: hit.occurrences,
            extra_execution_ids: hit.execution_ids.clone(),
            extra_tracker_refs: hit.tracker_refs.clone(),
        };
        let saved = store
            .record_pending_triage(&promote_input)
            .map_err(|e| e.to_string())?;
        promoted_anomalies.push(store.record_rel(&saved.file_name));
    }
    Ok(json!({
        "success": true,
        "emitted_count": hits.len(),
        "threshold": cfg.threshold,
        "window_hours": cfg.window_hours,
        "promoted_anomalies": promoted_anomalies,
    }))
}

fn json_positive_u64(value: &Value) -> Option<u64> {
    if let Some(n) = value.as_u64().filter(|&n| n > 0) {
        return Some(n);
    }
    if let Some(n) = value.as_i64().filter(|&n| n > 0) {
        return Some(n as u64);
    }
    value
        .as_str()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|&v| v > 0)
}

fn positive_u64_from_inputs(inputs: &Value, keys: &[&str]) -> Option<u64> {
    let mut sources = vec![inputs];
    if let Some(payload) = inputs.get("payload") {
        sources.push(payload);
    }
    for source in sources {
        for key in keys {
            if let Some(n) = source.get(*key).and_then(json_positive_u64) {
                return Some(n);
            }
        }
    }
    None
}

fn env_positive_u64(name: &str) -> Option<u64> {
    std::env::var(name)
        .ok()
        .and_then(|raw| raw.trim().parse::<u64>().ok())
        .filter(|&v| v > 0)
}

#[doc(hidden)]
pub fn resolve_friction_cluster_config(inputs: &Value) -> FrictionClusterConfig {
    let threshold = positive_u64_from_inputs(inputs, &["cluster_threshold", "threshold"])
        .or_else(|| env_positive_u64("SDDIA_FRICTION_CLUSTER_THRESHOLD"));
    let window_hours = positive_u64_from_inputs(inputs, &["cluster_window_hours", "window_hours"])
        .or_else(|| env_positive_u64("SDDIA_FRICTION_CLUSTER_WINDOW_HOURS"));
    FrictionClusterConfig::from_optional(threshold, window_hours)
}

fn resolve_cluster_hit_code(
    hit: &FrictionClusterHitDto,
) -> Result<(FrictionCodeDto, Option<String>), String> {
    if hit.friction_code == "UNCLASSIFIED" {
        let raw = hit
            .raw_code
            .clone()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "raw_code obligatorio para UNCLASSIFIED".to_string())?;
        return Ok((FrictionCodeDto::Unclassified, Some(raw)));
    }
    let code = serde_json::from_value::<FrictionCodeDto>(json!(hit.friction_code)).or_else(|_| {
        let mapped = map_friction_code(&hit.friction_code);
        if mapped.code == FrictionCodeDto::Unclassified {
            Err(format!("friction_code desconocido: {}", hit.friction_code))
        } else {
            Ok(mapped.code)
        }
    })?;
    let raw = hit
        .raw_code
        .clone()
        .filter(|s| !s.trim().is_empty())
        .filter(|raw| map_friction_code(raw).code == code);
    Ok((code, raw))
}

fn execution_finished_at_utc(inputs: &Value) -> Option<String> {
    if let Some(et) = payload_obj(inputs).and_then(|p| p.get("execution_telemetry")) {
        if let Some(f) = str_field(et, "finished_at_utc") {
            return Some(f);
        }
    }
    if let Some(et) = inputs.get("execution_telemetry") {
        if let Some(f) = str_field(et, "finished_at_utc") {
            return Some(f);
        }
    }
    field_from_inputs(inputs, "finished_at_utc")
}

pub fn observe_kaizen_friction_cluster(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let payload = resolve_cluster_payload(inputs)?.clone();
    if payload.get("friction_code").is_none() {
        return Err("friction_code requerido en payload".into());
    }
    let dedupe_key = payload
        .get("dedupe_key")
        .and_then(|v| v.as_str())
        .unwrap_or("observe");
    let attestation_path = write_cluster_attestation(repo, dedupe_key, &payload)?;
    Ok(json!({
        "success": true,
        "attestation_path": attestation_path.display().to_string(),
    }))
}

fn write_cluster_attestation(
    repo: &Path,
    dedupe_key: &str,
    payload: &Map<String, Value>,
) -> Result<PathBuf, String> {
    let root =
        sddia_telemetry_rollup::adapters::ledger_fs::telemetry_root_from_cumulo(repo)
            .ok_or("telemetryRoot ausente")?;
    let rel = std::fs::read_to_string(repo.join("SddIA/core/cumulo.paths.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|v| {
            v.get("paths")
                .and_then(|p| p.get("telemetryClustersRel"))
                .and_then(|t| t.as_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "clusters/".into());
    let dir = root.join(rel.trim_end_matches('/'));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let filename =
        sddia_telemetry_rollup::cluster_attestation_json_filename(dedupe_key);
    let path = dir.join(&filename);
    let body = serde_json::to_vec_pretty(payload).map_err(|e| e.to_string())?;
    fs::write(&path, body).map_err(|e| e.to_string())?;
    Ok(path)
}
