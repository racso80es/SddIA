mod env_key;

use std::sync::Arc;

use gemini_http_embed::{GeminiHttpEmbedder, MODEL_ID as GEMINI_MODEL_ID};
use sddia_core::ports::embedding::{
    EmbeddingDiFactory, EmbeddingPort, EmbeddingProviderLayers, ENV_EMBEDDING_PROVIDER,
    PROVIDER_LOCAL_HASHING,
};
use sddia_core_memory::models::evolution_node::{EvolutionEvent, SpatialPolarity};
use sddia_core_memory::models::thought_node::ThoughtNode;
use sddia_core_memory::ports::{EvolutionStore, ThoughtGraphRepository};
use sddia_infrastructure_lancedb_evolution::{
    import_legacy_evolution_json, LanceDbEvolutionAdapter, TABLE_EVOLUTION,
};
use sddia_infrastructure_lancedb_preferences::{LanceDbPreferenceAdapter, TABLE_PREFERENCES};
use sddia_infrastructure_lancedb_thought::{LanceDbThoughtRepo, TABLE_THOUGHT};
use sddia_infrastructure_lancedb_atoms::{LanceDbAtomsAdapter, TABLE_MEMORY_ATOMS};
use env_key::{resolve_gemini_api_key, vault_embedding_provider_layers};
use sddia_core_memory::cognitive::contract::{
    DeleteAtomRequest, GetAtomRequest, HandshakeVersionRequest, MemoryAtom, QueryAtomsRequest,
    QueryBudget, UpsertAtomRequest,
};
use sddia_core_memory::cognitive::port::CognitiveMemoryPort;
use futures::TryStreamExt;
use lancedb::arrow::arrow_array::cast::AsArray;
use lancedb::arrow::arrow_array::types::UInt16Type;
use lancedb::arrow::arrow_array::RecordBatch;
use lancedb::query::ExecutableQuery;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use user_preference_core::{QuerySpec, UserPreference, UserPreferenceStore};

const ENTITY_ID: &str = "lancedb-memory-adapter";
const VECTOR_STORE_DEFAULT: &str = ".SddIA/vector_store";
const LANCEDB_SUBDIR: &str = "lancedb";
const WRITE_RETRY_ATTEMPTS: usize = 5;

pub fn emit_v2_json(
    success: bool,
    message: &str,
    result: Option<Value>,
    feedback: Option<&str>,
) -> Value {
    let mut body = json!({
        "meta": {
            "schemaVersion": "2.0",
            "entityKind": "tool",
            "entityId": ENTITY_ID,
        },
        "success": success,
        "message": message,
    });
    if let Some(r) = result {
        body["result"] = r;
    }
    if let Some(fb) = feedback {
        body["feedback"] = json!(fb);
        body["error"] = json!(fb);
    }
    body
}

fn request_inner(doc: &Value) -> &Value {
    doc.get("request").unwrap_or(doc)
}

fn required_str(req: &Value, key: &str) -> Result<String, String> {
    req.get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| format!("request.{key} obligatorio"))
}

fn load_cumulo(repo: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(repo.join("SddIA/core/cumulo.paths.json"))
        .map_err(|e| format!("cumulo.paths.json: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("cumulo JSON: {e}"))
}

fn resolve_lancedb_path(repo: &Path) -> Result<PathBuf, String> {
    let cfg = load_cumulo(repo)?;
    if let Some(lance_rel) = cfg
        .pointer("/paths/lancedbStore")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Ok(repo.join(lance_rel.trim_start_matches("./")));
    }
    let vs = cfg
        .pointer("/paths/vectorStore")
        .and_then(|v| v.as_str())
        .unwrap_or(VECTOR_STORE_DEFAULT);
    let vs_rel = vs.trim().trim_start_matches("./");
    Ok(repo.join(vs_rel).join(LANCEDB_SUBDIR))
}

fn is_absolute_host_path(raw: &str) -> bool {
    let p = Path::new(raw);
    if p.is_absolute() || raw.starts_with('/') {
        return true;
    }
    let bytes = raw.as_bytes();
    bytes.len() >= 3 && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// Resuelve `legacy_json_rel` relativo al cúmulo (L-PATH). Default: `{vectorStore}/evolution`.
fn resolve_legacy_json_rel(repo: &Path, req: &Value) -> Result<(String, PathBuf), String> {
    if let Some(raw) = req
        .get("legacy_json_rel")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if is_absolute_host_path(raw) {
            return Err("legacy_json_rel debe ser relativa al cúmulo (sin rutas absolutas de host)".into());
        }
        let rel = raw.trim_start_matches("./").to_string();
        return Ok((rel.clone(), repo.join(&rel)));
    }
    let cfg = load_cumulo(repo)?;
    let vs = cfg
        .pointer("/paths/vectorStore")
        .and_then(|v| v.as_str())
        .unwrap_or(VECTOR_STORE_DEFAULT);
    let vs_rel = vs.trim().trim_start_matches("./").trim_end_matches('/');
    let rel = format!("{vs_rel}/evolution");
    Ok((rel.clone(), repo.join(&rel)))
}

fn is_transient_lance_err(msg: &str) -> bool {
    let lower = msg.to_ascii_lowercase();
    lower.contains("commit conflict")
        || lower.contains("already exists")
        || lower.contains("retry")
        || lower.contains("lock")
        || lower.contains("temporarily unavailable")
}

fn ollama_embedding_enabled() -> bool {
    std::env::var("SDDIA_EMBEDDING_OLLAMA")
        .ok()
        .map(|v| v.trim() == "1")
        .unwrap_or(false)
}

pub fn resolve_embedding_port(repo: &Path) -> Result<Arc<dyn EmbeddingPort>, String> {
    let (instance, global) = vault_embedding_provider_layers(repo);
    let layers = EmbeddingProviderLayers {
        so: std::env::var(ENV_EMBEDDING_PROVIDER)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        instance,
        global,
        binding: None,
    };
    let id = EmbeddingDiFactory::select_embedding_provider_id(&layers).map_err(|e| e.to_string())?;
    let mut factory = EmbeddingDiFactory::new();
    let trimmed = id.trim();
    match trimmed {
        GEMINI_MODEL_ID => {
            let key = resolve_gemini_api_key(repo)
                .ok_or_else(|| "GEMINI_API_KEY ausente".to_string())?;
            let key_for_builder = key.clone();
            factory.register_builder(GEMINI_MODEL_ID, Box::new(move || {
                let embedder = GeminiHttpEmbedder::with_api_key(key_for_builder.clone())?;
                Ok(Arc::new(embedder) as Arc<dyn EmbeddingPort>)
            }));
        }
        PROVIDER_LOCAL_HASHING => factory.register_local_hashing(),
        "ollama" if ollama_embedding_enabled() => {
            return Err("ollama embedding builder not registered in this build".into());
        }
        other => {
            return Err(format!(
                "embedding provider unresolved or unsupported: {other}"
            ));
        }
    }
    factory.resolve_selected(trimmed).map_err(|e| e.to_string())
}

fn lance_table_present(repo: &Path, table: &str) -> Result<bool, String> {
    let root = resolve_lancedb_path(repo)?;
    Ok(root.join(format!("{table}.lance")).is_dir())
}

fn with_lancedb_retry<T, E: ToString>(mut op: impl FnMut() -> Result<T, E>) -> Result<T, String> {
    let mut attempt = 0usize;
    loop {
        match op() {
            Ok(v) => return Ok(v),
            Err(e) => {
                let msg = e.to_string();
                attempt += 1;
                if attempt >= WRITE_RETRY_ATTEMPTS || !is_transient_lance_err(&msg) {
                    return Err(msg);
                }
                thread::sleep(Duration::from_millis((25 * attempt) as u64));
            }
        }
    }
}

fn parse_polarity(raw: &str) -> Result<SpatialPolarity, String> {
    match raw {
        "EfficientSymmetry" => Ok(SpatialPolarity::EfficientSymmetry),
        "StructuralFracture" => Ok(SpatialPolarity::StructuralFracture),
        other => Err(format!("polarity desconocida: {other}")),
    }
}


fn ingest_descriptor_json(embedder: &Arc<dyn EmbeddingPort>) -> (String, usize) {
    let desc = embedder.descriptor();
    (desc.model, desc.dim)
}

static STATUS_RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn status_rt() -> &'static tokio::runtime::Runtime {
    STATUS_RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("embedding_status tokio runtime")
    })
}

