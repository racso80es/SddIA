//! Ingesta `Domain_Entity_Telemetry_Captured` → proveedor DI resuelto por selector de memoria.

use super::capsules::invoke_tool_capsule_json;
use super::memory_provider_resolve::{resolve_memory_tool_id, CAP_EVOLUTION_STORE};
use super::fractal_bus::stamp_fractal_delivery_state_by_id;
use super::workspace::load_paths_config;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub const MEMORY_EVOLUTION_INGEST_SUBSCRIBER_KEY: &str = "cumulo.memory-evolution-ingest";
const VECTOR_STORE_DEFAULT: &str = ".SddIA/vector_store";
const LANCEDB_SUBDIR: &str = "lancedb";
const TABLE_EVOLUTION: &str = "evolution";
pub trait EvolutionIngestPort {
    fn ingest_telemetry(
        &self,
        repo: &Path,
        record_id: &str,
        polarity: &str,
        payload: &str,
        operational_metadata: &Value,
    ) -> Result<Value, String>;
}

pub struct CapsuleEvolutionIngestPort;

impl EvolutionIngestPort for CapsuleEvolutionIngestPort {
    fn ingest_telemetry(
        &self,
        repo: &Path,
        record_id: &str,
        polarity: &str,
        payload: &str,
        operational_metadata: &Value,
    ) -> Result<Value, String> {
        let req = json!({
            "request": {
                "operation": "evolution.ingest_telemetry",
                "repository_path": repo.display().to_string(),
                "record_id": record_id,
                "polarity": polarity,
                "payload": payload,
                "operational_metadata": operational_metadata,
            }
        });
        let tool_id = resolve_memory_tool_id(repo, CAP_EVOLUTION_STORE)?;
        let cap = invoke_tool_capsule_json(repo, &tool_id, &req, false)?;
        if cap.exit_code != 0 || cap.body.get("success") == Some(&json!(false)) {
            let msg = cap
                .body
                .get("error")
                .and_then(|v| v.as_str())
                .or_else(|| cap.body.get("message").and_then(|v| v.as_str()))
                .unwrap_or("memory adapter failed");
            return Err(msg.to_string());
        }
        Ok(cap.body.get("result").cloned().unwrap_or_else(|| json!({})))
    }
}

fn sha256_hex(payload: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(payload.as_bytes());
    hex_encode(hasher.finalize().as_slice())
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0xf) as usize] as char);
    }
    out
}

fn origin_stimulus_id(payload: &Value) -> Option<String> {
    payload
        .get("origin_stimulus")
        .and_then(|o| o.get("event_id"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub fn vector_store_root(repo: &Path) -> PathBuf {
    load_paths_config(repo)
        .ok()
        .and_then(|cfg| {
            cfg.get("paths")
                .and_then(|p| p.get("vectorStore"))
                .and_then(|v| v.as_str())
                .map(|s| {
                    let rel = s.trim().trim_start_matches("./");
                    repo.join(rel)
                })
        })
        .unwrap_or_else(|| repo.join(VECTOR_STORE_DEFAULT))
}

pub fn lancedb_uri(repo: &Path) -> PathBuf {
    if let Ok(cfg) = load_paths_config(repo) {
        if let Some(rel) = cfg
            .pointer("/paths/lancedbStore")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return repo.join(rel.trim_start_matches("./"))
        }
    }
    vector_store_root(repo).join(LANCEDB_SUBDIR)
}

/// Procesa un evento domain en ruta relativa; fail-soft hacia el caller vía `ok`.
pub fn ingest_domain_event_file(repo: &Path, rel_path: &str) -> Value {
    ingest_domain_event_file_with_port(repo, rel_path, &CapsuleEvolutionIngestPort)
}

pub fn ingest_domain_event_file_with_port(
    repo: &Path,
    rel_path: &str,
    port: &dyn EvolutionIngestPort,
) -> Value {
    match ingest_inner(repo, rel_path, port) {
        Ok(v) => v,
        Err(e) => json!({"ok": false, "error": e}),
    }
}

/// Entrada de proceso (`event` / `event_id` / `event_uri`); AUT-57.
pub fn ingest_from_process_inputs(repo: &Path, inputs: &Value) -> Value {
    ingest_from_process_inputs_with_port(repo, inputs, &CapsuleEvolutionIngestPort)
}

pub fn ingest_from_process_inputs_with_port(
    repo: &Path,
    inputs: &Value,
    port: &dyn EvolutionIngestPort,
) -> Value {
    match ingest_from_inputs(repo, inputs, port) {
        Ok(v) => v,
        Err(e) => json!({"ok": false, "error": e}),
    }
}

fn ingest_from_inputs(
    repo: &Path,
    inputs: &Value,
    port: &dyn EvolutionIngestPort,
) -> Result<Value, String> {
    let body = super::ecst_input_loader::load_ecst_from_inputs(repo, inputs)?;
    let event_ref = inputs
        .get("event_uri")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            body.get("event_id")
                .and_then(|v| v.as_str())
                .map(|id| format!("eda://domain/{id}"))
                .unwrap_or_else(|| "unknown".into())
        });
    ingest_ecst_body_with_port(repo, &body, &event_ref, port)
}

