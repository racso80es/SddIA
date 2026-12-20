---
feature_name: cognitive-memory-atom-contracts
created: "2026-12-20"
updated: "2026-12-20"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM2-01 MemoryAtom satélite (M2 híbrida + M3 upsert superseded_by)
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/cognitive-memory-atom-contracts
persist_ref: docs/features/cognitive-memory-atom-contracts
pbi_ref: AUT-303
document_id: PBI-MEM2-01
execution_id: "047370a6-c2b1-4cbf-ab86-157ac81fda45"
refinement_execution_id: "4e130896-d1fd-4ab8-84ce-4fe9426c2a9f"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: cognitive-memory-atom-contracts-hybrid-upsert-superseded
open_decisions: 0
---

# Clarificación — cognitive-memory-atom-contracts

Transcript Mayeuta (2026-12-20). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-MEM2-01** / tracker **AUT-303** (`refine-item` `4e130896-d1fd-4ab8-84ce-4fe9426c2a9f`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-303.jsonl`.
Baseline DoR: `003a55c3` (workspace-init recreó rama desde `main`; anclaje reconfirmado en árbol vivo).

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `cognitive-memory-atom-contracts` |
| Rama | `feat/cognitive-memory-atom-contracts` |
| `persist_ref` | `docs/features/cognitive-memory-atom-contracts` |
| `document_id` | `PBI-MEM2-01` |
| Tracker | **AUT-303** (Linear) |
| `execution_id` | `047370a6-c2b1-4cbf-ab86-157ac81fda45` |
| Refine previo | `4e130896-d1fd-4ab8-84ce-4fe9426c2a9f` — DoR feature cerrado |
| Dependencias | `depends_on: []` (puerto MEM-01 ya en árbol; no bloquea) |
| Stop planning | esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `MemoryAtom` = `id`, `namespace`, `trust_tier`, `payload`, `updated_at_unix_s` — **sin** `superseded_by` / `domain` / `collection` / `status` | `ports/cognitive_memory/contract.rs` (struct `MemoryAtom`) |
| `QueryBudget` = `max_results`, `max_scan?`, `namespace?`, `trust_tier?` — **sin** `top_k` / `max_tokens` / filtros `domain`/`collection`/`status` | `contract.rs` (`QueryBudget`) |
| `CognitiveMemoryPort` declara `handshake_version`, `upsert_atom`, `get_atom`, `query_atoms`, `delete_atom` | `ports/cognitive_memory/port.rs` |
| `MemoryDiFactory::with_test_role_defaults` solo registra `InMemoryMemoryMock` | `memory_factory.rs` |
| Mock filtra por `namespace`/`trust_tier` y sustituye por `id`; **sin** `superseded_by` | `memory_mock.rs` (`upsert_atom` / `query_atoms`) |
| `lancedb-memory-adapter` despacha 8 ops (`evolution.*`, `preferences.*`, `thought.*`); **ninguna** es el puerto cognitivo | `tools/lancedb-memory-adapter/src/main.rs` `match op` |
| `thought.search` aplica solo `limit` sobre thoughts | mismo `main.rs` (`thought_search`) |
| `LanceDbEvolutionAdapter::knn` / `search_similar_events` solo imponen `limit` | `lancedb_evolution_repo/src/lib.rs` |
| Upsert evolución = `merge_insert` por `id`; `evolution_schema` cerrado; mismatch rechazado | mismo crate (`upsert`, `evolution_schema`, `schema_mismatch_is_rejected`) |
| Contrato kernel marca `REQUIRED_CONTRACT_RANGE = "^1.0.0"` | `contract.rs` |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-303.jsonl` (refine + lifecycle) |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Mutar `evolution_schema` / meter átomos en `evolution.lance` | *Contaminación de sustrato* | **L-TABLE** — tabla nueva del adaptador para `MemoryAtom`; `evolution_schema` intacto. |
| L-02 | Incluir compactación / migración JSON legado (M4) | *Acreción / talla* | **L-M4** — fuera; opera sobre `evolution.lance`, no sobre sustrato átomo; M2+M3 ya ocupan talla M. |
| L-03 | Romper SemVer mayor del contrato (`2.0.0`) | *Rotura innecesaria* | **L-SEMVER** — extensión **aditiva** compatible con `^1.0.0`. |
| L-04 | Selector de proveedor / hardcodes runtime | *Acreción MEM-02* | **L-SCOPE** — fuera; vive en AUT-300 / PBI-MEM-02. |
| L-05 | Publicar schemas Sustrato B `memory.*` / fail-closed F5 | *Acreción MEM-03* | **L-SCOPE** — fuera (AUT-299). |
| L-06 | Inventar rutas absolutas de host en payloads | *Soberanía de cúmulo* | **L-PATH** — solo rutas relativas vía `cumulo.paths.json`. |
| L-07 | Fijar conteo numérico de binarios en AC | *Oráculo frágil* | **L-CAPSULE** — invariante `binary_count == crate_count`, `stale/missing: 0`, `success: true`; sin número mágico. |
| L-08 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-303`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-SAT** | Materializar el contrato `CognitiveMemoryPort` en el **adaptador satélite** (`lancedb-memory-adapter` + capa LanceDB necesaria), no reimplementar el puerto en otro crate. |
| **L-ATOM** | Extender `MemoryAtom` de forma aditiva: filtros/campos opacos `domain`, `collection`, `status` (defecto **activo**), enlace `superseded_by`; literales `trust_tier` MEM-01 intactos. |
| **L-BUDGET** | Extender `QueryBudget` / consulta con presupuestos duros `top_k` y `max_tokens` (además de lo ya tipado); Dedalo fija forma exacta de campos sin romper `^1.0.0`. |
| **L-HYBRID** | Búsqueda híbrida: **filtro duro antes del KNN**; exige `trust_tier`; filtros duros `namespace`, `domain`, `collection`, `status` activo. |
| **L-UPSERT** | Upsert por `atom_id` **idempotente**; conserva el átomo anterior vía `superseded_by` (no borrado silencioso). |
| **L-TABLE** | Persistencia de átomos en **tabla nueva** del adaptador; `evolution_schema` / `evolution.lance` **sin cambio**. |
| **L-MOCK** | `InMemoryMemoryMock` refleja los mismos campos nuevos **sin I/O** (suite `--lib`). |
| **L-PATH** | Payloads del adaptador usan rutas **relativas de cúmulo** (0 absolutas de host). |
| **L-SEMVER** | Extensión aditiva compatible con `REQUIRED_CONTRACT_RANGE = "^1.0.0"`. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido fijar conteo numérico de binarios; 0 DA-2 indebido. |
| **L-M4** | Fuera: compactación de versiones y migración JSON legado sobre `evolution.lance`. |
| **L-SCOPE** | Fuera: MEM-02 (selector), MEM-03 (schemas), MEM-04 (poda), MEM-05 (`memory-store-status`). |
| **L-TRACKER** | Canal **AUT-303**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | La cápsula resuelve `query_atoms` con `top_k`, `max_tokens` y filtros duros `namespace`, `domain`, `collection`, `status` activo y `trust_tier`. |
| **AC-2** | El upsert por `atom_id` es idempotente y escribe `superseded_by` conservando el átomo anterior. |
| **AC-3** | `evolution_schema` permanece el de `LanceDbEvolutionAdapter`; los átomos viven en otra tabla. |
| **AC-4** | `InMemoryMemoryMock` acepta los campos nuevos sin I/O. |
| **AC-5** | Los payloads del adaptador usan rutas relativas de cúmulo. |
| **AC-6** | Cierre de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin conteo numérico fijo de binarios). |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests `--lib` del mock + adaptador; verificación de esquema evolución intacto; sellado/KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje. Nombre de la tabla átomo, forma exacta de campos aditivos y cableado despacho→puerto los fija Dedalo respetando **L-ATOM** / **L-HYBRID** / **L-UPSERT** / **L-TABLE** / **L-SEMVER**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-MEM2-01), este `clarify.md`, `objectives.md`, `contract.rs` / `port.rs` / `memory_mock.rs` / `memory_factory.rs`, `lancedb-memory-adapter/src/main.rs`, `lancedb_evolution_repo` (`evolution_schema`, `knn`, upsert).

Restricciones no relajables: extensión aditiva `^1.0.0`; híbrida con filtro duro pre-KNN + `trust_tier`; upsert idempotente con `superseded_by`; tabla átomo ≠ `evolution.lance`; mock sin I/O; rutas relativas de cúmulo; sin M4; sin MEM-02…05; invariante cápsulas sin número mágico; sin KM desde Mayeuta/Tekton/Argos.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
