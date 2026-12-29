use lancedb::arrow::arrow_array::builder::{FixedSizeListBuilder, Float32Builder, StringBuilder, UInt16Builder};
use lancedb::arrow::arrow_array::cast::AsArray;
use lancedb::arrow::arrow_array::types::{Float32Type, UInt16Type};
use lancedb::arrow::arrow_array::{RecordBatch, RecordBatchIterator};
use lancedb::arrow::arrow_schema::{DataType, Field, Schema};
use futures::TryStreamExt;
use lancedb::query::{ExecutableQuery, QueryBase};
use lancedb::table::{CompactionOptions, Duration, OptimizeAction};
use sddia_core_memory::error::MemoryStoreError;
use sddia_core_memory::models::evolution_node::{EvolutionEvent, SpatialPolarity};
use sddia_core_memory::ports::EvolutionStore;
use sddia_core_memory::embedding::{
    assert_rows_compatible_with_port, EmbeddingDescriptor, EmbeddingError, EmbeddingPort,
};
use sddia_core_memory::services::inference_binding::validate_embedding_dim;
use sddia_core_memory::EMBEDDING_DIM;
#[cfg(test)]
use sddia_core_memory::services::inference_binding::LocalHashingEmbedder;
use std::fs;
use std::path::Path;
use std::sync::{Arc, OnceLock};

pub const TABLE_EVOLUTION: &str = "evolution";
const REINDEX_BATCH_SIZE: usize = 100;

/// Informe observacional de compactación/prune sobre la tabla `evolution`.
/// Los contadores opcionales no son oráculos de aceptación (L-THRESHOLD).
pub struct EvolutionCompactReport {
    pub table: &'static str,
    pub compacted: bool,
    pub fragments_removed: Option<usize>,
    pub old_versions_removed: Option<u64>,
}

/// Conteos de `import_legacy_evolution_json`: inserciones nuevas vs ids ya indexados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegacyImportReport {
    pub imported_count: usize,
    pub skipped_count: usize,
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

fn sql_quote(value: &str) -> String {
    value.replace('\'', "''")
}

fn polarity_str(p: &SpatialPolarity) -> &'static str {
    match p {
        SpatialPolarity::EfficientSymmetry => "EfficientSymmetry",
        SpatialPolarity::StructuralFracture => "StructuralFracture",
    }
}

fn polarity_from_str(s: &str) -> Result<SpatialPolarity, MemoryStoreError> {
    match s {
        "EfficientSymmetry" => Ok(SpatialPolarity::EfficientSymmetry),
        "StructuralFracture" => Ok(SpatialPolarity::StructuralFracture),
        other => Err(MemoryStoreError::StoreCorrupt {
            reason: format!("unknown polarity {other}"),
        }),
    }
}

