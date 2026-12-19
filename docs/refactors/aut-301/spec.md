---
feature_name: aut-301
created: "2026-12-19"
updated: "2026-12-19"
process: refactorization
purpose: "Spec técnica — poda VectorStore/KnowledgeChunk/ThoughtTriageService; alinear persist-thought-record y memory-evolution-ingest; preservar+emitir Vector_Memory_Indexed (AUT-301 / PBI-MEM-04)"
base: main
branch_name: refactor/aut-301
persist_ref: docs/refactors/aut-301
tracker_ref: AUT-301
document_id: PBI-MEM-04
related_refs: ["AUT-298", "AUT-299", "AUT-300", "AUT-119"]
agent: dedalo
phase: diseno-refactor
status: design-ready
norm_ref: features-documentation-pattern
project_slug: core
execution_id: "d445671c-23ca-40c3-b37e-510788def643"
---
# Especificación técnica — aut-301 (`AUT-301` / `PBI-MEM-04`)

Laudos bloqueados: `L-*` en `clarify.md` / objetivos O1–O5. Esta spec fija el *cómo* mecanizable; **no** reabre AUT-298/299/300 ni el contrato ECST `Vector_Memory_Indexed`. Git solo vía `skill:git-manager`.

## 0. Inventario de evidencia (HEAD diseño)

| Hecho | Evidencia |
|-------|-----------|
| API paralela muerta | `SddIA/core/memory/src/lib.rs` — `KnowledgeChunk` + trait `VectorStore` (`store_chunk` / `search_similar`); **cero** `impl VectorStore` y cero call-sites productivos. |
| `EmbeddingGenerator` vivo | Mismo `lib.rs`; usado por cápsula/adapters + `LocalHashingEmbedder` — **no podar**. |
| Puertos productivos | `SddIA/core/memory/src/ports.rs` — `ThoughtGraphRepository` / `EvolutionStore`; satélite `tool:lancedb-memory-adapter`. |
| `ThoughtTriageService` huérfano | `SddIA/core/memory/src/services/thought_triage.rs` + `pub mod thought_triage` en `services/mod.rs`; cero call-sites en latido Aiúa / ingest. |
| Emisión thought productiva | `handlers/aiua_stimulus.rs` → `persist_thought_record`: `thought.store` vía DI + publish ECST `Thought_Persisted` (`emitter_agent: aiua-stimulus-processing`). |
| Genoma acción desalineado | `SddIA/actions/persist-thought-record.md` v1.1.0 niega emisión y cita `tool:thought-graph-access` / `lancedb-thought-repo` como emisor. |
| Emisores thought obsoletos | `SddIA/events/domain/thought-persisted.md` lista `thought-triage-service` + `lancedb-thought-repo`. |
| Ingest evolution productivo | `memory_evolution_ingest_core.rs` → `EvolutionIngestPort` / `evolution.ingest_telemetry`; genoma proceso ya describe ruta DI (sin JSON SSOT). |
| Gap VMI | Contrato vivo en `vector-memory-indexed.md`; **ningún** `publish_ecst` de `Vector_Memory_Indexed` tras ingest exitoso; fan-out `[]` permitido (`L-VMI-SUBS`). |
| Tests ingest sin VMI | `execute-process/tests/memory_evolution_ingest.rs` — mock DI + idempotencia; sin assert de publicación VMI. |
| Lab Thought_Persisted | `aiua_stimulus.rs` `#[cfg(test)]` — aserta `event_type` + `emitter_agent: aiua-stimulus-processing`. |

## 1. Principio rector

```text
API paralela muerta (VectorStore / KnowledgeChunk / ThoughtTriageService)  →  poda
Puertos / cápsula / EmbeddingGenerator / EvolutionProxyService           →  intactos (L-KEEP-PORTS)
Thought_Persisted                                                        →  orquestador post-cápsula (ya vivo; alinear docs)
Vector_Memory_Indexed                                                    →  preservar contrato + emitir post-index en core (paridad AUT-119)
Cápsula / adapters LanceDB                                               →  storage puro; sin reacoplar EventManagerPort
```