fn stamp_row(table: &str, present: bool, row_count: u64, model: Option<String>, dim: Option<u32>, homogeneous: bool) -> Value {
    json!({
        "table": table,
        "present": present,
        "row_count": row_count,
        "embedding_model": model,
        "embedding_dim": dim,
        "embedding_homogeneous": homogeneous,
    })
}

fn scan_table_embedding_status(store: &Path, table: &str) -> Result<Value, String> {
    let table_dir = store.join(format!("{table}.lance"));
    if !table_dir.is_dir() {
        return Ok(stamp_row(table, false, 0, None, None, true));
    }
    let uri = store
        .to_str()
        .ok_or_else(|| "lancedb path is not utf-8".to_string())?;
    status_rt().block_on(async {
        let db = lancedb::connect(uri)
            .execute()
            .await
            .map_err(|e| e.to_string())?;
        let tbl = db
            .open_table(table)
            .execute()
            .await
            .map_err(|e| e.to_string())?;
        let n = tbl.count_rows(None).await.map_err(|e| e.to_string())? as u64;
        if n == 0 {
            return Ok(stamp_row(table, true, 0, None, None, true));
        }
        let stream = tbl.query().execute().await.map_err(|e| e.to_string())?;
        let batches: Vec<RecordBatch> = stream.try_collect().await.map_err(|e| e.to_string())?;
        let mut first_model: Option<String> = None;
        let mut first_dim: Option<u32> = None;
        let mut homogeneous = true;
        let mut seen = 0u64;
        for batch in &batches {
            let model_col = batch
                .column_by_name("embedding_model")
                .ok_or_else(|| "missing embedding_model".to_string())?
                .as_string::<i32>();
            let dim_col = batch
                .column_by_name("embedding_dim")
                .ok_or_else(|| "missing embedding_dim".to_string())?
                .as_primitive::<UInt16Type>();
            for i in 0..batch.num_rows() {
                let model = model_col.value(i).to_string();
                let dim = dim_col.value(i) as u32;
                if seen == 0 {
                    first_model = Some(model);
                    first_dim = Some(dim);
                } else if first_model.as_deref() != Some(model.as_str()) || first_dim != Some(dim) {
                    homogeneous = false;
                }
                seen += 1;
            }
        }
        Ok(stamp_row(table, true, n, first_model, first_dim, homogeneous))
    })
}

fn op_store_embedding_status(repo: &Path, _req: &Value) -> Result<Value, String> {
    let store = resolve_lancedb_path(repo)?;
    if !store.is_dir() {
        return Ok(json!({ "tables": [] }));
    }
    let tables = [
        TABLE_EVOLUTION,
        TABLE_MEMORY_ATOMS,
        TABLE_THOUGHT,
        TABLE_PREFERENCES,
    ];
    let mut out = Vec::new();
    for table in tables {
        out.push(scan_table_embedding_status(&store, table)?);
    }
    Ok(json!({ "tables": out }))
}

fn evolution_get_by_id(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let record_id = required_str(req, "record_id")?;
    let uri = resolve_lancedb_path(repo)?;
    let adapter =
        LanceDbEvolutionAdapter::open_with_embedder(&uri, embedder).map_err(|e| e.to_string())?;
    let found = adapter
        .get_event_by_id(&record_id)
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "found": found.is_some(),
        "record_id": record_id,
        "table": TABLE_EVOLUTION,
    }))
}

fn evolution_store(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let ev = req.get("event").unwrap_or(req);
    let id = required_str(ev, "id")?;
    let polarity = parse_polarity(&required_str(ev, "polarity")?)?;
    let payload = required_str(ev, "payload")?;
    let operational_metadata = ev
        .get("operational_metadata")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let event = EvolutionEvent {
        id: id.clone(),
        polarity,
        payload,
        operational_metadata,
        embedding: None,
    };
    let uri = resolve_lancedb_path(repo)?;
    let adapter =
        LanceDbEvolutionAdapter::open_with_embedder(&uri, embedder).map_err(|e| e.to_string())?;
    with_lancedb_retry(|| adapter.store_event(event.clone()))?;
    Ok(json!({
        "stored": true,
        "record_id": id,
        "store_backend": "lancedb",
        "table": TABLE_EVOLUTION,
    }))
}

fn evolution_ingest_telemetry(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let record_id = required_str(req, "record_id")?;
    let polarity_raw = required_str(req, "polarity")?;
    let polarity = parse_polarity(&polarity_raw)?;
    let payload = required_str(req, "payload")?;
    let operational_metadata = req
        .get("operational_metadata")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let uri = resolve_lancedb_path(repo)?;
    let adapter =
        LanceDbEvolutionAdapter::open_with_embedder(&uri, embedder.clone()).map_err(|e| e.to_string())?;
    if adapter
        .get_event_by_id(&record_id)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        let (embedding_model, embedding_dim) = ingest_descriptor_json(&embedder);
        return Ok(json!({
            "skipped": "already_indexed",
            "record_id": record_id,
            "store_backend": "lancedb",
            "table": TABLE_EVOLUTION,
            "embedding_model": embedding_model,
            "embedding_dim": embedding_dim,
        }));
    }

    let event = EvolutionEvent {
        id: record_id.clone(),
        polarity,
        payload,
        operational_metadata,
        embedding: None,
    };
    with_lancedb_retry(|| adapter.store_event(event.clone()))?;
    let (embedding_model, embedding_dim) = ingest_descriptor_json(&embedder);
    Ok(json!({
        "record_id": record_id,
        "store_backend": "lancedb",
        "table": TABLE_EVOLUTION,
        "embedding_model": embedding_model,
        "embedding_dim": embedding_dim,
    }))
}

