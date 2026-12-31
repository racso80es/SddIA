//! Proyección de cierre: anomalías recovered → episodic_memory; co-activación → capability_usage; dominio SE.

use super::capsules::{invoke_tool_capsule_json, tool_invoke_error_message};
use super::relative_anchor::normalize_relative_file_anchor;
use super::memory_provider_resolve::{resolve_memory_tool_id, CAP_EVOLUTION_STORE};
use super::workspace::load_paths_config;
use serde_json::{json, Value};
use sddia_core::ports::cognitive_memory::contract::{
    Clock, DeleteAtomRequest, GetAtomRequest, HandshakeVersionRequest, HandshakeVersionResult,
    MemoryAtom, QueryAtomsRequest, QueryAtomsResult, SystemClock, TrustTier, UpsertAtomRequest,
    UpsertAtomResult, STATUS_ACTIVE,
};
use sddia_core::ports::cognitive_memory::error::CognitiveMemoryError;
use sddia_core::ports::cognitive_memory::port::CognitiveMemoryPort;
use sddia_io::AnomalyStatus;
use sddia_telemetry_rollup::{AnomalyStorePort, FsAnomalyStore, ListedAnomaly};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use sw_memory_projector::{
    project_software_engineering_atoms, SeProjectionInput, SeProjectionItem, DOMAIN_SE,
};

pub const NS_NATIVE: &str = "sddia.cognitive.native";
pub const COLL_EPISODIC: &str = "episodic_memory";
pub const COLL_CAPABILITY: &str = "capability_usage";

