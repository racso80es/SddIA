---
feature_name: aut-301
created: "2026-12-19"
updated: "2026-12-19"
process: refactorization
purpose: Estabilización de alcance — poda VectorStore/KnowledgeChunk/ThoughtTriageService; alinear persist-thought-record y memory-evolution-ingest; preservar Vector_Memory_Indexed
branch_name: refactor/aut-301
persist_ref: docs/refactors/aut-301
tracker_ref: AUT-301
document_id: PBI-MEM-04
phase: mayeuta-stabilization
agents: mayeuta
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
related_refs: ["AUT-298", "AUT-299", "AUT-300", "AUT-119", "PBI-MEM-01", "PBI-MEM-02", "PBI-MEM-03"]
project_slug: core
execution_id: "d445671c-23ca-40c3-b37e-510788def643"
open_decisions: 0
---
# Clarificación — aut-301

Transcript Mayeuta (2026-12-19). Fase **Estabilización de alcance** del proceso `refactorization`.
Semilla de orquestación (`pbi_ref` vacío en inyección; tracker Linear **AUT-301** / canal `.SddIA/state/tracker-outbound/AUT-301.jsonl`; refine-item + lifecycle): **podar** `VectorStore`, `KnowledgeChunk`, `ThoughtTriageService`; **alinear** `persist-thought-record` y `memory-evolution-ingest` con el runtime productivo; **preservar** el evento `Vector_Memory_Indexed`.
Serie cognitiva: sucesor documentado como **PBI-MEM-04** (fuera de alcance en MEM-01…03).

## D0 — Evidencia viva (baseline de estabilización)

| Hecho | Evidencia |
|-------|-----------|
| API paralela muerta en `sddia-core-memory` | `SddIA/core/memory/src/lib.rs` define `KnowledgeChunk` + trait `VectorStore` (`store_chunk` / `search_similar`) **además** de los puertos vivos en `ports.rs` |
| Puertos productivos | `ThoughtGraphRepository` + `EvolutionStore` en `SddIA/core/memory/src/ports.rs`; adaptadores LanceDB + satélite `tool:lancedb-memory-adapter` |
| `ThoughtTriageService` huérfano operativo | `SddIA/core/memory/src/services/thought_triage.rs` — triaje/prune sobre el puerto thought; **cero** call-site en el latido Aiúa / ingest (ruta productiva = cápsula + handler) |
| Persistencia thought productiva | `handlers/aiua_stimulus.rs` → `thought.store` vía `resolve_memory_tool_id` + cápsula; luego emite ECST `Thought_Persisted` desde el orquestador |
| Genoma acción desalineado | `SddIA/actions/persist-thought-record.md` v1.1.0: *«No emite Thought_Persisted: el adaptador lancedb-thought-repo es el emisor autorizado»* — contradice el runtime y el laudo AUT-119 (emisión post-cápsula en orquestador) |
| Emisores evento thought obsoletos | `SddIA/events/domain/thought-persisted.md` lista `thought-triage-service` + `lancedb-thought-repo`; runtime emite con `emitter_agent: aiua-stimulus-processing` |
| Ingest evolution productivo | `memory_evolution_ingest_core.rs` + proceso `memory-evolution-ingest` → `EvolutionIngestPort` / `evolution.ingest_telemetry` (cápsula); suscripción `Domain_Entity_Telemetry_Captured` |
| `Vector_Memory_Indexed` vivo como contrato | `SddIA/events/domain/vector-memory-indexed.md` (REQUIRED `record_id`/`store_path`/`record_class`); emisores documentados `evolution-proxy-service` / `lancedb-evolution-adapter` |
| Gap emisión / fan-out | `event-domain-subscriptions.json` → `Vector_Memory_Indexed: []`; cápsula `evolution.ingest_telemetry` **no** publica el ECST tras indexar |
| Predecesores serie MEM | AUT-298 (puerto), AUT-299 (schemas, APTO), AUT-300 (selector; call-sites ya resuelven tool vía DI) |

## D1 — Matriz semilla × laudo

| Afirmación (semilla) | Laudo |
|----------------------|-------|
| Poda `VectorStore` | **L-PODA-VECTORSTORE** |
| Poda `KnowledgeChunk` | **L-PODA-CHUNK** |
| Poda `ThoughtTriageService` | **L-PODA-TRIAGE** |
| Alinear `persist-thought-record` | **L-ALIGN-THOUGHT** |
| Alinear `memory-evolution-ingest` | **L-ALIGN-INGEST** |
| Preservar `Vector_Memory_Indexed` | **L-PRESERVE-VMI** |

## D2 — Laudos de estabilización (cerrados)

