---
feature_name: mem3-p3-bounded-query-qa-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
branch_name: feat/mem3-p3-bounded-query-qa-reindex
persist_ref: docs/features/mem3-p3-bounded-query-qa-reindex
pbi_ref: AUT-349
document_id: PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX
norm_ref: features-documentation-pattern
agent: tekton
phase: ejecucion
execution_id: "d63f0e08-b078-4085-95c2-cf982b9e3dc1"
items:
  - bounded_agent_memory trust_tier core_sovereign + QueryError
  - satellite store.embedding_status + ingest descriptor
  - QA overlay stamps + maintain reindex/dry_run
  - Vector_Memory_Indexed payload from satellite descriptor
---
# Implementación — mem3-p3-bounded-query-qa-reindex

## Resumen

Desbloqueo de la consulta bounded híbrida (`trust_tier: core_sovereign`), distinción de `Err` de consulta frente a abstención limpia, stamps reales de embedding vía satélite RO, acción `reindex` en `memory-maintain` por delegación, y payload `Vector_Memory_Indexed` con modelo/dim del descriptor satélite. **0** deps `lancedb`/`arrow`/`tokio` en `execute-process` y `sddia-qa`. **0** handlers P7 nuevos. **0** diff `sddia-io`.

## Código modificado

| Ruta | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | Presupuesto `Some(TrustTier::CoreSovereign)`; variante `QueryError`; sample/payload `memory_query_error: true` ante `Err`; cápsula trata `exit_code != 0` o `success: false`; fixtures `CoreSovereign` |
| `SddIA/engine/execute-process/src/engine/memory_evolution_ingest_core.rs` | `build_vector_memory_indexed_payload` desde resultado satélite; sin uso exclusivo de `EMBEDDING_DIM`; si falta descriptor no emite VMI y sella `vmi_missing_descriptor` |
| `SddIA/engine/execute-process/tests/memory_evolution_ingest.rs` | Mock ingest con `synthetic-model-x` / `128`; assert de payload VMI |
| `SddIA/tools/sddia-qa/src/memory_store_status.rs` | Overlay inyectable; invoke `store.embedding_status`; fallo → null + `embedding_status_error`; constantes hashing fuera de fuente productiva |
| `SddIA/tools/sddia-qa/src/memory_maintain.rs` | Action `reindex`; `dry_run` fail-closed si no bool; envelope `operation/table/dry_run`; `table` omitida → `all` |
| `SddIA/tools/lancedb-memory-adapter/src/lib.rs` | Op RO `store.embedding_status`; ingest reporta descriptor; tests absent/empty/homogeneous |
| `SddIA/tools/lancedb-memory-adapter/Cargo.toml` | Deps directas `lancedb =0.37.1`, `tokio`, `futures` para scan RO |
| `SddIA/Cargo.lock` | Cierre de deps del satélite |
| `SddIA/tools/lancedb-memory-adapter.md` | Documenta `reindex`, `store.embedding_status` e ingest descriptor |

## Código no tocado (alcance)

| Ruta | Motivo |
|------|--------|
| `SddIA/sddia-io/**` | L-IO |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | IO no nombra acciones; 0 slugs nuevos |
| `SddIA/engine/execute-process/src/engine/handlers/mod.rs` | 32 `pub mod`; 0 handlers nuevos |
| `SddIA/events/domain/vector-memory-indexed.md` | v1.2.0 vía `entity-manager` (OPTIONAL `embedding_model`; uuid estable) |

## APIs clave

- `bounded_agent_memory_budget().trust_tier = Some(TrustTier::CoreSovereign)`
- `BoundedMemoryOutcome::QueryError` → sample `abstain` + `memory_query_error: true`
- `store.embedding_status` (satélite, RO, sin embedder)
- `collect_report_with_overlay` en `memory-store-status`
- `normalize_actions` admite `reindex`; envelope `dry_run`
- `publish_vector_memory_indexed(..., ingest_result)` toma `embedding_model` / `embedding_dim`

## Pruebas

Oráculos `--lib` vía `SddIA/target/release/sddia-qa run-cargo-test` (harness aplica `-D warnings`):

- `execute-process --lib`: 1367 passed, 0 failed, 1 ignored
- `sddia-qa --lib`: 171 passed, 0 failed
- `lancedb-memory-adapter --lib`: 22 passed, 0 failed
- integración `memory_evolution_ingest`: 2 passed (payload VMI `synthetic-model-x` / 128)

Detalle de comandos y T4 incompleto en `execution.md`.