fn evolution_schema() -> Arc<Schema> {
    let item = Arc::new(Field::new("item", DataType::Float32, true));
    Arc::new(Schema::new(vec![
        Field::new("id", DataType::Utf8, false),
        Field::new("polarity", DataType::Utf8, false),
        Field::new("payload", DataType::Utf8, false),
        Field::new("operational_metadata", DataType::Utf8, false),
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

fn event_to_batch(
    event: &EvolutionEvent,
    embedding: &[f32],
    stamp: &EmbeddingDescriptor,
) -> Result<RecordBatch, MemoryStoreError> {
    validate_embedding_dim(embedding)?;
    let schema = evolution_schema();
    let mut id = StringBuilder::new();
    id.append_value(&event.id);
    let mut polarity = StringBuilder::new();
    polarity.append_value(polarity_str(&event.polarity));
    let mut payload = StringBuilder::new();
    payload.append_value(&event.payload);
    let mut metadata = StringBuilder::new();
    metadata.append_value(serde_json::to_string(&event.operational_metadata).map_err(|e| {
        MemoryStoreError::Io {
            reason: e.to_string(),
        }
    })?);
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
            Arc::new(polarity.finish()),
            Arc::new(payload.finish()),
            Arc::new(metadata.finish()),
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

fn events_to_batch(
    events: &[EvolutionEvent],
    embeddings: &[Vec<f32>],
    stamp: &EmbeddingDescriptor,
) -> Result<RecordBatch, MemoryStoreError> {
    if events.len() != embeddings.len() {
        return Err(MemoryStoreError::EmbeddingFailed {
            reason: "batch cardinality mismatch".into(),
        });
    }
    let schema = evolution_schema();
    let mut id = StringBuilder::new();
    let mut polarity = StringBuilder::new();
    let mut payload = StringBuilder::new();
    let mut metadata = StringBuilder::new();
    let mut floats = Float32Builder::with_capacity(events.len() * EMBEDDING_DIM);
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
    for event in events {
        id.append_value(&event.id);
        polarity.append_value(polarity_str(&event.polarity));
        payload.append_value(&event.payload);
        metadata.append_value(serde_json::to_string(&event.operational_metadata).map_err(|e| {
            MemoryStoreError::Io {
                reason: e.to_string(),
            }
        })?);
        list.append(true);
        model.append_value(&stamp.model);
        dim.append_value(stamp.dim as u16);
        norm.append_value(&stamp.norm);
    }
    RecordBatch::try_new(
        schema,
        vec![
            Arc::new(id.finish()),
            Arc::new(polarity.finish()),
            Arc::new(payload.finish()),
            Arc::new(metadata.finish()),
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

fn batches_to_events(batches: &[RecordBatch]) -> Result<Vec<EvolutionEvent>, MemoryStoreError> {
    let mut out = Vec::new();
    for batch in batches {
        let id = batch
            .column_by_name("id")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing id".into(),
            })?
            .as_string::<i32>();
        let polarity = batch
            .column_by_name("polarity")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing polarity".into(),
            })?
            .as_string::<i32>();
        let payload = batch
            .column_by_name("payload")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing payload".into(),
            })?
            .as_string::<i32>();
        let metadata = batch
            .column_by_name("operational_metadata")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing operational_metadata".into(),
            })?
            .as_string::<i32>();
        let embedding = batch
            .column_by_name("embedding")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing embedding".into(),
            })?
            .as_fixed_size_list();
        for i in 0..batch.num_rows() {
            let values = embedding.value(i);
            let floats = values.as_primitive::<Float32Type>();
            let vec: Vec<f32> = (0..floats.len()).map(|j| floats.value(j)).collect();
            let meta_raw = metadata.value(i);
            let meta = serde_json::from_str(meta_raw).unwrap_or(serde_json::json!({}));
            out.push(EvolutionEvent {
                id: id.value(i).to_string(),
                polarity: polarity_from_str(polarity.value(i))?,
                payload: payload.value(i).to_string(),
                operational_metadata: meta,
                embedding: Some(vec),
            });
        }
    }
    Ok(out)
}

fn is_zero_or_missing(embedding: &Option<Vec<f32>>) -> bool {
    match embedding {
        None => true,
        Some(v) if v.is_empty() => true,
        Some(v) => v.iter().all(|x| *x == 0.0),
    }
}

pub struct EvolutionReindexReport {
    pub reindexed_count: usize,
    pub skipped_homogeneous: usize,
}

pub struct LanceDbEvolutionAdapter {
    db: lancedb::Connection,
    embedder: Option<Arc<dyn EmbeddingPort>>,
}

impl LanceDbEvolutionAdapter {
    pub fn open_with_embedder(
        path: impl AsRef<Path>,
        embedder: Arc<dyn EmbeddingPort>,
    ) -> Result<Self, MemoryStoreError> {
        let path = path.as_ref();
        std::fs::create_dir_all(path).map_err(|e| MemoryStoreError::Io {
            reason: e.to_string(),
        })?;
        let uri = path.to_str().ok_or_else(|| MemoryStoreError::Io {
            reason: "path is not utf-8".into(),
        })?;
        let db = rt()
            .block_on(async { lancedb::connect(uri).execute().await })
            .map_err(map_lance)?;
        let adapter = Self { db, embedder: Some(embedder) };
        rt().block_on(adapter.ensure_table())?;
        Ok(adapter)
    }

    #[cfg(test)]
    pub fn open(path: impl AsRef<Path>) -> Result<Self, MemoryStoreError> {
        Self::open_with_embedder(path, Arc::new(LocalHashingEmbedder))
    }

    pub fn open_maintenance(path: impl AsRef<Path>) -> Result<Self, MemoryStoreError> {
        let path = path.as_ref();
        std::fs::create_dir_all(path).map_err(|e| MemoryStoreError::Io {
            reason: e.to_string(),
        })?;
        let uri = path.to_str().ok_or_else(|| MemoryStoreError::Io {
            reason: "path is not utf-8".into(),
        })?;
        let db = rt()
            .block_on(async { lancedb::connect(uri).execute().await })
            .map_err(map_lance)?;
        let adapter = Self { db, embedder: None };
        rt().block_on(adapter.ensure_table())?;
        Ok(adapter)
    }

    fn require_embedder(&self) -> Result<&dyn EmbeddingPort, MemoryStoreError> {
        self.embedder.as_deref().ok_or_else(|| MemoryStoreError::EmbeddingFailed {
            reason: "embedding provider unresolved".into(),
        })
    }