| ID | Decisión |
|----|----------|
| **L-PODA-VECTORSTORE** | Eliminar el trait `VectorStore` y su superficie asociada de `sddia-core-memory`. La memoria vectorial productiva usa `ThoughtGraphRepository` / `EvolutionStore` (+ cápsula satélite). No reintroducir `VectorStore` en Shared Kernel (`sddia-core`) ni en `sddia-core-memory`. |
| **L-PODA-CHUNK** | Eliminar el struct `KnowledgeChunk` de `lib.rs` (y reexports/tests que solo lo sostengan). Modelos vivos: `ThoughtNode` / `EvolutionEvent`. |
| **L-PODA-TRIAGE** | Eliminar `ThoughtTriageService` (`services/thought_triage.rs` + export en `services/mod.rs`) y residuos documentales que lo traten como emisor/ruta productiva. El triaje operativo del latido Aiúa no pasa por este servicio. |
| **L-KEEP-PORTS** | Preservar `ThoughtGraphRepository`, `EvolutionStore`, `EvolutionProxyService`, `LocalHashingEmbedder` / `EMBEDDING_*` y adaptadores/cápsula LanceDB. |
| **L-ALIGN-THOUGHT** | Alinear genoma `persist-thought-record` + contrato `Thought_Persisted` con el runtime: tras `thought.store` exitoso, el **orquestador** (`aiua-stimulus-processing` / handler `persist_thought_record`) es el emisor autorizado de `Thought_Persisted`. Retirar `thought-triage-service` (y, si procede, `lancedb-thought-repo` como emisor ECST) de la lista de emisores. La acción **sí** participa en la publicación ECST vía handler nativo (contradicción actual del `.md` se cierra a favor del runtime + AUT-119). |
| **L-ALIGN-INGEST** | Alinear genoma/proceso `memory-evolution-ingest` y docs asociados a la ruta DI actual (`EvolutionIngestPort` → selector MEM-02 → cápsula; tabla `evolution`; idempotencia `already_indexed`; fail-soft). Sin JSON SSOT paralelo bajo `.SddIA/vector_store/evolution/`. Sin dependencia de `VectorStore`/`KnowledgeChunk`/`ThoughtTriageService`. |
| **L-PRESERVE-VMI** | El evento `Vector_Memory_Indexed` **no se elimina ni se renombra**. Contrato ECST y ficha `vector-memory-indexed.md` se preservan. |
| **L-VMI-EMIT** | Tras indexación evolution exitosa (no skip), el camino productivo debe emitir `Vector_Memory_Indexed` con payload canónico (`record_id`, `store_path`, `record_class`; opcionales documentados). Emisor autorizado se actualiza al órgano productivo real (cápsula `lancedb-memory-adapter` y/o runtime `memory-evolution-ingest` / proxy — Dedalo fija el punto exacto de publish sin inventar un segundo evento). Prohibido dejar el contrato huérfano si se declara «preservar». |
| **L-VMI-SUBS** | Fan-out: se permite `Vector_Memory_Indexed: []` si no hay suscriptor productivo; no es bloqueante. No inventar suscriptores en este refactor. |
| **L-NON-GOALS** | Fuera: reabrir puerto `CognitiveMemoryPort` (AUT-298); selector MEM-02 salvo toques mínimos de alineación documental; schemas MEM-03; primitiva `memory-store-status` (MEM-05); migrar datos LanceDB; resucitar JSON SSOT; mutar `sddia-io`; semillas Kaizen en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager` / evidencia nativa PPR. |
| **L-TRACKER** | Provider Linear **AUT-301** (`pbi_ref` vacío en inyección): sin ficheros nuevos bajo `docs/todos/`; KM/TODOs solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-DOC-NORM** | Artefactos de fase con frontmatter `features-documentation-pattern`; un `.md` por acción. |

## D3 — Tajos canónicos (qué, no cómo)

| Tajo | Contenido estabilizado |
|------|------------------------|
| **T1** | Poda `VectorStore` + `KnowledgeChunk` (+ residuos de compilación/docs/tests). |
| **T2** | Poda `ThoughtTriageService` (+ export módulo + docs emisores). |
| **T3** | Alineación `persist-thought-record` / `Thought_Persisted` ↔ runtime orquestador. |
| **T4** | Alineación `memory-evolution-ingest` (genoma/proceso/runtime) + emisión preservada de `Vector_Memory_Indexed` post-index. |
| **T-close** | Oráculos `--lib` crates tocados / `sddia-qa` + `validacion.md` APTO. |

## D4 — Preguntas abiertas → cerradas

| # | Pregunta | Resolución |
|---|----------|------------|
| 1 | ¿Se conserva `VectorStore` «por si acaso»? | No — poda (**L-PODA-VECTORSTORE**). |
| 2 | ¿Quién emite `Thought_Persisted`? | Orquestador post-cápsula (**L-ALIGN-THOUGHT**). |
| 3 | ¿Se borra `Vector_Memory_Indexed`? | No — preservar + emitir (**L-PRESERVE-VMI** / **L-VMI-EMIT**). |
| 4 | ¿Hay que cablear suscriptores VMI? | No en este refactor (**L-VMI-SUBS**). |
| 5 | ¿Cuerpo Linear / `pbi_ref` vacío bloquea? | No (**L-TRACKER**); semilla + evidencia de código bastan. |
| 6 | ¿Reabrir MEM-01…03? | No (**L-NON-GOALS**). |

## D5 — Bloqueadores

- Ninguno documental. Riesgo de forja: punto exacto de `publish` de `Vector_Memory_Indexed` (cápsula vs `memory_evolution_ingest_core`) — detalle de Dedalo bajo **L-VMI-EMIT**, no reabre el laudo de preservación.
- Dependencias de serie: MEM-01…03 como contexto; AUT-300 ya dejó call-sites sin literal hardcode (confirmado en `memory_evolution_ingest_core` / `aiua_stimulus`).

## D6 — Veredicto

**ok** — Alcance estabilizado. El *qué* queda cerrado: poda de `VectorStore`/`KnowledgeChunk`/`ThoughtTriageService`; alineación documental+emisores de `persist-thought-record` y `memory-evolution-ingest` con el runtime DI/cápsula; preservar y emitir `Vector_Memory_Indexed` sin borrar el contrato. Cero preguntas bloqueantes. Handoff a Dedalo/Tekton.
