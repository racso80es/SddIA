use std::path::Path;
use std::sync::{Arc, OnceLock};

use futures::TryStreamExt;
use lancedb::arrow::arrow_array::builder::{
    FixedSizeListBuilder, Float32Builder, Int64Builder, StringBuilder, UInt16Builder,
};
use lancedb::arrow::arrow_array::cast::AsArray;
use lancedb::arrow::arrow_array::types::Int64Type;
use lancedb::arrow::arrow_array::{Array, RecordBatch, RecordBatchIterator};
use lancedb::arrow::arrow_schema::{DataType, Field, Schema};
use lancedb::query::{ExecutableQuery, QueryBase};
use lancedb::table::{CompactionOptions, Duration, OptimizeAction};
use sddia_core_memory::cognitive::contract::{
    apply_max_tokens, atoms_semantically_equal, effective_status, logical_atom_id,
    DeleteAtomRequest, GetAtomRequest, HandshakeVersionRequest, HandshakeVersionResult,
    MemoryAtom, QueryAtomsRequest, QueryAtomsResult, QueryBudget, STATUS_ACTIVE, STATUS_SUPERSEDED,
    TrustTier, UpsertAtomRequest, UpsertAtomResult, CONTRACT_ID, CONTRACT_VERSION,
};
use sddia_core_memory::cognitive::error::CognitiveMemoryError;
use sddia_core_memory::cognitive::port::CognitiveMemoryPort;
use sddia_core_memory::cognitive::version_gate::version_gate;
use sddia_core_memory::error::MemoryStoreError;
use sddia_core_memory::embedding::{
    assert_rows_compatible_with_port, EmbeddingDescriptor, EmbeddingError, EmbeddingPort,
};
use sddia_core_memory::services::inference_binding::validate_embedding_dim;
#[cfg(test)]
use sddia_core_memory::services::inference_binding::LocalHashingEmbedder;
use sddia_core_memory::EMBEDDING_DIM;
use lancedb::arrow::arrow_array::types::{Float32Type, UInt16Type};

pub const TABLE_MEMORY_ATOMS: &str = "memory_atoms";
const REINDEX_BATCH_SIZE: usize = 100;

/// Informe observacional de compactación/prune sobre la tabla `memory_atoms`.
/// Los contadores opcionales no son oráculos de aceptación (L-THRESHOLD).
pub struct AtomsCompactReport {
    pub table: &'static str,
    pub compacted: bool,
    pub fragments_removed: Option<usize>,
    pub old_versions_removed: Option<u64>,
}

static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn rt() -> &'static tokio::runtime::Runtime {
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("lancedb tokio runtime")
    })
}

fn map_lance(err: lancedb::Error) -> MemoryStoreError {
    MemoryStoreError::StoreCorrupt {
        reason: err.to_string(),
    }
}

fn map_store(err: MemoryStoreError) -> CognitiveMemoryError {
    CognitiveMemoryError::Storage(err.to_string())
}

fn sql_quote(value: &str) -> String {
    value.replace('\'', "''")
}

pub fn memory_atoms_schema() -> Arc<Schema> {
    let item = Arc::new(Field::new("item", DataType::Float32, true));
    Arc::new(Schema::new(vec![
        Field::new("id", DataType::Utf8, false),
        Field::new("atom_id", DataType::Utf8, false),
        Field::new("namespace", DataType::Utf8, false),
        Field::new("trust_tier", DataType::Utf8, false),
        Field::new("domain", DataType::Utf8, true),
        Field::new("collection", DataType::Utf8, true),
        Field::new("status", DataType::Utf8, false),
        Field::new("superseded_by", DataType::Utf8, true),
        Field::new("payload", DataType::Utf8, false),
        Field::new("updated_at_unix_s", DataType::Int64, false),
        Field::new(
            "embedding",
            DataType::FixedSizeList(item, EMBEDDING_DIM as i32),
            false,
        ),
        Field::new("embedding_model", DataType::Utf8, false),
        Field::new("embedding_dim", DataType::UInt16, false),
        Field::new("embedding_norm", DataType::Utf8, false),
    ]))
}

fn embedding_dim_of(schema: &Schema) -> Result<usize, MemoryStoreError> {
    let field = schema
        .field_with_name("embedding")
        .map_err(|e| MemoryStoreError::SchemaIncompatible {
            reason: e.to_string(),
        })?;
    match field.data_type() {
        DataType::FixedSizeList(_, n) if *n as usize == EMBEDDING_DIM => Ok(*n as usize),
        DataType::FixedSizeList(_, n) => Err(MemoryStoreError::SchemaIncompatible {
            reason: format!("embedding dim {n}, expected {EMBEDDING_DIM}"),
        }),
        other => Err(MemoryStoreError::SchemaIncompatible {
            reason: format!("embedding type {other:?}"),
        }),
    }
}

fn append_opt(builder: &mut StringBuilder, value: Option<&str>) {
    match value {
        Some(v) => builder.append_value(v),
        None => builder.append_null(),
    }
}

fn map_embedding_guard(err: EmbeddingError) -> MemoryStoreError {
    match err {
        EmbeddingError::DimensionMismatch { expected, actual } => {
            MemoryStoreError::DimensionMismatch { expected, actual }
        }
        other => MemoryStoreError::EmbeddingFailed {
            reason: other.to_string(),
        },
    }
}

fn payload_json_string(atom: &MemoryAtom) -> Result<String, MemoryStoreError> {
    serde_json::to_string(&atom.payload).map_err(|e| MemoryStoreError::Io {
        reason: e.to_string(),
    })
}

/// Texto semántico derivado del JSON de `payload` (sin persistir el extracto).
pub fn extract_atom_payload_text(payload: &serde_json::Value) -> String {
    fn extract_inner(value: &serde_json::Value) -> Option<String> {
        match value {
            serde_json::Value::Object(map) => {
                let mut keys: Vec<&str> = map.keys().map(|k| k.as_str()).collect();
                keys.sort_unstable();
                let lines: Vec<String> = keys
                    .iter()
                    .filter_map(|k| {
                        let inner = extract_inner(&map[*k])?;
                        let trimmed = inner.trim();
                        if trimmed.is_empty() {
                            None
                        } else {
                            Some(format!("{k}: {trimmed}"))
                        }
                    })
                    .collect();
                if lines.is_empty() {
                    None
                } else {
                    Some(lines.join("\n"))
                }
            }
            serde_json::Value::Array(items) => {
                let lines: Vec<String> = items.iter().filter_map(extract_inner).collect();
                if lines.is_empty() {
                    None
                } else {
                    Some(lines.join("\n"))
                }
            }
            serde_json::Value::String(s) => {
                let t = s.trim();
                if t.is_empty() {
                    None
                } else {
                    Some(t.to_string())
                }
            }
            serde_json::Value::Number(n) => Some(n.to_string()),
            serde_json::Value::Bool(_) | serde_json::Value::Null => None,
        }
    }
    let raw = extract_inner(payload).unwrap_or_default();
    normalize_extracted_text(&raw)
}

