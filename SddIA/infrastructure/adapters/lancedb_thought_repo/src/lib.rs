use lancedb::arrow::arrow_array::builder::{FixedSizeListBuilder, Float32Builder, StringBuilder, UInt16Builder};
use lancedb::arrow::arrow_array::cast::AsArray;
use lancedb::arrow::arrow_array::types::{Float32Type, UInt16Type};
use lancedb::arrow::arrow_array::{Array, RecordBatch, RecordBatchIterator};
use lancedb::arrow::arrow_schema::{DataType, Field, Schema};
use futures::TryStreamExt;
use lancedb::query::{ExecutableQuery, QueryBase};
use lancedb::table::{CompactionOptions, Duration, OptimizeAction};
use sddia_core_memory::error::MemoryStoreError;
use sddia_core_memory::models::thought_node::ThoughtNode;
use sddia_core_memory::ports::ThoughtGraphRepository;
use sddia_core_memory::embedding::{
    assert_rows_compatible_with_port, EmbeddingDescriptor, EmbeddingError, EmbeddingPort,
};
use sddia_core_memory::services::inference_binding::validate_embedding_dim;
use sddia_core_memory::EMBEDDING_DIM;
#[cfg(test)]
use sddia_core_memory::services::inference_binding::LocalHashingEmbedder;
use std::path::Path;
use std::sync::{Arc, OnceLock};

pub const TABLE_THOUGHT: &str = "thought_graph_collection";
const REINDEX_BATCH_SIZE: usize = 100;

/// Informe observacional de compactación/prune sobre la tabla `thought_graph_collection`.
/// Los contadores opcionales no son oráculos de aceptación (L-THRESHOLD).
pub struct ThoughtCompactReport {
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

fn sql_quote(value: &str) -> String {
    value.replace('\'', "''")
}

fn thought_schema() -> Arc<Schema> {
    let item = Arc::new(Field::new("item", DataType::Float32, true));
    Arc::new(Schema::new(vec![
        Field::new("node_id", DataType::Utf8, false),
        Field::new("parent_id", DataType::Utf8, true),
        Field::new("content", DataType::Utf8, false),
        Field::new("metadata", DataType::Utf8, false),
        Field::new("friction_trace", DataType::Utf8, true),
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

fn thought_to_batch(
    thought: &ThoughtNode,
    embedding: &[f32],
    stamp: &EmbeddingDescriptor,
) -> Result<RecordBatch, MemoryStoreError> {
    validate_embedding_dim(embedding)?;
    let schema = thought_schema();
    let mut node_id = StringBuilder::new();
    node_id.append_value(&thought.node_id);
    let mut parent_id = StringBuilder::new();
    match &thought.parent_id {
        Some(v) => parent_id.append_value(v),
        None => parent_id.append_null(),
    }
    let mut content = StringBuilder::new();
    content.append_value(&thought.content);
    let mut metadata = StringBuilder::new();
    metadata.append_value(serde_json::to_string(&thought.metadata).map_err(|e| {
        MemoryStoreError::Io {
            reason: e.to_string(),
        }
    })?);
    let mut friction = StringBuilder::new();
    match &thought.friction_trace {
        Some(v) => friction.append_value(v),
        None => friction.append_null(),
    }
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
            Arc::new(node_id.finish()),
            Arc::new(parent_id.finish()),
            Arc::new(content.finish()),
            Arc::new(metadata.finish()),
            Arc::new(friction.finish()),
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

fn thoughts_to_batch(
    thoughts: &[ThoughtNode],
    embeddings: &[Vec<f32>],
    stamp: &EmbeddingDescriptor,
) -> Result<RecordBatch, MemoryStoreError> {
    if thoughts.len() != embeddings.len() {
        return Err(MemoryStoreError::EmbeddingFailed {
            reason: "batch cardinality mismatch".into(),
        });
    }
    let schema = thought_schema();
    let mut node_id = StringBuilder::new();
    let mut parent_id = StringBuilder::new();
    let mut content = StringBuilder::new();
    let mut metadata = StringBuilder::new();
    let mut friction = StringBuilder::new();
    let mut floats = Float32Builder::with_capacity(thoughts.len() * EMBEDDING_DIM);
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
    for thought in thoughts {
        node_id.append_value(&thought.node_id);
        match &thought.parent_id {
            Some(v) => parent_id.append_value(v),
            None => parent_id.append_null(),
        }
        content.append_value(&thought.content);
        metadata.append_value(serde_json::to_string(&thought.metadata).map_err(|e| {
            MemoryStoreError::Io {
                reason: e.to_string(),
            }
        })?);
        match &thought.friction_trace {
            Some(v) => friction.append_value(v),
            None => friction.append_null(),
        }
        list.append(true);
        model.append_value(&stamp.model);
        dim.append_value(stamp.dim as u16);
        norm.append_value(&stamp.norm);
    }
    RecordBatch::try_new(
        schema,
        vec![
            Arc::new(node_id.finish()),
            Arc::new(parent_id.finish()),
            Arc::new(content.finish()),
            Arc::new(metadata.finish()),
            Arc::new(friction.finish()),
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

fn batches_to_thoughts(batches: &[RecordBatch]) -> Result<Vec<ThoughtNode>, MemoryStoreError> {
    let mut out = Vec::new();
    for batch in batches {
        let node_id = batch
            .column_by_name("node_id")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing node_id".into(),
            })?
            .as_string::<i32>();
        let parent_id = batch
            .column_by_name("parent_id")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing parent_id".into(),
            })?
            .as_string::<i32>();
        let content = batch
            .column_by_name("content")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing content".into(),
            })?
            .as_string::<i32>();
        let metadata = batch
            .column_by_name("metadata")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing metadata".into(),
            })?
            .as_string::<i32>();
        let friction = batch
            .column_by_name("friction_trace")
            .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
                reason: "missing friction_trace".into(),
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
            out.push(ThoughtNode {
                node_id: node_id.value(i).to_string(),
                parent_id: if parent_id.is_null(i) {
                    None
                } else {
                    Some(parent_id.value(i).to_string())
                },
                content: content.value(i).to_string(),
                metadata: meta,
                friction_trace: if friction.is_null(i) {
                    None
                } else {
                    Some(friction.value(i).to_string())
                },
                embedding: Some(vec),
            });
        }
    }
    Ok(out)
}

