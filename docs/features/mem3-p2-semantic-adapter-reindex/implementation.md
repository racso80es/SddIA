---
feature_name: mem3-p2-semantic-adapter-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
branch_name: feat/mem3-p2-semantic-adapter-reindex
persist_ref: docs/features/mem3-p2-semantic-adapter-reindex
pbi_ref: AUT-348
document_id: PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX
execution_id: "78bcbec2-3fdb-4677-bcc2-51c9733cf0b3"
agent: tekton
phase: ejecucion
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

`RUSTFLAGS="-Dwarnings"` — **47** tests `--lib` en los 6 paquetes del alcance (ver `oracle-green.log`).