fn normalize_extracted_text(raw: &str) -> String {
    raw.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

pub fn atom_embed_text(atom: &MemoryAtom) -> String {
    let extracted = extract_atom_payload_text(&atom.payload);
    if extracted.is_empty() {
        format!("atom_id: {}", logical_atom_id(atom))
    } else {
        extracted
    }
}

fn atom_to_batch(
    atom: &MemoryAtom,
    embedding: &[f32],
    stamp: &EmbeddingDescriptor,
) -> Result<RecordBatch, MemoryStoreError> {
    validate_embedding_dim(embedding)?;
    let schema = memory_atoms_schema();
    let logical = logical_atom_id(atom);
    let mut id = StringBuilder::new();
    id.append_value(&atom.id);
    let mut atom_id = StringBuilder::new();
    atom_id.append_value(logical);
    let mut namespace = StringBuilder::new();
    namespace.append_value(&atom.namespace);
    let mut trust_tier = StringBuilder::new();
    trust_tier.append_value(atom.trust_tier.as_str());
    let mut domain = StringBuilder::new();
    append_opt(&mut domain, atom.domain.as_deref());
    let mut collection = StringBuilder::new();
    append_opt(&mut collection, atom.collection.as_deref());
    let mut status = StringBuilder::new();
    status.append_value(effective_status(atom));
    let mut superseded_by = StringBuilder::new();
    append_opt(&mut superseded_by, atom.superseded_by.as_deref());
    let mut payload = StringBuilder::new();
    payload.append_value(payload_json_string(atom)?);
    let mut updated = Int64Builder::new();
    updated.append_value(atom.updated_at_unix_s);
    let mut floats = Float32Builder::with_capacity(EMBEDDING_DIM);
    for x in embedding {
        floats.append_value(*x);
    }
    let mut list = FixedSizeListBuilder::new(floats, EMBEDDING_DIM as i32);
    list.append(true);
    let mut model = StringBuilder::new();
    model.append_value(&stamp.model);
    let mut dim = UInt16Builder::new();
    dim.append_value(stamp.dim as u16);
    let mut norm = StringBuilder::new();
    norm.append_value(&stamp.norm);

    RecordBatch::try_new(
        schema,
        vec![
            Arc::new(id.finish()),
            Arc::new(atom_id.finish()),
            Arc::new(namespace.finish()),
            Arc::new(trust_tier.finish()),
            Arc::new(domain.finish()),
            Arc::new(collection.finish()),
            Arc::new(status.finish()),
            Arc::new(superseded_by.finish()),
            Arc::new(payload.finish()),
            Arc::new(updated.finish()),
            Arc::new(list.finish()),
            Arc::new(model.finish()),
            Arc::new(dim.finish()),
            Arc::new(norm.finish()),
        ],
    )
    .map_err(|e| MemoryStoreError::Io {
        reason: e.to_string(),
    })
}

fn atoms_to_batch(
    atoms: &[MemoryAtom],
    embeddings: &[Vec<f32>],
    stamp: &EmbeddingDescriptor,
) -> Result<RecordBatch, MemoryStoreError> {
    if atoms.len() != embeddings.len() {
        return Err(MemoryStoreError::EmbeddingFailed {
            reason: "batch cardinality mismatch".into(),
        });
    }
    let schema = memory_atoms_schema();
    let mut id = StringBuilder::new();
    let mut atom_id = StringBuilder::new();
    let mut namespace = StringBuilder::new();
    let mut trust_tier = StringBuilder::new();
    let mut domain = StringBuilder::new();
    let mut collection = StringBuilder::new();
    let mut status = StringBuilder::new();
    let mut superseded_by = StringBuilder::new();
    let mut payload = StringBuilder::new();
    let mut updated = Int64Builder::new();
    let mut floats = Float32Builder::with_capacity(atoms.len() * EMBEDDING_DIM);
    for embedding in embeddings {
        validate_embedding_dim(embedding)?;
        for x in embedding {
            floats.append_value(*x);
        }
    }
    let mut list = FixedSizeListBuilder::new(floats, EMBEDDING_DIM as i32);
    let mut model = StringBuilder::new();
    let mut dim = UInt16Builder::new();
    let mut norm = StringBuilder::new();
    for atom in atoms {
        let logical = logical_atom_id(atom);
        id.append_value(&atom.id);
        atom_id.append_value(logical);
        namespace.append_value(&atom.namespace);
        trust_tier.append_value(atom.trust_tier.as_str());
        append_opt(&mut domain, atom.domain.as_deref());
        append_opt(&mut collection, atom.collection.as_deref());
        status.append_value(effective_status(atom));
        append_opt(&mut superseded_by, atom.superseded_by.as_deref());
        payload.append_value(payload_json_string(atom)?);
        updated.append_value(atom.updated_at_unix_s);
        list.append(true);
        model.append_value(&stamp.model);
        dim.append_value(stamp.dim as u16);
        norm.append_value(&stamp.norm);
    }
    RecordBatch::try_new(
        schema,
        vec![
            Arc::new(id.finish()),
            Arc::new(atom_id.finish()),
            Arc::new(namespace.finish()),
            Arc::new(trust_tier.finish()),
            Arc::new(domain.finish()),
            Arc::new(collection.finish()),
            Arc::new(status.finish()),
            Arc::new(superseded_by.finish()),
            Arc::new(payload.finish()),
            Arc::new(updated.finish()),
            Arc::new(list.finish()),
            Arc::new(model.finish()),
            Arc::new(dim.finish()),
            Arc::new(norm.finish()),
        ],
    )
    .map_err(|e| MemoryStoreError::Io {
        reason: e.to_string(),
    })
}

fn batches_to_atoms(batches: &[RecordBatch]) -> Result<Vec<MemoryAtom>, MemoryStoreError> {
    let mut out = Vec::new();
    for batch in batches {
        let missing = |name: &str| MemoryStoreError::SchemaIncompatible {
            reason: format!("missing {name}"),
        };
        let id = batch
            .column_by_name("id")
            .ok_or_else(|| missing("id"))?
            .as_string::<i32>();
        let atom_id = batch
            .column_by_name("atom_id")
            .ok_or_else(|| missing("atom_id"))?
            .as_string::<i32>();
        let namespace = batch
            .column_by_name("namespace")
            .ok_or_else(|| missing("namespace"))?
            .as_string::<i32>();
        let trust_tier = batch
            .column_by_name("trust_tier")
            .ok_or_else(|| missing("trust_tier"))?
            .as_string::<i32>();
        let domain = batch
            .column_by_name("domain")
            .ok_or_else(|| missing("domain"))?
            .as_string::<i32>();
        let collection = batch
            .column_by_name("collection")
            .ok_or_else(|| missing("collection"))?
            .as_string::<i32>();
        let status = batch
            .column_by_name("status")
            .ok_or_else(|| missing("status"))?
            .as_string::<i32>();
        let superseded_by = batch
            .column_by_name("superseded_by")
            .ok_or_else(|| missing("superseded_by"))?
            .as_string::<i32>();
        let payload = batch
            .column_by_name("payload")
            .ok_or_else(|| missing("payload"))?
            .as_string::<i32>();
        let updated = batch
            .column_by_name("updated_at_unix_s")
            .ok_or_else(|| missing("updated_at_unix_s"))?
            .as_primitive::<Int64Type>();

        for i in 0..batch.num_rows() {
            let tier = match trust_tier.value(i) {
                "core_sovereign" => TrustTier::CoreSovereign,
                "user_verified" => TrustTier::UserVerified,
                "external_capsule" => TrustTier::ExternalCapsule,
                other => {
                    return Err(MemoryStoreError::Io {
                        reason: format!("invalid trust_tier: {other}"),
                    })
                }
            };
            let payload_raw = payload.value(i);
            let payload_json = serde_json::from_str(payload_raw).unwrap_or(serde_json::json!({}));
            out.push(MemoryAtom {
                id: id.value(i).to_string(),
                namespace: namespace.value(i).to_string(),
                trust_tier: tier,
                payload: payload_json,
                updated_at_unix_s: updated.value(i),
                atom_id: Some(atom_id.value(i).to_string()),
                domain: if domain.is_null(i) {
                    None
                } else {
                    Some(domain.value(i).to_string())
                },
                collection: if collection.is_null(i) {
                    None
                } else {
                    Some(collection.value(i).to_string())
                },
                status: Some(status.value(i).to_string()),
                superseded_by: if superseded_by.is_null(i) {
                    None
                } else {
                    Some(superseded_by.value(i).to_string())
                },
            });
        }
    }
    Ok(out)
}

pub fn hard_filter_sql(
    budget: &QueryBudget,
    require_trust_tier: bool,
) -> Result<String, CognitiveMemoryError> {
    budget.validate()?;
    let mut parts = vec![format!(
        "status = '{}'",
        sql_quote(budget.effective_status_filter())
    )];
    if require_trust_tier {
        let tier = budget.trust_tier.ok_or_else(|| {
            CognitiveMemoryError::InvalidRequest(
                "trust_tier required for satellite hybrid query".into(),
            )
        })?;
        parts.push(format!("trust_tier = '{}'", sql_quote(tier.as_str())));
    } else if let Some(tier) = budget.trust_tier {
        parts.push(format!("trust_tier = '{}'", sql_quote(tier.as_str())));
    }
    if let Some(ns) = budget.namespace.as_deref() {
        parts.push(format!("namespace = '{}'", sql_quote(ns)));
    }
    if let Some(dom) = budget.domain.as_deref() {
        parts.push(format!("domain = '{}'", sql_quote(dom)));
    }
    if let Some(coll) = budget.collection.as_deref() {
        parts.push(format!("collection = '{}'", sql_quote(coll)));
    }
    Ok(parts.join(" AND "))
}

/// Informe de reindexación de embeddings en `memory_atoms`.
pub struct AtomsReindexReport {
    pub reindexed_count: usize,
    pub skipped_homogeneous: usize,
}

pub struct LanceDbAtomsAdapter {
    db: lancedb::Connection,
    rev_seq: std::sync::Mutex<u64>,
    embedder: Option<Arc<dyn EmbeddingPort>>,
}

impl LanceDbAtomsAdapter {
    pub fn open_with_embedder(
        path: impl AsRef<Path>,
        embedder: Arc<dyn EmbeddingPort>,
    ) -> Result<Self, CognitiveMemoryError> {
        let path = path.as_ref();
        std::fs::create_dir_all(path).map_err(|e| map_store(MemoryStoreError::Io {
            reason: e.to_string(),
        }))?;
        let uri = path
            .to_str()
            .ok_or_else(|| CognitiveMemoryError::Storage("path is not utf-8".into()))?;
        let db = rt()
            .block_on(async { lancedb::connect(uri).execute().await })
            .map_err(|e| map_store(map_lance(e)))?;
        let repo = Self {
            db,
            rev_seq: std::sync::Mutex::new(0),
            embedder: Some(embedder),
        };
        rt().block_on(repo.ensure_table()).map_err(map_store)?;
        Ok(repo)
    }

    #[cfg(test)]
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CognitiveMemoryError> {
        Self::open_with_embedder(path, Arc::new(LocalHashingEmbedder))
    }

    pub fn open_maintenance(path: impl AsRef<Path>) -> Result<Self, CognitiveMemoryError> {
        let path = path.as_ref();
        std::fs::create_dir_all(path).map_err(|e| map_store(MemoryStoreError::Io {
            reason: e.to_string(),
        }))?;
        let uri = path
            .to_str()
            .ok_or_else(|| CognitiveMemoryError::Storage("path is not utf-8".into()))?;
        let db = rt()
            .block_on(async { lancedb::connect(uri).execute().await })
            .map_err(|e| map_store(map_lance(e)))?;
        let repo = Self {
            db,
            rev_seq: std::sync::Mutex::new(0),
            embedder: None,
        };
        rt().block_on(repo.ensure_table()).map_err(map_store)?;
        Ok(repo)
    }

    fn require_embedder(&self) -> Result<&dyn EmbeddingPort, CognitiveMemoryError> {
        self.embedder.as_deref().ok_or_else(|| {
            CognitiveMemoryError::Storage("embedding provider unresolved".into())
        })
    }

    fn embed_text(&self, text: &str) -> Result<Vec<f32>, CognitiveMemoryError> {
        self.require_embedder()?
            .embed_text(text)
            .map_err(|e| CognitiveMemoryError::Storage(e.to_string()))
    }

    /// Compacta fragmentos y poda versiones antiguas de `TABLE_MEMORY_ATOMS` (API pública pin 0.37.1).
    /// Idempotente: una segunda llamada debe devolver `Ok` (L-COMPACT / L-THRESHOLD).
    pub fn compact_versions(&self) -> Result<AtomsCompactReport, MemoryStoreError> {
        rt().block_on(async {
            let table = self
                .db
                .open_table(TABLE_MEMORY_ATOMS)
                .execute()
                .await
                .map_err(map_lance)?;
            let compact_stats = table
                .optimize(OptimizeAction::Compact {
                    options: CompactionOptions::default(),
                    remap_options: None,
                })
                .await
                .map_err(map_lance)?;
            let prune_stats = table
                .optimize(OptimizeAction::Prune {
                    older_than: Some(Duration::try_days(0).expect("valid duration")),
                    delete_unverified: Some(true),
                    error_if_tagged_old_versions: Some(false),
                })
                .await
                .map_err(map_lance)?;
            Ok(AtomsCompactReport {
                table: TABLE_MEMORY_ATOMS,
                compacted: true,
                fragments_removed: compact_stats
                    .compaction
                    .as_ref()
                    .map(|m| m.fragments_removed),
                old_versions_removed: prune_stats.prune.as_ref().map(|m| m.old_versions),
            })
        })
    }

    async fn ensure_table(&self) -> Result<(), MemoryStoreError> {
        let names = self.db.table_names().execute().await.map_err(map_lance)?;
        if names.iter().any(|n| n == TABLE_MEMORY_ATOMS) {
            let table = self
                .db
                .open_table(TABLE_MEMORY_ATOMS)
                .execute()
                .await
                .map_err(map_lance)?;
            let schema = table.schema().await.map_err(map_lance)?;
            embedding_dim_of(schema.as_ref())?;
            Ok(())
        } else {
            self.db
                .create_empty_table(TABLE_MEMORY_ATOMS, memory_atoms_schema())
                .execute()
                .await
                .map_err(map_lance)?;
            Ok(())
        }
    }

    fn next_rev_id(&self, logical: &str) -> String {
        let mut g = self.rev_seq.lock().expect("rev_seq");
        *g = g.saturating_add(1);
        format!("{logical}#{g}")
    }

    async fn collect_stamp_rows(
        &self,
    ) -> Result<Vec<(String, u16, usize)>, MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_MEMORY_ATOMS)
            .execute()
            .await
            .map_err(map_lance)?;
        let n = table.count_rows(None).await.map_err(map_lance)?;
        if n == 0 {
            return Ok(vec![]);
        }
        let stream = table.query().execute().await.map_err(map_lance)?;
        let batches: Vec<RecordBatch> = stream.try_collect().await.map_err(map_lance)?;
        Self::stamp_rows_from_batches(&batches)
    }

    async fn load_atoms_with_stamp(
        &self,
    ) -> Result<Vec<(MemoryAtom, String, u16)>, MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_MEMORY_ATOMS)
            .execute()
            .await
            .map_err(map_lance)?;
        let stream = table.query().execute().await.map_err(map_lance)?;
        let batches: Vec<RecordBatch> = stream.try_collect().await.map_err(map_lance)?;
        let atoms = batches_to_atoms(&batches)?;
        let stamp_rows = Self::stamp_rows_from_batches(&batches)?;
        if atoms.len() != stamp_rows.len() {
            return Err(MemoryStoreError::StoreCorrupt {
                reason: "atom/stamp row count mismatch".into(),
            });
        }
        Ok(atoms
            .into_iter()
            .zip(stamp_rows)
            .map(|(atom, (model, dim, _))| (atom, model, dim))
            .collect())
    }

    fn stamp_rows_from_batches(
        batches: &[RecordBatch],
    ) -> Result<Vec<(String, u16, usize)>, MemoryStoreError> {
        let mut rows = Vec::new();
        for batch in batches {
            let model = batch
                .column_by_name("embedding_model")
                .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                    reason: "missing embedding_model".into(),
                })?
                .as_string::<i32>();
            let dim = batch
                .column_by_name("embedding_dim")
                .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                    reason: "missing embedding_dim".into(),
                })?
                .as_primitive::<UInt16Type>();
            let embedding = batch
                .column_by_name("embedding")
                .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                    reason: "missing embedding".into(),
                })?
                .as_fixed_size_list();
            for i in 0..batch.num_rows() {
                let values = embedding.value(i);
                let floats = values.as_primitive::<Float32Type>();
                rows.push((
                    model.value(i).to_string(),
                    dim.value(i),
                    floats.len(),
                ));
            }
        }
        Ok(rows)
    }

    /// Re-embebe filas heterogéneas respecto al descriptor del puerto activo.
    pub fn reindex_embeddings(&self, dry_run: bool) -> Result<AtomsReindexReport, CognitiveMemoryError> {
        self.reindex_embeddings_with_batch(dry_run, REINDEX_BATCH_SIZE)
    }

    #[cfg(test)]
    pub fn reindex_embeddings_batched(
        &self,
        dry_run: bool,
        batch_size: usize,
    ) -> Result<AtomsReindexReport, CognitiveMemoryError> {
        self.reindex_embeddings_with_batch(dry_run, batch_size.max(1))
    }

    fn reindex_embeddings_with_batch(
        &self,
        dry_run: bool,
        batch_size: usize,
    ) -> Result<AtomsReindexReport, CognitiveMemoryError> {
        let desc = self.require_embedder()?.descriptor();
        let rows = rt()
            .block_on(self.load_atoms_with_stamp())
            .map_err(map_store)?;
        let mut reindexed_count = 0usize;
        let mut skipped_homogeneous = 0usize;
        let mut pending: Vec<MemoryAtom> = Vec::new();
        for (atom, model, dim) in rows {
            let heterogeneous = model != desc.model || dim as usize != desc.dim;
            if !heterogeneous {
                skipped_homogeneous += 1;
                continue;
            }
            reindexed_count += 1;
            if dry_run {
                continue;
            }
            pending.push(atom);
        }
        if !dry_run {
            for chunk in pending.chunks(batch_size) {
                let owned: Vec<String> = chunk.iter().map(atom_embed_text).collect();
                let texts: Vec<&str> = owned.iter().map(String::as_str).collect();
                let vectors = self
                    .require_embedder()?
                    .embed_batch(&texts)
                    .map_err(|e| CognitiveMemoryError::Storage(e.to_string()))?;
                if vectors.len() != chunk.len() {
                    return Err(CognitiveMemoryError::Storage(
                        "batch cardinality mismatch".into(),
                    ));
                }
                rt()
                    .block_on(self.merge_atoms_batch(chunk, &vectors))
                    .map_err(map_store)?;
            }
        }
        Ok(AtomsReindexReport {
            reindexed_count,
            skipped_homogeneous,
        })
    }

    async fn merge_atoms_batch(
        &self,
        atoms: &[MemoryAtom],
        embeddings: &[Vec<f32>],
    ) -> Result<(), MemoryStoreError> {
        let stamp = self
            .require_embedder()
            .map_err(|e| MemoryStoreError::EmbeddingFailed {
                reason: e.to_string(),
            })?
            .descriptor();
        let schema = memory_atoms_schema();
        let batch = atoms_to_batch(atoms, embeddings, &stamp)?;
        let reader = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema);
        let table = self
            .db
            .open_table(TABLE_MEMORY_ATOMS)
            .execute()
            .await
            .map_err(map_lance)?;
        let mut merge = table.merge_insert(&["id"]);
        merge
            .when_matched_update_all(None)
            .when_not_matched_insert_all();
        merge.execute(Box::new(reader)).await.map_err(map_lance)?;
        Ok(())
    }

    async fn merge_atom(&self, atom: &MemoryAtom, embedding: &[f32]) -> Result<(), MemoryStoreError> {
        let stamps = self.collect_stamp_rows().await?;
        assert_rows_compatible_with_port(
            &stamps,
            self.require_embedder().map_err(|e| MemoryStoreError::EmbeddingFailed { reason: e.to_string() })?,
        )
            .map_err(map_embedding_guard)?;
        self.merge_atom_unchecked(atom, embedding).await
    }

    async fn merge_atom_unchecked(
        &self,
        atom: &MemoryAtom,
        embedding: &[f32],
    ) -> Result<(), MemoryStoreError> {
        let stamp = self
            .require_embedder()
            .map_err(|e| MemoryStoreError::EmbeddingFailed {
                reason: e.to_string(),
            })?
            .descriptor();
        let schema = memory_atoms_schema();
        let batch = atom_to_batch(atom, embedding, &stamp)?;
        let reader = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema);
        let table = self
            .db
            .open_table(TABLE_MEMORY_ATOMS)
            .execute()
            .await
            .map_err(map_lance)?;
        let mut merge = table.merge_insert(&["id"]);
        merge
            .when_matched_update_all(None)
            .when_not_matched_insert_all();
        merge.execute(Box::new(reader)).await.map_err(map_lance)?;
        Ok(())
    }

    async fn query_filter(&self, filter: &str) -> Result<Vec<MemoryAtom>, MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_MEMORY_ATOMS)
            .execute()
            .await
            .map_err(map_lance)?;
        let stream = table
            .query()
            .only_if(filter)
            .execute()
            .await
            .map_err(map_lance)?;
        let batches: Vec<RecordBatch> = stream.try_collect().await.map_err(map_lance)?;
        batches_to_atoms(&batches)
    }

    async fn hybrid_knn(
        &self,
        filter: &str,
        query: &[f32],
        limit: usize,
    ) -> Result<Vec<MemoryAtom>, MemoryStoreError> {
        validate_embedding_dim(query)?;
        if limit == 0 {
            return Ok(vec![]);
        }
        let stamps = self.collect_stamp_rows().await?;
        assert_rows_compatible_with_port(
            &stamps,
            self.require_embedder().map_err(|e| MemoryStoreError::EmbeddingFailed { reason: e.to_string() })?,
        )
            .map_err(map_embedding_guard)?;
        let table = self
            .db
            .open_table(TABLE_MEMORY_ATOMS)
            .execute()
            .await
            .map_err(map_lance)?;
        let stream = table
            .query()
            .only_if(filter)
            .nearest_to(query.to_vec())
            .map_err(map_lance)?
            .limit(limit)
            .execute()
            .await
            .map_err(map_lance)?;
        let batches: Vec<RecordBatch> = stream.try_collect().await.map_err(map_lance)?;
        batches_to_atoms(&batches)
    }

    async fn delete_by_id(&self, id: &str) -> Result<(), MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_MEMORY_ATOMS)
            .execute()
            .await
            .map_err(map_lance)?;
        let pred = format!("id = '{}'", sql_quote(id));
        table.delete(&pred).await.map_err(map_lance)?;
        Ok(())
    }

    fn find_active_sync(&self, logical: &str) -> Result<Option<MemoryAtom>, CognitiveMemoryError> {
        let filter = format!(
            "atom_id = '{}' AND status = '{}'",
            sql_quote(logical),
            STATUS_ACTIVE
        );
        let rows = rt()
            .block_on(self.query_filter(&filter))
            .map_err(map_store)?;
        Ok(rows.into_iter().next())
    }
}

