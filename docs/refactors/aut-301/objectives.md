---
feature_name: aut-301
created: "2026-12-19"
updated: "2026-12-19"
process: refactorization
purpose: Objetivos estabilizados — poda VectorStore/KnowledgeChunk/ThoughtTriageService; alinear persist-thought-record y memory-evolution-ingest; preservar Vector_Memory_Indexed
branch_name: refactor/aut-301
persist_ref: docs/refactors/aut-301
tracker_ref: AUT-301
document_id: PBI-MEM-04
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
related_refs: ["AUT-298", "AUT-299", "AUT-300", "AUT-119"]
project_slug: core
execution_id: "d445671c-23ca-40c3-b37e-510788def643"
---
# Objetivos — aut-301

## Misión

Cerrar la deuda ontológica **PBI-MEM-04** / **AUT-301**: (1) **podar** de `sddia-core-memory` los símbolos muertos `VectorStore`, `KnowledgeChunk` y `ThoughtTriageService`; (2) **alinear** genomas y emisores de `persist-thought-record` y `memory-evolution-ingest` con el runtime productivo (cápsula DI + orquestador); (3) **preservar** el contrato ECST `Vector_Memory_Indexed` y restaurar su emisión post-indexación evolution.

**Por qué:** coexisten una API paralela (`VectorStore`/`KnowledgeChunk`/`ThoughtTriageService`) y la ruta viva (`ThoughtGraphRepository`/`EvolutionStore` + `tool:lancedb-memory-adapter`). El genoma de `persist-thought-record` niega la emisión de `Thought_Persisted` mientras el handler la publica; `Thought_Persisted` aún cita `thought-triage-service`. El ingest evolution indexa en LanceDB sin publicar `Vector_Memory_Indexed` pese a que el evento existe.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-301** (Linear; `pbi_ref` vacío en inyección — no bloquea) |
| Documento | **PBI-MEM-04** (serie cognitiva; fuera de alcance en MEM-01…03) |
| Semilla | Poda tres símbolos + alinear dos órganos + preservar VMI |
| Predecesores | **AUT-298** puerto; **AUT-299** schemas APTO; **AUT-300** selector; **AUT-119** desacople DI LanceDB |
| Evidencia poda | `core/memory/src/lib.rs` + `services/thought_triage.rs` vs `ports.rs` + cápsula |
| Evidencia thought | `persist-thought-record.md` vs `aiua_stimulus::persist_thought_record` |
| Evidencia ingest | `memory_evolution_ingest_core` + `evolution.ingest_telemetry`; VMI sin fan-out/emisión |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| `execution_id` | `d445671c-23ca-40c3-b37e-510788def643` |

## Alcance (tajos T1–T4)

| Tajo | Objetivo |
|------|----------|
| **T1** | Poda `VectorStore` + `KnowledgeChunk` (y residuos). |
| **T2** | Poda `ThoughtTriageService` (+ export/docs emisores). |
| **T3** | Alinear `persist-thought-record` / `Thought_Persisted` con emisión orquestador. |
| **T4** | Alinear `memory-evolution-ingest` + emitir `Vector_Memory_Indexed` post-index (no skip). |
| **T-close** | Oráculos Rust `--lib` / `sddia-qa` + `validacion.md` APTO. |

### Incluido

- `SddIA/core/memory` — retirada de símbolos muertos; conservar puertos/modelos/embedding vivos.
- Genomas: `SddIA/actions/persist-thought-record.md`, `SddIA/process/memory-evolution-ingest.md`, `SddIA/events/domain/thought-persisted.md`, `SddIA/events/domain/vector-memory-indexed.md` (emisores).
- Runtime mínimo para **L-VMI-EMIT** (publish tras ingest exitoso) y coherencia documental thought.
- Tests/`--lib` de crates tocados.

### Fuera de alcance

- Reabrir AUT-298 / contrato `CognitiveMemoryPort`.
- Rehacer selector AUT-300 (salvo docs de alineación).
- Schemas MEM-03 / primitiva MEM-05.
- Migración de datos LanceDB o borrado de JSON legado.
- Inventar suscriptores de `Vector_Memory_Indexed`.
- Diff en `sddia-io`; semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Objetivos medibles

| ID | Objetivo | Criterio de cierre |
|----|----------|-------------------|
| **O1** | Poda API paralela | Cero `VectorStore` / `KnowledgeChunk` / `ThoughtTriageService` en árbol productivo |
| **O2** | Thought alineado | Genoma acción + emisores `Thought_Persisted` coherentes con orquestador |
| **O3** | Ingest alineado | Proceso/docs/runtime sin símbolos podados; ruta cápsula DI intacta |
| **O4** | VMI preservado | Evento intacto + emisión post-index (no skip) |
| **O5** | Cierre | `validacion.md` APTO; oráculos verdes |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1 (`K-PODA-SYMBOLS`)** | No existen definiciones ni usos productivos de `VectorStore`, `KnowledgeChunk` o `ThoughtTriageService` en `sddia-core-memory` (ni reexports). |
|  | **Oráculo:** `--lib` del crate + búsqueda determinista sin hits productivos. |
| **AC-2 (`K-THOUGHT-ALIGN`)** | `persist-thought-record.md` y `thought-persisted.md` declaran emisión/emisores coherentes con el handler orquestador; `thought-triage-service` no figura como emisor. |
|  | **Oráculo:** inspección genoma + test/lab existente de `Thought_Persisted` desde Aiúa. |
| **AC-3 (`K-INGEST-ALIGN`)** | `memory-evolution-ingest` documenta y ejecuta solo la ruta `EvolutionIngestPort`/cápsula; sin dependencia de símbolos podados ni JSON SSOT paralelo. |
|  | **Oráculo:** `--lib` ingest/cápsula; genoma proceso coherente. |
| **AC-4 (`K-VMI-PRESERVE-EMIT`)** | Contrato `Vector_Memory_Indexed` permanece; tras ingest evolution exitoso (no `already_indexed`) se publica ECST con `record_id`/`store_path`/`record_class`. |
|  | **Oráculo:** test `--lib` / lab que aserta publicación (o fixture determinista acordado en `spec.md`). |
| **AC-5 (`K-LIB-GREEN`)** | Pruebas unitarias Rust `--lib` en verde vía `sddia-qa run-cargo-test` en crates tocados. |
|  | **Oráculo:** exit 0 del comando QA canónico. |

## Invariantes

- Puertos `ThoughtGraphRepository` / `EvolutionStore` y cápsula `lancedb-memory-adapter` permanecen.
- Selector MEM-02 / bindings: default documental intacto; sin reintroducir literales productivos.
- `Vector_Memory_Indexed` no se borra ni se renombra.
- Git solo vía `skill:git-manager`.
- Sin materializar PBI en `docs/todos/` (Linear).

## Dependencias

- Serie MEM: AUT-298 / AUT-299 / AUT-300 (contexto; no reabrir).
- AUT-119 — desacople DI LanceDB (emisión thought en orquestador).
- Clarificaciones canónicas: `clarify.md` (laudos L-*).

## Ley aplicada

- Norma `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Proceso `refactorization`; Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