const LANCEDB_STORE_DEFAULT: &str = ".SddIA/vector_store/lancedb";
const UPSERT_STORAGE_FALLBACK: &str = "atoms.upsert capsule failed";
const DA2_CONTEXT_MAX_CHARS: usize = 512;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct PassiveCoactivationItem {
    pub kind: String,
    pub identity: String,
    pub source_hint: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct PassiveCoactivationSnapshot {
    pub execution_id: String,
    pub items: Vec<PassiveCoactivationItem>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CloseProjectionReport {
    pub store_key: String,
    pub episodic_upserted: u32,
    pub episodic_skipped: u32,
    pub capability_upserted: u32,
    pub capability_skipped: u32,
    pub se_upserted: Option<u32>,
    pub vector_memory_indexed: bool,
    pub errors: Vec<String>,
}

/// Clave relativa de store LanceDB (L-PATH / AC-5). No `repo.join` en el string emitido.
pub fn relative_lancedb_store_key(repo: &Path) -> Result<String, String> {
    let key = if let Ok(cfg) = load_paths_config(repo) {
        cfg.pointer("/paths/lancedbStore")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.trim_start_matches("./").trim_end_matches('/').to_string())
            .unwrap_or_else(|| LANCEDB_STORE_DEFAULT.to_string())
    } else {
        LANCEDB_STORE_DEFAULT.to_string()
    };
    if store_key_is_absolute_host(&key) {
        return Err(format!("lancedb store_key must be relative, got: {key}"));
    }
    Ok(key)
}

fn store_key_is_absolute_host(raw: &str) -> bool {
    let t = raw.trim();
    if t.starts_with('/') || t.starts_with("~/") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

fn looks_like_windows_abs_path(tok: &str) -> bool {
    let b = tok.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

fn token_looks_sensitive(tok: &str) -> bool {
    let lower = tok.to_ascii_lowercase();
    lower.starts_with("bearer")
        || lower.starts_with("sk-")
        || lower.starts_with("token=")
        || lower.starts_with("apikey=")
}

fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    let mut t = s[..end].to_string();
    t.push('…');
    t
}

/// Sanitiza contexto DA-2 de cápsula: rutas absolutas/secretos → redacción; tope UTF-8 seguro.
fn sanitize_da2_capsule_context(raw: &str) -> String {
    let replaced: Vec<String> = raw
        .split_whitespace()
        .map(|tok| {
            if store_key_is_absolute_host(tok)
                || looks_like_windows_abs_path(tok)
                || (tok.starts_with('/') && tok.matches('/').count() >= 2)
            {
                "[path]".to_string()
            } else if token_looks_sensitive(tok) {
                "[redacted]".to_string()
            } else {
                tok.to_string()
            }
        })
        .collect();
    let mut out = replaced.join(" ");
    out = truncate_utf8_bytes(&out, DA2_CONTEXT_MAX_CHARS);
    if out.trim().is_empty() {
        UPSERT_STORAGE_FALLBACK.to_string()
    } else {
        out
    }
}

fn map_upsert_invoke_err(e: String) -> CognitiveMemoryError {
    CognitiveMemoryError::Storage(sanitize_da2_capsule_context(&e))
}

fn map_upsert_capsule_exit(exit_code: i32, body: &Value) -> CognitiveMemoryError {
    let msg = tool_invoke_error_message(body);
    let raw = format!("atoms.upsert exit_code={exit_code} {msg}");
    CognitiveMemoryError::Storage(sanitize_da2_capsule_context(&raw))
}

struct CapsuleCognitiveMemoryPort {
    repo: PathBuf,
    tool_id: String,
}

impl CapsuleCognitiveMemoryPort {
    fn new(repo: PathBuf, tool_id: String) -> Self {
        Self { repo, tool_id }
    }
}

impl CognitiveMemoryPort for CapsuleCognitiveMemoryPort {
    fn handshake_version(
        &self,
        req: HandshakeVersionRequest,
    ) -> Result<HandshakeVersionResult, CognitiveMemoryError> {
        let body = json!({
            "request": {
                "operation": "atoms.handshake_version",
                "repository_path": ".",
                "requested_range": req.requested_range,
            }
        });
        let cap = invoke_tool_capsule_json(&self.repo, &self.tool_id, &body, false)
            .map_err(CognitiveMemoryError::InjectedFault)?;
        if cap.exit_code != 0 {
            return Err(CognitiveMemoryError::InjectedFault(
                "atoms.handshake_version capsule failed".into(),
            ));
        }
        Ok(HandshakeVersionResult {
            contract: cap
                .body
                .pointer("/result/contract")
                .and_then(|v| v.as_str())
                .unwrap_or("sddia.cognitive.memory")
                .to_string(),
            contract_version: cap
                .body
                .pointer("/result/contract_version")
                .and_then(|v| v.as_str())
                .unwrap_or("1.1.0")
                .to_string(),
            compatible: cap
                .body
                .pointer("/result/compatible")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
        })
    }

    fn upsert_atom(
        &self,
        req: UpsertAtomRequest,
    ) -> Result<UpsertAtomResult, CognitiveMemoryError> {
        let atom = serde_json::to_value(&req.atom)
            .map_err(|e| CognitiveMemoryError::InvalidRequest(e.to_string()))?;
        let body = json!({
            "request": {
                "operation": "atoms.upsert",
                "repository_path": ".",
                "atom": atom,
            }
        });
        let cap = invoke_tool_capsule_json(&self.repo, &self.tool_id, &body, false)
            .map_err(map_upsert_invoke_err)?;
        if cap.exit_code != 0 {
            return Err(map_upsert_capsule_exit(cap.exit_code, &cap.body));
        }
        let result = cap.body.get("result").cloned().unwrap_or_else(|| json!({}));
        Ok(UpsertAtomResult {
            id: result
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string(),
            atom_id: result
                .get("atom_id")
                .and_then(|v| v.as_str())
                .map(str::to_string),
            previous_id: result
                .get("previous_id")
                .and_then(|v| v.as_str())
                .map(str::to_string),
        })
    }

    fn get_atom(&self, req: GetAtomRequest) -> Result<MemoryAtom, CognitiveMemoryError> {
        let _ = req;
        Err(CognitiveMemoryError::InvalidRequest(
            "get_atom not used in close projections".into(),
        ))
    }

    fn query_atoms(
        &self,
        req: QueryAtomsRequest,
    ) -> Result<QueryAtomsResult, CognitiveMemoryError> {
        let _ = req;
        Err(CognitiveMemoryError::InvalidRequest(
            "query_atoms not used in close projections".into(),
        ))
    }

    fn delete_atom(&self, req: DeleteAtomRequest) -> Result<(), CognitiveMemoryError> {
        let _ = req;
        Err(CognitiveMemoryError::InvalidRequest(
            "delete_atom not used in close projections".into(),
        ))
    }
}

fn resolve_productive_memory_port(repo: &Path) -> Result<CapsuleCognitiveMemoryPort, String> {
    let tool_id = resolve_memory_tool_id(repo, CAP_EVOLUTION_STORE)?;
    Ok(CapsuleCognitiveMemoryPort::new(
        repo.to_path_buf(),
        tool_id,
    ))
}

pub fn project_recovered_anomalies(
    port: &dyn CognitiveMemoryPort,
    listed: &[ListedAnomaly],
    store_key: &str,
) -> Result<(u32, u32), String> {
    let clock = SystemClock;
    let now = clock.now_unix_s();
    let mut upserted = 0u32;
    let mut skipped = 0u32;

    for row in listed {
        if row.record.status != AnomalyStatus::Recovered {
            skipped = skipped.saturating_add(1);
            continue;
        }
        let fp = row.record.fingerprint.trim();
        if fp.is_empty() {
            skipped = skipped.saturating_add(1);
            continue;
        }
        let code = serde_json::to_value(row.record.code)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_else(|| "unknown".into());
        let severity = serde_json::to_value(row.record.severity)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_else(|| "unknown".into());
        let origin = serde_json::to_value(row.record.origin)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_else(|| "unknown".into());

        let payload = json!({
            "fingerprint": fp,
            "code": code,
            "severity": severity,
            "origin": origin,
            "recovered_at_utc": row.record.recovered_at_utc,
            "store_key": store_key,
            "execution_ids": row.record.execution_ids,
            "tracker_refs": row.record.tracker_refs,
            "anomaly_store_key": row.file_name,
        });

        let atom = MemoryAtom {
            id: fp.to_string(),
            atom_id: Some(fp.to_string()),
            namespace: NS_NATIVE.to_string(),
            trust_tier: TrustTier::CoreSovereign,
            payload,
            updated_at_unix_s: now,
            domain: None,
            collection: Some(COLL_EPISODIC.to_string()),
            status: Some(STATUS_ACTIVE.to_string()),
            superseded_by: None,
        };

        port.upsert_atom(UpsertAtomRequest { atom })
            .map_err(|e| e.to_string())?;
        upserted = upserted.saturating_add(1);
    }
    Ok((upserted, skipped))
}

pub fn build_passive_coactivation_snapshot(
    execution_id: &str,
    state: &Value,
    phase_reports: &[Value],
) -> PassiveCoactivationSnapshot {
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut items = Vec::new();
    let exec = execution_id.trim();

    if let Some(arr) = state.get("telemetry_receipts").and_then(|v| v.as_array()) {
        for rec in arr {
            if let Some(id) = rec
                .get("capsule_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let key = ("capsule".into(), id.to_string());
                if seen.insert(key.clone()) {
                    items.push(PassiveCoactivationItem {
                        kind: "capsule".into(),
                        identity: id.to_string(),
                        source_hint: "telemetry_receipts".into(),
                    });
                }
            }
        }
    }

    for report in phase_reports {
        if let Some(di) = report.get("di_binding") {
            let binding_id = di
                .get("binding_id")
                .or_else(|| di.get("contract_id"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            if let Some(id) = binding_id {
                let key = ("contract".into(), id.to_string());
                if seen.insert(key) {
                    items.push(PassiveCoactivationItem {
                        kind: "contract".into(),
                        identity: id.to_string(),
                        source_hint: "di_binding".into(),
                    });
                }
            }
        }
        if let Some(arr) = report.get("delegates_to").and_then(|v| v.as_array()) {
            for d in arr {
                if let Some(s) = d.as_str() {
                    if let Some(rest) = s.strip_prefix("capsule-") {
                        if !rest.is_empty() {
                            let key = ("capsule".into(), rest.to_string());
                            if seen.insert(key) {
                                items.push(PassiveCoactivationItem {
                                    kind: "capsule".into(),
                                    identity: rest.to_string(),
                                    source_hint: "delegates_to".into(),
                                });
                            }
                        }
                    } else if s.starts_with("capsule:") {
                        let id = s.trim_start_matches("capsule:").trim();
                        if !id.is_empty() {
                            let key = ("capsule".into(), id.to_string());
                            if seen.insert(key) {
                                items.push(PassiveCoactivationItem {
                                    kind: "capsule".into(),
                                    identity: id.to_string(),
                                    source_hint: "delegates_to".into(),
                                });
                            }
                        }
                    }
                }
            }
        }
        collect_relative_files_from_value(report, &mut seen, &mut items);
    }

    for key in ["persist_ref", "feature_persist_ref"] {
        if let Some(p) = state
            .get(key)
            .and_then(|v| v.as_str())
            .and_then(normalize_relative_file_anchor)
        {
            let k = ("file".into(), p.clone());
            if seen.insert(k) {
                items.push(PassiveCoactivationItem {
                    kind: "file".into(),
                    identity: p,
                    source_hint: key.to_string(),
                });
            }
        }
    }

    let _ = exec;
    PassiveCoactivationSnapshot {
        execution_id: execution_id.to_string(),
        items,
    }
}

fn collect_relative_files_from_value(
    v: &Value,
    seen: &mut BTreeSet<(String, String)>,
    items: &mut Vec<PassiveCoactivationItem>,
) {
    match v {
        Value::String(s) => {
            if let Some(p) = normalize_relative_file_anchor(s) {
                let key = ("file".into(), p.clone());
                if seen.insert(key) {
                    items.push(PassiveCoactivationItem {
                        kind: "file".into(),
                        identity: p,
                        source_hint: "phase_report".into(),
                    });
                }
            }
        }
        Value::Array(arr) => {
            for x in arr {
                collect_relative_files_from_value(x, seen, items);
            }
        }
        Value::Object(map) => {
            for x in map.values() {
                collect_relative_files_from_value(x, seen, items);
            }
        }
        _ => {}
    }
}

pub fn project_passive_coactivation(
    port: &dyn CognitiveMemoryPort,
    snapshot: &PassiveCoactivationSnapshot,
    store_key: &str,
) -> Result<(u32, u32), String> {
    let clock = SystemClock;
    let now = clock.now_unix_s();
    let mut upserted = 0u32;
    let mut skipped = 0u32;

    for item in &snapshot.items {
        let identity_raw = item.identity.trim();
        if identity_raw.is_empty() {
            skipped = skipped.saturating_add(1);
            continue;
        }
        let (identity, payload) = if item.kind == "file" {
            let Some(p) = normalize_relative_file_anchor(identity_raw) else {
                skipped = skipped.saturating_add(1);
                continue;
            };
            let payload = json!({
                "kind": item.kind,
                "identity": p,
                "execution_id": snapshot.execution_id,
                "source_hint": item.source_hint,
                "store_key": store_key,
                "source_uri": p,
            });
            (p, payload)
        } else {
            let payload = json!({
                "kind": item.kind,
                "identity": identity_raw,
                "execution_id": snapshot.execution_id,
                "source_hint": item.source_hint,
                "store_key": store_key,
            });
            (identity_raw.to_string(), payload)
        };
        let logical = format!("capability:{}:{}", item.kind, identity);
        let atom = MemoryAtom {
            id: logical.clone(),
            atom_id: Some(logical),
            namespace: NS_NATIVE.to_string(),
            trust_tier: TrustTier::CoreSovereign,
            payload,
            updated_at_unix_s: now,
            domain: None,
            collection: Some(COLL_CAPABILITY.to_string()),
            status: Some(STATUS_ACTIVE.to_string()),
            superseded_by: None,
        };
        port.upsert_atom(UpsertAtomRequest { atom })
            .map_err(|e| e.to_string())?;
        upserted = upserted.saturating_add(1);
    }
    Ok((upserted, skipped))
}

/// VMI para proyección nueva: `store_key` relativa (contraste con `memory_evolution_ingest_core` absoluto).
pub fn publish_vector_memory_indexed_relative(
    repo: &Path,
    store_key: &str,
    projection_summary: &Value,
) -> bool {
    if store_key_is_absolute_host(store_key) {
        return false;
    }
    let mut stamped = json!({
        "event_id": uuid::Uuid::new_v4().to_string(),
        "event_type": "Vector_Memory_Indexed",
        "event_family": "domain",
        "timestamp": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "emitter_agent": "memory-atom-project",
        "payload": {
            "store_key": store_key,
            "record_class": "memory_atom_projection",
            "projection": projection_summary,
        },
        "delivery_state": {},
    });
    if sddia_eda_catalog::stamp_published_event(repo, &mut stamped).is_err() {
        return false;
    }
    super::eda_port::publish_ecst(repo, "pending", &stamped).is_ok()
}

fn codex_is_software_engineering(state: &Value, inputs: &Value) -> bool {
    for src in [state, inputs] {
        if let Some(slug) = src
            .pointer("/domain_profile/codex_slug")
            .or_else(|| src.get("codex_slug"))
            .and_then(|v| v.as_str())
        {
            if slug.contains("software-engineering") {
                return true;
            }
        }
    }
    false
}

pub fn run_close_projections(
    repo: &Path,
    state: &Value,
    inputs: &Value,
    phase_reports: &[Value],
) -> CloseProjectionReport {
    let mut report = CloseProjectionReport::default();
    let store_key = match relative_lancedb_store_key(repo) {
        Ok(k) => k,
        Err(e) => {
            report.errors.push(e);
            return report;
        }
    };
    report.store_key = store_key.clone();

    let port: Result<CapsuleCognitiveMemoryPort, String> = resolve_productive_memory_port(repo);
    let port_dyn: &dyn CognitiveMemoryPort = match &port {
        Ok(p) => p,
        Err(e) => {
            report.errors.push(e.clone());
            return report;
        }
    };

    run_projection_steps(
        port_dyn,
        repo,
        state,
        inputs,
        phase_reports,
        &store_key,
        &mut report,
    );
    report
}

fn run_projection_steps(
    port: &dyn CognitiveMemoryPort,
    repo: &Path,
    state: &Value,
    inputs: &Value,
    phase_reports: &[Value],
    store_key: &str,
    report: &mut CloseProjectionReport,
) {
    if let Ok(store) = FsAnomalyStore::from_repo_cumulo(repo) {
        match store.list_anomalies() {
            Ok(rows) => match project_recovered_anomalies(port, &rows, store_key) {
                Ok((u, s)) => {
                    report.episodic_upserted = u;
                    report.episodic_skipped = s;
                }
                Err(e) => report.errors.push(e),
            },
            Err(e) => report.errors.push(e.to_string()),
        }
    } else {
        report.errors.push("anomaly store unavailable".into());
    }

    let execution_id = state
        .get("execution_id")
        .or_else(|| inputs.get("execution_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let snapshot = build_passive_coactivation_snapshot(execution_id, state, phase_reports);
    match project_passive_coactivation(port, &snapshot, store_key) {
        Ok((u, s)) => {
            report.capability_upserted = u;
            report.capability_skipped = s;
        }
        Err(e) => report.errors.push(e),
    }

    if codex_is_software_engineering(state, inputs) {
        let collection = state
            .get("persist_ref")
            .or_else(|| inputs.get("persist_ref"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("software_engineering_projection")
            .to_string();
        let se_input = SeProjectionInput {
            execution_id: execution_id.to_string(),
            collection,
            store_key: store_key.to_string(),
            items: vec![SeProjectionItem {
                logical_key: format!("close:{execution_id}"),
                payload: json!({
                    "process": state.get("process_name").or(inputs.get("process_name")),
                    "domain": DOMAIN_SE,
                }),
            }],
        };
        match project_software_engineering_atoms(port, &se_input) {
            Ok(se) => report.se_upserted = Some(se.upserted),
            Err(e) => report.errors.push(e.to_string()),
        }
    }

    let summary = json!({
        "episodic_upserted": report.episodic_upserted,
        "capability_upserted": report.capability_upserted,
        "se_upserted": report.se_upserted,
        "store_key": store_key,
    });
    report.vector_memory_indexed =
        publish_vector_memory_indexed_relative(repo, store_key, &summary);
}

pub fn run_close_projections_fail_soft(
    repo: &Path,
    state: &Value,
    inputs: &Value,
    phase_reports: &[Value],
) -> Value {
    let rep = run_close_projections(repo, state, inputs, phase_reports);
    serde_json::to_value(&rep).unwrap_or_else(|_| json!({"errors": ["serialize"]}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_core::ports::cognitive_memory::memory_mock::{FaultInjection, InMemoryMemoryMock};
    use sddia_io::{
        AnomalyRecord, FrictionCodeDto, FrictionOrigin, FrictionSeverity, AnomalyStatus,
    };

    fn sample_recovered(fp: &str, recovered: &str) -> ListedAnomaly {
        ListedAnomaly {
            file_name: format!("anom/{fp}.json"),
            record: AnomalyRecord {
                fingerprint: fp.into(),
                code: FrictionCodeDto::Unclassified,
                raw_code: None,
                severity: FrictionSeverity::Friction,
                origin: FrictionOrigin::Engine,
                status: AnomalyStatus::Recovered,
                occurrences: 1,
                duration_ms_impacted: 0,
                pareto_score: 1.0,
                execution_ids: vec!["ex-1".into()],
                tracker_refs: vec!["AUT-305".into()],
                first_seen_at_utc: "2026-01-01T00:00:00Z".into(),
                last_seen_at_utc: "2026-01-01T00:00:00Z".into(),
                tracker_ref: None,
                dismiss_reason: None,
                telegram_notified_at_utc: None,
                recovered_at_utc: Some(recovered.into()),
                clean_windows_count: 0,
            },
        }
    }

    #[test]
    fn relative_store_key_from_cumulo_default() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        let key = relative_lancedb_store_key(repo).unwrap();
        assert_eq!(key, LANCEDB_STORE_DEFAULT);
        assert!(!key.starts_with('/'));
    }

    #[test]
    fn relative_store_key_rejects_absolute() {
        assert!(store_key_is_absolute_host("/abs/path"));
        assert!(store_key_is_absolute_host("C:\\store"));
    }

    #[test]
    fn episodic_projects_recovered_and_supersede() {
        let mock = InMemoryMemoryMock::new();
        let store_key = ".SddIA/vector_store/lancedb";
        let rows = vec![sample_recovered("fp-a", "2026-01-02T00:00:00Z")];
        let (u, _) = project_recovered_anomalies(&mock, &rows, store_key).unwrap();
        assert_eq!(u, 1);

        let mut row2 = rows[0].clone();
        row2.record.recovered_at_utc = Some("2026-01-03T00:00:00Z".into());
        let rows2 = vec![row2];
        project_recovered_anomalies(&mock, &rows2, store_key).unwrap();
        let superseded = mock
            .get_atom(GetAtomRequest {
                id: "fp-a".into(),
            })
            .unwrap();
        assert_eq!(superseded.status.as_deref(), Some("superseded"));
        assert!(superseded.superseded_by.is_some());
    }

    #[test]
    fn episodic_idempotent_same_payload() {
        let mock = InMemoryMemoryMock::new();
        let store_key = ".SddIA/vector_store/lancedb";
        let rows = vec![sample_recovered("fp-idem", "2026-01-02T00:00:00Z")];
        project_recovered_anomalies(&mock, &rows, store_key).unwrap();
        let r2 = project_recovered_anomalies(&mock, &rows, store_key).unwrap();
        assert_eq!(r2.0, 1);
        let q = mock
            .query_atoms(QueryAtomsRequest {
                budget: sddia_core::ports::cognitive_memory::contract::QueryBudget {
                    max_results: 4,
                    max_scan: None,
                    namespace: Some(NS_NATIVE.into()),
                    trust_tier: None,
                    top_k: None,
                    max_tokens: None,
                    domain: None,
                    collection: Some(COLL_EPISODIC.into()),
                    status: None,
                },
                query_text: None,
                query_embedding: None,
            })
            .unwrap();
        assert_eq!(q.atoms.len(), 1);
    }

    #[test]
    fn coactivation_omits_empty_identity() {
        let mock = InMemoryMemoryMock::new();
        let snap = PassiveCoactivationSnapshot {
            execution_id: "ex".into(),
            items: vec![
                PassiveCoactivationItem {
                    kind: "capsule".into(),
                    identity: "cap-a".into(),
                    source_hint: "t".into(),
                },
                PassiveCoactivationItem {
                    kind: "file".into(),
                    identity: "   ".into(),
                    source_hint: "t".into(),
                },
            ],
        };
        let (u, s) = project_passive_coactivation(&mock, &snap, ".SddIA/vector_store/lancedb").unwrap();
        assert_eq!(u, 1);
        assert_eq!(s, 1);
    }

    #[test]
    fn coactivation_snapshot_from_receipts() {
        let state = json!({
            "telemetry_receipts": [{"capsule_id": "execute-process"}],
            "persist_ref": "docs/features/demo",
        });
        let snap = build_passive_coactivation_snapshot("exec-9", &state, &[]);
        assert!(snap.items.iter().any(|i| i.kind == "capsule"));
        assert!(snap.items.iter().any(|i| i.kind == "file"));
    }

    fn aut358_min_atom() -> MemoryAtom {
        MemoryAtom {
            id: "aut358-min".into(),
            atom_id: Some("aut358-min".into()),
            namespace: NS_NATIVE.to_string(),
            trust_tier: TrustTier::CoreSovereign,
            payload: json!({"k": "v"}),
            updated_at_unix_s: 1,
            domain: None,
            collection: Some(COLL_EPISODIC.to_string()),
            status: Some(STATUS_ACTIVE.to_string()),
            superseded_by: None,
        }
    }

    fn aut358_storage_ctx(err: &CognitiveMemoryError) -> &str {
        match err {
            CognitiveMemoryError::Storage(s) => s.as_str(),
            other => panic!("expected Storage, got {other:?}"),
        }
    }

    #[test]
    fn aut358_upsert_missing_capsule_maps_storage() {
        let td = tempfile::tempdir().unwrap();
        let port = CapsuleCognitiveMemoryPort::new(
            td.path().to_path_buf(),
            "lancedb-memory-adapter".into(),
        );
        let err = port
            .upsert_atom(UpsertAtomRequest {
                atom: aut358_min_atom(),
            })
            .unwrap_err();
        assert!(
            matches!(err, CognitiveMemoryError::Storage(_)),
            "expected Storage, got {err:?}"
        );
        assert!(
            !err.to_string().starts_with("injected fault"),
            "Display must not start with injected fault: {err}"
        );
    }

    #[test]
    fn aut358_upsert_exit_maps_storage_with_tool_message() {
        let body = json!({"error": "lance lock"});
        let err = map_upsert_capsule_exit(7, &body);
        assert!(matches!(err, CognitiveMemoryError::Storage(_)));
        let ctx = aut358_storage_ctx(&err);
        assert!(ctx.contains('7'), "missing exit_code in {ctx}");
        assert!(ctx.contains("lance lock"), "missing tool message in {ctx}");
        assert_ne!(ctx, "atoms.upsert capsule failed");
        assert!(!err.to_string().starts_with("injected fault"));
    }

    #[test]
    fn aut358_upsert_storage_sanitizes_absolute_host_path() {
        let invoke = map_upsert_invoke_err(
            "spawn failed at /tmp/da2-host and ~/da2-host".into(),
        );
        let invoke_ctx = aut358_storage_ctx(&invoke);
        assert!(invoke_ctx.contains("[path]"), "{invoke_ctx}");
        assert!(!invoke_ctx.contains("/tmp/da2-host"), "{invoke_ctx}");
        assert!(!invoke_ctx.contains("~/da2-host"), "{invoke_ctx}");
        assert!(!invoke_ctx.contains("/home/"), "{invoke_ctx}");

        let exit = map_upsert_capsule_exit(
            1,
            &json!({"error": "io /tmp/da2-host ~/da2-host"}),
        );
        let exit_ctx = aut358_storage_ctx(&exit);
        assert!(exit_ctx.contains("[path]"), "{exit_ctx}");
        assert!(!exit_ctx.contains("/tmp/da2-host"), "{exit_ctx}");
        assert!(!exit_ctx.contains("~/da2-host"), "{exit_ctx}");
        assert!(!exit_ctx.contains("/home/"), "{exit_ctx}");
    }

    #[test]
    fn aut358_upsert_storage_redacts_windows_and_secrets() {
        let exit = map_upsert_capsule_exit(
            2,
            &json!({"error": {"code": "IO", "message": "C:\\data\\store corrupt bearer sk-live-abc"}}),
        );
        let ctx = aut358_storage_ctx(&exit);
        assert!(!ctx.contains("C:\\"));
        assert!(!ctx.to_lowercase().contains("sk-live"));
        assert!(ctx.contains("[redacted]") || ctx.contains("corrupt"));
    }

    #[test]
    fn aut358_mock_fail_write_stays_injected_fault() {
        let mock = InMemoryMemoryMock::with_fault(FaultInjection { fail_write: true });
        let err = mock
            .upsert_atom(UpsertAtomRequest {
                atom: aut358_min_atom(),
            })
            .unwrap_err();
        assert!(
            matches!(err, CognitiveMemoryError::InjectedFault(_)),
            "expected InjectedFault, got {err:?}"
        );
    }
    #[test]
    fn aut367_snapshot_filters_dirty_phase_strings() {
        let snap = build_passive_coactivation_snapshot(
            "exec",
            &json!({"persist_ref": "  ./docs/fixes/aut-367/  "}),
            &[json!([
                "?? docs/fixes/x/",
                "- docs/a.md",
                "`docs/b.md`",
                "docs/c.md\nmás",
                "ver docs/d.md",
                ".SddIA/workspaces/bug-fix/u",
            ])],
        );
        let mut files: Vec<_> = snap
            .items
            .iter()
            .filter(|i| i.kind == "file")
            .map(|i| i.identity.as_str())
            .collect();
        files.sort_unstable();
        assert_eq!(
            files,
            [
                "docs/a.md",
                "docs/b.md",
                "docs/fixes/aut-367",
                "docs/fixes/x"
            ]
        );
    }

    #[test]
    fn aut367_coactivation_file_emits_source_uri() {
        let mock = InMemoryMemoryMock::new();
        let sk = ".SddIA/vector_store/lancedb";
        let snap = PassiveCoactivationSnapshot {
            execution_id: "ex".into(),
            items: vec![
                PassiveCoactivationItem {
                    kind: "file".into(),
                    identity: "docs/features/demo".into(),
                    source_hint: "t".into(),
                },
                PassiveCoactivationItem {
                    kind: "file".into(),
                    identity: "docs/c.md\nmás".into(),
                    source_hint: "t".into(),
                },
                PassiveCoactivationItem {
                    kind: "capsule".into(),
                    identity: "cap-a".into(),
                    source_hint: "t".into(),
                },
            ],
        };
        let (u, s) = project_passive_coactivation(&mock, &snap, sk).unwrap();
        assert_eq!((u, s), (2, 1));
        let file = mock
            .get_atom(GetAtomRequest {
                id: "capability:file:docs/features/demo".into(),
            })
            .unwrap();
        assert_eq!(
            file.payload.get("source_uri").and_then(|v| v.as_str()),
            Some("docs/features/demo")
        );
        let cap = mock
            .get_atom(GetAtomRequest {
                id: "capability:capsule:cap-a".into(),
            })
            .unwrap();
        assert!(cap.payload.get("source_uri").is_none());
    }

}