    pub fn row_count(&self) -> Result<usize, MemoryStoreError> {
        rt().block_on(async {
            let table = self
                .db
                .open_table(TABLE_EVOLUTION)
                .execute()
                .await
                .map_err(map_lance)?;
            table.count_rows(None).await.map_err(map_lance)
        })
    }

    /// Compacta fragmentos y poda versiones antiguas de `TABLE_EVOLUTION` (API pública pin 0.37.1).
    /// Idempotente: una segunda llamada debe devolver `Ok` (L-COMPACT / L-THRESHOLD).
    pub fn compact_versions(&self) -> Result<EvolutionCompactReport, MemoryStoreError> {
        rt().block_on(async {
            let table = self
                .db
                .open_table(TABLE_EVOLUTION)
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
            Ok(EvolutionCompactReport {
                table: TABLE_EVOLUTION,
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
        if names.iter().any(|n| n == TABLE_EVOLUTION) {
            let table = self
                .db
                .open_table(TABLE_EVOLUTION)
                .execute()
                .await
                .map_err(map_lance)?;
            let schema = table.schema().await.map_err(map_lance)?;
            embedding_dim_of(schema.as_ref())?;
            Ok(())
        } else {
            self.db
                .create_empty_table(TABLE_EVOLUTION, evolution_schema())
                .execute()
                .await
                .map_err(map_lance)?;
            Ok(())
        }
    }

    async fn collect_stamp_rows(
        &self,
    ) -> Result<Vec<(String, u16, usize)>, MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_EVOLUTION)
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

    pub fn reindex_embeddings(&self, dry_run: bool) -> Result<EvolutionReindexReport, MemoryStoreError> {
        self.reindex_embeddings_with_batch(dry_run, REINDEX_BATCH_SIZE)
    }

    #[cfg(test)]
    pub fn reindex_embeddings_batched(
        &self,
        dry_run: bool,
        batch_size: usize,
    ) -> Result<EvolutionReindexReport, MemoryStoreError> {
        self.reindex_embeddings_with_batch(dry_run, batch_size.max(1))
    }

    fn reindex_embeddings_with_batch(
        &self,
        dry_run: bool,
        batch_size: usize,
    ) -> Result<EvolutionReindexReport, MemoryStoreError> {
        let embedder = self.require_embedder()?;
        let desc = embedder.descriptor();
        let table = rt().block_on(async {
            self.db
                .open_table(TABLE_EVOLUTION)
                .execute()
                .await
                .map_err(map_lance)
        })?;
        let stream = rt().block_on(async {
            table.query().execute().await.map_err(map_lance)
        })?;
        let batches: Vec<RecordBatch> = rt()
            .block_on(async { stream.try_collect().await.map_err(map_lance) })?;
        let events = batches_to_events(&batches)?;
        let stamps = Self::stamp_rows_from_batches(&batches)?;
        if events.len() != stamps.len() {
            return Err(MemoryStoreError::StoreCorrupt {
                reason: "event/stamp row count mismatch".into(),
            });
        }
        let mut reindexed_count = 0usize;
        let mut skipped_homogeneous = 0usize;
        let mut pending: Vec<EvolutionEvent> = Vec::new();
        for (event, (model, dim, _)) in events.into_iter().zip(stamps) {
            let heterogeneous = model != desc.model || dim as usize != desc.dim;
            if !heterogeneous {
                skipped_homogeneous += 1;
                continue;
            }
            reindexed_count += 1;
            if dry_run {
                continue;
            }
            pending.push(event);
        }
        if !dry_run {
            for chunk in pending.chunks(batch_size) {
                let texts: Vec<&str> = chunk.iter().map(|e| e.payload.as_str()).collect();
                let vectors = embedder.embed_batch(&texts).map_err(map_embedding_guard)?;
                if vectors.len() != chunk.len() {
                    return Err(MemoryStoreError::EmbeddingFailed {
                        reason: "batch cardinality mismatch".into(),
                    });
                }
                rt().block_on(self.merge_events_batch(chunk, &vectors))?;
            }
        }
        Ok(EvolutionReindexReport {
            reindexed_count,
            skipped_homogeneous,
        })
    }

    async fn merge_events_batch(
        &self,
        events: &[EvolutionEvent],
        embeddings: &[Vec<f32>],
    ) -> Result<(), MemoryStoreError> {
        let stamp = self.require_embedder()?.descriptor();
        let schema = evolution_schema();
        let batch = events_to_batch(events, embeddings, &stamp)?;
        let reader = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema);
        let table = self
            .db
            .open_table(TABLE_EVOLUTION)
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

    async fn upsert(&self, event: EvolutionEvent) -> Result<(), MemoryStoreError> {
        let stamps = self.collect_stamp_rows().await?;
        assert_rows_compatible_with_port(&stamps, self.require_embedder()?)
            .map_err(map_embedding_guard)?;
        self.upsert_unchecked(event).await
    }

    async fn upsert_unchecked(&self, mut event: EvolutionEvent) -> Result<(), MemoryStoreError> {
        self.upsert_body(&mut event).await?;
        self.merge_event(event).await
    }

    async fn upsert_body(&self, event: &mut EvolutionEvent) -> Result<(), MemoryStoreError> {
        if is_zero_or_missing(&event.embedding) {
            let vec = self
                .require_embedder()?
                .embed_text(&event.payload)
                .map_err(map_embedding_guard)?;
            event.embedding = Some(vec);
        } else if let Some(v) = event.embedding.as_ref() {
            validate_embedding_dim(v)?;
        }
        Ok(())
    }

    async fn merge_event(&self, event: EvolutionEvent) -> Result<(), MemoryStoreError> {
        let embedding = event.embedding.clone().ok_or_else(|| {
            MemoryStoreError::EmbeddingFailed {
                reason: "embedding missing after generate".into(),
            }
        })?;
        let stamp = self.require_embedder()?.descriptor();
        let schema = evolution_schema();
        let batch = event_to_batch(&event, &embedding, &stamp)?;
        let reader = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema);
        let table = self
            .db
            .open_table(TABLE_EVOLUTION)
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

    async fn query_filter(&self, filter: &str) -> Result<Vec<EvolutionEvent>, MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_EVOLUTION)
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
        batches_to_events(&batches)
    }

    async fn knn(
        &self,
        query: &[f32],
        limit: usize,
    ) -> Result<Vec<EvolutionEvent>, MemoryStoreError> {
        validate_embedding_dim(query)?;
        if limit == 0 {
            return Ok(vec![]);
        }
        let table = self
            .db
            .open_table(TABLE_EVOLUTION)
            .execute()
            .await
            .map_err(map_lance)?;
        let n = table.count_rows(None).await.map_err(map_lance)?;
        if n == 0 {
            return Ok(vec![]);
        }
        let stamps = self.collect_stamp_rows().await?;
        assert_rows_compatible_with_port(&stamps, self.require_embedder()?)
            .map_err(map_embedding_guard)?;
        let stream = table
            .query()
            .nearest_to(query)
            .map_err(map_lance)?
            .limit(limit)
            .execute()
            .await
            .map_err(map_lance)?;
        let batches: Vec<RecordBatch> = stream.try_collect().await.map_err(map_lance)?;
        batches_to_events(&batches)
    }
}

impl EvolutionStore for LanceDbEvolutionAdapter {
    type Error = MemoryStoreError;