## 2. T1 — Poda `VectorStore` + `KnowledgeChunk`

### 2.1 Acción

En `SddIA/core/memory/src/lib.rs`:

1. Eliminar el struct `KnowledgeChunk` y el trait `VectorStore` (métodos `store_chunk` / `search_similar`).
2. **Conservar** `pub trait EmbeddingGenerator`, `EMBEDDING_DIM`, reexports de `error` / `services::inference_binding`, y módulos `models` / `ports` / `services`.
3. Retirar imports `Serialize`/`Deserialize` de `lib.rs` si quedan huérfanos tras quitar `KnowledgeChunk` (solo si ya no se usan en ese archivo).

### 2.2 Intacto

- `ports.rs` (`ThoughtGraphRepository`, `EvolutionStore`).
- `services/evolution_proxy.rs`, `services/inference_binding.rs`.
- Cápsula `lancedb-memory-adapter` y adapters LanceDB.

### 2.3 Oráculo AC-1 (`K-PODA-SYMBOLS`) — parcial T1

- Búsqueda determinista en fuentes productivas `SddIA/core/memory/`: cero `VectorStore` / `KnowledgeChunk` (definiciones o usos).
- `sddia-qa run-cargo-test -- -p sddia-core-memory --lib` verde.

## 3. T2 — Poda `ThoughtTriageService`

### 3.1 Acción

| Path | Cambio |
|------|--------|
| `SddIA/core/memory/src/services/thought_triage.rs` | **Borrar** archivo. |
| `SddIA/core/memory/src/services/mod.rs` | Quitar `pub mod thought_triage;`. |
| `SddIA/events/domain/thought-persisted.md` | Retirar `thought-triage-service` de emisores (cierre completo en T3). |

### 3.2 Intacto

- `ThoughtGraphRepository` y operaciones `thought.store` / `thought.search` de la cápsula.
- Triaje operativo del latido Aiúa (handler nativo; no pasa por este servicio).

### 3.3 Oráculo AC-1 (`K-PODA-SYMBOLS`) — cierre T1+T2

- Cero `ThoughtTriageService` / `thought_triage` / `mod thought_triage` en árbol productivo `SddIA/core/memory/`.
- `--lib` `sddia-core-memory` verde; recompilación selectiva de dependientes (`execute-process`, `lancedb-memory-adapter`, adapters) si el grafo lo exige.

## 4. T3 — Alinear `persist-thought-record` / `Thought_Persisted`

### 4.1 Runtime (ya conforme — verificar, no mutar lógica)

`persist_thought_record` en `aiua_stimulus.rs`:

1. Resuelve tool vía `resolve_memory_tool_id` + `thought.store`.
2. Tras éxito, publica ECST `Thought_Persisted` con `emitter_agent: "aiua-stimulus-processing"` y payload REQUIRED (`node_id`, `parent_id`, `status`, `store_path`).

**Prohibido** mover la emisión a la cápsula o a adapters LanceDB.

### 4.2 Corpus documental mutable

| Path | Cambio |
|------|--------|
| `SddIA/actions/persist-thought-record.md` | Declarar que **sí** participa en la publicación ECST vía handler nativo post-`thought.store` exitoso; emisor autorizado = proceso/orquestador `aiua-stimulus-processing`. Sustituir paso `tool:thought-graph-access` / `operation: store` por la ruta viva `tool:lancedb-memory-adapter` / `thought.store` (selector MEM-02). Retirar la frase *«No emite Thought_Persisted…»* y el límite *«Sin emisión ECST desde esta acción»*. Bump de versión de acción (p.ej. `1.2.0`) + regenerar `hash_signature` según norma de genomas. |
| `SddIA/events/domain/thought-persisted.md` | Emisores autorizados = únicamente `aiua-stimulus-processing` (o el identificador de proceso ya usado en runtime). Quitar `thought-triage-service` y `lancedb-thought-repo` como emisores ECST. Ajustar prosa si aún habla de «triaje vectorial» como ruta del servicio podado (sin cambiar schema REQUIRED/OPTIONAL/FORBIDDEN). |