fn resolve_compact_table(req: &Value) -> Result<&'static str, String> {
    match req.get("table") {
        None | Some(Value::Null) => Ok(TABLE_EVOLUTION),
        Some(Value::String(s)) => match s.trim() {
            "" => Ok(TABLE_EVOLUTION),
            "evolution" => Ok(TABLE_EVOLUTION),
            "memory_atoms" => Ok(TABLE_MEMORY_ATOMS),
            "thought_graph_collection" => Ok(TABLE_THOUGHT),
            "preferences" | "user_preferences" => Ok(TABLE_PREFERENCES),
            "all" => Ok("all"),
            other => Err(format!(
                "table desconocida: '{other}' (admitidas: evolution|memory_atoms|thought_graph_collection|preferences|user_preferences|all)"
            )),
        },
        Some(_) => Err("table debe ser string".into()),
    }
}

fn compact_evolution_table(repo: &Path) -> Result<Value, String> {
    let uri = resolve_lancedb_path(repo)?;
    let adapter = LanceDbEvolutionAdapter::open_maintenance(&uri).map_err(|e| e.to_string())?;
    let report = with_lancedb_retry(|| adapter.compact_versions())?;
    Ok(json!({
        "table": report.table,
        "compacted": report.compacted,
    }))
}

fn compact_atoms_table(repo: &Path) -> Result<Value, String> {
    let uri = resolve_lancedb_path(repo)?;
    let adapter = LanceDbAtomsAdapter::open_maintenance(&uri).map_err(|e| e.to_string())?;
    let report = with_lancedb_retry(|| adapter.compact_versions().map_err(|e| e.to_string()))?;
    Ok(json!({
        "table": report.table,
        "compacted": report.compacted,
    }))
}

fn compact_thought_table(repo: &Path) -> Result<Value, String> {
    let uri = resolve_lancedb_path(repo)?;
    let store = LanceDbThoughtRepo::open_maintenance(&uri).map_err(|e| e.to_string())?;
    let report = with_lancedb_retry(|| store.compact_versions())?;
    Ok(json!({
        "table": report.table,
        "compacted": report.compacted,
    }))
}

fn compact_preferences_table(repo: &Path) -> Result<Value, String> {
    let uri = resolve_lancedb_path(repo)?;
    let adapter = LanceDbPreferenceAdapter::open_maintenance(&uri).map_err(|e| e.to_string())?;
    let report = with_lancedb_retry(|| adapter.compact_versions())?;
    Ok(json!({
        "table": report.table,
        "compacted": report.compacted,
    }))
}

fn evolution_compact_versions(repo: &Path, req: &Value) -> Result<Value, String> {
    let table = resolve_compact_table(req)?;
    if table == "all" {
        let evolution = compact_evolution_table(repo)?;
        let atoms = compact_atoms_table(repo)?;
        let thought = compact_thought_table(repo)?;
        let preferences = compact_preferences_table(repo)?;
        return Ok(json!({
            "operation": "evolution.compact_versions",
            "table": "all",
            "compacted": true,
            "tables": [evolution, atoms, thought, preferences],
        }));
    }
    let one = match table {
        TABLE_EVOLUTION => compact_evolution_table(repo)?,
        TABLE_MEMORY_ATOMS => compact_atoms_table(repo)?,
        TABLE_THOUGHT => compact_thought_table(repo)?,
        TABLE_PREFERENCES => compact_preferences_table(repo)?,
        other => return Err(format!("table desconocida: '{other}'")),
    };
    Ok(json!({
        "table": one["table"],
        "operation": "evolution.compact_versions",
        "compacted": one["compacted"],
    }))
}

fn evolution_import_legacy(
    repo: &Path,
    req: &Value,
    embedder: Arc<dyn EmbeddingPort>,
) -> Result<Value, String> {
    let (legacy_json_rel, src_dir) = resolve_legacy_json_rel(repo, req)?;
    let uri = resolve_lancedb_path(repo)?;
    let adapter =
        LanceDbEvolutionAdapter::open_with_embedder(&uri, embedder).map_err(|e| e.to_string())?;
    let report =
        with_lancedb_retry(|| import_legacy_evolution_json(&src_dir, &adapter))?;
    Ok(json!({
        "table": TABLE_EVOLUTION,
        "operation": "evolution.import_legacy",
        "legacy_json_rel": legacy_json_rel,
        "imported_count": report.imported_count,
        "skipped_count": report.skipped_count,
        "source_retained": true,
    }))
}

fn preferences_put_revision(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let rev_val = req
        .get("revision")
        .ok_or_else(|| "request.revision obligatorio".to_string())?;
    let pref: UserPreference =
        serde_json::from_value(rev_val.clone()).map_err(|e| format!("revision inválida: {e}"))?;
    let uri = resolve_lancedb_path(repo)?;
    let adapter =
        LanceDbPreferenceAdapter::open_with_embedder(&uri, embedder).map_err(|e| e.to_string())?;
    let stored = with_lancedb_retry(|| UserPreferenceStore::put_revision(&adapter, pref.clone()))?;
    Ok(json!({
        "stored": true,
        "preference_id": stored.preference_id,
        "revision_id": stored.revision_id,
        "table": TABLE_PREFERENCES,
    }))
}

fn preferences_purge(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let preference_id = required_str(req, "preference_id")?;
    let uri = resolve_lancedb_path(repo)?;
    let adapter =
        LanceDbPreferenceAdapter::open_with_embedder(&uri, embedder).map_err(|e| e.to_string())?;
    with_lancedb_retry(|| UserPreferenceStore::purge_preference(&adapter, &preference_id))?;
    Ok(json!({
        "purged": true,
        "preference_id": preference_id,
        "table": TABLE_PREFERENCES,
    }))
}

fn preferences_query_context(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let spec_val = req.get("spec").cloned().unwrap_or_else(|| json!({}));
    let spec: QuerySpec =
        serde_json::from_value(spec_val).map_err(|e| format!("spec inválido: {e}"))?;
    let uri = resolve_lancedb_path(repo)?;
    let adapter =
        LanceDbPreferenceAdapter::open_with_embedder(&uri, embedder).map_err(|e| e.to_string())?;
    let block = UserPreferenceStore::query_context_block(&adapter, &spec).map_err(|e| e.to_string())?;
    Ok(json!({
        "context_block": block,
        "table": TABLE_PREFERENCES,
    }))
}