fn ingest_inner(
    repo: &Path,
    rel_path: &str,
    port: &dyn EvolutionIngestPort,
) -> Result<Value, String> {
    let body = super::ecst_input_loader::load_ecst_from_rel(repo, rel_path)?;
    ingest_ecst_body_with_port(repo, &body, rel_path, port)
}

fn resolve_event_id(body: &Value, event_ref: &str) -> String {
    if let Some(id) = body
        .get("event_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return id.to_string();
    }
    if let Ok(uri) = sddia_core::ports::event_manager::EventUri::parse(event_ref) {
        return uri.event_id;
    }
    Path::new(event_ref.trim())
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string()
}

fn ingest_embedding_descriptor(ingest_result: &Value) -> Option<(String, u64)> {
    let model = ingest_result
        .get("embedding_model")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    let dim = ingest_result.get("embedding_dim").and_then(|v| {
        v.as_u64()
            .or_else(|| v.as_i64().and_then(|n| u64::try_from(n).ok()))
    })?;
    Some((model.to_string(), dim))
}

/// Payload VMI a partir del resultado satélite. `None` si falta modelo o dim (L-VMI).
pub fn build_vector_memory_indexed_payload(
    record_id: &str,
    store_path: &str,
    polarity_label: &str,
    op_meta: &Value,
    ingest_result: &Value,
) -> Option<Value> {
    let (embedding_model, embedding_dim) = ingest_embedding_descriptor(ingest_result)?;
    Some(json!({
        "record_id": record_id,
        "store_path": store_path,
        "record_class": "evolution",
        "polarity": polarity_label,
        "embedding_dim": embedding_dim,
        "embedding_model": embedding_model,
        "operational_metadata": {
            "success": op_meta.get("success"),
            "entity_id": op_meta.get("entity_id"),
            "entity_type": op_meta.get("entity_type"),
            "source_event_id": op_meta.get("source_event_id"),
        },
    }))
}

/// AUT-301 / L-VMI-EMIT: publish post-index (fail-soft; paridad Thought_Persisted / AUT-119).
fn publish_vector_memory_indexed(
    repo: &Path,
    record_id: &str,
    polarity_label: &str,
    op_meta: &Value,
    ingest_result: &Value,
) -> bool {
    let store_path = lancedb_uri(repo).to_string_lossy().into_owned();
    let Some(payload) = build_vector_memory_indexed_payload(
        record_id,
        &store_path,
        polarity_label,
        op_meta,
        ingest_result,
    ) else {
        return false;
    };
    let mut stamped = json!({
        "event_id": uuid::Uuid::new_v4().to_string(),
        "event_type": "Vector_Memory_Indexed",
        "event_family": "domain",
        "timestamp": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "emitter_agent": "memory-evolution-ingest",
        "payload": payload,
        "delivery_state": {},
    });
    let _ = sddia_eda_catalog::stamp_published_event(repo, &mut stamped);
    // `eda_port::publish_ecst` respeta mock TLS de lab y puerto productivo (paridad envelope Thought).
    let _ = super::eda_port::publish_ecst(repo, "pending", &stamped);
    true
}

