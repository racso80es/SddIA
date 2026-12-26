---
feature_name: mem3-p2-semantic-adapter-reindex
created: "2026-12-26"
updated: "2026-12-26T21:30:00Z"
process: feature
branch_name: feat/mem3-p2-semantic-adapter-reindex
persist_ref: docs/features/mem3-p2-semantic-adapter-reindex
pbi_ref: AUT-348
document_id: PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX
agent: tekton
phase: ejecucion
execution_id: "0cdb9013-4992-48b0-9aff-368e22d34223"
---
# Implementación — mem3-p2-semantic-adapter-reindex

## Resumen

Cutover del almacén LanceDB a `Arc<dyn EmbeddingPort>` con adaptador HTTP `gemini-http-embed` (lib-only), extracción textual de `atom.payload`, guardia `ModelMismatch`/`DimensionMismatch`, operación `reindex` en el satélite y `compact_versions` en preferences. **0** deps hacia `execute-process` / `sddia-aduana` en el crate HTTP.

## Código creado

| Ruta | Rol |
|------|-----|
| `SddIA/tools/gemini-http-embed/` | `GeminiHttpEmbedder` (`EmbeddingPort`), mock lab determinista, Ollama opt-in por env |
| `SddIA/core/memory/src/embedding/guard.rs` | `assert_rows_compatible_with_port` compartida |
| `SddIA/tools/lancedb-memory-adapter/src/lib.rs` | Ops + `reindex` + DI |
| `SddIA/tools/lancedb-memory-adapter/src/env_key.rs` | `resolve_gemini_api_key` read-only (OS ≻ bóveda) |
| `SddIA/tools/lancedb-memory-adapter/src/main.rs` | Envoltorio fino → `lib::run` |

## Código modificado

| Ruta | Cambio |
|------|--------|
| `SddIA/infrastructure/adapters/lancedb_*_repo` (×4) | `open_with_embedder`, sello `descriptor()`, guardia, `reindex_embeddings`; atoms: `extract_atom_payload_text` |
| `SddIA/tools/lancedb-memory-adapter/Cargo.toml` | `[lib]` + deps `sddia-core`, `gemini-http-embed` |
| `SddIA/core/memory/src/embedding/mod.rs` | export guard |

## APIs clave

- `pub fn extract_atom_payload_text(payload: &serde_json::Value) -> String`
- `LanceDb*Adapter::open_with_embedder(path, Arc<dyn EmbeddingPort>)`
- `operation: "reindex"` en satélite (`table`, `dry_run`, `repository_path`) según `spec.md` §8.2
- `resolve_embedding_port(repo)` → `EmbeddingDiFactory` fail-closed (sin default hashing)

## Pruebas

`RUSTFLAGS="-Dwarnings"` — **64** tests `--lib` en los 6 paquetes del alcance (stdout literal en `oracle-green.log`, sección T4.3).

### AC-3 — guardias mismatch + ausencia productiva de `LocalHashingEmbedder` (sin red)

| Ubicación | Tests |
|-----------|--------|
| `lancedb_*_repo` (×4) | `guard_model_mismatch_on_vector_query` (tabla `local-hashing` / stub modelo distinto → fail-closed); `guard_dimension_mismatch_on_vector_query_from_stamp_column` (columna `embedding_dim=128` vs puerto 384, mismo `embedding_model`) |
| `lancedb-memory-adapter` | `ac3_product_sources_exclude_local_hashing_embedder`: `include_str!` de `lib.rs`/`main.rs` del satélite y `src/lib.rs` de los 4 repos; tramo productivo = texto antes del primer `#[cfg(test)]`; assert `!contains("LocalHashingEmbedder")` |
| `env_key.rs` | `ENV_LOCK: Mutex<()>` serializa tests que mutan `GEMINI_API_KEY` (paralelo AC-5 sin `--test-threads=1`) |

Kernel `assert_rows_compatible_with_port` en `guard.rs`: sin cambios en este turno (solo consumo desde repos).

### AC-4 — `reindex` / `reindex_embeddings` (sin red)

| Ubicación | Tests |
|-----------|--------|
| `lancedb-memory-adapter` | `ac4_reindex_*`, `reindex_operation_dispatches_via_run_homogeneous_noop` (heterogéneo vía `ReindexTargetStub` + `local-hashing` legacy; `dry_run`; `all`/skipped; preservación de campos; idempotencia) |
| `lancedb_atoms_repo` | `reindex_embeddings_selective_dry_run_idempotent_preserves_fields` |
| `lancedb_evolution_repo` | homónimo |
| `lancedb_thought_repo` | homónimo |
| `lancedb_preferences_repo` | homónimo |

HTTP 429 / reintento: no cubierto en `--lib` del satélite (spec §9 AC-4 no lo exige como oráculo mecánico; algoritmo en productivo vía `gemini-http-embed`).

### REGRESSION_EXECUTE_PROCESS_LAB

Tests `aiua_stimulus` en `execute-process` (solo `#[cfg(test)]`): guard `SDDIA_EMBEDDING_PROVIDER=local-hashing` para consumidor del satélite; **11/11** `--lib aiua_stimulus` verdes (`oracle-green.log`).