fn thought_search(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let query = required_str(req, "query_text")?;
    let limit = req.get("limit").and_then(|v| v.as_u64()).unwrap_or(5) as usize;
    let embedding = embedder.embed_text(&query).map_err(|e| e.to_string())?;
    let uri = resolve_lancedb_path(repo)?;
    let store =
        LanceDbThoughtRepo::open_with_embedder(&uri, embedder).map_err(|e| e.to_string())?;
    let hits = store
        .search_similar_thoughts(&embedding, limit)
        .map_err(|e| e.to_string())?;
    let memories: Vec<Value> = hits
        .into_iter()
        .map(|t| {
            json!({
                "node_id": t.node_id,
                "content": t.content,
                "metadata": t.metadata,
            })
        })
        .collect();
    Ok(json!({ "memories": memories }))
}

fn atoms_open(repo: &Path, embedder: Arc<dyn EmbeddingPort>) -> Result<LanceDbAtomsAdapter, String> {
    let uri = resolve_lancedb_path(repo)?;
    LanceDbAtomsAdapter::open_with_embedder(&uri, embedder).map_err(|e| e.to_string())
}

fn atoms_handshake(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let adapter = atoms_open(repo, embedder)?;
    let requested_range = required_str(req, "requested_range")?;
    let result = adapter
        .handshake_version(HandshakeVersionRequest { requested_range })
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "contract": result.contract,
        "contract_version": result.contract_version,
        "compatible": result.compatible,
        "table": TABLE_MEMORY_ATOMS,
    }))
}

fn atoms_upsert(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let atom_val = req.get("atom").ok_or_else(|| "request.atom obligatorio".to_string())?;
    let atom: MemoryAtom =
        serde_json::from_value(atom_val.clone()).map_err(|e| format!("atom inválido: {e}"))?;
    let adapter = atoms_open(repo, embedder)?;
    let stored = with_lancedb_retry(|| {
        adapter
            .upsert_atom(UpsertAtomRequest {
                atom: atom.clone(),
            })
            .map_err(|e| e.to_string())
    })?;
    Ok(json!({
        "id": stored.id,
        "atom_id": stored.atom_id,
        "previous_id": stored.previous_id,
        "table": TABLE_MEMORY_ATOMS,
    }))
}

fn atoms_get(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let id = required_str(req, "id")?;
    let adapter = atoms_open(repo, embedder)?;
    let atom = adapter
        .get_atom(GetAtomRequest { id: id.clone() })
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "found": true,
        "id": id,
        "atom": atom,
        "table": TABLE_MEMORY_ATOMS,
    }))
}

fn atoms_query(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let budget_val = req
        .get("budget")
        .ok_or_else(|| "request.budget obligatorio".to_string())?;
    let budget: QueryBudget =
        serde_json::from_value(budget_val.clone()).map_err(|e| format!("budget inválido: {e}"))?;
    let query_text = req
        .get("query_text")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let query_embedding = req
        .get("query_embedding")
        .and_then(|v| serde_json::from_value(v.clone()).ok());
    let adapter = atoms_open(repo, embedder)?;
    let result = adapter
        .query_atoms(QueryAtomsRequest {
            budget,
            query_text,
            query_embedding,
        })
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "atoms": result.atoms,
        "table": TABLE_MEMORY_ATOMS,
    }))
}

fn atoms_delete(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let id = required_str(req, "id")?;
    let adapter = atoms_open(repo, embedder)?;
    with_lancedb_retry(|| {
        adapter
            .delete_atom(DeleteAtomRequest { id: id.clone() })
            .map_err(|e| e.to_string())
    })?;
    Ok(json!({
        "deleted": true,
        "id": id,
        "table": TABLE_MEMORY_ATOMS,
    }))
}

fn thought_store(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let content = required_str(req, "content")?;
    let parent_id = req
        .get("parent_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let metadata = req
        .get("metadata")
        .cloned()
        .unwrap_or_else(|| json!({"status": "ACTIVE"}));
    let thought = ThoughtNode::new(parent_id, content, metadata, None);
    let node_id = thought.node_id.clone();
    let uri = resolve_lancedb_path(repo)?;
    let store =
        LanceDbThoughtRepo::open_with_embedder(&uri, embedder).map_err(|e| e.to_string())?;
    with_lancedb_retry(|| store.store_thought(thought.clone()))?;
    Ok(json!({ "node_id": node_id, "persisted": true }))
}

fn resolve_reindex_table(req: &Value) -> Result<&'static str, String> {
    match req.get("table") {
        Some(Value::String(s)) => match s.trim() {
            "evolution" => Ok(TABLE_EVOLUTION),
            "memory_atoms" => Ok(TABLE_MEMORY_ATOMS),
            "thought_graph_collection" => Ok(TABLE_THOUGHT),
            "preferences" | "user_preferences" => Ok(TABLE_PREFERENCES),
            "all" => Ok("all"),
            other => Err(format!("table desconocida: '{other}'")),
        },
        None | Some(Value::Null) => Err("request.table obligatorio para reindex".into()),
        Some(_) => Err("table debe ser string".into()),
    }
}

fn reindex_one_table(
    repo: &Path,
    table: &str,
    dry_run: bool,
    embedder: Arc<dyn EmbeddingPort>,
) -> Result<Value, String> {
    if !lance_table_present(repo, table)? {
        return Ok(json!({
            "operation": "reindex",
            "table": table,
            "dry_run": dry_run,
            "reindexed_count": 0,
            "skipped_homogeneous": 0,
            "skipped": true,
            "compacted": false,
        }));
    }
    let uri = resolve_lancedb_path(repo)?;
    let (reindexed_count, skipped_homogeneous, compacted) = match table {
        TABLE_EVOLUTION => {
            let adapter = LanceDbEvolutionAdapter::open_with_embedder(&uri, embedder.clone())
                .map_err(|e| e.to_string())?;
            let report = adapter.reindex_embeddings(dry_run).map_err(|e| e.to_string())?;
            let compacted = if !dry_run {
                adapter.compact_versions().map_err(|e| e.to_string())?;
                true
            } else {
                false
            };
            (report.reindexed_count, report.skipped_homogeneous, compacted)
        }
        TABLE_MEMORY_ATOMS => {
            let adapter =
                LanceDbAtomsAdapter::open_with_embedder(&uri, embedder.clone()).map_err(|e| e.to_string())?;
            let report = adapter.reindex_embeddings(dry_run).map_err(|e| e.to_string())?;
            let compacted = if !dry_run {
                adapter.compact_versions().map_err(|e| e.to_string())?;
                true
            } else {
                false
            };
            (report.reindexed_count, report.skipped_homogeneous, compacted)
        }
        TABLE_THOUGHT => {
            let store = LanceDbThoughtRepo::open_with_embedder(&uri, embedder.clone())
                .map_err(|e| e.to_string())?;
            let report = store.reindex_embeddings(dry_run).map_err(|e| e.to_string())?;
            let compacted = if !dry_run {
                store.compact_versions().map_err(|e| e.to_string())?;
                true
            } else {
                false
            };
            (report.reindexed_count, report.skipped_homogeneous, compacted)
        }
        TABLE_PREFERENCES => {
            let adapter = LanceDbPreferenceAdapter::open_with_embedder(&uri, embedder.clone())
                .map_err(|e| e.to_string())?;
            let report = adapter.reindex_embeddings(dry_run).map_err(|e| e.to_string())?;
            let compacted = if !dry_run {
                adapter.compact_versions().map_err(|e| e.to_string())?;
                true
            } else {
                false
            };
            (report.reindexed_count, report.skipped_homogeneous, compacted)
        }
        other => return Err(format!("table no soportada: {other}")),
    };
    Ok(json!({
        "operation": "reindex",
        "table": table,
        "dry_run": dry_run,
        "reindexed_count": reindexed_count,
        "skipped_homogeneous": skipped_homogeneous,
        "compacted": compacted,
    }))
}

