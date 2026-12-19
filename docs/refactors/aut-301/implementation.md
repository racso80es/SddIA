---
feature_name: aut-301
created: "2026-12-19"
updated: "2026-12-19"
process: refactorization
purpose: "Implementación Tekton — poda VectorStore/KnowledgeChunk/ThoughtTriageService; alinear thought/ingest; emitir Vector_Memory_Indexed"
branch_name: refactor/aut-301
persist_ref: docs/refactors/aut-301
tracker_ref: AUT-301
document_id: PBI-MEM-04
agent: tekton
phase: Ejecución
status: forged
norm_ref: features-documentation-pattern
project_slug: core
execution_id: "d445671c-23ca-40c3-b37e-510788def643"
---
# Implementation — aut-301

## Resumen

Forja productiva T1–T4 según `spec.md` / `plan.md`. API paralela muerta podada; genomas thought/ingest alineados al orquestador; emisión `Vector_Memory_Indexed` post-index en `memory_evolution_ingest_core` (fail-soft, paridad AUT-119).

## Cambios por tajo

### T1 — poda VectorStore + KnowledgeChunk

- `SddIA/core/memory/src/lib.rs`: eliminados `KnowledgeChunk` y trait `VectorStore`; conservados `EmbeddingGenerator`, `EMBEDDING_DIM`, reexports `inference_binding`, módulos `error`/`models`/`ports`/`services`. Imports `serde` retirados (huérfanos).

### T2 — poda ThoughtTriageService

- **Borrado** `SddIA/core/memory/src/services/thought_triage.rs`.
- `SddIA/core/memory/src/services/mod.rs`: retirado `pub mod thought_triage`.

### T3 — alinear persist-thought-record / Thought_Persisted

- `SddIA/actions/persist-thought-record.md` → v1.2.0: declara emisión ECST vía handler; ruta `tool:lancedb-memory-adapter` / `thought.store`; emisor `aiua-stimulus-processing`.
- `SddIA/events/domain/thought-persisted.md` → v1.1.0: único emisor `aiua-stimulus-processing` (sin triage / lancedb-thought-repo).
- Runtime `aiua_stimulus::persist_thought_record`: **sin mutación de lógica** (ya conforme).

### T4 — ingest + Vector_Memory_Indexed

- `SddIA/engine/execute-process/src/engine/memory_evolution_ingest_core.rs`: `publish_vector_memory_indexed` tras ingest exitoso (no `already_indexed`); envelope `emitter_agent: memory-evolution-ingest`; payload REQUIRED + opcionales; `stamp_published_event` + `eda_port::publish_ecst(..., "pending", ...)` fail-soft.
- `SddIA/events/domain/vector-memory-indexed.md` → v1.1.0: emisor `memory-evolution-ingest`.
- `SddIA/process/memory-evolution-ingest.md` → v2.1.0: documenta publish VMI; `hash_signature` regenerado vía `sddia-qa recalc-process-hash-signatures`.
- `SddIA/engine/execute-process/tests/memory_evolution_ingest.rs`: aserta un VMI en primer ingest y cero incremento en `already_indexed`.

## Intactos (L-KEEP-PORTS)

- `ports.rs` (`ThoughtGraphRepository` / `EvolutionStore`), `EvolutionProxyService`, `EmbeddingGenerator` / `EMBEDDING_*`, cápsula `lancedb-memory-adapter`.
- Contrato REQUIRED/OPTIONAL/FORBIDDEN de `Vector_Memory_Indexed` sin renombrar.
- Fan-out VMI vacío (`L-VMI-SUBS`) sin inventar suscriptores.

## Sellos genoma

| Artefacto | Versión | hash_signature |
|-----------|---------|----------------|
| `persist-thought-record.md` | 1.2.0 | `sha256:45323276…0595` (`canonical_artifact_hash`) |
| `thought-persisted.md` | 1.1.0 | `sha256:7e58d1dd…f454` |
| `vector-memory-indexed.md` | 1.1.0 | `sha256:d5e87e8e…217d` |
| `memory-evolution-ingest.md` | 2.1.0 | `sha256:e4739748…355e` (`sddia-qa recalc`) |
