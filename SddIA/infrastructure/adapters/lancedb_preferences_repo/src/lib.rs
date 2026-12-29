use futures::TryStreamExt;
use lancedb::arrow::arrow_array::builder::{
    FixedSizeListBuilder, Float32Builder, StringBuilder, UInt16Builder,
};
use lancedb::arrow::arrow_array::cast::AsArray;
use lancedb::arrow::arrow_array::types::{Float32Type, UInt16Type};
use lancedb::arrow::arrow_array::{Array, RecordBatch, RecordBatchIterator};
use lancedb::arrow::arrow_schema::{DataType, Field, Schema};
use lancedb::query::{ExecutableQuery, QueryBase};
use lancedb::table::{CompactionOptions, Duration, OptimizeAction};
use sddia_core_memory::embedding::{
    assert_rows_compatible_with_port, EmbeddingDescriptor, EmbeddingError, EmbeddingPort,
};
use sddia_core_memory::error::MemoryStoreError;
use sddia_core_memory::services::inference_binding::validate_embedding_dim;
use sddia_core_memory::EMBEDDING_DIM;
#[cfg(test)]
use sddia_core_memory::services::inference_binding::LocalHashingEmbedder;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use user_preference_core::{
    authority_snake, context_block_from_prefs, list_head_revisions, sort_preference_hits,
    status_snake, PreferenceAuthority, PreferenceStatus, QuerySpec, ScopeType, UserPreference,
    UserPreferenceStore,
};

pub const TABLE_PREFERENCES: &str = "user_preferences";
const REINDEX_BATCH_SIZE: usize = 100;

/// Informe observacional de compactación/prune sobre `user_preferences`.
pub struct PreferencesCompactReport {
    pub table: &'static str,
    pub compacted: bool,
    pub fragments_removed: Option<usize>,
    pub old_versions_removed: Option<u64>,
}