### 4.3 Oráculo AC-2 (`K-THOUGHT-ALIGN`)

- Inspección: genoma acción + ficha evento coherentes con runtime.
- Lab/test existente en `aiua_stimulus` que aserta `Thought_Persisted` + `emitter_agent: aiua-stimulus-processing` permanece verde.
- Cero mención de `thought-triage-service` como emisor en `thought-persisted.md`.

## 5. T4 — Alinear ingest + emitir `Vector_Memory_Indexed`

### 5.1 Punto exacto de publish (`L-VMI-EMIT`)

**Publicar en** `SddIA/engine/execute-process/src/engine/memory_evolution_ingest_core.rs`, función `ingest_ecst_body_with_port`, **después** de ingest exitoso y **antes o junto** al `stamp_fractal_delivery_state_by_id(..., "success")`.

Condiciones:

1. `port.ingest_telemetry(...)` devolvió Ok **sin** `skipped: "already_indexed"`.
2. No emitir en ramas `event_type_mismatch` ni `already_indexed`.
3. Fallo de publish: **fail-soft** (log/resultado no tumba el ingest ni Self-Healing); el stamp `success` del delivery fractal permanece si el store ya indexó (paridad con thought: `_ = with_productive_port(...)`).

### 5.2 Payload canónico

| Campo | Fuente |
|-------|--------|
| `record_id` | Ya calculado en `ingest_ecst_body_with_port`. |
| `store_path` | `lancedb_uri(repo)` (string), misma resolución que thought. |
| `record_class` | Constante productiva `"evolution"` (tabla `TABLE_EVOLUTION`). |
| OPTIONAL `polarity` | `polarity_label` ya derivado. |
| OPTIONAL `embedding_dim` | `sddia_core_memory::EMBEDDING_DIM` si se dispone sin acoplar LanceDB. |
| OPTIONAL `operational_metadata` | Subconjunto no secreto de `op_meta` (sin inventar campos FORBIDDEN). |

Envelope ECST (paridad `persist_thought_record`):

- `event_type: "Vector_Memory_Indexed"`
- `event_family: "domain"`
- `emitter_agent: "memory-evolution-ingest"` (órgano productivo = proceso/runtime ingest; **no** cápsula)
- `stamp_published_event` + `eda_port::with_productive_port` + `publish_ecst(..., "pending", ...)`

### 5.3 Prohibiciones

- No añadir `publish_ecst` / `EventManagerPort` a `lancedb-memory-adapter` ni a `lancedb_evolution_repo`.
- No inventar suscriptores ni mutar fan-out a no-vacío (`L-VMI-SUBS`).
- No borrar ni renombrar el evento (`L-PRESERVE-VMI`).
- No resucitar JSON SSOT bajo `.SddIA/vector_store/evolution/`.

### 5.4 Corpus documental

| Path | Cambio |
|------|--------|
| `SddIA/events/domain/vector-memory-indexed.md` | Emisores autorizados = `memory-evolution-ingest` (retirar `evolution-proxy-service` / `lancedb-evolution-adapter` como emisores ECST). Contrato REQUIRED intacto. |
| `SddIA/process/memory-evolution-ingest.md` | Añadir mención explícita: tras indexación exitosa (no skip) el runtime publica `Vector_Memory_Indexed`; ruta DI/cápsula sin cambio de arquitectura. Bump versión proceso + `hash_signature` si la norma lo exige. |

### 5.5 Test oráculo AC-4 (`K-VMI-PRESERVE-EMIT`)

Extender `SddIA/engine/execute-process/tests/memory_evolution_ingest.rs` (mock `EvolutionIngestPort` + lab EDA filesystem/redb ya usado):

