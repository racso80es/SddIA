---
feature_name: aut-305-memory-projectors
created: "2026-12-20"
updated: "2026-12-20"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM2-03 proyectores nativo y de dominio sobre CognitiveMemoryPort
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-305-memory-projectors
persist_ref: docs/features/aut-305-memory-projectors
pbi_ref: AUT-305
document_id: PBI-MEM2-03
execution_id: "dee3b5b7-5dab-4f65-afb4-5c33df003cff"
refinement_execution_id: "d6df734e-97a5-4b77-9fb9-329e950a413b"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: aut-305-memory-projectors-native-domain-atoms
open_decisions: 0
depends_on:
  - AUT-303
---

# Clarificación — aut-305-memory-projectors

Transcript Mayeuta (2026-12-20). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-MEM2-03** / tracker **AUT-305** (`refine-item` `d6df734e-97a5-4b77-9fb9-329e950a413b`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-305.jsonl`.
Baseline DoR: `003a55c3` (workspace-init recreó rama `feat/aut-305-memory-projectors` desde `main`; anclaje reconfirmado en árbol vivo).

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `aut-305-memory-projectors` |
| Rama | `feat/aut-305-memory-projectors` |
| `persist_ref` | `docs/features/aut-305-memory-projectors` |
| `document_id` | `PBI-MEM2-03` |
| Tracker | **AUT-305** (Linear) |
| `execution_id` | `dee3b5b7-5dab-4f65-afb4-5c33df003cff` |
| Refine previo | `d6df734e-97a5-4b77-9fb9-329e950a413b` — DoR feature cerrado |
| Dependencias | **AUT-303** / **PBI-MEM2-01** (`cognitive-memory-atom-contracts`) — Argos **APTO** (`validacion.md`; contrato `sddia.cognitive.memory` **1.1.0** con `superseded_by` / `domain` / `collection`) |
| Stop planning | esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `resolve_memory_tool_id` / `memory.provider` resuelven tool id para `memory:evolution-store`, `memory:pref-vector`, `memory:thought-graph` | `SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs` (L9 `ENV_MEMORY_PROVIDER`; L102–L120 `resolve_memory_tool_id`) |
| En `execute-process` **no** hay módulo/proyector hacia átomos; el engine lista `memory_provider_resolve` + `memory_evolution_ingest_core` sin superficie `CognitiveMemoryPort` | Listado MCP `…/execute-process/src/engine/` |
| `publish_vector_memory_indexed` emite `Vector_Memory_Indexed` tras indexar evolución; `payload.store_path` sale de `lancedb_uri(repo)` (ruta absoluta de host) | `memory_evolution_ingest_core.rs` L198–L214 |
| `AnomalyStorePort` persiste observaciones, triage, listados y updates; **sin** proyección a `MemoryAtom` | `SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs` L61–L89 |
| Kernel: `CognitiveMemoryPort` + `InMemoryMemoryMock` con upsert lineage (`superseded_by`) y filtros `domain`/`collection` | `ports/cognitive_memory/port.rs`, `memory_mock.rs`, `contract.rs` v**1.1.0** |
| Dependencia MEM2-01 cerrada en custodia | `docs/features/cognitive-memory-atom-contracts/validacion.md` — global **APTO**; AC-1…AC-6 |
| Símbolos de entrega `episodic_memory` / `capability_usage` como colecciones de proyector **no** aparecen en el alcance vivo de execute-process (semilla locked + ausencia de módulos proyector) | `item.refined.md` + listado engine |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-305.jsonl` (refine + lifecycle feature) |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Meter tipos de dominio `software-engineering` en `sddia-core` | *Contaminación de Shared Kernel* | **L-OPAQUE** — proyector de dominio fuera del kernel; solo cadenas opacas `namespace` / `domain` / `collection`. |
| L-02 | Abrir LanceDB en tests `--lib` de proyectores | *Contaminación termodinámica / oráculo frágil* | **L-MOCK** — `InMemoryMemoryMock` únicamente; 0 I/O LanceDB en `--lib`. |
| L-03 | Propagar rutas absolutas de host en payload de índice (como hoy `store_path` en VMI) | *Soberanía de cúmulo* | **L-PATH** — clave de store **relativa**; cero absolutas de host. |
| L-04 | Fijar conteo numérico de binarios en AC | *Oráculo frágil* | **L-CAPSULE** — invariante `binary_count == crate_count`, `stale/missing: 0`, `success: true`; sin número mágico. |
| L-05 | Reabrir / reimplementar contrato átomo (MEM2-01) | *Acreción / duplicación* | **L-DEP** — consumir puerto/contrato ya APTO (AUT-303); no mutar semántica de lineage salvo uso. |
| L-06 | Absorber selector MEM-02, schemas MEM-03, poda MEM-04, status MEM-05 | *Acreción de ola 1 residual* | **L-SCOPE** — fuera; ejes distintos. |
| L-07 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-305`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-08 | Inventar fuente de “co-activación” sin anclaje | *Narrativa sin Filtro A* | **L-COACT** — requisito estabilizado: co-activación **pasiva** de ficheros/contratos/cápsulas → átomos `capability_usage`; el **hook exacto** (quién observa) lo fija Dedalo junto al cierre de ejecución, sin inventar telemetría nueva fuera del PBI. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-NATIVE** | Proyector **nativo** junto al cierre de ejecución: anomalía **convergida** del `AnomalyStorePort` → átomo con `collection`/`namespace` de **`episodic_memory`** vía `CognitiveMemoryPort.upsert_atom`; reemisión escribe lineage **`superseded_by`** (contrato 1.1.0). |
| **L-COACT** | Misma superficie nativa: co-activación pasiva observada de ficheros, contratos y cápsulas → átomos **`capability_usage`** por el mismo puerto. |
| **L-DOMAIN** | Primer proyector de dominio **`software-engineering`** vive **fuera** de `sddia-core`; pasa solo literales opacos de `namespace`, `domain` y `collection` (sin tipos de dominio en el kernel). |
| **L-PORT** | Ambos proyectores escriben exclusivamente a través de `CognitiveMemoryPort` (no bypasear a LanceDB ni a cápsula por literal). |
| **L-MOCK** | Tests `--lib` cubren ambos proyectores con `InMemoryMemoryMock`; prohibido abrir LanceDB. |
| **L-PATH** | Payload de índice / evidencia de store usa **clave relativa** de cúmulo; 0 rutas absolutas de host. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido fijar conteo numérico de binarios; 0 DA-2 indebido. |
| **L-DEP** | Prerequisito **AUT-303** (contrato + adaptador átomos); mock de kernel basta para `--lib`. |
| **L-SCOPE** | Fuera: M4 evolución; reabrir MEM-01…05 salvo consumo del puerto; mutar `AnomalyStorePort` más allá de lo necesario para leer anomalías convergidas. |
| **L-TRACKER** | Canal **AUT-305**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Una anomalía convergida del `AnomalyStorePort` genera un átomo `episodic_memory` con `superseded_by` cuando se reemite. |
| **AC-2** | La co-activación pasiva de ficheros, contratos y cápsulas genera átomos `capability_usage` por el mismo `CognitiveMemoryPort`. |
| **AC-3** | El proyector `software-engineering` no añade tipos de dominio a `sddia-core`. |
| **AC-4** | Los tests `--lib` contra `InMemoryMemoryMock` cubren ambos proyectores sin I/O de LanceDB. |
| **AC-5** | El payload de índice usa una clave de store relativa (cero rutas absolutas de host). |
| **AC-6** | Cierre de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin conteo numérico fijo de binarios). |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests `--lib` de proyectores + mock; verificación estática de ausencia de tipos de dominio en `sddia-core`; sellado/KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje. Ubicación exacta del hook de cierre de ejecución, forma de detectar “anomalía convergida” y “co-activación pasiva”, y crate del proyector de dominio los fija Dedalo respetando **L-NATIVE** / **L-COACT** / **L-DOMAIN** / **L-PORT** / **L-OPAQUE**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-MEM2-03), este `clarify.md`, `objectives.md`, `anomaly_store.rs`, `memory_evolution_ingest_core.rs` / `memory_provider_resolve.rs`, `ports/cognitive_memory/*` (contrato 1.1.0 + mock), custodia AUT-303.

Restricciones no relajables: proyectores vía `CognitiveMemoryPort`; lineage `superseded_by` en reemisión; dominio solo opaco fuera del kernel; `--lib` sin LanceDB; store key relativa; invariante cápsulas sin número mágico; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