pub struct PreferencesReindexReport {
    pub reindexed_count: usize,
    pub skipped_homogeneous: usize,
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
const VECTOR_STORE_DEFAULT: &str = ".SddIA/vector_store";
const LANCEDB_SUBDIR: &str = "lancedb";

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

fn io_err(reason: impl Into<String>) -> MemoryStoreError {
    MemoryStoreError::Io {
        reason: reason.into(),
    }
}

pub fn default_lancedb_uri(repo: &Path) -> PathBuf {
    let cfg_path = repo.join("SddIA/core/cumulo.paths.json");
    let fallback = repo.join(VECTOR_STORE_DEFAULT).join(LANCEDB_SUBDIR);
    let Ok(text) = std::fs::read_to_string(&cfg_path) else {
        return fallback;
    };
    let Ok(cfg) = serde_json::from_str::<Value>(&text) else {
        return fallback;
    };
    if let Some(lance_rel) = cfg
        .get("paths")
        .and_then(|p| p.get("lancedbStore"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return repo.join(lance_rel.trim_start_matches("./"));
    }
    cfg.get("paths")
        .and_then(|p| p.get("vectorStore"))
        .and_then(|v| v.as_str())
        .map(|s| {
            let rel = s.trim().trim_start_matches("./");
            repo.join(rel).join(LANCEDB_SUBDIR)
        })
        .unwrap_or(fallback)
}

fn preferences_schema() -> Arc<Schema> {
    let item = Arc::new(Field::new("item", DataType::Float32, true));
    Arc::new(Schema::new(vec![
        Field::new("preference_id", DataType::Utf8, false),
        Field::new("revision_id", DataType::Utf8, false),
        Field::new("subject_kind", DataType::Utf8, false),
        Field::new("subject_key", DataType::Utf8, false),
        Field::new("predicate", DataType::Utf8, false),
        Field::new("value", DataType::Utf8, false),
        Field::new("scope_type", DataType::Utf8, false),
        Field::new("scope_id", DataType::Utf8, true),
        Field::new("status", DataType::Utf8, false),
        Field::new("authority", DataType::Utf8, false),
        Field::new("sensitivity", DataType::Utf8, false),
        Field::new("valid_from", DataType::Utf8, true),
        Field::new("valid_until", DataType::Utf8, true),
        Field::new("supersedes", DataType::Utf8, true),
        Field::new("provenance", DataType::Utf8, false),
        Field::new("recorded_at", DataType::Utf8, false),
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

fn pref_to_batch(
    pref: &UserPreference,
    embedding: &[f32],
    stamp: &EmbeddingDescriptor,
) -> Result<RecordBatch, MemoryStoreError> {
    validate_embedding_dim(embedding)?;
    let schema = preferences_schema();
    let mut preference_id = StringBuilder::new();
    preference_id.append_value(&pref.preference_id);
    let mut revision_id = StringBuilder::new();
    revision_id.append_value(&pref.revision_id);
    let mut subject_kind = StringBuilder::new();
    subject_kind.append_value(&pref.subject_kind);
    let mut subject_key = StringBuilder::new();
    subject_key.append_value(&pref.subject_key);
    let mut predicate = StringBuilder::new();
    predicate.append_value(&pref.predicate);
    let mut value = StringBuilder::new();
    value.append_value(serde_json::to_string(&pref.value).map_err(|e| io_err(e.to_string()))?);
    let mut scope_type = StringBuilder::new();
    scope_type.append_value(user_preference_core::scope_type_snake(&pref.scope_type));
    let mut scope_id = StringBuilder::new();
    append_opt(&mut scope_id, pref.scope_id.as_deref());
    let mut status = StringBuilder::new();
    status.append_value(status_snake(&pref.status));
    let mut authority = StringBuilder::new();
    authority.append_value(authority_snake(&pref.authority));
    let mut sensitivity = StringBuilder::new();
    sensitivity.append_value(&pref.sensitivity);
    let mut valid_from = StringBuilder::new();
    append_opt(&mut valid_from, pref.valid_from.as_deref());
    let mut valid_until = StringBuilder::new();
    append_opt(&mut valid_until, pref.valid_until.as_deref());
    let mut supersedes = StringBuilder::new();
    append_opt(&mut supersedes, pref.supersedes.as_deref());
    let mut provenance = StringBuilder::new();
    provenance.append_value(serde_json::to_string(&pref.provenance).map_err(|e| io_err(e.to_string()))?);
    let mut recorded_at = StringBuilder::new();
    recorded_at.append_value(&pref.recorded_at);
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
            Arc::new(preference_id.finish()),
            Arc::new(revision_id.finish()),
            Arc::new(subject_kind.finish()),
            Arc::new(subject_key.finish()),
            Arc::new(predicate.finish()),
            Arc::new(value.finish()),
            Arc::new(scope_type.finish()),
            Arc::new(scope_id.finish()),
            Arc::new(status.finish()),
            Arc::new(authority.finish()),
            Arc::new(sensitivity.finish()),
            Arc::new(valid_from.finish()),
            Arc::new(valid_until.finish()),
            Arc::new(supersedes.finish()),
            Arc::new(provenance.finish()),
            Arc::new(recorded_at.finish()),
            Arc::new(list.finish()),
            Arc::new(model.finish()),
            Arc::new(dim.finish()),
            Arc::new(norm.finish()),
        ],
    )
    .map_err(|e| io_err(e.to_string()))
}

fn prefs_to_batch(
    prefs: &[UserPreference],
    embeddings: &[Vec<f32>],
    stamp: &EmbeddingDescriptor,
) -> Result<RecordBatch, MemoryStoreError> {
    if prefs.len() != embeddings.len() {
        return Err(MemoryStoreError::EmbeddingFailed {
            reason: "batch cardinality mismatch".into(),
        });
    }
    let schema = preferences_schema();
    let mut preference_id = StringBuilder::new();
    let mut revision_id = StringBuilder::new();
    let mut subject_kind = StringBuilder::new();
    let mut subject_key = StringBuilder::new();
    let mut predicate = StringBuilder::new();
    let mut value = StringBuilder::new();
    let mut scope_type = StringBuilder::new();
    let mut scope_id = StringBuilder::new();
    let mut status = StringBuilder::new();
    let mut authority = StringBuilder::new();
    let mut sensitivity = StringBuilder::new();
    let mut valid_from = StringBuilder::new();
    let mut valid_until = StringBuilder::new();
    let mut supersedes = StringBuilder::new();
    let mut provenance = StringBuilder::new();
    let mut recorded_at = StringBuilder::new();
    let mut floats = Float32Builder::with_capacity(prefs.len() * EMBEDDING_DIM);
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
    for pref in prefs {
        preference_id.append_value(&pref.preference_id);
        revision_id.append_value(&pref.revision_id);
        subject_kind.append_value(&pref.subject_kind);
        subject_key.append_value(&pref.subject_key);
        predicate.append_value(&pref.predicate);
        value.append_value(serde_json::to_string(&pref.value).map_err(|e| io_err(e.to_string()))?);
        scope_type.append_value(user_preference_core::scope_type_snake(&pref.scope_type));
        append_opt(&mut scope_id, pref.scope_id.as_deref());
        status.append_value(status_snake(&pref.status));
        authority.append_value(authority_snake(&pref.authority));
        sensitivity.append_value(&pref.sensitivity);
        append_opt(&mut valid_from, pref.valid_from.as_deref());
        append_opt(&mut valid_until, pref.valid_until.as_deref());
        append_opt(&mut supersedes, pref.supersedes.as_deref());
        provenance.append_value(serde_json::to_string(&pref.provenance).map_err(|e| io_err(e.to_string()))?);
        recorded_at.append_value(&pref.recorded_at);
        list.append(true);
        model.append_value(&stamp.model);
        dim.append_value(stamp.dim as u16);
        norm.append_value(&stamp.norm);
    }
    RecordBatch::try_new(
        schema,
        vec![
            Arc::new(preference_id.finish()),
            Arc::new(revision_id.finish()),
            Arc::new(subject_kind.finish()),
            Arc::new(subject_key.finish()),
            Arc::new(predicate.finish()),
            Arc::new(value.finish()),
            Arc::new(scope_type.finish()),
            Arc::new(scope_id.finish()),
            Arc::new(status.finish()),
            Arc::new(authority.finish()),
            Arc::new(sensitivity.finish()),
            Arc::new(valid_from.finish()),
            Arc::new(valid_until.finish()),
            Arc::new(supersedes.finish()),
            Arc::new(provenance.finish()),
            Arc::new(recorded_at.finish()),
            Arc::new(list.finish()),
            Arc::new(model.finish()),
            Arc::new(dim.finish()),
            Arc::new(norm.finish()),
        ],
    )
    .map_err(|e| io_err(e.to_string()))
}

fn utf8_col<'a>(
    batch: &'a RecordBatch,
    name: &str,
) -> Result<&'a lancedb::arrow::arrow_array::StringArray, MemoryStoreError> {
    Ok(batch
        .column_by_name(name)
        .ok_or_else(|| MemoryStoreError::SchemaIncompatible {
            reason: format!("missing {name}"),
        })?
        .as_string::<i32>())
}

fn opt_utf8(col: &lancedb::arrow::arrow_array::StringArray, i: usize) -> Option<String> {
    if col.is_null(i) {
        None
    } else {
        Some(col.value(i).to_string())
    }
}

fn parse_scope(raw: &str) -> Result<ScopeType, MemoryStoreError> {
    match raw {
        "global" => Ok(ScopeType::Global),
        "domain" => Ok(ScopeType::Domain),
        "project" => Ok(ScopeType::Project),
        "channel" => Ok(ScopeType::Channel),
        other => Err(MemoryStoreError::StoreCorrupt {
            reason: format!("scope_type '{other}'"),
        }),
    }
}

fn parse_status(raw: &str) -> Result<PreferenceStatus, MemoryStoreError> {
    match raw {
        "proposed" => Ok(PreferenceStatus::Proposed),
        "active" => Ok(PreferenceStatus::Active),
        "revoked" => Ok(PreferenceStatus::Revoked),
        "superseded" => Ok(PreferenceStatus::Superseded),
        other => Err(MemoryStoreError::StoreCorrupt {
            reason: format!("status '{other}'"),
        }),
    }
}

fn parse_authority(raw: &str) -> Result<PreferenceAuthority, MemoryStoreError> {
    match raw {
        "explicit_user" => Ok(PreferenceAuthority::ExplicitUser),
        "inferred" => Ok(PreferenceAuthority::Inferred),
        other => Err(MemoryStoreError::StoreCorrupt {
            reason: format!("authority '{other}'"),
        }),
    }
}

fn batches_to_prefs(batches: &[RecordBatch]) -> Result<Vec<UserPreference>, MemoryStoreError> {
    let mut out = Vec::new();
    for batch in batches {
        let preference_id = utf8_col(batch, "preference_id")?;
        let revision_id = utf8_col(batch, "revision_id")?;
        let subject_kind = utf8_col(batch, "subject_kind")?;
        let subject_key = utf8_col(batch, "subject_key")?;
        let predicate = utf8_col(batch, "predicate")?;
        let value = utf8_col(batch, "value")?;
        let scope_type = utf8_col(batch, "scope_type")?;
        let scope_id = utf8_col(batch, "scope_id")?;
        let status = utf8_col(batch, "status")?;
        let authority = utf8_col(batch, "authority")?;
        let sensitivity = utf8_col(batch, "sensitivity")?;
        let valid_from = utf8_col(batch, "valid_from")?;
        let valid_until = utf8_col(batch, "valid_until")?;
        let supersedes = utf8_col(batch, "supersedes")?;
        let provenance = utf8_col(batch, "provenance")?;
        let recorded_at = utf8_col(batch, "recorded_at")?;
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
            let value_json: Value =
                serde_json::from_str(value.value(i)).unwrap_or(Value::Null);
            let provenance_json: Value =
                serde_json::from_str(provenance.value(i)).unwrap_or_else(|_| serde_json::json!({}));
            out.push(UserPreference {
                preference_id: preference_id.value(i).to_string(),
                revision_id: revision_id.value(i).to_string(),
                subject_kind: subject_kind.value(i).to_string(),
                subject_key: subject_key.value(i).to_string(),
                predicate: predicate.value(i).to_string(),
                value: value_json,
                scope_type: parse_scope(scope_type.value(i))?,
                scope_id: opt_utf8(scope_id, i),
                status: parse_status(status.value(i))?,
                authority: parse_authority(authority.value(i))?,
                sensitivity: sensitivity.value(i).to_string(),
                valid_from: opt_utf8(valid_from, i),
                valid_until: opt_utf8(valid_until, i),
                supersedes: opt_utf8(supersedes, i),
                provenance: provenance_json,
                recorded_at: recorded_at.value(i).to_string(),
                embedding: Some(vec),
            });
        }
    }
    Ok(out)
}

fn resolve_embedding(
    pref: &UserPreference,
    embedder: &dyn EmbeddingPort,
) -> Result<Vec<f32>, MemoryStoreError> {
    match pref.embedding.as_ref() {
        Some(v) if !v.is_empty() => {
            validate_embedding_dim(v)?;
            Ok(v.clone())
        }
        _ => {
            let text = canonical_embedding_text(pref).map_err(io_err)?;
            embedder.embed_text(&text).map_err(map_embedding_guard)
        }
    }
}

fn status_prefilter(include_proposed: bool) -> String {
    if include_proposed {
        "status != 'revoked' AND status != 'superseded'".into()
    } else {
        "status != 'revoked' AND status != 'superseded' AND status != 'proposed'".into()
    }
}

fn matches_spec(pref: &UserPreference, spec: &QuerySpec) -> bool {
    let include_proposed = spec.include_proposed.unwrap_or(false);
    match pref.status {
        PreferenceStatus::Revoked | PreferenceStatus::Superseded => return false,
        PreferenceStatus::Proposed if !include_proposed => return false,
        _ => {}
    }
    if let Some(sk) = spec.subject_key.as_deref() {
        if pref.subject_key != sk {
            return false;
        }
    }
    if let Some(pred) = spec.predicate.as_deref() {
        if pref.predicate != pred {
            return false;
        }
    }
    if let Some(st) = spec.scope_type.as_ref() {
        if &pref.scope_type != st {
            return false;
        }
    }
    if let Some(sid) = spec.scope_id.as_deref() {
        if pref.scope_id.as_deref() != Some(sid) {
            return false;
        }
    }
    true
}

fn spec_filter(spec: &QuerySpec) -> String {
    let mut parts = vec![status_prefilter(spec.include_proposed.unwrap_or(false))];
    if let Some(sk) = spec.subject_key.as_deref() {
        parts.push(format!("subject_key = '{}'", sql_quote(sk)));
    }
    if let Some(pred) = spec.predicate.as_deref() {
        parts.push(format!("predicate = '{}'", sql_quote(pred)));
    }
    if let Some(st) = spec.scope_type.as_ref() {
        parts.push(format!(
            "scope_type = '{}'",
            sql_quote(user_preference_core::scope_type_snake(st))
        ));
    }
    if let Some(sid) = spec.scope_id.as_deref() {
        parts.push(format!("scope_id = '{}'", sql_quote(sid)));
    }
    parts.join(" AND ")
}

pub struct LanceDbPreferenceAdapter {
    db: lancedb::Connection,
    embedder: Option<Arc<dyn EmbeddingPort>>,
}

impl LanceDbPreferenceAdapter {
    pub fn table_exists(path: impl AsRef<Path>) -> bool {
        let path = path.as_ref();
        if !path.exists() {
            return false;
        }
        let Some(uri) = path.to_str() else {
            return false;
        };
        rt()
            .block_on(async {
                let db = lancedb::connect(uri).execute().await.ok()?;
                let names = db.table_names().execute().await.ok()?;
                Some(names.iter().any(|n| n == TABLE_PREFERENCES))
            })
            .unwrap_or(false)
    }

