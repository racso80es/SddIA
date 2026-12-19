---
feature_name: aut-301
created: "2026-12-19"
updated: "2026-12-19"
process: refactorization
purpose: "Blueprint de ejecución — poda API paralela memoria + alinear thought/ingest + emitir Vector_Memory_Indexed (AUT-301)"
phases:
  - ola0-red-oracles-baseline
  - t1-poda-vectorstore-chunk
  - t2-poda-thought-triage
  - t3-align-persist-thought
  - t4-align-ingest-emit-vmi
  - t-close-lib-validacion
branch_name: refactor/aut-301
persist_ref: docs/refactors/aut-301
tracker_ref: AUT-301
document_id: PBI-MEM-04
related_refs: ["AUT-298", "AUT-299", "AUT-300", "AUT-119"]
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
project_slug: core
execution_id: "d445671c-23ca-40c3-b37e-510788def643"
---
# Plan — aut-301 (`AUT-301` / `PBI-MEM-04`)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. **No** reabrir laudos L-*.

## Fases declarativas

> Coherencia de cierre (`execution.md:phases_closed`): los `id` siguientes coinciden **1:1** con el frontmatter `phases:`.

```yaml
phases:
  - id: ola0-red-oracles-baseline
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar evidencia pre-mutación: VectorStore/KnowledgeChunk/ThoughtTriageService presentes; persist-thought-record niega emisión; cero publish Vector_Memory_Indexed → oracle-red.log."
    delegates_to: ["agent:tekton"]
  - id: t1-poda-vectorstore-chunk
    name: "T1 — poda VectorStore + KnowledgeChunk"
    intent: "Eliminar KnowledgeChunk y trait VectorStore de sddia-core-memory/lib.rs; conservar EmbeddingGenerator/EMBEDDING_DIM/puertos; --lib verde."
    delegates_to: ["agent:tekton"]
  - id: t2-poda-thought-triage
    name: "T2 — poda ThoughtTriageService"
    intent: "Borrar services/thought_triage.rs y export en mod.rs; AC-1 cerrado para los tres símbolos."
    delegates_to: ["agent:tekton"]
  - id: t3-align-persist-thought
    name: "T3 — alinear persist-thought-record / Thought_Persisted"
    intent: "Actualizar genoma acción + emisores del evento al orquestador aiua-stimulus-processing; ruta thought.store vía cápsula; runtime sin cambio de lógica."
    delegates_to: ["agent:tekton"]
  - id: t4-align-ingest-emit-vmi
    name: "T4 — alinear ingest + emitir Vector_Memory_Indexed"
    intent: "Publish VMI en memory_evolution_ingest_core post-index (no already_indexed); actualizar ficha/proceso emisores; test memory_evolution_ingest aserta publish."
    delegates_to: ["agent:tekton"]
  - id: t-close-lib-validacion
    name: "Cierre lib + validacion"
    intent: "AC-1..AC-5 verdes con cargo -p (PROHIBIDO --workspace); implementation.md/execution.md; Argos validacion.md APTO."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Fase (slug `phases_closed`) | Alcance | ACs |
|-----------------------------|---------|-----|
| `ola0-red-oracles-baseline` | Baseline: `rg` símbolos en `SddIA/core/memory/`; cita genoma thought que niega ECST; `rg Vector_Memory_Indexed` en `memory_evolution_ingest_core` / cápsula sin publish → `oracle-red.log`. Cero cambios productivos. | AC-1..AC-4 (rojo) |
| `t1-poda-vectorstore-chunk` | `lib.rs`: quitar `KnowledgeChunk` + `VectorStore`; conservar `EmbeddingGenerator`. `-p sddia-core-memory --lib`. | AC-1 (parcial), AC-5 |
| `t2-poda-thought-triage` | Borrar `thought_triage.rs` + quitar `pub mod` en `services/mod.rs`. Cierre AC-1. | AC-1, AC-5 |
| `t3-align-persist-thought` | `persist-thought-record.md` + `thought-persisted.md` (emisores/`thought.store`); verificar lab thought sin mutar handler salvo docs. | AC-2, AC-5 |
| `t4-align-ingest-emit-vmi` | `memory_evolution_ingest_core.rs` publish VMI; `vector-memory-indexed.md` + `memory-evolution-ingest.md`; test `--test memory_evolution_ingest`. | AC-3, AC-4, AC-5 |
| `t-close-lib-validacion` | Regresión selectiva `-p`; recompilación `--release -p` bins stale; `implementation.md`/`execution.md` cerrando los 6 slugs; Argos `validacion.md` APTO. | AC-1..AC-5 |

## Oráculos por ola

| Momento | Comando / chequeo | Expectativa |
|---------|-------------------|-------------|
| `ola0-red-oracles-baseline` | `rg` símbolos + genoma thought + ausencia publish VMI | Hits documentados → `oracle-red.log` |
| Post `t1-poda-vectorstore-chunk` | `sddia-qa run-cargo-test -- -p sddia-core-memory --lib` + `rg VectorStore\|KnowledgeChunk SddIA/core/memory/` | 0 hits productivos de esos dos |
| Post `t2-poda-thought-triage` | Mismo `--lib` + `rg ThoughtTriageService\|thought_triage SddIA/core/memory/` | AC-1 verde completo |
| Post `t3-align-persist-thought` | Inspección genomas + `sddia-qa run-cargo-test -- -p execute-process --lib` (filtros aiua/thought) | AC-2 verde |
| Post `t4-align-ingest-emit-vmi` | `sddia-qa run-cargo-test -- -p execute-process --test memory_evolution_ingest` | AC-3, AC-4 verdes |
| Cierre `t-close-lib-validacion` | Suites `-p` tocadas + `validacion.md` APTO | AC-5 + O5 |

## Orden y dependencias

```text
ola0-red-oracles-baseline → t1-poda-vectorstore-chunk → t2-poda-thought-triage → t3-align-persist-thought → t4-align-ingest-emit-vmi → t-close-lib-validacion
```

- `t1` y `t2` son podas independientes en el mismo crate; orden T1→T2 facilita un solo cierre AC-1.
- `t3` es documental (+ verificación runtime); no depende de T4.
- `t4` es el único cambio de runtime ECST nuevo; requiere T1/T2 solo para no reintroducir símbolos en docs cruzados.
- `t-close-lib-validacion` solo con fases previas en verde.

## Corpus mutable (cerrado)

**Productivo:**

- `SddIA/core/memory/src/lib.rs`
- `SddIA/core/memory/src/services/mod.rs`
- `SddIA/core/memory/src/services/thought_triage.rs` (delete)
- `SddIA/engine/execute-process/src/engine/memory_evolution_ingest_core.rs`
- `SddIA/engine/execute-process/tests/memory_evolution_ingest.rs`

**Genomas / contratos:**

- `SddIA/actions/persist-thought-record.md`
- `SddIA/events/domain/thought-persisted.md`
- `SddIA/events/domain/vector-memory-indexed.md`
- `SddIA/process/memory-evolution-ingest.md`

**Prohibido:** mutar adapters/cápsula para emitir ECST; reabrir AUT-298/300; fan-out VMI no vacío; `cargo --workspace`; semillas `docs/todos/`; podar `EmbeddingGenerator` / `EvolutionProxyService`.

## Invariantes de ejecución

- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo en rojo Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Emisión ECST post-cápsula en orquestador (paridad AUT-119 / Thought_Persisted).
- `Vector_Memory_Indexed` no se borra ni se renombra.
