---
feature_name: memory-batch-embed-lazy-port
created: "2026-12-29"
updated: "2026-12-29"
process: feature
branch_name: feat/memory-batch-embed-lazy-port
persist_ref: docs/features/memory-batch-embed-lazy-port
pbi_ref: AUT-353
norm_ref: features-documentation-pattern
agent: tekton
phase: ejecucion
execution_id: "c153db7e-c690-4550-b393-126a6a4b5732"
---
# Implementación — memory-batch-embed-lazy-port

## Resumen

`GeminiHttpEmbedder` sobrescribe `embed_batch` con `:batchEmbedContents` (chunk efectivo 1–100, L2, 429 vía `post_json`). Los cuatro repos LanceDB reindexan por lote (`embed_batch` + un `merge_insert` multi-fila). Compact y `store.embedding_status` concluyen sin proveedor ni clave. `0 B` en `SddIA/sddia-io` y `SddIA/core/memory`.

## Código modificado

| Ruta | Cambio |
|------|--------|
| `SddIA/tools/gemini-http-embed/src/lib.rs` | `batch_chunk_size`; `embed_batch`; parseo de cardinalidad/dim; mock HTTP local en tests AC-1 |
| `SddIA/infrastructure/adapters/lancedb_evolution_repo/src/lib.rs` | `Option<embedder>`; `open_maintenance`; reindex por lote (`id`) |
| `SddIA/infrastructure/adapters/lancedb_atoms_repo/src/lib.rs` | Igual; texto `atom_embed_text`; clave `id` |
| `SddIA/infrastructure/adapters/lancedb_thought_repo/src/lib.rs` | Igual; texto `content`; clave `node_id` |
| `SddIA/infrastructure/adapters/lancedb_preferences_repo/src/lib.rs` | Igual; `canonical_embedding_text`; clave `revision_id` |
| `SddIA/tools/lancedb-memory-adapter/src/lib.rs` | `run` lazy: compact antes de `resolve_embedding_port`; `open_maintenance`; tests AC-3 |

## APIs clave

- `GeminiHttpEmbedder::embed_batch`: vacío → `Ok([])`; ítem vacío → `EmptyInput`; URL mock → HTTP real.
- `LanceDb*::{open_maintenance, reindex_embeddings}`; helper `#[cfg(test)] reindex_embeddings_batched`.
- Compact productivo: `embedder: None`; métodos que embeben fallan cerrado si el puerto falta.

## Pruebas `--lib` (sddia-qa `run-cargo-test`)

| Crate | Resultado |
|-------|-----------|
| `gemini-http-embed` | 10 passed |
| `sddia-infrastructure-lancedb-evolution` | 13 passed |
| `sddia-infrastructure-lancedb-atoms` | 13 passed |
| `sddia-infrastructure-lancedb-thought` | 11 passed |
| `sddia-infrastructure-lancedb-preferences` | 12 passed |
| `lancedb-memory-adapter` | 24 passed |

## Cierre T4

Release/debug `-p lancedb-memory-adapter` y dependientes; `--seal-capsules` multiperfil; KA-TOR-01 verde; doc cápsula vía `entity-manager` (`markdown_body_replacements`). Evidencia: `oracle-green.log`.