fn op_reindex(repo: &Path, req: &Value, embedder: Arc<dyn EmbeddingPort>) -> Result<Value, String> {
    let dry_run = req.get("dry_run").and_then(|v| v.as_bool()).unwrap_or(false);
    let table = resolve_reindex_table(req)?;
    if table == "all" {
        let tables = [
            TABLE_EVOLUTION,
            TABLE_MEMORY_ATOMS,
            TABLE_THOUGHT,
            TABLE_PREFERENCES,
        ];
        let mut out = Vec::new();
        for t in tables {
            out.push(reindex_one_table(repo, t, dry_run, embedder.clone())?);
        }
        return Ok(json!({
            "operation": "reindex",
            "table": "all",
            "dry_run": dry_run,
            "tables": out,
        }));
    }
    reindex_one_table(repo, table, dry_run, embedder)
}

pub fn run(doc: &Value) -> Result<Value, String> {
    let req = request_inner(doc);
    let op = required_str(req, "operation")?;
    let repo_s = required_str(req, "repository_path")?;
    let repo = PathBuf::from(repo_s);
    if op.as_str() == "store.embedding_status" {
        return op_store_embedding_status(&repo, req);
    }
    if op.as_str() == "evolution.compact_versions" {
        return evolution_compact_versions(&repo, req);
    }
    let embedder = resolve_embedding_port(&repo)?;
    match op.as_str() {
        "evolution.get_by_id" => evolution_get_by_id(&repo, req, embedder),
        "evolution.store" => evolution_store(&repo, req, embedder),
        "evolution.ingest_telemetry" => evolution_ingest_telemetry(&repo, req, embedder),
        "evolution.import_legacy" => evolution_import_legacy(&repo, req, embedder),
        "preferences.put_revision" => preferences_put_revision(&repo, req, embedder),
        "preferences.purge" => preferences_purge(&repo, req, embedder),
        "preferences.query_context" => preferences_query_context(&repo, req, embedder),
        "thought.search" => thought_search(&repo, req, embedder),
        "thought.store" => thought_store(&repo, req, embedder),
        "atoms.handshake_version" => atoms_handshake(&repo, req, embedder),
        "atoms.upsert" => atoms_upsert(&repo, req, embedder),
        "atoms.get" => atoms_get(&repo, req, embedder),
        "atoms.query" => atoms_query(&repo, req, embedder),
        "atoms.delete" => atoms_delete(&repo, req, embedder),
        "reindex" => op_reindex(&repo, req, embedder),
        other => Err(format!("operation desconocida: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_core_memory::cognitive::contract::{
        GetAtomRequest, MemoryAtom, TrustTier, UpsertAtomRequest,
    };
    use sddia_core_memory::cognitive::port::CognitiveMemoryPort;
    use sddia_core_memory::embedding::{EmbeddingDescriptor, EmbeddingError, EmbeddingPort};
    use sddia_core_memory::EMBEDDING_DIM;
    use sddia_core_memory::services::inference_binding::LocalHashingEmbedder;
    use sddia_core_memory::models::evolution_node::{EvolutionEvent, SpatialPolarity};
    use std::sync::{Arc, Mutex, OnceLock};
    use tempfile::tempdir;
    use user_preference_core::{PreferenceAuthority, PreferenceStatus, ScopeType, UserPreferenceStore};


    static SAT_ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

    fn sat_env_guard() -> std::sync::MutexGuard<'static, ()> {
        SAT_ENV_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    struct ReindexTargetStub {
        desc: EmbeddingDescriptor,
    }

    impl EmbeddingPort for ReindexTargetStub {
        fn embed_text(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
            LocalHashingEmbedder.embed_text(text)
        }

        fn descriptor(&self) -> EmbeddingDescriptor {
            self.desc.clone()
        }
    }

    fn reindex_target_port() -> Arc<dyn EmbeddingPort> {
        Arc::new(ReindexTargetStub {
            desc: EmbeddingDescriptor {
                provider: "test".into(),
                model: "gemini-embedding-001".into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        })
    }

    fn fixture_repo() -> tempfile::TempDir {
        let dir = tempdir().unwrap();
        let repo = dir.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"vectorStore":".SddIA/vector_store/","lancedbStore":".SddIA/vector_store/lancedb/"}}"#,
        )
        .unwrap();
        std::env::set_var(ENV_EMBEDDING_PROVIDER, PROVIDER_LOCAL_HASHING);
        dir
    }

    #[test]
    fn required_operation_rejects_empty() {
        let _sat = sat_env_guard();
        let req = json!({"operation": "  "});
        assert!(required_str(&req, "operation").is_err());
    }

    #[test]
    fn evolution_ingest_telemetry_is_idempotent() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let req = json!({
            "operation": "evolution.ingest_telemetry",
            "repository_path": dir.path().display().to_string(),
            "record_id": "stim-1234",
            "polarity": "EfficientSymmetry",
            "payload": "{\"entity_id\":\"feature\"}",
            "operational_metadata": {"success": true}
        });
        let first = run(&req).unwrap();
        assert_eq!(first["record_id"], "stim-1234");
        assert!(first.get("skipped").is_none());
        assert_eq!(first["embedding_model"], "sddia-local-hashing-v1");
        assert_eq!(first["embedding_dim"], EMBEDDING_DIM);

        let second = run(&req).unwrap();
        assert_eq!(second["skipped"], "already_indexed");
        assert_eq!(second["embedding_model"], "sddia-local-hashing-v1");
        assert_eq!(second["embedding_dim"], EMBEDDING_DIM);
    }

    #[test]
    fn ac2_embedding_status_absent_store_empty_tables() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let out = run(&json!({
            "operation": "store.embedding_status",
            "repository_path": dir.path().display().to_string(),
        }))
        .unwrap();
        assert!(out["tables"].as_array().unwrap().is_empty());
    }

    #[test]
    fn ac2_embedding_status_empty_table_null_stamps() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        run(&json!({
            "operation": "evolution.compact_versions",
            "repository_path": &repo_s,
            "table": "evolution"
        }))
        .unwrap();
        let out = run(&json!({
            "operation": "store.embedding_status",
            "repository_path": &repo_s,
        }))
        .unwrap();
        let tables = out["tables"].as_array().unwrap();
        let evo = tables.iter().find(|t| t["table"] == TABLE_EVOLUTION).expect("evolution");
        assert_eq!(evo["present"], true);
        assert_eq!(evo["row_count"], 0);
        assert!(evo["embedding_model"].is_null());
        assert!(evo["embedding_dim"].is_null());
        assert_eq!(evo["embedding_homogeneous"], true);
    }

    #[test]
    fn ac2_embedding_status_homogeneous_reports_stamp() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        run(&json!({
            "operation": "evolution.store",
            "repository_path": &repo_s,
            "event": {
                "id": "evt-stamp",
                "polarity": "EfficientSymmetry",
                "payload": "stamp-row",
                "operational_metadata": {}
            }
        }))
        .unwrap();
        let out = run(&json!({
            "operation": "store.embedding_status",
            "repository_path": &repo_s,
        }))
        .unwrap();
        let tables = out["tables"].as_array().unwrap();
        let evo = tables.iter().find(|t| t["table"] == TABLE_EVOLUTION).expect("evolution");
        assert_eq!(evo["present"], true);
        assert_eq!(evo["row_count"], 1);
        assert_eq!(evo["embedding_model"], "sddia-local-hashing-v1");
        assert_eq!(evo["embedding_dim"], EMBEDDING_DIM);
        assert_eq!(evo["embedding_homogeneous"], true);
        let raw = serde_json::to_string(&out).unwrap();
        assert!(!raw.contains("/home/"));
    }

    #[test]
    fn evolution_compact_versions_op_is_idempotent() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        let store = run(&json!({
            "operation": "evolution.store",
            "repository_path": &repo_s,
            "event": {
                "id": "evt-sat-compact",
                "polarity": "EfficientSymmetry",
                "payload": "sat-compact",
                "operational_metadata": {}
            }
        }))
        .unwrap();
        assert_eq!(store["stored"], true);

        let first = run(&json!({
            "operation": "evolution.compact_versions",
            "repository_path": &repo_s
        }))
        .unwrap();
        assert_eq!(first["table"], TABLE_EVOLUTION);
        assert_eq!(first["compacted"], true);

        let second = run(&json!({
            "operation": "evolution.compact_versions",
            "repository_path": &repo_s
        }))
        .unwrap();
        assert_eq!(second["compacted"], true);
    }

    #[test]
    fn aut334_satellite_dispatches_table_memory_atoms() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        let upserted = run(&json!({
            "operation": "atoms.upsert",
            "repository_path": &repo_s,
            "atom": {
                "id": "a-aut334",
                "atom_id": "aid-aut334",
                "namespace": "ns",
                "trust_tier": "user_verified",
                "payload": {"v": 1},
                "updated_at_unix_s": 1,
                "domain": "dom",
                "collection": "col"
            }
        }))
        .unwrap();
        assert_eq!(upserted["table"], TABLE_MEMORY_ATOMS);

        let compact = run(&json!({
            "operation": "evolution.compact_versions",
            "repository_path": &repo_s,
            "table": "memory_atoms"
        }))
        .unwrap();
        assert_eq!(compact["table"], TABLE_MEMORY_ATOMS);
        assert_eq!(compact["compacted"], true);
        assert_eq!(compact["operation"], "evolution.compact_versions");
    }

    #[test]
    fn aut334_satellite_dispatches_table_invalid_fails_closed() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        let err = run(&json!({
            "operation": "evolution.compact_versions",
            "repository_path": &repo_s,
            "table": "nope"
        }));
        assert!(err.is_err(), "{err:?}");
        let msg = err.unwrap_err();
        assert!(msg.contains("table desconocida"), "{msg}");
    }

    #[test]
    fn aut334_satellite_dispatches_table_all() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        let compact = run(&json!({
            "operation": "evolution.compact_versions",
            "repository_path": &repo_s,
            "table": "all"
        }))
        .unwrap();
        assert_eq!(compact["table"], "all");
        assert_eq!(compact["compacted"], true);
        let tables = compact["tables"].as_array().expect("tables");
        assert_eq!(tables.len(), 4);
        assert_eq!(tables[0]["table"], TABLE_EVOLUTION);
        assert_eq!(tables[1]["table"], TABLE_MEMORY_ATOMS);
        assert_eq!(tables[2]["table"], TABLE_THOUGHT);
        assert_eq!(tables[3]["table"], TABLE_PREFERENCES);
        for row in tables {
            assert_eq!(row["compacted"], true);
        }
    }

    #[test]
    fn aut334_satellite_omitted_table_defaults_evolution() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        let compact = run(&json!({
            "operation": "evolution.compact_versions",
            "repository_path": &repo_s
        }))
        .unwrap();
        assert_eq!(compact["table"], TABLE_EVOLUTION);
        assert_eq!(compact["compacted"], true);
    }

    #[test]
    fn evolution_import_legacy_retains_json_and_rejects_absolute() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo = dir.path();
        let repo_s = repo.display().to_string();
        let json_dir = repo.join(".SddIA/vector_store/evolution");
        fs::create_dir_all(&json_dir).unwrap();
        let fixture_name = "legacy-sat-1.json";
        assert!(fixture_name.len() <= 128);
        let fixture_path = json_dir.join(fixture_name);
        let body = json!({
            "id": "legacy-sat-1",
            "polarity": "EfficientSymmetry",
            "payload": "from-json",
            "operational_metadata": {"src": "json"},
            "embedding": null
        });
        let original = serde_json::to_string(&body).unwrap();
        fs::write(&fixture_path, &original).unwrap();

        let imported = run(&json!({
            "operation": "evolution.import_legacy",
            "repository_path": &repo_s
        }))
        .unwrap();
        assert_eq!(imported["table"], TABLE_EVOLUTION);
        assert_eq!(imported["imported_count"], 1);
        assert_eq!(imported["skipped_count"], 0);
        assert_eq!(imported["source_retained"], true);
        let rel = imported["legacy_json_rel"].as_str().unwrap();
        assert!(!Path::new(rel).is_absolute());
        assert!(!rel.starts_with('/'));
        assert_eq!(fs::read_to_string(&fixture_path).unwrap(), original);

        let abs_err = run(&json!({
            "operation": "evolution.import_legacy",
            "repository_path": &repo_s,
            "legacy_json_rel": "/tmp/absolute-legacy"
        }));
        assert!(abs_err.is_err());
    }

    #[test]
    fn preferences_roundtrip_put_query_and_purge() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        let pref = UserPreference {
            preference_id: String::new(),
            revision_id: String::new(),
            subject_kind: "person".into(),
            subject_key: "hash-test".into(),
            predicate: "priority".into(),
            value: json!({"level": "max"}),
            scope_type: ScopeType::Channel,
            scope_id: Some("email".into()),
            status: PreferenceStatus::Active,
            authority: PreferenceAuthority::ExplicitUser,
            sensitivity: "personal".into(),
            valid_from: None,
            valid_until: None,
            supersedes: None,
            provenance: json!({}),
            recorded_at: "2026-11-23T12:00:00Z".into(),
            embedding: None,
        };
        let put = run(&json!({
            "operation": "preferences.put_revision",
            "repository_path": repo_s,
            "revision": pref
        }))
        .unwrap();
        assert_eq!(put["stored"], true);
        let pid = put["preference_id"].as_str().unwrap().to_string();

        let queried = run(&json!({
            "operation": "preferences.query_context",
            "repository_path": repo_s,
            "spec": {"subject_key": "hash-test", "max_results": 4}
        }))
        .unwrap();
        assert_eq!(
            queried["context_block"]["preferences"].as_array().unwrap().len(),
            1
        );

        let purged = run(&json!({
            "operation": "preferences.purge",
            "repository_path": repo_s,
            "preference_id": pid
        }))
        .unwrap();
        assert_eq!(purged["purged"], true);
    }

    #[test]
    fn atoms_upsert_query_supersede_roundtrip() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        let upserted = run(&json!({
            "operation": "atoms.upsert",
            "repository_path": repo_s,
            "atom": {
                "id": "a-rev-1",
                "atom_id": "aid-1",
                "namespace": "ns",
                "trust_tier": "user_verified",
                "payload": {"v": 1},
                "updated_at_unix_s": 1,
                "domain": "dom",
                "collection": "col"
            }
        }))
        .unwrap();
        assert_eq!(upserted["table"], TABLE_MEMORY_ATOMS);

        let queried = run(&json!({
            "operation": "atoms.query",
            "repository_path": repo_s,
            "budget": {
                "max_results": 2,
                "trust_tier": "user_verified",
                "top_k": 2,
                "max_tokens": 200,
                "namespace": "ns",
                "domain": "dom",
                "collection": "col"
            },
            "query_text": "probe"
        }))
        .unwrap();
        assert_eq!(queried["atoms"].as_array().unwrap().len(), 1);

        let up2 = run(&json!({
            "operation": "atoms.upsert",
            "repository_path": repo_s,
            "atom": {
                "id": "a-rev-2",
                "atom_id": "aid-1",
                "namespace": "ns",
                "trust_tier": "user_verified",
                "payload": {"v": 2},
                "updated_at_unix_s": 2,
                "domain": "dom",
                "collection": "col"
            }
        }))
        .unwrap();
        assert!(up2["previous_id"].is_string());
    }

    #[test]
    fn thought_store_and_search_roundtrip() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        let stored = run(&json!({
            "operation": "thought.store",
            "repository_path": repo_s,
            "content": "arquitectura hexagonal de memoria vectorial",
            "metadata": {"status": "ACTIVE"}
        }))
        .unwrap();
        assert_eq!(stored["persisted"], true);
        assert_eq!(stored["node_id"].as_str().unwrap().len(), 64);

        let found = run(&json!({
            "operation": "thought.search",
            "repository_path": repo_s,
            "query_text": "memoria vectorial",
            "limit": 5
        }))
        .unwrap();
        assert_eq!(found["memories"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn ac4_reindex_evolution_dry_run_idempotent_and_compacts() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo = dir.path();
        let uri = resolve_lancedb_path(repo).unwrap();
        let legacy = Arc::new(LocalHashingEmbedder);
        let adapter = LanceDbEvolutionAdapter::open_with_embedder(&uri, legacy).unwrap();
        adapter
            .store_event(EvolutionEvent {
                id: "evt-ac4".into(),
                polarity: SpatialPolarity::EfficientSymmetry,
                payload: "ac4-evolution".into(),
                operational_metadata: json!({"k": 1}),
                embedding: None,
            })
            .unwrap();
        let target = reindex_target_port();
        let dry = reindex_one_table(repo, TABLE_EVOLUTION, true, target.clone()).unwrap();
        assert_eq!(dry["reindexed_count"], 1);
        assert_eq!(dry["compacted"], false);
        assert_eq!(dry["dry_run"], true);

        let real = reindex_one_table(repo, TABLE_EVOLUTION, false, target.clone()).unwrap();
        assert_eq!(real["reindexed_count"], 1);
        assert_eq!(real["compacted"], true);

        let again = reindex_one_table(repo, TABLE_EVOLUTION, false, target).unwrap();
        assert_eq!(again["reindexed_count"], 0);
        assert_eq!(again["skipped_homogeneous"], 1);

        let reopened = LanceDbEvolutionAdapter::open_with_embedder(&uri, reindex_target_port()).unwrap();
        let got = reopened.get_event_by_id("evt-ac4").unwrap().unwrap();
        assert_eq!(got.payload, "ac4-evolution");
        assert_eq!(got.operational_metadata["k"], json!(1));
    }

    #[test]
    fn ac4_reindex_memory_atoms_preserves_atom_fields() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo = dir.path();
        let uri = resolve_lancedb_path(repo).unwrap();
        let legacy = Arc::new(LocalHashingEmbedder);
        let store = LanceDbAtomsAdapter::open_with_embedder(&uri, legacy).unwrap();
        store
            .upsert_atom(UpsertAtomRequest {
                atom: MemoryAtom {
                    id: "rev-ac4".into(),
                    namespace: "ns".into(),
                    trust_tier: TrustTier::UserVerified,
                    payload: json!({"marker": "ac4"}),
                    updated_at_unix_s: 0,
                    atom_id: Some("aid-ac4".into()),
                    domain: None,
                    collection: None,
                    status: None,
                    superseded_by: None,
                },
            })
            .unwrap();
        let before = store
            .get_atom(GetAtomRequest {
                id: "rev-ac4".into(),
            })
            .unwrap();
        let updated_at = before.updated_at_unix_s;
        let target = reindex_target_port();
        let out = reindex_one_table(repo, TABLE_MEMORY_ATOMS, false, target.clone()).unwrap();
        assert_eq!(out["reindexed_count"], 1);
        let store2 = LanceDbAtomsAdapter::open_with_embedder(&uri, target).unwrap();
        let got = store2
            .get_atom(GetAtomRequest {
                id: "rev-ac4".into(),
            })
            .unwrap();
        assert_eq!(got.updated_at_unix_s, updated_at);
        assert_eq!(got.payload["marker"], json!("ac4"));
        assert_eq!(got.atom_id.as_deref(), Some("aid-ac4"));
    }

    #[test]
    fn ac4_reindex_thought_and_preferences_tables() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo = dir.path();
        let uri = resolve_lancedb_path(repo).unwrap();
        let legacy = Arc::new(LocalHashingEmbedder);
        let thought = LanceDbThoughtRepo::open_with_embedder(&uri, legacy.clone()).unwrap();
        let node = ThoughtNode::new(
            None,
            "ac4-thought".into(),
            json!({"status": "ACTIVE"}),
            None,
        );
        let node_id = node.node_id.clone();
        thought.store_thought(node).unwrap();

        let pref_adapter = LanceDbPreferenceAdapter::open_with_embedder(&uri, legacy).unwrap();
        let pref = UserPreference {
            preference_id: String::new(),
            revision_id: String::new(),
            subject_kind: "topic".into(),
            subject_key: "ac4-subject".into(),
            predicate: "mute".into(),
            value: json!({"muted": false}),
            scope_type: ScopeType::Global,
            scope_id: None,
            status: PreferenceStatus::Active,
            authority: PreferenceAuthority::ExplicitUser,
            sensitivity: "internal".into(),
            valid_from: None,
            valid_until: None,
            supersedes: None,
            provenance: json!({}),
            recorded_at: "2026-09-08T12:00:00Z".into(),
            embedding: None,
        };
        UserPreferenceStore::put_revision(&pref_adapter, pref).unwrap();

        let target = reindex_target_port();
        let thought_out = reindex_one_table(repo, TABLE_THOUGHT, false, target.clone()).unwrap();
        assert_eq!(thought_out["reindexed_count"], 1);
        let pref_out = reindex_one_table(repo, TABLE_PREFERENCES, false, target.clone()).unwrap();
        assert_eq!(pref_out["reindexed_count"], 1);

        let thought_repo =
            LanceDbThoughtRepo::open_with_embedder(&uri, reindex_target_port()).unwrap();
        let got = thought_repo.get_thought_by_id(&node_id).unwrap().expect("thought");
        assert_eq!(got.content, "ac4-thought");

        let pref_repo =
            LanceDbPreferenceAdapter::open_with_embedder(&uri, reindex_target_port()).unwrap();
        assert_eq!(pref_repo.count_rows().unwrap(), 1);
    }

    #[test]
    fn ac4_reindex_all_skips_missing_tables() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo = dir.path();
        let uri = resolve_lancedb_path(repo).unwrap();
        let legacy = Arc::new(LocalHashingEmbedder);
        LanceDbEvolutionAdapter::open_with_embedder(&uri, legacy)
            .unwrap()
            .store_event(EvolutionEvent {
                id: "evt-all".into(),
                polarity: SpatialPolarity::EfficientSymmetry,
                payload: "only-evolution".into(),
                operational_metadata: json!({}),
                embedding: None,
            })
            .unwrap();

        let target = reindex_target_port();
        let out = op_reindex(
            repo,
            &json!({
                "table": "all",
                "dry_run": true
            }),
            target,
        )
        .unwrap();
        assert_eq!(out["table"], "all");
        let tables = out["tables"].as_array().unwrap();
        assert_eq!(tables.len(), 4);
        let mut skipped = 0usize;
        let mut reindexed = 0usize;
        for entry in tables {
            if entry["skipped"].as_bool() == Some(true) {
                skipped += 1;
                assert_eq!(entry["reindexed_count"], 0);
            } else if entry["table"] == TABLE_EVOLUTION {
                assert_eq!(entry["reindexed_count"], 1);
                reindexed += 1;
            }
        }
        assert_eq!(skipped, 3);
        assert_eq!(reindexed, 1);
    }

    #[test]
    fn reindex_operation_dispatches_via_run_homogeneous_noop() {
        let _sat = sat_env_guard();
        let dir = fixture_repo();
        let repo_s = dir.path().display().to_string();
        run(&json!({
            "operation": "evolution.store",
            "repository_path": &repo_s,
            "event": {
                "id": "evt-run-reindex",
                "polarity": "EfficientSymmetry",
                "payload": "homogeneous",
                "operational_metadata": {}
            }
        }))
        .unwrap();
        let out = run(&json!({
            "operation": "reindex",
            "repository_path": &repo_s,
            "table": "evolution",
            "dry_run": false
        }))
        .unwrap();
        assert_eq!(out["operation"], "reindex");
        assert_eq!(out["reindexed_count"], 0);
        assert_eq!(out["skipped_homogeneous"], 1);
        assert_eq!(out["compacted"], true);
    }

    fn production_rust_section(src: &str) -> &str {
        src.split("#[cfg(test)]").next().unwrap_or(src)
    }

    /// AC-3: sin `LocalHashingEmbedder` en tramo productivo (antes del primer `#[cfg(test)]`).
    #[test]
    fn ac3_product_sources_exclude_local_hashing_embedder() {
        let _sat = sat_env_guard();
        let sources: &[(&str, &str)] = &[
            (
                "lancedb_atoms_repo",
                include_str!("../../../infrastructure/adapters/lancedb_atoms_repo/src/lib.rs"),
            ),
            (
                "lancedb_evolution_repo",
                include_str!("../../../infrastructure/adapters/lancedb_evolution_repo/src/lib.rs"),
            ),
            (
                "lancedb_thought_repo",
                include_str!("../../../infrastructure/adapters/lancedb_thought_repo/src/lib.rs"),
            ),
            (
                "lancedb_preferences_repo",
                include_str!("../../../infrastructure/adapters/lancedb_preferences_repo/src/lib.rs"),
            ),
            ("lancedb-memory-adapter lib", include_str!("lib.rs")),
            ("lancedb-memory-adapter main", include_str!("main.rs")),
        ];
        for (label, src) in sources {
            let product = production_rust_section(src);
            assert!(
                !product.contains("LocalHashingEmbedder"),
                "{label}: LocalHashingEmbedder en tramo productivo"
            );
        }
    }

    fn fixture_repo_without_provider() -> tempfile::TempDir {
        let dir = tempdir().unwrap();
        let repo = dir.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"vectorStore":".SddIA/vector_store/","lancedbStore":".SddIA/vector_store/lancedb/"}}"#,
        )
        .unwrap();
        std::env::remove_var(ENV_EMBEDDING_PROVIDER);
        std::env::remove_var("GEMINI_API_KEY");
        dir
    }

    #[test]
    fn ac3_compact_and_status_succeed_without_provider_or_key() {
        let _sat = sat_env_guard();
        let dir = fixture_repo_without_provider();
        let repo_s = dir.path().display().to_string();
        let status = run(&json!({
            "operation": "store.embedding_status",
            "repository_path": &repo_s,
        }))
        .expect("status without provider");
        assert!(status["tables"].as_array().unwrap().is_empty() || status["tables"].is_array());
        let compact = run(&json!({
            "operation": "evolution.compact_versions",
            "repository_path": &repo_s,
            "table": "all"
        }))
        .expect("compact without provider or key");
        assert_eq!(compact["compacted"], true);
        let status2 = run(&json!({
            "operation": "store.embedding_status",
            "repository_path": &repo_s,
        }))
        .expect("status after compact");
        assert_eq!(status2["tables"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn ac3_reindex_still_requires_provider() {
        let _sat = sat_env_guard();
        let dir = fixture_repo_without_provider();
        let repo_s = dir.path().display().to_string();
        let err = run(&json!({
            "operation": "reindex",
            "repository_path": &repo_s,
            "table": "evolution",
            "dry_run": true
        }));
        assert!(err.is_err(), "{err:?}");
    }
}
