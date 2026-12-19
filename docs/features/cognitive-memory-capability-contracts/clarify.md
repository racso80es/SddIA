---
feature_name: cognitive-memory-capability-contracts
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM-03 schemas memory.* + fail-closed verify + io_contracts F5
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/cognitive-memory-capability-contracts
persist_ref: docs/features/cognitive-memory-capability-contracts
pbi_ref: AUT-299
document_id: PBI-MEM-03
execution_id: "a7f8c42d-5123-4718-b16a-998aab470279"
refinement_execution_id: "562e7f41-12a3-42ca-a7df-ff00748fc789"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: cognitive-memory-capability-contracts-schemas-failclosed-f5
open_decisions: 0
---

# Clarificación — cognitive-memory-capability-contracts

Transcript Mayeuta (2026-12-19). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-MEM-03** / tracker **AUT-299** (`refine-item` `562e7f41-12a3-42ca-a7df-ff00748fc789`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-299.jsonl`.
Dependencia cerrada: **AUT-298** / **PBI-MEM-01** (`cognitive-memory-port`, `validacion.md` global APTO).

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `cognitive-memory-capability-contracts` |
| Rama | `feat/cognitive-memory-capability-contracts` |
| `persist_ref` | `docs/features/cognitive-memory-capability-contracts` |
| `document_id` | `PBI-MEM-03` |
| Tracker | **AUT-299** (Linear) |
| `execution_id` | `a7f8c42d-5123-4718-b16a-998aab470279` |
| Refine previo | `562e7f41-12a3-42ca-a7df-ff00748fc789` — DoR feature cerrado |
| Dependencia | **AUT-298** cerrado (puerto `CognitiveMemoryPort` + `TrustTier` / `namespace`) |
| Stop planning | esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Taxonomía declara `memory.evolution_store`, `memory.pref_vector`, `memory.thought_graph` v1.0.0 | `capability-taxonomy.md` catalog + tabla legible (`memory:evolution-store` / `memory:pref-vector` / `memory:thought-graph`) |
| Índice Sustrato B solo lista `memory.pref_query` y `memory.pref_write` | `capability-contracts/index.md` — **0** filas de los tres stems MEM-03 |
| Disco: 0 ficheros `memory.evolution_store.schema.json` / `memory.pref_vector.schema.json` / `memory.thought_graph.schema.json` | Listado MCP de `SddIA/library/norms/capability-contracts/` |
| Brazo silencioso: taxonomía sin disco **y** sin fila índice → no empuja error | `verify_capability_contracts.rs` `match disk_versions.get(&stem)` → rama `None => {}` |
| `qa_io_contracts_ssot` solo rellena `execution-status` y `sanitized-config` | Semilla + `capabilities_manifest.rs` (proyección F5) |
| F5 proyecta `io_contracts` de cápsula desde frontmatter del genoma | `capabilities_manifest.rs` (proyección desde genoma) |
| Genoma frontera `lancedb-memory-adapter` declara `provides` de los tres ids pero **sin** `io_contracts` | `SddIA/tools/lancedb-memory-adapter.md` |
| `memory.pref_write.schema.json` vigente sin `namespace`/`trust_tier` | Lectura MCP L1–L12 — **no reescribir** en este PBI |
| Bindings SSOT ya apuntan los tres caps a `tool:lancedb-memory-adapter` | `SddIA/core/capability-bindings.md` |
| Puerto MEM-01 aporta literales canónicos de `trust_tier` | `ports/cognitive_memory/contract.rs`: `core_sovereign` \| `user_verified` \| `external_capsule` |
| AUT-298 | `docs/features/cognitive-memory-port/validacion.md` → `global: APTO` |

Baseline citado en DoR: `5083cb60` (workspace-init recreó rama desde `main`; anclaje reconfirmado en árbol vivo).

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Reescribir `memory.pref_write` / `memory.pref_query` para alinear `namespace`/`trust_tier` | *Alcance inflado / deuda ajena* | **L-LEGACY** — esos schemas quedan intactos; solo nacen los tres stems nuevos. |
| L-02 | Inventar subcomando QA `memory-store-status` o ampliar `qa_io_contracts_ssot` ad hoc | *Acreción MEM-05* | **L-NOCMD** — proyección vía frontmatter del genoma de la cápsula frontera; sin subcomando nuevo. |
| L-03 | Dejar el brazo `None => {}` y solo “avisar” | *Fail-open residual* | **L-FAILCLOSED** — contrato de taxonomía ausente en índice **y** disco ⇒ error en `verify-capability-contracts`. |
| L-04 | Implementar o mutar el puerto Shared Kernel | *Colisión con AUT-298* | **L-PORT** — cero cambio de contrato `CognitiveMemoryPort`; solo alinear schemas a literales ya sellados. |
| L-05 | Cambiar proveedor por defecto / hardcodes runtime | *Acreción MEM-02* | **L-SCOPE** — fuera; selector vive en AUT-300 / PBI-MEM-02. |
| L-06 | Poda de símbolos muertos | *Acreción MEM-04* | **L-SCOPE** — fuera. |
| L-07 | Mutar taxonomía “porque falta el schema” | *DA-2 / entity-manager sin mandato* | **L-TAX** — taxonomía ya declara v1.0.0; este PBI materializa schemas + índice + aduana, no inventa ids. |
| L-08 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-299`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-STEMS** | Publicar exactamente tres Sustrato B: `memory.evolution_store.schema.json`, `memory.pref_vector.schema.json`, `memory.thought_graph.schema.json`. |
| **L-XSDDIA** | Cada schema lleva bloque `x-sddia` (uuid v4, SemVer, `hash_signature` canónica) y fila 1:1 en `capability-contracts/index.md`. |
| **L-SEMVER** | Versión alineada a taxonomía: **1.0.0** en disco, índice y `capability-taxonomy.md`. |
| **L-ATOM** | Los tres schemas incluyen propiedades `namespace` y `trust_tier`; `trust_tier` cerrado a los literales MEM-01: `core_sovereign` \| `user_verified` \| `external_capsule`. |
| **L-FAILCLOSED** | Cerrar el brazo silencioso de `verify_capability_contracts`: taxonomía declara contrato ausente en disco e índice ⇒ FAIL (deja de ser no-op). |
| **L-F5** | Manifiesto F5 expone `io_contracts` **no vacíos** para la cápsula de memoria de frontera (`tool:lancedb-memory-adapter`) proyectados desde frontmatter del genoma; **sin** inventar subcomando QA. |
| **L-LEGACY** | No reescribir `memory.pref_write.schema.json` ni `memory.pref_query.schema.json`. |
| **L-PORT** | No reimplementar ni alterar el puerto AUT-298. |
| **L-CAPSULE** | Tras forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; 0 DA-2. |
| **L-FORGE** | Alta de schemas vía forja `capability_contract` / proceso gobernado ( Dedalo fija el corte operativo ); sincronizar `index.md` tras create. |
| **L-SCOPE** | Fuera: MEM-02 (selector), MEM-04 (poda), MEM-05 (`memory-store-status` / su `io_contracts`). |
| **L-TRACKER** | Canal **AUT-299**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Los tres stems existen en disco, en `index.md` y en taxonomía con la misma versión SemVer, e incluyen `namespace` y `trust_tier` (literales MEM-01). |
| **AC-2** | Un contrato de taxonomía ausente en índice y disco hace fallar `verify-capability-contracts` (el brazo `None => {}` deja de ser no-op). |
| **AC-3** | F5 expone `io_contracts` no vacíos para la cápsula de memoria de frontera (`lancedb-memory-adapter`). |
| **AC-4** | Invariante de cápsulas: `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; cero DA-2. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): `sddia-qa verify-capability-contracts`; proyección manifiesto F5; sellado/KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje. Forma exacta del JSON Schema (shape de `result` / required) y patch mínimo del brazo fail-closed los fija Dedalo respetando **L-ATOM** / **L-FAILCLOSED** / **L-F5**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-MEM-03), este `clarify.md`, `objectives.md`, taxonomía, índice, `verify_capability_contracts.rs`, `capabilities_manifest.rs`, genoma `lancedb-memory-adapter.md`, contrato MEM-01 (`TrustTier` / `namespace`).

Restricciones no relajables: tres stems + SemVer 1.0.0; `namespace`/`trust_tier` con literales cerrados; fail-closed taxonomía↔disco↔índice; F5 `io_contracts` no vacíos vía genoma (no subcomando); no tocar pref_write/pref_query; no mutar puerto; 0 DA-2; sin KM desde Mayeuta/Tekton/Argos.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Familia `capability-contracts` (Sustrato B + `x-sddia` + índice)
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