impl CognitiveMemoryPort for LanceDbAtomsAdapter {
    fn handshake_version(
        &self,
        req: HandshakeVersionRequest,
    ) -> Result<HandshakeVersionResult, CognitiveMemoryError> {
        version_gate(&req.requested_range, CONTRACT_VERSION)?;
        Ok(HandshakeVersionResult {
            contract: CONTRACT_ID.to_string(),
            contract_version: CONTRACT_VERSION.to_string(),
            compatible: true,
        })
    }

    fn upsert_atom(&self, req: UpsertAtomRequest) -> Result<UpsertAtomResult, CognitiveMemoryError> {
        req.atom.validate_shape()?;
        let mut incoming = req.atom;
        let logical = logical_atom_id(&incoming).to_string();
        if incoming.atom_id.is_none() {
            incoming.atom_id = Some(logical.clone());
        }
        incoming.updated_at_unix_s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        incoming.status = Some(STATUS_ACTIVE.to_string());
        incoming.superseded_by = None;

        let embedding = self.embed_text(&atom_embed_text(&incoming))?;

        if let Some(active) = self.find_active_sync(&logical)? {
            if atoms_semantically_equal(&active, &incoming) {
                return Ok(UpsertAtomResult {
                    id: active.id.clone(),
                    atom_id: active.atom_id.clone(),
                    previous_id: None,
                });
            }
            let mut new_atom = incoming.clone();
            if new_atom.id == active.id {
                new_atom.id = self.next_rev_id(&logical);
            }
            new_atom.status = Some(STATUS_ACTIVE.to_string());
            new_atom.superseded_by = None;
            let new_id = new_atom.id.clone();
            rt()
                .block_on(self.merge_atom(&new_atom, &embedding))
                .map_err(map_store)?;

            let mut old = active;
            old.status = Some(STATUS_SUPERSEDED.to_string());
            old.superseded_by = Some(new_id.clone());
            let previous_id = old.id.clone();
            let old_embed = self.embed_text(&atom_embed_text(&old))?;
            rt()
                .block_on(self.merge_atom(&old, &old_embed))
                .map_err(map_store)?;

            return Ok(UpsertAtomResult {
                id: new_id,
                atom_id: Some(logical),
                previous_id: Some(previous_id),
            });
        }

        if incoming.atom_id.is_none() {
            incoming.atom_id = Some(incoming.id.clone());
        }
        let id = incoming.id.clone();
        let atom_id = incoming.atom_id.clone();
        rt()
            .block_on(self.merge_atom(&incoming, &embedding))
            .map_err(map_store)?;
        Ok(UpsertAtomResult {
            id,
            atom_id,
            previous_id: None,
        })
    }