fn ingest_ecst_body_with_port(
    repo: &Path,
    body: &Value,
    event_ref: &str,
    port: &dyn EvolutionIngestPort,
) -> Result<Value, String> {
    let event_id = resolve_event_id(body, event_ref);

    let event_type = body
        .get("event_type")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if event_type != "Domain_Entity_Telemetry_Captured" {
        stamp_fractal_delivery_state_by_id(
            repo,
            &event_id,
            MEMORY_EVOLUTION_INGEST_SUBSCRIBER_KEY,
            "skipped",
        );
        return Ok(json!({
            "ok": true,
            "skipped": "event_type_mismatch",
            "event_type": event_type,
        }));
    }

    let payload = body
        .get("payload")
        .cloned()
        .ok_or_else(|| "payload ausente".to_string())?;
    if !payload.is_object() {
        return Err("payload debe ser objeto".into());
    }

    let entity_id = payload
        .get("entity_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("entity_id requerido")?;
    let metrics = payload
        .get("execution_metrics")
        .cloned()
        .unwrap_or(json!({}));
    let success = metrics
        .get("success_status")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let polarity_label = if success {
        "EfficientSymmetry"
    } else {
        "StructuralFracture"
    };

    let payload_str = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
    let record_id = if let Some(origin_id) = origin_stimulus_id(&payload) {
        let h = sha256_hex(&origin_id);
        format!("stim-{}", &h[..16.min(h.len())])
    } else {
        sha256_hex(&payload_str)
    };

    let op_meta = json!({
        "success": success,
        "entity_id": entity_id,
        "entity_type": payload.get("entity_type"),
        "origin_stimulus": payload.get("origin_stimulus"),
        "duration_ms": metrics.get("duration_ms"),
        "exit_code": metrics.get("exit_code"),
        "source_event_id": body.get("event_id"),
    });

    let res = port.ingest_telemetry(repo, &record_id, polarity_label, &payload_str, &op_meta)?;
    if res.get("skipped").and_then(|v| v.as_str()) == Some("already_indexed") {
        stamp_fractal_delivery_state_by_id(
            repo,
            &event_id,
            MEMORY_EVOLUTION_INGEST_SUBSCRIBER_KEY,
            "skipped",
        );
        return Ok(json!({
            "ok": true,
            "skipped": "already_indexed",
            "record_id": record_id,
            "store_backend": "lancedb",
            "table": TABLE_EVOLUTION,
        }));
    }

    let vmi_emitted = publish_vector_memory_indexed(
        repo,
        &record_id,
        polarity_label,
        &op_meta,
        &res,
    );

    stamp_fractal_delivery_state_by_id(
        repo,
        &event_id,
        MEMORY_EVOLUTION_INGEST_SUBSCRIBER_KEY,
        "success",
    );

    let mut out = json!({
        "ok": true,
        "record_id": record_id,
        "entity_id": entity_id,
        "polarity": polarity_label,
        "store_backend": "lancedb",
        "table": TABLE_EVOLUTION,
        "purged": false,
    });
    if !vmi_emitted {
        if let Some(obj) = out.as_object_mut() {
            obj.insert("vmi_missing_descriptor".into(), json!(true));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac4_vmi_productive_source_not_exclusive_embedding_dim_constant() {
        let src = include_str!("memory_evolution_ingest_core.rs");
        let product = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert!(
            !product.contains("sddia_core_memory::EMBEDDING_DIM"),
            "VMI no debe hardcodear en exclusiva EMBEDDING_DIM"
        );
        assert!(
            product.contains("embedding_model"),
            "VMI debe emitir embedding_model efectivo"
        );
    }

    #[test]
    fn ac4_vmi_payload_uses_satellite_descriptor() {
        let ingest = json!({
            "record_id": "stim-ac4",
            "store_backend": "lancedb",
            "table": "evolution",
            "embedding_model": "synthetic-model-x",
            "embedding_dim": 128,
        });
        let op_meta = json!({"success": true, "entity_id": "feature"});
        let payload = build_vector_memory_indexed_payload(
            "stim-ac4",
            ".SddIA/vector_store/lancedb",
            "EfficientSymmetry",
            &op_meta,
            &ingest,
        )
        .expect("descriptor");
        assert_eq!(payload["embedding_model"], "synthetic-model-x");
        assert_eq!(payload["embedding_dim"], 128);
        assert_ne!(payload["embedding_model"], "sddia-local-hashing-v1");
    }

    #[test]
    fn ac4_vmi_missing_descriptor_skips_hardcoded_payload() {
        let ingest = json!({
            "record_id": "stim-miss",
            "store_backend": "lancedb",
            "table": "evolution",
        });
        let payload = build_vector_memory_indexed_payload(
            "stim-miss",
            ".SddIA/vector_store/lancedb",
            "EfficientSymmetry",
            &json!({}),
            &ingest,
        );
        assert!(payload.is_none());
    }
}