    pub fn open_with_embedder(
        path: impl AsRef<Path>,
        embedder: Arc<dyn EmbeddingPort>,
    ) -> Result<Self, MemoryStoreError> {
        let path = path.as_ref();
        std::fs::create_dir_all(path).map_err(|e| io_err(e.to_string()))?;
        let uri = path.to_str().ok_or_else(|| io_err("path is not utf-8"))?;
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
        std::fs::create_dir_all(path).map_err(|e| io_err(e.to_string()))?;
        let uri = path.to_str().ok_or_else(|| io_err("path is not utf-8"))?;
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

    pub fn compact_versions(&self) -> Result<PreferencesCompactReport, MemoryStoreError> {
        rt().block_on(async {
            let table = self
                .db
                .open_table(TABLE_PREFERENCES)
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
            Ok(PreferencesCompactReport {
                table: TABLE_PREFERENCES,
                compacted: true,
                fragments_removed: compact_stats
                    .compaction
                    .as_ref()
                    .map(|m| m.fragments_removed),
                old_versions_removed: prune_stats.prune.as_ref().map(|m| m.old_versions),
            })
        })
    }

    async fn collect_stamp_rows(
        &self,
    ) -> Result<Vec<(String, u16, usize)>, MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_PREFERENCES)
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

    pub fn reindex_embeddings(&self, dry_run: bool) -> Result<PreferencesReindexReport, MemoryStoreError> {
        self.reindex_embeddings_with_batch(dry_run, REINDEX_BATCH_SIZE)
    }