1. Primer ingest exitoso → existe ECST `Vector_Memory_Indexed` con `payload.record_id` / `store_path` / `record_class == "evolution"` y `emitter_agent: memory-evolution-ingest`.
2. Segundo ingest (`already_indexed`) → **no** publica un segundo VMI (o no incrementa el conteo de ese tipo).
3. Sin escribir JSON fallback bajo `vector_store/evolution/`.

Comando: `sddia-qa run-cargo-test -- -p execute-process --test memory_evolution_ingest`.

### 5.6 Oráculo AC-3 (`K-INGEST-ALIGN`)

- Genoma proceso + runtime sin símbolos podados ni JSON SSOT paralelo.
- `--lib` / tests de ingest verdes; ruta `EvolutionIngestPort` → selector → cápsula intacta.

## 6. Oráculos mecánicos y matriz `cargo -p`

**Prohibido `--workspace` en `cargo test` y `cargo build`.**

| ID | Criterio | Comando / chequeo |
| :--- | :--- | :--- |
| AC-1 `K-PODA-SYMBOLS` | Cero `VectorStore` / `KnowledgeChunk` / `ThoughtTriageService` productivos en `sddia-core-memory` | `rg` acotado a `SddIA/core/memory/` + `sddia-qa run-cargo-test -- -p sddia-core-memory --lib` |
| AC-2 `K-THOUGHT-ALIGN` | Genomas thought ↔ orquestador; sin emisor triage | Inspección `persist-thought-record.md` + `thought-persisted.md` + lab `aiua_stimulus` / `-p execute-process --lib` filtros thought |
| AC-3 `K-INGEST-ALIGN` | Ingest solo ruta DI/cápsula; sin símbolos podados | Genoma proceso + `sddia-qa run-cargo-test -- -p execute-process --test memory_evolution_ingest` |
| AC-4 `K-VMI-PRESERVE-EMIT` | Contrato intacto + publish post-index (no skip) | Test §5.5 + ficha `vector-memory-indexed.md` |
| AC-5 `K-LIB-GREEN` | Suites `--lib` / tests tocados en verde | `sddia-qa run-cargo-test -- -p sddia-core-memory --lib` + `-p execute-process --lib` + `--test memory_evolution_ingest`; recompilar `--release -p` solo bins stale (`execute-process`, `lancedb-memory-adapter` si aplica) |

Ola 0 (`KZ-PRM-01`): capturar baseline en `docs/refactors/aut-301/oracle-red.log` **antes** de mutar productivos (símbolos presentes; genoma thought niega emisión; cero publish VMI).

## 7. Fuera de alcance (reafirmado)

- Reabrir `CognitiveMemoryPort` (AUT-298); selector MEM-02 salvo alineación documental mínima; schemas MEM-03; primitiva MEM-05.
- Migrar datos LanceDB; resucitar JSON SSOT; mutar `sddia-io`.
- Inventar suscriptores de `Vector_Memory_Indexed`.
- Podar `EvolutionProxyService` / `EmbeddingGenerator` / `EMBEDDING_*`.
- Semillas `docs/todos/` desde Dedalo/Tekton/Argos (solo `agent:cumulo` / `Kaizen_Alert_Required`).

## 8. Viabilidad RBAC (ejecutor Tekton)

Alineado a `agent:tekton`: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`. Cápsulas: `skill:git-manager`, QA vía `sddia-qa`. Sin mutación de genoma no indexado fuera del corpus §4.2 / §5.4.

## 9. Criterios de Done de diseño

- [x] Laudos L-* consumidos sin reabrir.
- [x] Tajos T1–T4 + punto exacto de publish VMI cerrados.
- [x] Oráculos AC-1..AC-5 con comando ejecutable.
- [x] `plan.md` con Ola 0 + tareas atomizables (1 commit / tarea).
- [x] Paridad AUT-119: emisión ECST en orquestador, no en cápsula.