    fn store_event(&self, event: EvolutionEvent) -> Result<(), Self::Error> {
        rt().block_on(self.upsert(event))
    }

    fn get_event_by_id(&self, id: &str) -> Result<Option<EvolutionEvent>, Self::Error> {
        let filter = format!("id = '{}'", sql_quote(id));
        let rows = rt().block_on(self.query_filter(&filter))?;
        Ok(rows.into_iter().next())
    }

    fn search_similar_events(
        &self,
        query_embedding: &[f32],
        limit: usize,
    ) -> Result<Vec<EvolutionEvent>, Self::Error> {
        rt().block_on(self.knn(query_embedding, limit))
    }
}

/// Importa JSON legado. Si `id` ya está indexado, no llama `store_event` (evita versión Lance).
/// `imported_count` cuenta inserciones nuevas; `skipped_count` cuenta ids ya presentes.
pub fn import_legacy_evolution_json(
    src_dir: &Path,
    adapter: &LanceDbEvolutionAdapter,
) -> Result<LegacyImportReport, MemoryStoreError> {
    let rd = match fs::read_dir(src_dir) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(LegacyImportReport {
                imported_count: 0,
                skipped_count: 0,
            })
        }
        Err(e) => {
            return Err(MemoryStoreError::Io {
                reason: e.to_string(),
            })
        }
    };
    let mut imported_count = 0usize;
    let mut skipped_count = 0usize;
    for ent in rd {
        let ent = ent.map_err(|e| MemoryStoreError::Io {
            reason: e.to_string(),
        })?;
        let path = ent.path();
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if !name.ends_with(".json") || name.ends_with(".tmp") {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| MemoryStoreError::Io {
            reason: e.to_string(),
        })?;
        let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| MemoryStoreError::Io {
            reason: format!("{}: {e}", path.display()),
        })?;
        let id = v
            .get("id")
            .and_then(|x| x.as_str())
            .ok_or_else(|| MemoryStoreError::Io {
                reason: format!("{} missing id", path.display()),
            })?
            .to_string();
        if adapter.get_event_by_id(&id)?.is_some() {
            skipped_count += 1;
            continue;
        }
        let polarity = polarity_from_str(
            v.get("polarity")
                .and_then(|x| x.as_str())
                .unwrap_or("StructuralFracture"),
        )?;
        let payload = match v.get("payload") {
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
            None => String::new(),
        };
        let operational_metadata = v
            .get("operational_metadata")
            .cloned()
            .unwrap_or(serde_json::json!({}));
        let embedding = v.get("embedding").and_then(|e| {
            e.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_f64().map(|f| f as f32))
                    .collect::<Vec<f32>>()
            })
        });
        let event = EvolutionEvent {
            id,
            polarity,
            payload,
            operational_metadata,
            embedding,
        };
        adapter.store_event(event)?;
        imported_count += 1;
    }
    Ok(LegacyImportReport {
        imported_count,
        skipped_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lancedb::arrow::arrow_array::Array;
    use serde_json::json;
    use sddia_core_memory::embedding::{EmbeddingDescriptor, EmbeddingError, EmbeddingPort};
    use sddia_core_memory::services::inference_binding::LocalHashingEmbedder;
    use std::sync::Arc;
    use tempfile::tempdir;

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

    fn fixture_vec(first: f32) -> Vec<f32> {
        let mut v = vec![0.0f32; EMBEDDING_DIM];
        v[0] = first;
        v
    }

    #[test]
    fn evolution_roundtrip_after_reopen() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let event = EvolutionEvent {
            id: "evt-roundtrip".into(),
            polarity: SpatialPolarity::EfficientSymmetry,
            payload: "payload-stable".into(),
            operational_metadata: json!({"success": true, "entity_id": "feature"}),
            embedding: Some(fixture_vec(1.0)),
        };
        {
            let adapter = LanceDbEvolutionAdapter::open(&path).unwrap();
            adapter.store_event(event.clone()).unwrap();
        }
        let adapter = LanceDbEvolutionAdapter::open(&path).unwrap();
        let got = adapter.get_event_by_id("evt-roundtrip").unwrap().unwrap();
        assert_eq!(got.payload, "payload-stable");
        assert_eq!(got.polarity, SpatialPolarity::EfficientSymmetry);
        assert_eq!(got.operational_metadata["entity_id"], json!("feature"));
        assert_eq!(got.embedding.as_ref().unwrap()[0], 1.0);
    }

    #[test]
    fn duplicate_ids_are_idempotent() {
        let dir = tempdir().unwrap();
        let adapter = LanceDbEvolutionAdapter::open(dir.path().join("lancedb")).unwrap();
        let event = EvolutionEvent {
            id: "evt-dup".into(),
            polarity: SpatialPolarity::StructuralFracture,
            payload: "once".into(),
            operational_metadata: json!({}),
            embedding: Some(fixture_vec(0.5)),
        };
        adapter.store_event(event.clone()).unwrap();
        adapter.store_event(event).unwrap();
        assert_eq!(adapter.row_count().unwrap(), 1);
        assert!(adapter.get_event_by_id("evt-dup").unwrap().is_some());
    }

    #[test]
    fn wrong_vector_dimension_is_rejected() {
        let dir = tempdir().unwrap();
        let adapter = LanceDbEvolutionAdapter::open(dir.path().join("lancedb")).unwrap();
        let event = EvolutionEvent {
            id: "evt-dim".into(),
            polarity: SpatialPolarity::EfficientSymmetry,
            payload: "x".into(),
            operational_metadata: json!({}),
            embedding: Some(vec![0.1; 8]),
        };
        let err = adapter.store_event(event).unwrap_err();
        assert!(matches!(
            err,
            MemoryStoreError::DimensionMismatch {
                expected: 384,
                actual: 8
            }
        ));
    }

    #[test]
    fn schema_mismatch_is_rejected() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        std::fs::create_dir_all(&path).unwrap();
        let item = Arc::new(Field::new("item", DataType::Float32, true));
        let wrong = Arc::new(Schema::new(vec![
            Field::new("id", DataType::Utf8, false),
            Field::new(
                "embedding",
                DataType::FixedSizeList(item, 8),
                false,
            ),
        ]));
        rt().block_on(async {
            let db = lancedb::connect(path.to_str().unwrap())
                .execute()
                .await
                .unwrap();
            db.create_empty_table(TABLE_EVOLUTION, wrong)
                .execute()
                .await
                .unwrap();
        });
        let err = match LanceDbEvolutionAdapter::open(&path) {
            Err(e) => e,
            Ok(_) => panic!("expected schema incompatible"),
        };
        assert!(matches!(err, MemoryStoreError::SchemaIncompatible { .. }));
    }

    #[test]
    fn import_legacy_json_is_idempotent() {
        let dir = tempdir().unwrap();
        let json_dir = dir.path().join("evolution");
        std::fs::create_dir_all(&json_dir).unwrap();
        let rec = json!({
            "id": "legacy-1",
            "polarity": "EfficientSymmetry",
            "payload": "legacy-payload",
            "operational_metadata": {"k": 1},
            "embedding": null
        });
        let fixture_name = "legacy-1.json";
        assert!(fixture_name.len() <= 128);
        std::fs::write(json_dir.join(fixture_name), serde_json::to_string(&rec).unwrap()).unwrap();
        let adapter = LanceDbEvolutionAdapter::open(dir.path().join("lancedb")).unwrap();
        let first = import_legacy_evolution_json(&json_dir, &adapter).unwrap();
        assert_eq!(first.imported_count, 1);
        assert_eq!(first.skipped_count, 0);
        let second = import_legacy_evolution_json(&json_dir, &adapter).unwrap();
        assert_eq!(second.imported_count, 0);
        assert_eq!(second.skipped_count, 1);
        assert_eq!(adapter.row_count().unwrap(), 1);
        let got = adapter.get_event_by_id("legacy-1").unwrap().unwrap();
        assert_eq!(got.payload, "legacy-payload");
    }

    fn lance_hint_version(lance_root: &std::path::Path, table: &str) -> u64 {
        let hint = lance_root
            .join(format!("{table}.lance"))
            .join("_versions")
            .join("latest_version_hint.json");
        let text = std::fs::read_to_string(&hint).expect("latest_version_hint");
        let v: serde_json::Value = serde_json::from_str(&text).expect("hint json");
        v["version"].as_u64().expect("version")
    }

    #[test]
    fn aut334_import_skips_existing_ids_without_new_versions() {
        let dir = tempdir().unwrap();
        let json_dir = dir.path().join("evolution");
        std::fs::create_dir_all(&json_dir).unwrap();
        let rec = json!({
            "id": "legacy-aut334",
            "polarity": "EfficientSymmetry",
            "payload": "aut334-payload",
            "operational_metadata": {"k": 1},
            "embedding": null
        });
        let fixture_name = "legacy-aut334.json";
        assert!(fixture_name.len() <= 128);
        let fixture_path = json_dir.join(fixture_name);
        let original = serde_json::to_string(&rec).unwrap();
        std::fs::write(&fixture_path, &original).unwrap();
        let lance_root = dir.path().join("lancedb");
        let adapter = LanceDbEvolutionAdapter::open(&lance_root).unwrap();
        let first = import_legacy_evolution_json(&json_dir, &adapter).unwrap();
        assert_eq!(first.imported_count, 1);
        assert_eq!(first.skipped_count, 0);
        assert_eq!(adapter.row_count().unwrap(), 1);
        let versions_after_first = lance_hint_version(&lance_root, TABLE_EVOLUTION);
        let second = import_legacy_evolution_json(&json_dir, &adapter).unwrap();
        assert_eq!(second.imported_count, 0);
        assert_eq!(second.skipped_count, 1);
        assert_eq!(adapter.row_count().unwrap(), 1);
        let versions_after_second = lance_hint_version(&lance_root, TABLE_EVOLUTION);
        assert_eq!(
            versions_after_second, versions_after_first,
            "segunda pasada no debe crear versiones Lance"
        );
        assert_eq!(std::fs::read_to_string(&fixture_path).unwrap(), original);
        let got = adapter.get_event_by_id("legacy-aut334").unwrap().unwrap();
        assert_eq!(got.payload, "aut334-payload");
    }

    #[test]
    fn compact_versions_is_idempotent_and_preserves_rows() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let event = EvolutionEvent {
            id: "evt-compact".into(),
            polarity: SpatialPolarity::EfficientSymmetry,
            payload: "compact-stable".into(),
            operational_metadata: json!({"k": "v"}),
            embedding: Some(fixture_vec(0.25)),
        };
        let adapter = LanceDbEvolutionAdapter::open(&path).unwrap();
        adapter.store_event(event).unwrap();
        let first = adapter.compact_versions().unwrap();
        assert_eq!(first.table, TABLE_EVOLUTION);
        assert!(first.compacted);
        let second = adapter.compact_versions().unwrap();
        assert!(second.compacted);
        let got = adapter.get_event_by_id("evt-compact").unwrap().unwrap();
        assert_eq!(got.payload, "compact-stable");
        assert_eq!(got.operational_metadata["k"], json!("v"));
        assert_eq!(adapter.row_count().unwrap(), 1);
    }

    #[test]
    fn evolution_schema_fields_are_canonical() {
        let schema = evolution_schema();
        let names: Vec<&str> = schema.fields().iter().map(|f| f.name().as_str()).collect();
        assert_eq!(
            names,
            vec![
                "id",
                "polarity",
                "payload",
                "operational_metadata",
                "embedding",
                "embedding_model",
                "embedding_dim",
                "embedding_norm",
            ]
        );
    }

    #[test]
    fn reindex_embeddings_selective_dry_run_idempotent_preserves_fields() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let legacy = Arc::new(LocalHashingEmbedder);
        let legacy_adapter =
            LanceDbEvolutionAdapter::open_with_embedder(&path, legacy).expect("open legacy");
        let event_legacy = EvolutionEvent {
            id: "evt-legacy".into(),
            polarity: SpatialPolarity::StructuralFracture,
            payload: "legacy-payload".into(),
            operational_metadata: json!({"source": "reindex-test"}),
            embedding: None,
        };
        legacy_adapter.store_event(event_legacy.clone()).expect("seed legacy");

        legacy_adapter
            .store_event(EvolutionEvent {
                id: "evt-legacy-b".into(),
                polarity: SpatialPolarity::EfficientSymmetry,
                payload: "second-legacy".into(),
                operational_metadata: json!({"source": "second"}),
                embedding: None,
            })
            .expect("seed second legacy");

        let target = Arc::new(ReindexTargetStub {
            desc: EmbeddingDescriptor {
                provider: "test".into(),
                model: "gemini-embedding-001".into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        });
        let target_adapter =
            LanceDbEvolutionAdapter::open_with_embedder(&path, target).expect("open target");

        let dry = target_adapter.reindex_embeddings(true).expect("dry_run");
        assert_eq!(dry.reindexed_count, 2);
        assert_eq!(dry.skipped_homogeneous, 0);

        let still_legacy = target_adapter.get_event_by_id("evt-legacy").unwrap().unwrap();
        assert_eq!(still_legacy.payload, "legacy-payload");
        assert_eq!(still_legacy.polarity, SpatialPolarity::StructuralFracture);
        assert_eq!(still_legacy.operational_metadata["source"], json!("reindex-test"));

        let applied = target_adapter.reindex_embeddings(false).expect("apply");
        assert_eq!(applied.reindexed_count, 2);
        let second = target_adapter.reindex_embeddings(false).expect("idempotent");
        assert_eq!(second.reindexed_count, 0);
        assert_eq!(second.skipped_homogeneous, 2);

        let got = target_adapter.get_event_by_id("evt-legacy").unwrap().unwrap();
        assert_eq!(got.id, "evt-legacy");
        assert_eq!(got.payload, event_legacy.payload);
        assert_eq!(got.polarity, event_legacy.polarity);
        assert_eq!(got.operational_metadata, event_legacy.operational_metadata);
    }

    struct GuardStubEmbedder {
        desc: EmbeddingDescriptor,
    }

    impl EmbeddingPort for GuardStubEmbedder {
        fn embed_text(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
            LocalHashingEmbedder.embed_text(text)
        }

        fn descriptor(&self) -> EmbeddingDescriptor {
            self.desc.clone()
        }
    }

    fn event_to_batch_dim_column(
        event: &EvolutionEvent,
        embedding: &[f32],
        stamp: &EmbeddingDescriptor,
        dim_column: u16,
    ) -> Result<RecordBatch, MemoryStoreError> {
        let batch = event_to_batch(event, embedding, stamp)?;
        let schema = evolution_schema();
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
    fn guard_model_mismatch_on_vector_query() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let hashing = Arc::new(LocalHashingEmbedder);
        let adapter = LanceDbEvolutionAdapter::open_with_embedder(&path, hashing).unwrap();
        adapter
            .store_event(EvolutionEvent {
                id: "g1".into(),
                polarity: SpatialPolarity::EfficientSymmetry,
                payload: "p".into(),
                operational_metadata: json!({}),
                embedding: None,
            })
            .unwrap();
        let other = Arc::new(GuardStubEmbedder {
            desc: EmbeddingDescriptor {
                provider: "mock".into(),
                model: "other-model".into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        });
        let probe = LanceDbEvolutionAdapter::open_with_embedder(&path, other).unwrap();
        let err = probe
            .search_similar_events(&vec![0.0; EMBEDDING_DIM], 1)
            .unwrap_err();
        assert!(err.to_string().contains("model mismatch"));
    }

    #[test]
    fn guard_dimension_mismatch_on_vector_query_from_stamp_column() {
        const WRONG_DIM: u16 = 128;
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let hashing = Arc::new(LocalHashingEmbedder);
        let adapter = LanceDbEvolutionAdapter::open_with_embedder(&path, hashing.clone()).unwrap();
        adapter
            .store_event(EvolutionEvent {
                id: "g-dim".into(),
                polarity: SpatialPolarity::EfficientSymmetry,
                payload: "p".into(),
                operational_metadata: json!({}),
                embedding: None,
            })
            .unwrap();
        let event = adapter.get_event_by_id("g-dim").unwrap().unwrap();
        let embedding = event.embedding.clone().expect("vec");
        let stamp = hashing.descriptor();
        let corrupt =
            event_to_batch_dim_column(&event, &embedding, &stamp, WRONG_DIM).expect("batch");
        rt().block_on(async {
            let db = lancedb::connect(path.to_str().unwrap())
                .execute()
                .await
                .unwrap();
            let table = db.open_table(TABLE_EVOLUTION).execute().await.unwrap();
            let schema = evolution_schema();
            let reader = RecordBatchIterator::new(vec![Ok(corrupt)].into_iter(), schema);
            let mut merge = table.merge_insert(&["id"]);
            merge
                .when_matched_update_all(None)
                .when_not_matched_insert_all();
            merge.execute(Box::new(reader)).await.unwrap();
        });
        let same_model = Arc::new(GuardStubEmbedder {
            desc: EmbeddingDescriptor {
                provider: "test".into(),
                model: stamp.model.clone(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        });
        let probe = LanceDbEvolutionAdapter::open_with_embedder(&path, same_model).unwrap();
        let err = probe
            .search_similar_events(&vec![0.0; EMBEDDING_DIM], 1)
            .unwrap_err();
        assert!(matches!(
            err,
            MemoryStoreError::DimensionMismatch {
                expected: 384,
                actual: 128
            }
        ));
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

    fn seed_legacy_events(path: &std::path::Path, n: usize) {
        let legacy = Arc::new(LocalHashingEmbedder);
        let adapter = LanceDbEvolutionAdapter::open_with_embedder(path, legacy).unwrap();
        for i in 0..n {
            adapter
                .store_event(EvolutionEvent {
                    id: format!("evt-ac2-{i}"),
                    polarity: SpatialPolarity::EfficientSymmetry,
                    payload: format!("payload-{i}"),
                    operational_metadata: serde_json::json!({"i": i}),
                    embedding: None,
                })
                .unwrap();
        }
    }

    #[test]
    fn ac2_reindex_uses_embed_batch() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        seed_legacy_events(&path, 3);
        let spy = Arc::new(BatchSpy::new());
        let repo = LanceDbEvolutionAdapter::open_with_embedder(&path, spy.clone()).unwrap();
        let dry = repo.reindex_embeddings(true).unwrap();
        assert_eq!(dry.reindexed_count, 3);
        assert_eq!(spy.embed_batch_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert_eq!(spy.embed_text_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        let applied = repo.reindex_embeddings(false).unwrap();
        assert_eq!(applied.reindexed_count, 3);
        assert!(spy.embed_batch_calls.load(std::sync::atomic::Ordering::SeqCst) >= 1);
        assert_eq!(spy.embed_text_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        let second = repo.reindex_embeddings(false).unwrap();
        assert_eq!(second.reindexed_count, 0);
    }

    #[test]
    fn ac2_reindex_resumes_after_partial_batch() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        seed_legacy_events(&path, 4);
        let spy = Arc::new(BatchSpy::new());
        spy.fail_on_batch.store(2, std::sync::atomic::Ordering::SeqCst);
        let repo = LanceDbEvolutionAdapter::open_with_embedder(&path, spy.clone()).unwrap();
        let err = repo.reindex_embeddings_batched(false, 2);
        assert!(err.is_err());
        spy.fail_on_batch.store(0, std::sync::atomic::Ordering::SeqCst);
        let resume_spy = Arc::new(BatchSpy::new());
        let repo2 = LanceDbEvolutionAdapter::open_with_embedder(&path, resume_spy.clone()).unwrap();
        let resumed = repo2.reindex_embeddings_batched(false, 2).unwrap();
        assert_eq!(resumed.reindexed_count, 2);
        let done = repo2.reindex_embeddings_batched(false, 2).unwrap();
        assert_eq!(done.reindexed_count, 0);
        assert_eq!(done.skipped_homogeneous, 4);
    }
}