    #[cfg(test)]
    pub fn reindex_embeddings_batched(
        &self,
        dry_run: bool,
        batch_size: usize,
    ) -> Result<PreferencesReindexReport, MemoryStoreError> {
        self.reindex_embeddings_with_batch(dry_run, batch_size.max(1))
    }

    fn reindex_embeddings_with_batch(
        &self,
        dry_run: bool,
        batch_size: usize,
    ) -> Result<PreferencesReindexReport, MemoryStoreError> {
        let embedder = self.require_embedder()?;
        let desc = embedder.descriptor();
        let batches: Vec<RecordBatch> = rt().block_on(async {
            let table = self
                .db
                .open_table(TABLE_PREFERENCES)
                .execute()
                .await
                .map_err(map_lance)?;
            let stream = table.query().execute().await.map_err(map_lance)?;
            stream.try_collect().await.map_err(map_lance)
        })?;
        let prefs = batches_to_prefs(&batches)?;
        let stamps = Self::stamp_rows_from_batches(&batches)?;
        if prefs.len() != stamps.len() {
            return Err(MemoryStoreError::StoreCorrupt {
                reason: "preference/stamp row count mismatch".into(),
            });
        }
        let mut reindexed_count = 0usize;
        let mut skipped_homogeneous = 0usize;
        let mut pending: Vec<UserPreference> = Vec::new();
        for (pref, (model, dim, _)) in prefs.into_iter().zip(stamps) {
            let heterogeneous = model != desc.model || dim as usize != desc.dim;
            if !heterogeneous {
                skipped_homogeneous += 1;
                continue;
            }
            reindexed_count += 1;
            if dry_run {
                continue;
            }
            pending.push(pref);
        }
        if !dry_run {
            for chunk in pending.chunks(batch_size) {
                let owned: Vec<String> = chunk
                    .iter()
                    .map(|pref| canonical_embedding_text(pref).map_err(io_err))
                    .collect::<Result<Vec<_>, _>>()?;
                let texts: Vec<&str> = owned.iter().map(String::as_str).collect();
                let vectors = embedder.embed_batch(&texts).map_err(map_embedding_guard)?;
                if vectors.len() != chunk.len() {
                    return Err(MemoryStoreError::EmbeddingFailed {
                        reason: "batch cardinality mismatch".into(),
                    });
                }
                rt().block_on(self.merge_prefs_batch(chunk, &vectors))?;
            }
        }
        Ok(PreferencesReindexReport {
            reindexed_count,
            skipped_homogeneous,
        })
    }