    fn get_atom(&self, req: GetAtomRequest) -> Result<MemoryAtom, CognitiveMemoryError> {
        let filter = format!("id = '{}'", sql_quote(&req.id));
        let rows = rt()
            .block_on(self.query_filter(&filter))
            .map_err(map_store)?;
        rows.into_iter()
            .next()
            .ok_or(CognitiveMemoryError::NotFound(req.id))
    }

    fn query_atoms(&self, req: QueryAtomsRequest) -> Result<QueryAtomsResult, CognitiveMemoryError> {
        req.budget.validate()?;
        let hybrid = req.query_embedding.is_some() || req.query_text.is_some();
        let filter = hard_filter_sql(&req.budget, hybrid)?;
        let max_results = req.budget.max_results as usize;

        let mut atoms = if hybrid {
            let embedding = if let Some(v) = req.query_embedding.as_ref() {
                validate_embedding_dim(v).map_err(map_store)?;
                v.clone()
            } else {
                let text = req.query_text.as_deref().unwrap_or("");
                self.embed_text(text)?
            };
            let knn_limit = req.budget.knn_limit() as usize;
            rt()
                .block_on(self.hybrid_knn(&filter, &embedding, knn_limit))
                .map_err(map_store)?
        } else {
            let mut rows = rt()
                .block_on(self.query_filter(&filter))
                .map_err(map_store)?;
            rows.sort_by(|a, b| {
                a.namespace
                    .cmp(&b.namespace)
                    .then_with(|| a.id.cmp(&b.id))
            });
            let scan_cap = req.budget.max_scan.map(|n| n as usize);
            if let Some(cap) = scan_cap {
                rows.truncate(cap);
            }
            rows
        };

        atoms.truncate(max_results);
        atoms = apply_max_tokens(atoms, req.budget.max_tokens);
        Ok(QueryAtomsResult { atoms })
    }