pub struct ThoughtReindexReport {
    pub reindexed_count: usize,
    pub skipped_homogeneous: usize,
}

pub struct LanceDbThoughtRepo {
    db: lancedb::Connection,
    embedder: Option<Arc<dyn EmbeddingPort>>,
}

impl LanceDbThoughtRepo {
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
        let repo = Self { db, embedder: Some(embedder) };
        rt().block_on(repo.ensure_table())?;
        Ok(repo)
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
        let repo = Self { db, embedder: None };
        rt().block_on(repo.ensure_table())?;
        Ok(repo)
    }

    fn require_embedder(&self) -> Result<&dyn EmbeddingPort, MemoryStoreError> {
        self.embedder.as_deref().ok_or_else(|| MemoryStoreError::EmbeddingFailed {
            reason: "embedding provider unresolved".into(),
        })
    }

    /// Compacta fragmentos y poda versiones antiguas de `TABLE_THOUGHT` (API pública pin 0.37.1).
    /// Idempotente: una segunda llamada debe devolver `Ok` (L-COMPACT / L-THRESHOLD).
    pub fn compact_versions(&self) -> Result<ThoughtCompactReport, MemoryStoreError> {
        rt().block_on(async {
            let table = self
                .db
                .open_table(TABLE_THOUGHT)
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
            Ok(ThoughtCompactReport {
                table: TABLE_THOUGHT,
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
        if names.iter().any(|n| n == TABLE_THOUGHT) {
            let table = self
                .db
                .open_table(TABLE_THOUGHT)
                .execute()
                .await
                .map_err(map_lance)?;
            let schema = table.schema().await.map_err(map_lance)?;
            embedding_dim_of(schema.as_ref())?;
            Ok(())
        } else {
            self.db
                .create_empty_table(TABLE_THOUGHT, thought_schema())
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
            .open_table(TABLE_THOUGHT)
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

    pub fn reindex_embeddings(&self, dry_run: bool) -> Result<ThoughtReindexReport, MemoryStoreError> {
        self.reindex_embeddings_with_batch(dry_run, REINDEX_BATCH_SIZE)
    }

    #[cfg(test)]
    pub fn reindex_embeddings_batched(
        &self,
        dry_run: bool,
        batch_size: usize,
    ) -> Result<ThoughtReindexReport, MemoryStoreError> {
        self.reindex_embeddings_with_batch(dry_run, batch_size.max(1))
    }

    fn reindex_embeddings_with_batch(
        &self,
        dry_run: bool,
        batch_size: usize,
    ) -> Result<ThoughtReindexReport, MemoryStoreError> {
        let embedder = self.require_embedder()?;
        let desc = embedder.descriptor();
        let batches: Vec<RecordBatch> = rt().block_on(async {
            let table = self
                .db
                .open_table(TABLE_THOUGHT)
                .execute()
                .await
                .map_err(map_lance)?;
            let stream = table.query().execute().await.map_err(map_lance)?;
            stream.try_collect().await.map_err(map_lance)
        })?;
        let thoughts = batches_to_thoughts(&batches)?;
        let stamps = Self::stamp_rows_from_batches(&batches)?;
        if thoughts.len() != stamps.len() {
            return Err(MemoryStoreError::StoreCorrupt {
                reason: "thought/stamp row count mismatch".into(),
            });
        }
        let mut reindexed_count = 0usize;
        let mut skipped_homogeneous = 0usize;
        let mut pending: Vec<ThoughtNode> = Vec::new();
        for (thought, (model, dim, _)) in thoughts.into_iter().zip(stamps) {
            let heterogeneous = model != desc.model || dim as usize != desc.dim;
            if !heterogeneous {
                skipped_homogeneous += 1;
                continue;
            }
            reindexed_count += 1;
            if dry_run {
                continue;
            }
            pending.push(thought);
        }
        if !dry_run {
            for chunk in pending.chunks(batch_size) {
                let texts: Vec<&str> = chunk.iter().map(|th| th.content.as_str()).collect();
                let vectors = embedder.embed_batch(&texts).map_err(map_embedding_guard)?;
                if vectors.len() != chunk.len() {
                    return Err(MemoryStoreError::EmbeddingFailed {
                        reason: "batch cardinality mismatch".into(),
                    });
                }
                rt().block_on(self.merge_thoughts_batch(chunk, &vectors))?;
            }
        }
        Ok(ThoughtReindexReport {
            reindexed_count,
            skipped_homogeneous,
        })
    }

    async fn merge_thoughts_batch(
        &self,
        thoughts: &[ThoughtNode],
        embeddings: &[Vec<f32>],
    ) -> Result<(), MemoryStoreError> {
        let stamp = self.require_embedder()?.descriptor();
        let schema = thought_schema();
        let batch = thoughts_to_batch(thoughts, embeddings, &stamp)?;
        let reader = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema);
        let table = self
            .db
            .open_table(TABLE_THOUGHT)
            .execute()
            .await
            .map_err(map_lance)?;
        let mut merge = table.merge_insert(&["node_id"]);
        merge
            .when_matched_update_all(None)
            .when_not_matched_insert_all();
        merge.execute(Box::new(reader)).await.map_err(map_lance)?;
        Ok(())
    }

    async fn upsert(&self, thought: ThoughtNode) -> Result<(), MemoryStoreError> {
        let stamps = self.collect_stamp_rows().await?;
        assert_rows_compatible_with_port(&stamps, self.require_embedder()?)
            .map_err(map_embedding_guard)?;
        self.upsert_unchecked(thought).await
    }

    async fn upsert_unchecked(&self, thought: ThoughtNode) -> Result<(), MemoryStoreError> {
        let embedding = match thought.embedding.as_ref() {
            Some(v) => {
                validate_embedding_dim(v)?;
                v.clone()
            }
            None => self
                .require_embedder()?
                .embed_text(&thought.content)
                .map_err(map_embedding_guard)?,
        };
        let stamp = self.require_embedder()?.descriptor();
        let schema = thought_schema();
        let batch = thought_to_batch(&thought, &embedding, &stamp)?;
        let reader = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema);
        let table = self
            .db
            .open_table(TABLE_THOUGHT)
            .execute()
            .await
            .map_err(map_lance)?;
        let mut merge = table.merge_insert(&["node_id"]);
        merge
            .when_matched_update_all(None)
            .when_not_matched_insert_all();
        merge.execute(Box::new(reader)).await.map_err(map_lance)?;
        Ok(())
    }

    async fn query_filter(&self, filter: &str) -> Result<Vec<ThoughtNode>, MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_THOUGHT)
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
        batches_to_thoughts(&batches)
    }

    async fn knn(&self, query: &[f32], limit: usize) -> Result<Vec<ThoughtNode>, MemoryStoreError> {
        validate_embedding_dim(query)?;
        if limit == 0 {
            return Ok(vec![]);
        }
        let table = self
            .db
            .open_table(TABLE_THOUGHT)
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
        batches_to_thoughts(&batches)
    }
}

impl ThoughtGraphRepository for LanceDbThoughtRepo {
    type Error = MemoryStoreError;

    fn store_thought(&self, thought: ThoughtNode) -> Result<(), Self::Error> {
        rt().block_on(self.upsert(thought))
    }

    fn get_thought_by_id(&self, node_id: &str) -> Result<Option<ThoughtNode>, Self::Error> {
        let filter = format!("node_id = '{}'", sql_quote(node_id));
        let rows = rt().block_on(self.query_filter(&filter))?;
        Ok(rows.into_iter().next())
    }

    fn get_children(&self, parent_id: &str) -> Result<Vec<ThoughtNode>, Self::Error> {
        let filter = format!("parent_id = '{}'", sql_quote(parent_id));
        rt().block_on(self.query_filter(&filter))
    }

    fn search_similar_thoughts(
        &self,
        query_embedding: &[f32],
        limit: usize,
    ) -> Result<Vec<ThoughtNode>, Self::Error> {
        rt().block_on(self.knn(query_embedding, limit))
    }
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

    fn fixture_vec(first: f32, second: f32) -> Vec<f32> {
        let mut v = vec![0.0f32; EMBEDDING_DIM];
        v[0] = first;
        v[1] = second;
        v
    }

    fn node(content: &str, parent: Option<&str>, embedding: Vec<f32>) -> ThoughtNode {
        let mut n = ThoughtNode::new(
            parent.map(str::to_string),
            content.to_string(),
            json!({"status": "ACTIVE"}),
            None,
        );
        n.embedding = Some(embedding);
        n
    }

    #[test]
    fn thought_roundtrip_after_reopen() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let original = node("roundtrip-content", None, fixture_vec(1.0, 0.0));
        let id = original.node_id.clone();
        {
            let repo = LanceDbThoughtRepo::open(&path).unwrap();
            repo.store_thought(original.clone()).unwrap();
        }
        let repo = LanceDbThoughtRepo::open(&path).unwrap();
        let got = repo.get_thought_by_id(&id).unwrap().expect("row");
        assert_eq!(got.node_id, id);
        assert_eq!(got.content, "roundtrip-content");
        assert_eq!(got.embedding.as_ref().unwrap()[0], 1.0);
    }

    #[test]
    fn thought_children_filtered_by_parent() {
        let dir = tempdir().unwrap();
        let repo = LanceDbThoughtRepo::open(dir.path().join("lancedb")).unwrap();
        let parent = node("parent", None, fixture_vec(1.0, 0.0));
        let c1 = node("c1", Some(&parent.node_id), fixture_vec(0.0, 1.0));
        let c2 = node("c2", Some(&parent.node_id), fixture_vec(0.0, 0.5));
        let other = node("other", None, fixture_vec(0.2, 0.2));
        repo.store_thought(parent.clone()).unwrap();
        repo.store_thought(c1.clone()).unwrap();
        repo.store_thought(c2.clone()).unwrap();
        repo.store_thought(other).unwrap();
        let kids = repo.get_children(&parent.node_id).unwrap();
        let mut ids: Vec<_> = kids.iter().map(|k| k.content.as_str()).collect();
        ids.sort();
        assert_eq!(ids, vec!["c1", "c2"]);
    }

    #[test]
    fn thought_knn_orders_known_vectors() {
        let dir = tempdir().unwrap();
        let repo = LanceDbThoughtRepo::open(dir.path().join("lancedb")).unwrap();
        let a = node("near", None, fixture_vec(1.0, 0.0));
        let b = node("mid", None, fixture_vec(0.8, 0.2));
        let c = node("far", None, fixture_vec(0.0, 1.0));
        repo.store_thought(a.clone()).unwrap();
        repo.store_thought(b.clone()).unwrap();
        repo.store_thought(c.clone()).unwrap();
        let hits = repo
            .search_similar_thoughts(&fixture_vec(1.0, 0.0), 2)
            .unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].content, "near");
        assert_eq!(hits[1].content, "mid");
    }

    #[test]
    fn wrong_vector_dimension_is_rejected() {
        let dir = tempdir().unwrap();
        let repo = LanceDbThoughtRepo::open(dir.path().join("lancedb")).unwrap();
        let mut n = node("bad-dim", None, vec![0.0; 8]);
        n.embedding = Some(vec![0.1; 8]);
        let err = repo.store_thought(n).unwrap_err();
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
            Field::new("node_id", DataType::Utf8, false),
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
            db.create_empty_table(TABLE_THOUGHT, wrong)
                .execute()
                .await
                .unwrap();
        });
        let err = match LanceDbThoughtRepo::open(&path) {
            Err(e) => e,
            Ok(_) => panic!("expected schema incompatible"),
        };
        assert!(matches!(err, MemoryStoreError::SchemaIncompatible { .. }));
    }

    #[test]
    fn aut334_thought_compact_versions_is_idempotent_and_preserves_rows() {
        let dir = tempdir().unwrap();
        let repo = LanceDbThoughtRepo::open(dir.path().join("lancedb")).unwrap();
        let original = node("aut334-compact", None, fixture_vec(0.3, 0.7));
        let id = original.node_id.clone();
        repo.store_thought(original).unwrap();
        let first = repo.compact_versions().unwrap();
        assert_eq!(first.table, TABLE_THOUGHT);
        assert!(first.compacted);
        let second = repo.compact_versions().unwrap();
        assert!(second.compacted);
        let got = repo.get_thought_by_id(&id).unwrap().expect("row");
        assert_eq!(got.content, "aut334-compact");
        assert_eq!(got.node_id, id);
    }

    #[test]
    fn reindex_embeddings_selective_dry_run_idempotent_preserves_fields() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let legacy = Arc::new(LocalHashingEmbedder);
        let legacy_repo =
            LanceDbThoughtRepo::open_with_embedder(&path, legacy).expect("open legacy");
        let legacy_node = node("legacy-thought", Some("root"), fixture_vec(0.1, 0.2));
        let legacy_id = legacy_node.node_id.clone();
        legacy_repo.store_thought(legacy_node).expect("seed legacy");

        let legacy_b = node("legacy-thought-b", None, fixture_vec(0.5, 0.6));
        legacy_repo.store_thought(legacy_b).expect("seed second legacy");

        let target = Arc::new(ReindexTargetStub {
            desc: EmbeddingDescriptor {
                provider: "test".into(),
                model: "gemini-embedding-001".into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        });
        let target_repo = LanceDbThoughtRepo::open_with_embedder(&path, target).expect("open target");

        let dry = target_repo.reindex_embeddings(true).expect("dry_run");
        assert_eq!(dry.reindexed_count, 2);
        assert_eq!(dry.skipped_homogeneous, 0);

        let unchanged = target_repo.get_thought_by_id(&legacy_id).unwrap().expect("row");
        assert_eq!(unchanged.content, "legacy-thought");

        let applied = target_repo.reindex_embeddings(false).expect("apply");
        assert_eq!(applied.reindexed_count, 2);
        let second = target_repo.reindex_embeddings(false).expect("idempotent");
        assert_eq!(second.reindexed_count, 0);
        assert_eq!(second.skipped_homogeneous, 2);

        let got = target_repo.get_thought_by_id(&legacy_id).unwrap().expect("row");
        assert_eq!(got.content, "legacy-thought");
        assert_eq!(got.node_id, legacy_id);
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

    fn thought_to_batch_dim_column(
        thought: &ThoughtNode,
        embedding: &[f32],
        stamp: &EmbeddingDescriptor,
        dim_column: u16,
    ) -> Result<RecordBatch, MemoryStoreError> {
        let batch = thought_to_batch(thought, embedding, stamp)?;
        let schema = thought_schema();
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
        let repo = LanceDbThoughtRepo::open_with_embedder(&path, hashing).unwrap();
        let node = node("guard-mismatch", None, fixture_vec(0.1, 0.2));
        repo.store_thought(node).unwrap();
        let other = Arc::new(GuardStubEmbedder {
            desc: EmbeddingDescriptor {
                provider: "mock".into(),
                model: "other-model".into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        });
        let probe = LanceDbThoughtRepo::open_with_embedder(&path, other).unwrap();
        let err = probe
            .search_similar_thoughts(&vec![0.0; EMBEDDING_DIM], 1)
            .unwrap_err();
        assert!(err.to_string().contains("model mismatch"));
    }

    #[test]
    fn guard_dimension_mismatch_on_vector_query_from_stamp_column() {
        const WRONG_DIM: u16 = 128;
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let hashing = Arc::new(LocalHashingEmbedder);
        let repo = LanceDbThoughtRepo::open_with_embedder(&path, hashing.clone()).unwrap();
        let node = node("guard-dim", None, fixture_vec(0.3, 0.4));
        let node_id = node.node_id.clone();
        repo.store_thought(node).unwrap();
        let got = repo.get_thought_by_id(&node_id).unwrap().expect("row");
        let embedding = got.embedding.clone().expect("vec");
        let stamp = hashing.descriptor();
        let corrupt =
            thought_to_batch_dim_column(&got, &embedding, &stamp, WRONG_DIM).expect("batch");
        rt().block_on(async {
            let db = lancedb::connect(path.to_str().unwrap())
                .execute()
                .await
                .unwrap();
            let table = db.open_table(TABLE_THOUGHT).execute().await.unwrap();
            let schema = thought_schema();
            let reader = RecordBatchIterator::new(vec![Ok(corrupt)].into_iter(), schema);
            let mut merge = table.merge_insert(&["node_id"]);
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
        let probe = LanceDbThoughtRepo::open_with_embedder(&path, same_model).unwrap();
        let err = probe
            .search_similar_thoughts(&vec![0.0; EMBEDDING_DIM], 1)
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

    fn seed_legacy_thoughts(path: &std::path::Path, n: usize) {
        let legacy = Arc::new(LocalHashingEmbedder);
        let repo = LanceDbThoughtRepo::open_with_embedder(path, legacy).unwrap();
        for i in 0..n {
            let node = ThoughtNode::new(
                None,
                format!("thought-ac2-{i}"),
                json!({"status": "ACTIVE"}),
                None,
            );
            repo.store_thought(node).unwrap();
        }
    }

    #[test]
    fn ac2_reindex_uses_embed_batch() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        seed_legacy_thoughts(&path, 3);
        let spy = Arc::new(BatchSpy::new());
        let repo = LanceDbThoughtRepo::open_with_embedder(&path, spy.clone()).unwrap();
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
        seed_legacy_thoughts(&path, 4);
        let spy = Arc::new(BatchSpy::new());
        spy.fail_on_batch.store(2, std::sync::atomic::Ordering::SeqCst);
        let repo = LanceDbThoughtRepo::open_with_embedder(&path, spy.clone()).unwrap();
        let err = repo.reindex_embeddings_batched(false, 2);
        assert!(err.is_err());
        spy.fail_on_batch.store(0, std::sync::atomic::Ordering::SeqCst);
        let resume_spy = Arc::new(BatchSpy::new());
        let repo2 = LanceDbThoughtRepo::open_with_embedder(&path, resume_spy).unwrap();
        let resumed = repo2.reindex_embeddings_batched(false, 2).unwrap();
        assert_eq!(resumed.reindexed_count, 2);
        let done = repo2.reindex_embeddings_batched(false, 2).unwrap();
        assert_eq!(done.reindexed_count, 0);
        assert_eq!(done.skipped_homogeneous, 4);
    }
}