    async fn merge_prefs_batch(
        &self,
        prefs: &[UserPreference],
        embeddings: &[Vec<f32>],
    ) -> Result<(), MemoryStoreError> {
        let stamp = self.require_embedder()?.descriptor();
        let schema = preferences_schema();
        let batch = prefs_to_batch(prefs, embeddings, &stamp)?;
        let reader = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema);
        let table = self
            .db
            .open_table(TABLE_PREFERENCES)
            .execute()
            .await
            .map_err(map_lance)?;
        let mut merge = table.merge_insert(&["revision_id"]);
        merge
            .when_matched_update_all(None)
            .when_not_matched_insert_all();
        merge.execute(Box::new(reader)).await.map_err(map_lance)?;
        Ok(())
    }

    async fn ensure_table(&self) -> Result<(), MemoryStoreError> {
        let names = self.db.table_names().execute().await.map_err(map_lance)?;
        if names.iter().any(|n| n == TABLE_PREFERENCES) {
            let table = self
                .db
                .open_table(TABLE_PREFERENCES)
                .execute()
                .await
                .map_err(map_lance)?;
            let schema = table.schema().await.map_err(map_lance)?;
            embedding_dim_of(schema.as_ref())?;
            Ok(())
        } else {
            self.db
                .create_empty_table(TABLE_PREFERENCES, preferences_schema())
                .execute()
                .await
                .map_err(map_lance)?;
            Ok(())
        }
    }

    async fn upsert(&self, pref: UserPreference) -> Result<UserPreference, MemoryStoreError> {
        let stamps = self.collect_stamp_rows().await?;
        assert_rows_compatible_with_port(&stamps, self.require_embedder()?)
            .map_err(map_embedding_guard)?;
        self.upsert_unchecked(pref).await
    }

    async fn upsert_unchecked(&self, pref: UserPreference) -> Result<UserPreference, MemoryStoreError> {
        let mut pref = user_preference_core::finalize_preference_ids(pref);
        let embedding = resolve_embedding(&pref, self.require_embedder()?)?;
        pref.embedding = Some(embedding.clone());
        let stamp = self.require_embedder()?.descriptor();
        let schema = preferences_schema();
        let batch = pref_to_batch(&pref, &embedding, &stamp)?;
        let reader = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema);
        let table = self
            .db
            .open_table(TABLE_PREFERENCES)
            .execute()
            .await
            .map_err(map_lance)?;
        let mut merge = table.merge_insert(&["revision_id"]);
        merge
            .when_matched_update_all(None)
            .when_not_matched_insert_all();
        merge.execute(Box::new(reader)).await.map_err(map_lance)?;
        Ok(pref)
    }

    async fn query_filter(&self, filter: &str) -> Result<Vec<UserPreference>, MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_PREFERENCES)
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
        batches_to_prefs(&batches)
    }

    async fn knn(
        &self,
        query: &[f32],
        spec: &QuerySpec,
        limit: usize,
    ) -> Result<Vec<UserPreference>, MemoryStoreError> {
        validate_embedding_dim(query)?;
        if limit == 0 {
            return Ok(vec![]);
        }
        let table = self
            .db
            .open_table(TABLE_PREFERENCES)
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
            .nearest_to(query.to_vec())
            .map_err(map_lance)?
            .limit(n)
            .execute()
            .await
            .map_err(map_lance)?;
        let batches: Vec<RecordBatch> = stream.try_collect().await.map_err(map_lance)?;
        let mut rows = batches_to_prefs(&batches)?;
        rows.retain(|p| matches_spec(p, spec));
        rows.truncate(limit);
        Ok(rows)
    }

    pub fn count_rows(&self) -> Result<usize, MemoryStoreError> {
        rt().block_on(async {
            let table = self
                .db
                .open_table(TABLE_PREFERENCES)
                .execute()
                .await
                .map_err(map_lance)?;
            table.count_rows(None).await.map_err(map_lance)
        })
    }

    pub fn get_by_revision_id(
        &self,
        revision_id: &str,
    ) -> Result<Option<UserPreference>, MemoryStoreError> {
        let filter = format!("revision_id = '{}'", sql_quote(revision_id));
        let rows = rt().block_on(self.query_filter(&filter))?;
        Ok(rows.into_iter().next())
    }

    async fn delete_preference(&self, preference_id: &str) -> Result<(), MemoryStoreError> {
        let table = self
            .db
            .open_table(TABLE_PREFERENCES)
            .execute()
            .await
            .map_err(map_lance)?;
        let pred = format!("preference_id = '{}'", sql_quote(preference_id));
        table.delete(&pred).await.map_err(map_lance)?;
        Ok(())
    }
}

impl UserPreferenceStore for LanceDbPreferenceAdapter {
    type Error = MemoryStoreError;

    fn put_revision(&self, pref: UserPreference) -> Result<UserPreference, Self::Error> {
        rt().block_on(self.upsert(pref))
    }

    fn get_active(&self, preference_id: &str) -> Result<Option<UserPreference>, Self::Error> {
        let filter = format!(
            "preference_id = '{}' AND {}",
            sql_quote(preference_id),
            status_prefilter(true)
        );
        let rows = rt().block_on(self.query_filter(&filter))?;
        Ok(rows.into_iter().next())
    }

    fn query(&self, spec: &QuerySpec) -> Result<Vec<UserPreference>, Self::Error> {
        let max = spec.max_results.unwrap_or(8).min(32);
        let filter = spec_filter(spec);
        if spec.query_embedding.is_some() || spec.query_text.is_some() {
            let embedding = if let Some(v) = spec.query_embedding.as_ref() {
                validate_embedding_dim(v)?;
                v.clone()
            } else {
                let text = spec.query_text.as_deref().unwrap_or("");
                self.require_embedder()?.embed_text(text).map_err(map_embedding_guard)?
            };
            rt().block_on(self.knn(&embedding, spec, max))
        } else {
            let mut hits = rt().block_on(self.query_filter(&filter))?;
            sort_preference_hits(&mut hits, max);
            Ok(hits)
        }
    }