    fn delete_atom(&self, req: DeleteAtomRequest) -> Result<(), CognitiveMemoryError> {
        let filter = format!("id = '{}'", sql_quote(&req.id));
        let rows = rt()
            .block_on(self.query_filter(&filter))
            .map_err(map_store)?;
        if rows.is_empty() {
            return Err(CognitiveMemoryError::NotFound(req.id));
        }
        rt()
            .block_on(self.delete_by_id(&req.id))
            .map_err(map_store)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_core_memory::cognitive::contract_suite::run_cognitive_memory_contract_suite;
    use sddia_core_memory::embedding::{EmbeddingDescriptor, EmbeddingError, EmbeddingPort};
    use tempfile::tempdir;

    struct StubEmbedder {
        desc: EmbeddingDescriptor,
    }

    impl EmbeddingPort for StubEmbedder {
        fn embed_text(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
            if text.trim().is_empty() {
                return Err(EmbeddingError::EmptyInput);
            }
            LocalHashingEmbedder.embed_text(text)
        }

        fn descriptor(&self) -> EmbeddingDescriptor {
            self.desc.clone()
        }
    }

    #[test]
    fn extract_atom_payload_orders_keys_and_strips_json_noise() {
        let payload = serde_json::json!({
            "zebra": "last",
            "alpha": {"nested": "v"},
            "skip": null,
            "n": 42,
            "arr": ["a", "b"]
        });
        let text = extract_atom_payload_text(&payload);
        assert!(text.contains("alpha: nested: v"));
        assert!(text.contains("arr: a\narr: b") || text.contains("arr: a"));
        assert!(text.contains("n: 42"));
        assert!(text.contains("zebra: last"));
        let alpha_pos = text.find("alpha:").unwrap();
        let zebra_pos = text.find("zebra:").unwrap();
        assert!(alpha_pos < zebra_pos);
        assert!(!text.contains('{'));
        assert!(!text.contains("null"));
    }

    #[test]
    fn atom_embed_text_falls_back_to_atom_id_on_empty_payload() {
        let atom = MemoryAtom {
            id: "r1".into(),
            namespace: "ns".into(),
            trust_tier: TrustTier::UserVerified,
            payload: serde_json::json!({}),
            updated_at_unix_s: 0,
            atom_id: Some("aid-xyz".into()),
            domain: None,
            collection: None,
            status: None,
            superseded_by: None,
        };
        assert_eq!(atom_embed_text(&atom), "atom_id: aid-xyz");
    }

    #[test]
    fn embed_text_empty_input_is_rejected() {
        let err = LocalHashingEmbedder
            .embed_text("   ")
            .expect_err("empty");
        assert!(matches!(err, EmbeddingError::EmptyInput));
    }

    #[test]
    fn guard_model_mismatch_on_vector_query() {
        let dir = tempdir().unwrap();
        let hashing = Arc::new(LocalHashingEmbedder);
        let store =
            LanceDbAtomsAdapter::open_with_embedder(dir.path(), hashing.clone()).expect("open");
        let atom = MemoryAtom {
            id: "g1".into(),
            namespace: "ns".into(),
            trust_tier: TrustTier::UserVerified,
            payload: serde_json::json!({"k": "v"}),
            updated_at_unix_s: 0,
            atom_id: Some("aid-g1".into()),
            domain: None,
            collection: None,
            status: None,
            superseded_by: None,
        };
        store
            .upsert_atom(UpsertAtomRequest { atom })
            .expect("upsert");

        let other = Arc::new(StubEmbedder {
            desc: EmbeddingDescriptor {
                provider: "mock".into(),
                model: "other-model".into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        });
        let mismatched =
            LanceDbAtomsAdapter::open_with_embedder(dir.path(), other).expect("reopen");
        let err = mismatched
            .query_atoms(QueryAtomsRequest {
                budget: QueryBudget {
                    max_results: 1,
                    max_scan: None,
                    namespace: Some("ns".into()),
                    trust_tier: Some(TrustTier::UserVerified),
                    top_k: Some(1),
                    max_tokens: None,
                    domain: None,
                    collection: None,
                    status: None,
                },
                query_embedding: Some(vec![0.0; EMBEDDING_DIM]),
                query_text: None,
            })
            .expect_err("model mismatch");
        assert!(err.to_string().contains("model mismatch"));
    }

    fn atom_to_batch_dim_column(
        atom: &MemoryAtom,
        embedding: &[f32],
        stamp: &EmbeddingDescriptor,
        dim_column: u16,
    ) -> Result<RecordBatch, MemoryStoreError> {
        let batch = atom_to_batch(atom, embedding, stamp)?;
        let schema = memory_atoms_schema();
        let idx = schema.index_of("embedding_dim").map_err(|e| MemoryStoreError::Io {
            reason: e.to_string(),
        })?;
        let mut cols: Vec<Arc<dyn Array>> = batch.columns().to_vec();
        let mut dim = UInt16Builder::new();
        dim.append_value(dim_column);
        cols[idx] = Arc::new(dim.finish());
        RecordBatch::try_new(schema, cols).map_err(|e| MemoryStoreError::Io {
            reason: e.to_string(),
        })
    }

    #[test]
    fn guard_dimension_mismatch_on_vector_query_from_stamp_column() {
        const WRONG_DIM: u16 = 128;
        let dir = tempdir().unwrap();
        let hashing = Arc::new(LocalHashingEmbedder);
        let store =
            LanceDbAtomsAdapter::open_with_embedder(dir.path(), hashing.clone()).expect("open");
        let atom = MemoryAtom {
            id: "g-dim".into(),
            namespace: "ns".into(),
            trust_tier: TrustTier::UserVerified,
            payload: serde_json::json!({"k": "dim"}),
            updated_at_unix_s: 0,
            atom_id: Some("aid-g-dim".into()),
            domain: None,
            collection: None,
            status: None,
            superseded_by: None,
        };
        store
            .upsert_atom(UpsertAtomRequest { atom: atom.clone() })
            .expect("upsert");
        let got = store
            .get_atom(GetAtomRequest {
                id: "g-dim".into(),
            })
            .expect("get");
        let embedding = hashing.embed_text(&atom_embed_text(&got)).expect("embed");
        let stamp = hashing.descriptor();
        let corrupt = atom_to_batch_dim_column(&got, &embedding, &stamp, WRONG_DIM).expect("batch");
        rt().block_on(async {
            let uri = dir.path().to_str().unwrap();
            let db = lancedb::connect(uri).execute().await.expect("connect");
            let table = db
                .open_table(TABLE_MEMORY_ATOMS)
                .execute()
                .await
                .expect("open");
            let schema = memory_atoms_schema();
            let reader = RecordBatchIterator::new(vec![Ok(corrupt)].into_iter(), schema);
            let mut merge = table.merge_insert(&["id"]);
            merge
                .when_matched_update_all(None)
                .when_not_matched_insert_all();
            merge.execute(Box::new(reader)).await.expect("merge");
        });
        let same_model = Arc::new(StubEmbedder {
            desc: EmbeddingDescriptor {
                provider: "test".into(),
                model: stamp.model.clone(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        });
        let probe =
            LanceDbAtomsAdapter::open_with_embedder(dir.path(), same_model).expect("reopen");
        let err = probe
            .query_atoms(QueryAtomsRequest {
                budget: QueryBudget {
                    max_results: 1,
                    max_scan: None,
                    namespace: Some("ns".into()),
                    trust_tier: Some(TrustTier::UserVerified),
                    top_k: Some(1),
                    max_tokens: None,
                    domain: None,
                    collection: None,
                    status: None,
                },
                query_embedding: Some(vec![0.0; EMBEDDING_DIM]),
                query_text: None,
            })
            .expect_err("dimension mismatch");
        assert!(
            err.to_string().contains("dimension mismatch"),
            "{err}"
        );
    }

    #[test]
    fn table_name_differs_from_evolution() {
        assert_ne!(TABLE_MEMORY_ATOMS, "evolution");
        assert!(memory_atoms_schema()
            .field_with_name("atom_id")
            .is_ok());
    }

    #[test]
    fn hybrid_requires_trust_tier() {
        let budget = QueryBudget {
            max_results: 1,
            max_scan: None,
            namespace: None,
            trust_tier: None,
            top_k: None,
            max_tokens: None,
            domain: None,
            collection: None,
            status: None,
        };
        assert!(hard_filter_sql(&budget, true).is_err());
    }

    #[test]
    fn atoms_roundtrip_upsert_and_query() {
        let dir = tempdir().unwrap();
        assert!(
            dir.path()
                .file_name()
                .unwrap()
                .len()
                <= 128
        );
        let store = LanceDbAtomsAdapter::open(dir.path()).expect("open");
        let mut atom = MemoryAtom {
            id: "rev-1".into(),
            namespace: "ns".into(),
            trust_tier: TrustTier::UserVerified,
            payload: serde_json::json!({"k": "v"}),
            updated_at_unix_s: 0,
            atom_id: Some("aid-1".into()),
            domain: Some("dom".into()),
            collection: Some("col".into()),
            status: None,
            superseded_by: None,
        };
        store
            .upsert_atom(UpsertAtomRequest { atom: atom.clone() })
            .expect("upsert");

        let qr = store
            .query_atoms(QueryAtomsRequest {
                budget: QueryBudget {
                    max_results: 3,
                    max_scan: None,
                    namespace: Some("ns".into()),
                    trust_tier: Some(TrustTier::UserVerified),
                    top_k: Some(2),
                    max_tokens: Some(500),
                    domain: Some("dom".into()),
                    collection: Some("col".into()),
                    status: None,
                },
                query_text: Some("probe".into()),
                query_embedding: None,
            })
            .expect("query");
        assert_eq!(qr.atoms.len(), 1);

        atom.payload = serde_json::json!({"k": "v2"});
        atom.id = "rev-2".into();
        let up = store
            .upsert_atom(UpsertAtomRequest { atom })
            .expect("supersede");
        assert!(up.previous_id.is_some());
    }

    #[test]
    fn contract_suite_on_lancedb_adapter() {
        let dir = tempdir().unwrap();
        let store = LanceDbAtomsAdapter::open(dir.path()).expect("open");
        run_cognitive_memory_contract_suite(&store);
    }

    #[test]
    fn aut334_atoms_compact_versions_is_idempotent_and_preserves_rows() {
        let dir = tempdir().unwrap();
        let store = LanceDbAtomsAdapter::open(dir.path()).expect("open");
        let atom = MemoryAtom {
            id: "rev-aut334".into(),
            namespace: "ns".into(),
            trust_tier: TrustTier::UserVerified,
            payload: serde_json::json!({"k": "compact"}),
            updated_at_unix_s: 0,
            atom_id: Some("aid-aut334".into()),
            domain: Some("dom".into()),
            collection: Some("col".into()),
            status: None,
            superseded_by: None,
        };
        store
            .upsert_atom(UpsertAtomRequest { atom })
            .expect("upsert");
        let first = store.compact_versions().expect("compact-1");
        assert_eq!(first.table, TABLE_MEMORY_ATOMS);
        assert!(first.compacted);
        let second = store.compact_versions().expect("compact-2");
        assert_eq!(second.table, TABLE_MEMORY_ATOMS);
        assert!(second.compacted);
        let got = store
            .get_atom(GetAtomRequest {
                id: "rev-aut334".into(),
            })
            .expect("get after compact");
        assert_eq!(got.payload["k"], "compact");
        assert_eq!(got.atom_id.as_deref(), Some("aid-aut334"));
    }

    #[test]
    fn reindex_embeddings_selective_dry_run_idempotent_preserves_fields() {
        let dir = tempdir().unwrap();
        let legacy = Arc::new(LocalHashingEmbedder);
        let legacy_store =
            LanceDbAtomsAdapter::open_with_embedder(dir.path(), legacy).expect("open legacy");
        let atom_legacy = MemoryAtom {
            id: "rev-legacy".into(),
            namespace: "ns".into(),
            trust_tier: TrustTier::UserVerified,
            payload: serde_json::json!({"topic": "reindex"}),
            updated_at_unix_s: 0,
            atom_id: Some("aid-legacy".into()),
            domain: Some("dom".into()),
            collection: Some("col".into()),
            status: None,
            superseded_by: None,
        };
        legacy_store
            .upsert_atom(UpsertAtomRequest {
                atom: atom_legacy.clone(),
            })
            .expect("seed legacy");
        let stored_ts = legacy_store
            .get_atom(GetAtomRequest {
                id: "rev-legacy".into(),
            })
            .expect("read seeded")
            .updated_at_unix_s;

        let atom_legacy_b = MemoryAtom {
            id: "rev-legacy-b".into(),
            namespace: "ns".into(),
            trust_tier: TrustTier::UserVerified,
            payload: serde_json::json!({"topic": "second"}),
            updated_at_unix_s: 0,
            atom_id: Some("aid-legacy-b".into()),
            domain: Some("dom".into()),
            collection: Some("col".into()),
            status: None,
            superseded_by: None,
        };
        legacy_store
            .upsert_atom(UpsertAtomRequest {
                atom: atom_legacy_b.clone(),
            })
            .expect("seed second legacy");

        let target_desc = EmbeddingDescriptor {
            provider: "test".into(),
            model: "gemini-embedding-001".into(),
            dim: EMBEDDING_DIM,
            norm: "l2".into(),
        };
        let target = Arc::new(StubEmbedder {
            desc: target_desc.clone(),
        });
        let target_store =
            LanceDbAtomsAdapter::open_with_embedder(dir.path(), target.clone()).expect("open target");

        let dry = target_store.reindex_embeddings(true).expect("dry_run");
        assert_eq!(dry.reindexed_count, 2);
        assert_eq!(dry.skipped_homogeneous, 0);

        let unchanged = target_store
            .get_atom(GetAtomRequest {
                id: "rev-legacy".into(),
            })
            .expect("get after dry");
        assert_eq!(unchanged.updated_at_unix_s, stored_ts);
        assert_eq!(unchanged.payload, atom_legacy.payload);
        assert_eq!(unchanged.atom_id.as_deref(), Some("aid-legacy"));

        let applied = target_store.reindex_embeddings(false).expect("apply");
        assert_eq!(applied.reindexed_count, 2);
        let second = target_store.reindex_embeddings(false).expect("idempotent");
        assert_eq!(second.reindexed_count, 0);
        assert_eq!(second.skipped_homogeneous, 2);

        let got = target_store
            .get_atom(GetAtomRequest {
                id: "rev-legacy".into(),
            })
            .expect("get after reindex");
        assert_eq!(got.updated_at_unix_s, stored_ts);
        assert_eq!(got.payload, atom_legacy.payload);
        assert_eq!(got.atom_id.as_deref(), Some("aid-legacy"));
        assert_eq!(target_desc.model, "gemini-embedding-001");
    }

    struct BatchSpy {
        desc: EmbeddingDescriptor,
        embed_text_calls: std::sync::atomic::AtomicUsize,
        embed_batch_calls: std::sync::atomic::AtomicUsize,
        fail_on_batch: std::sync::atomic::AtomicUsize,
    }

    impl BatchSpy {
        fn new() -> Self {
            Self {
                desc: EmbeddingDescriptor {
                    provider: "test".into(),
                    model: "gemini-embedding-001".into(),
                    dim: EMBEDDING_DIM,
                    norm: "l2".into(),
                },
                embed_text_calls: std::sync::atomic::AtomicUsize::new(0),
                embed_batch_calls: std::sync::atomic::AtomicUsize::new(0),
                fail_on_batch: std::sync::atomic::AtomicUsize::new(0),
            }
        }
    }

    impl EmbeddingPort for BatchSpy {
        fn embed_text(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
            self.embed_text_calls
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            LocalHashingEmbedder.embed_text(text)
        }

        fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbeddingError> {
            let n = self
                .embed_batch_calls
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                + 1;
            let fail_at = self.fail_on_batch.load(std::sync::atomic::Ordering::SeqCst);
            if fail_at > 0 && n >= fail_at {
                return Err(EmbeddingError::ProviderUnavailable {
                    provider: "spy".into(),
                    reason: "forced batch failure".into(),
                });
            }
            texts
                .iter()
                .map(|t| LocalHashingEmbedder.embed_text(t))
                .collect()
        }

        fn descriptor(&self) -> EmbeddingDescriptor {
            self.desc.clone()
        }
    }

    fn seed_legacy_atoms(path: &std::path::Path, n: usize) {
        let legacy = Arc::new(LocalHashingEmbedder);
        let store = LanceDbAtomsAdapter::open_with_embedder(path, legacy).unwrap();
        for i in 0..n {
            store
                .upsert_atom(UpsertAtomRequest {
                    atom: MemoryAtom {
                        id: format!("rev-ac2-{i}"),
                        namespace: "ns".into(),
                        trust_tier: TrustTier::UserVerified,
                        payload: serde_json::json!({"i": i}),
                        updated_at_unix_s: 0,
                        atom_id: Some(format!("aid-ac2-{i}")),
                        domain: Some("dom".into()),
                        collection: Some("col".into()),
                        status: None,
                        superseded_by: None,
                    },
                })
                .unwrap();
        }
    }

    #[test]
    fn ac2_reindex_uses_embed_batch() {
        let dir = tempdir().unwrap();
        seed_legacy_atoms(dir.path(), 3);
        let spy = Arc::new(BatchSpy::new());
        let store = LanceDbAtomsAdapter::open_with_embedder(dir.path(), spy.clone()).unwrap();
        let dry = store.reindex_embeddings(true).unwrap();
        assert_eq!(dry.reindexed_count, 3);
        assert_eq!(spy.embed_batch_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert_eq!(spy.embed_text_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        let applied = store.reindex_embeddings(false).unwrap();
        assert_eq!(applied.reindexed_count, 3);
        assert!(spy.embed_batch_calls.load(std::sync::atomic::Ordering::SeqCst) >= 1);
        assert_eq!(spy.embed_text_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        let second = store.reindex_embeddings(false).unwrap();
        assert_eq!(second.reindexed_count, 0);
    }

    #[test]
    fn ac2_reindex_resumes_after_partial_batch() {
        let dir = tempdir().unwrap();
        seed_legacy_atoms(dir.path(), 4);
        let spy = Arc::new(BatchSpy::new());
        spy.fail_on_batch.store(2, std::sync::atomic::Ordering::SeqCst);
        let store = LanceDbAtomsAdapter::open_with_embedder(dir.path(), spy.clone()).unwrap();
        let err = store.reindex_embeddings_batched(false, 2);
        assert!(err.is_err());
        spy.fail_on_batch.store(0, std::sync::atomic::Ordering::SeqCst);
        let resume_spy = Arc::new(BatchSpy::new());
        let store2 = LanceDbAtomsAdapter::open_with_embedder(dir.path(), resume_spy).unwrap();
        let resumed = store2.reindex_embeddings_batched(false, 2).unwrap();
        assert_eq!(resumed.reindexed_count, 2);
        let done = store2.reindex_embeddings_batched(false, 2).unwrap();
        assert_eq!(done.reindexed_count, 0);
        assert_eq!(done.skipped_homogeneous, 4);
    }
}