    fn query_context_block(&self, spec: &QuerySpec) -> Result<Value, Self::Error> {
        let prefs = self.query(spec)?;
        Ok(context_block_from_prefs(&prefs))
    }

    fn purge_preference(&self, preference_id: &str) -> Result<(), Self::Error> {
        rt().block_on(self.delete_preference(preference_id))
    }
}

pub fn canonical_embedding_text(pref: &UserPreference) -> Result<String, String> {
    let value = serde_json::to_string(&pref.value).map_err(|e| e.to_string())?;
    Ok(format!(
        "{}:{}:{}:{value}",
        pref.subject_kind,
        pref.predicate,
        user_preference_core::scope_type_snake(&pref.scope_type)
    ))
}

pub fn migrate_json_to_lancedb(
    repo: &Path,
    embedder: Arc<dyn EmbeddingPort>,
) -> Result<usize, MemoryStoreError> {
    migrate_json_to_lancedb_at(repo, &default_lancedb_uri(repo), embedder)
}

pub fn migrate_json_to_lancedb_at(
    repo: &Path,
    lancedb_path: &Path,
    embedder: Arc<dyn EmbeddingPort>,
) -> Result<usize, MemoryStoreError> {
    let adapter = LanceDbPreferenceAdapter::open_with_embedder(lancedb_path, embedder)?;
    let heads = list_head_revisions(repo).map_err(io_err)?;
    let n = heads.len();
    for pref in heads {
        UserPreferenceStore::put_revision(&adapter, pref)?;
    }
    Ok(n)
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
    use user_preference_core::{put_revision, PreferenceAuthority, PreferenceStatus, ScopeType};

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

    fn setup_json_repo(tmp: &Path) {
        std::fs::create_dir_all(tmp.join("SddIA/core")).unwrap();
        std::fs::write(
            tmp.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"userPreferencesStore":".SddIA/vector_store/user_preferences","vectorStore":".SddIA/vector_store/"}}"#,
        )
        .unwrap();
    }

    fn base_pref(key: &str, status: PreferenceStatus, embedding: Option<Vec<f32>>) -> UserPreference {
        UserPreference {
            preference_id: String::new(),
            revision_id: String::new(),
            subject_kind: "topic".into(),
            subject_key: key.into(),
            predicate: "mute".into(),
            value: json!({"muted": true}),
            scope_type: ScopeType::Global,
            scope_id: None,
            status,
            authority: PreferenceAuthority::ExplicitUser,
            sensitivity: "internal".into(),
            valid_from: None,
            valid_until: None,
            supersedes: None,
            provenance: json!({}),
            recorded_at: "2026-09-08T12:00:00Z".into(),
            embedding,
        }
    }

    #[test]
    fn table_exists_false_when_path_missing() {
        let dir = tempdir().unwrap();
        assert!(!LanceDbPreferenceAdapter::table_exists(
            dir.path().join("lancedb")
        ));
    }

    #[test]
    fn preferences_roundtrip_after_reopen() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let stored = {
            let adapter = LanceDbPreferenceAdapter::open(&path).unwrap();
            UserPreferenceStore::put_revision(
                &adapter,
                base_pref("k1", PreferenceStatus::Active, None),
            )
            .unwrap()
        };
        let adapter = LanceDbPreferenceAdapter::open(&path).unwrap();
        let got = adapter
            .get_by_revision_id(&stored.revision_id)
            .unwrap()
            .expect("row");
        assert_eq!(got.subject_key, "k1");
        assert_eq!(got.value["muted"], true);
        assert_eq!(got.embedding.as_ref().unwrap().len(), EMBEDDING_DIM);
    }

    #[test]
    fn duplicate_revision_ids_are_idempotent() {
        let dir = tempdir().unwrap();
        let adapter = LanceDbPreferenceAdapter::open(dir.path().join("lancedb")).unwrap();
        let pref = UserPreferenceStore::put_revision(
            &adapter,
            base_pref("idem", PreferenceStatus::Active, None),
        )
        .unwrap();
        let n1 = adapter.count_rows().unwrap();
        UserPreferenceStore::put_revision(&adapter, pref).unwrap();
        let n2 = adapter.count_rows().unwrap();
        assert_eq!(n1, n2);
        assert_eq!(n1, 1);
    }

    #[test]
    fn preferences_knn_orders_known_vectors() {
        let dir = tempdir().unwrap();
        let adapter = LanceDbPreferenceAdapter::open(dir.path().join("lancedb")).unwrap();
        let mut near = base_pref("near", PreferenceStatus::Active, Some(fixture_vec(1.0, 0.0)));
        near.recorded_at = "2026-09-08T12:00:01Z".into();
        let mut mid = base_pref("mid", PreferenceStatus::Active, Some(fixture_vec(0.8, 0.2)));
        mid.recorded_at = "2026-09-08T12:00:02Z".into();
        let mut far = base_pref("far", PreferenceStatus::Active, Some(fixture_vec(0.0, 1.0)));
        far.recorded_at = "2026-09-08T12:00:03Z".into();
        UserPreferenceStore::put_revision(&adapter, near).unwrap();
        UserPreferenceStore::put_revision(&adapter, mid).unwrap();
        UserPreferenceStore::put_revision(&adapter, far).unwrap();
        let hits = UserPreferenceStore::query(
            &adapter,
            &QuerySpec {
                query_embedding: Some(fixture_vec(1.0, 0.0)),
                max_results: Some(2),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].subject_key, "near");
        assert_eq!(hits[1].subject_key, "mid");
    }

    #[test]
    fn knn_omits_revoked_even_if_vector_near() {
        let dir = tempdir().unwrap();
        let adapter = LanceDbPreferenceAdapter::open(dir.path().join("lancedb")).unwrap();
        let active = base_pref("alive", PreferenceStatus::Active, Some(fixture_vec(0.0, 1.0)));
        let mut revoked =
            base_pref("dead", PreferenceStatus::Revoked, Some(fixture_vec(1.0, 0.0)));
        revoked.recorded_at = "2026-09-08T12:00:09Z".into();
        UserPreferenceStore::put_revision(&adapter, active).unwrap();
        let stored_revoked = UserPreferenceStore::put_revision(&adapter, revoked).unwrap();
        assert!(adapter
            .get_by_revision_id(&stored_revoked.revision_id)
            .unwrap()
            .is_some());
        let hits = UserPreferenceStore::query(
            &adapter,
            &QuerySpec {
                query_embedding: Some(fixture_vec(1.0, 0.0)),
                max_results: Some(8),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(hits.iter().all(|p| p.subject_key != "dead"));
        assert!(hits.iter().any(|p| p.subject_key == "alive"));
    }

    #[test]
    fn wrong_vector_dimension_is_rejected() {
        let dir = tempdir().unwrap();
        let adapter = LanceDbPreferenceAdapter::open(dir.path().join("lancedb")).unwrap();
        let err = UserPreferenceStore::put_revision(
            &adapter,
            base_pref("bad", PreferenceStatus::Active, Some(vec![0.1; 8])),
        )
        .unwrap_err();
        assert!(matches!(
            err,
            MemoryStoreError::DimensionMismatch {
                expected: 384,
                actual: 8
            }
        ));
    }

    #[test]
    fn migrate_preserves_json_and_filter_parity() {
        let tmp = tempdir().unwrap();
        setup_json_repo(tmp.path());
        let mut global = base_pref("racso", PreferenceStatus::Active, None);
        global.predicate = "priority".into();
        global.value = json!({"level": "low"});
        global.scope_type = ScopeType::Global;
        put_revision(tmp.path(), global).unwrap();
        let mut channel = base_pref("racso", PreferenceStatus::Active, None);
        channel.predicate = "priority".into();
        channel.value = json!({"level": "max"});
        channel.scope_type = ScopeType::Channel;
        channel.scope_id = Some("telegram".into());
        channel.recorded_at = "2026-09-08T12:00:01Z".into();
        put_revision(tmp.path(), channel).unwrap();

        let lance_path = tmp.path().join(".SddIA/vector_store/lancedb");
        let n = migrate_json_to_lancedb_at(
            tmp.path(),
            &lance_path,
            Arc::new(LocalHashingEmbedder),
        )
        .unwrap();
        assert_eq!(n, 2);
        let json_file = tmp
            .path()
            .join(".SddIA/vector_store/user_preferences/head_index.json");
        assert!(json_file.is_file());

        let adapter = LanceDbPreferenceAdapter::open(&lance_path).unwrap();
        let spec = QuerySpec {
            subject_key: Some("racso".into()),
            predicate: Some("priority".into()),
            max_results: Some(2),
            ..Default::default()
        };
        let json_hits = user_preference_core::query(tmp.path(), &spec).unwrap();
        let lance_hits = UserPreferenceStore::query(&adapter, &spec).unwrap();
        assert_eq!(json_hits.len(), 2);
        assert_eq!(lance_hits.len(), 2);
        assert_eq!(json_hits[0].scope_type, ScopeType::Channel);
        assert_eq!(lance_hits[0].scope_type, ScopeType::Channel);
        assert_eq!(json_hits[0].value["level"], lance_hits[0].value["level"]);
        assert_eq!(json_hits[1].preference_id, lance_hits[1].preference_id);
    }

    #[test]
    fn reindex_embeddings_selective_dry_run_idempotent_preserves_fields() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let legacy = Arc::new(LocalHashingEmbedder);
        let legacy_adapter =
            LanceDbPreferenceAdapter::open_with_embedder(&path, legacy).expect("open legacy");
        let legacy_pref = base_pref("legacy", PreferenceStatus::Active, None);
        let legacy_rev = UserPreferenceStore::put_revision(&legacy_adapter, legacy_pref)
            .expect("seed legacy");

        let mut legacy_b = base_pref("legacy-b", PreferenceStatus::Active, None);
        legacy_b.recorded_at = "2026-09-08T12:00:05Z".into();
        UserPreferenceStore::put_revision(&legacy_adapter, legacy_b).expect("seed second legacy");

        let target = Arc::new(ReindexTargetStub {
            desc: EmbeddingDescriptor {
                provider: "test".into(),
                model: "gemini-embedding-001".into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        });
        let target_adapter =
            LanceDbPreferenceAdapter::open_with_embedder(&path, target).expect("open target");

        let dry = target_adapter.reindex_embeddings(true).expect("dry_run");
        assert_eq!(dry.reindexed_count, 2);
        assert_eq!(dry.skipped_homogeneous, 0);

        let unchanged = target_adapter
            .get_by_revision_id(&legacy_rev.revision_id)
            .unwrap()
            .expect("legacy row");
        assert_eq!(unchanged.subject_key, "legacy");
        assert_eq!(unchanged.value["muted"], true);

        let applied = target_adapter.reindex_embeddings(false).expect("apply");
        assert_eq!(applied.reindexed_count, 2);
        let second = target_adapter.reindex_embeddings(false).expect("idempotent");
        assert_eq!(second.reindexed_count, 0);
        assert_eq!(second.skipped_homogeneous, 2);

        let got = target_adapter
            .get_by_revision_id(&legacy_rev.revision_id)
            .unwrap()
            .expect("legacy after reindex");
        assert_eq!(got.subject_key, "legacy");
        assert_eq!(got.predicate, legacy_rev.predicate);
        assert_eq!(got.preference_id, legacy_rev.preference_id);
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

    fn pref_to_batch_dim_column(
        pref: &UserPreference,
        embedding: &[f32],
        stamp: &EmbeddingDescriptor,
        dim_column: u16,
    ) -> Result<RecordBatch, MemoryStoreError> {
        let batch = pref_to_batch(pref, embedding, stamp)?;
        let schema = preferences_schema();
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
        let adapter = LanceDbPreferenceAdapter::open_with_embedder(&path, hashing).unwrap();
        UserPreferenceStore::put_revision(
            &adapter,
            base_pref("g1", PreferenceStatus::Active, None),
        )
        .unwrap();
        let other = Arc::new(GuardStubEmbedder {
            desc: EmbeddingDescriptor {
                provider: "mock".into(),
                model: "other-model".into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            },
        });
        let probe = LanceDbPreferenceAdapter::open_with_embedder(&path, other).unwrap();
        let err = UserPreferenceStore::query(
            &probe,
            &QuerySpec {
                query_embedding: Some(fixture_vec(1.0, 0.0)),
                max_results: Some(1),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("model mismatch"));
    }

    #[test]
    fn guard_dimension_mismatch_on_vector_query_from_stamp_column() {
        const WRONG_DIM: u16 = 128;
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        let hashing = Arc::new(LocalHashingEmbedder);
        let adapter = LanceDbPreferenceAdapter::open_with_embedder(&path, hashing.clone()).unwrap();
        let stored = UserPreferenceStore::put_revision(
            &adapter,
            base_pref("g-dim", PreferenceStatus::Active, None),
        )
        .unwrap();
        let got = adapter
            .get_by_revision_id(&stored.revision_id)
            .unwrap()
            .expect("row");
        let embedding = got.embedding.clone().expect("vec");
        let stamp = hashing.descriptor();
        let corrupt = pref_to_batch_dim_column(&got, &embedding, &stamp, WRONG_DIM).expect("batch");
        rt().block_on(async {
            let db = lancedb::connect(path.to_str().unwrap())
                .execute()
                .await
                .unwrap();
            let table = db.open_table(TABLE_PREFERENCES).execute().await.unwrap();
            let schema = preferences_schema();
            let reader = RecordBatchIterator::new(vec![Ok(corrupt)].into_iter(), schema);
            let mut merge = table.merge_insert(&["revision_id"]);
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
        let probe = LanceDbPreferenceAdapter::open_with_embedder(&path, same_model).unwrap();
        let err = UserPreferenceStore::query(
            &probe,
            &QuerySpec {
                query_embedding: Some(fixture_vec(0.0, 1.0)),
                max_results: Some(1),
                ..Default::default()
            },
        )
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

    fn seed_legacy_prefs(path: &std::path::Path, n: usize) {
        let legacy = Arc::new(LocalHashingEmbedder);
        let adapter = LanceDbPreferenceAdapter::open_with_embedder(path, legacy).unwrap();
        for i in 0..n {
            let mut pref = base_pref(&format!("legacy-ac2-{i}"), PreferenceStatus::Active, None);
            pref.recorded_at = format!("2026-09-08T12:00:0{i}Z");
            UserPreferenceStore::put_revision(&adapter, pref).unwrap();
        }
    }

    #[test]
    fn ac2_reindex_uses_embed_batch() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        seed_legacy_prefs(&path, 3);
        let spy = Arc::new(BatchSpy::new());
        let adapter = LanceDbPreferenceAdapter::open_with_embedder(&path, spy.clone()).unwrap();
        let dry = adapter.reindex_embeddings(true).unwrap();
        assert_eq!(dry.reindexed_count, 3);
        assert_eq!(spy.embed_batch_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert_eq!(spy.embed_text_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        let applied = adapter.reindex_embeddings(false).unwrap();
        assert_eq!(applied.reindexed_count, 3);
        assert!(spy.embed_batch_calls.load(std::sync::atomic::Ordering::SeqCst) >= 1);
        assert_eq!(spy.embed_text_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        let second = adapter.reindex_embeddings(false).unwrap();
        assert_eq!(second.reindexed_count, 0);
    }

    #[test]
    fn ac2_reindex_resumes_after_partial_batch() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lancedb");
        seed_legacy_prefs(&path, 4);
        let spy = Arc::new(BatchSpy::new());
        spy.fail_on_batch.store(2, std::sync::atomic::Ordering::SeqCst);
        let adapter = LanceDbPreferenceAdapter::open_with_embedder(&path, spy.clone()).unwrap();
        let err = adapter.reindex_embeddings_batched(false, 2);
        assert!(err.is_err());
        spy.fail_on_batch.store(0, std::sync::atomic::Ordering::SeqCst);
        let resume_spy = Arc::new(BatchSpy::new());
        let adapter2 = LanceDbPreferenceAdapter::open_with_embedder(&path, resume_spy).unwrap();
        let resumed = adapter2.reindex_embeddings_batched(false, 2).unwrap();
        assert_eq!(resumed.reindexed_count, 2);
        let done = adapter2.reindex_embeddings_batched(false, 2).unwrap();
        assert_eq!(done.reindexed_count, 0);
        assert_eq!(done.skipped_homogeneous, 4);
    }
}
