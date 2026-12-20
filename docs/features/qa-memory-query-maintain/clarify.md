---
feature_name: qa-memory-query-maintain
created: "2026-12-20"
updated: "2026-12-20"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM2-02 sddia-qa memory-query y memory-maintain vía memory.provider sin lancedb en QA
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/qa-memory-query-maintain
persist_ref: docs/features/qa-memory-query-maintain
pbi_ref: AUT-306
document_id: PBI-MEM2-02
uuid: 4e43587c-6f7b-4427-8bc1-613b7ddb383c
execution_id: "8f09d2be-8fe6-407f-9019-f7619ad54a4f"
refinement_execution_id: "80936b48-fec9-4b2d-8969-2882cf8310a8"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: qa-memory-query-maintain-di-delegate-no-lancedb
open_decisions: 0
depends_on:
  - AUT-303
  - AUT-304
---

# Clarificación — qa-memory-query-maintain

Transcript Mayeuta (2026-12-20). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-MEM2-02** / tracker **AUT-306** (`refine-item` `80936b48-fec9-4b2d-8969-2882cf8310a8`, verdict `refined`, `open_questions: []`).
Dependencias cerradas: **AUT-303** / **PBI-MEM2-01** (`cognitive-memory-atom-contracts`, `validacion.md` global APTO) y **AUT-304** / **PBI-MEM2-06** (`evolution-lance-compaction-legacy-migration`, `validacion.md` global APTO).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-306.jsonl`.
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `qa-memory-query-maintain` |
| Rama | `feat/qa-memory-query-maintain` |
| `persist_ref` | `docs/features/qa-memory-query-maintain` |
| `document_id` | `PBI-MEM2-02` |
| Tracker | **AUT-306** (Linear) |
| `execution_id` | `8f09d2be-8fe6-407f-9019-f7619ad54a4f` |
| Refine previo | `80936b48-fec9-4b2d-8969-2882cf8310a8` — DoR feature cerrado |
| Dependencias | **AUT-303** (consulta átomos) + **AUT-304** (compactación/migración) — ambas APTO |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `qa_command_slugs()` incluye `memory-store-status`; **no** incluye `memory-query` ni `memory-maintain` | `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` L45 |
| `qa_io_contracts_ssot` tiene brazo para `memory-store-status`; resto → `Vec::new()` (sin filas query/maintain) | mismo archivo L551–L554 |
| `QA_CLI_FLAG_TABLE` lista `memory-store-status` con `F_JSON`; sin filas query/maintain | L579 |
| Módulo patrón RO ya forjado | `SddIA/tools/sddia-qa/src/memory_store_status.rs` (usa `resolve_memory_tool_id`) |
| `sddia-qa/Cargo.toml` deps: `execute-process` presente; **sin** `lancedb` / `arrow` / `tokio` | bloque `[dependencies]` |
| Selector DI | `resolve_memory_tool_id` + `VAULT_MEMORY_PROVIDER = "memory.provider"` en `SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs` (L9, L102–L120) |
| Capacidad consulta (dep) | AUT-303 / PBI-MEM2-01 APTO — `query_atoms` + upsert `superseded_by` en satélite |
| Capacidad mantenimiento (dep) | AUT-304 / PBI-MEM2-06 APTO — compactación + `evolution.import_legacy` en satélite |
| Semilla | `item.refined.md` PBI-MEM2-02; ACs + locked_evidence DoR |
| Baseline DoR | `003a55c3` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Declarar `lancedb`/`arrow`/`tokio` en `sddia-qa` para “hacer la query aquí” | *Contaminación termodinámica* | **L-DEPS** — `Cargo.toml` de QA permanece sin esas deps (AC-3). |
| L-02 | Reimplementar KNN/compactación en el binario QA | *Duplicación / jurisdicción* | **L-DELEGATE** — QA solo despacha; la lógica vive en el proveedor resuelto por `memory.provider` (ops MEM2-01 / MEM2-06). |
| L-03 | Hardcodear `lancedb-memory-adapter` sin pasar por el selector | *Bypass DI* | **L-PROVIDER** — misma precedencia MAN-36 que `resolve_memory_tool_id` (env → vault instancia/global → binding). |
| L-04 | Dejar `qa_io_contracts_ssot` vacío para los nuevos slugs | *Frontera F5 hueca* | **L-IO** — poblar SSOT de ambos slugs; F5 proyecta `io_contracts` no vacío (AC-4). |
| L-05 | Omitir `--json` o aceptar salida no contractual | *Contrato Canal 1* | **L-JSON** — ambos subcomandos exigen `--json` (paridad `memory-store-status`). |
| L-06 | Emitir rutas absolutas de host en JSON | *DA-2* | **L-DA2** — 0 abs host; relativos/tokens de cúmulo. |
| L-07 | Absorber selector MEM-02, schemas MEM-03 o status M5 | *Acreción* | **L-SCOPE** — fuera; `memory-store-status` ya existe; este PBI solo añade query + maintain. |
| L-08 | Fijar conteo mágico de binarios en ACs/docs | *Invariante cápsulas corrupto* | **L-CAPSULE** — solo predicados `binary_count == crate_count`, stale/missing 0, `success: true`. |
| L-09 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-306`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Exponer en Canal 1 `sddia-qa memory-query --json` y `sddia-qa memory-maintain --json` que delegan en el proveedor resuelto por `memory.provider`, con `io_contracts` poblados y sin deps de store en QA. |
| **L-QUERY** | `memory-query` delega la búsqueda/consulta del **PBI-MEM2-01** (átomos / `query_atoms` en satélite). |
| **L-MAINTAIN** | `memory-maintain` delega compactación y migración del **PBI-MEM2-06** en ese mismo proveedor. |
| **L-PROVIDER** | Resolución del binario/cápsula vía selector `memory.provider` / `resolve_memory_tool_id` (dep ya presente `execute-process`). |
| **L-CMD** | Registrar slugs `memory-query` y `memory-maintain` en `qa_command_slugs`, `QA_CLI_FLAG_TABLE` y `match` de `sddia-qa`. |
| **L-JSON** | Ambos subcomandos exigen `--json`. |
| **L-DEPS** | Prohibido añadir `lancedb`, `arrow` o `tokio` a `SddIA/tools/sddia-qa/Cargo.toml`. |
| **L-IO** | Ampliar `qa_io_contracts_ssot` para ambos slugs con identificador de contrato no vacío (ids exactos: Dedalo). |
| **L-F5** | Manifiesto F5 / `capabilities-manifest` lista ambos slugs con `io_contracts` no vacíos. |
| **L-DA2** | 0 rutas absolutas de host en la salida JSON. |
| **L-CAPSULE** | Tras forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido fijar conteo numérico de binarios. |
| **L-PATTERN** | Extiende el patrón de frontera de `memory-store-status` (CLI QA delgada + DI); query/maintain **delegan** ops satélite (no reimplementan Lance en QA). |
| **L-SCOPE** | Fuera: rehacer MEM2-01/06; selector genómico MEM-02; schemas MEM-03; poda MEM-04; mutar `memory-store-status`. |
| **L-DEP** | Bloqueantes: **AUT-303**, **AUT-304** (ambas cerradas APTO). |
| **L-TRACKER** | Canal **AUT-306**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `sddia-qa memory-query --json` delega la consulta en el proveedor resuelto por `memory.provider`. |
| **AC-2** | `sddia-qa memory-maintain --json` delega compactación y migración en ese proveedor. |
| **AC-3** | `Cargo.toml` de `sddia-qa` sigue sin `lancedb`, `arrow` y `tokio`. |
| **AC-4** | F5 lista ambos slugs (`memory-query`, `memory-maintain`) con `io_contracts` no vacíos. |
| **AC-5** | La salida JSON no contiene rutas absolutas de host. |
| **AC-6** | Cierre de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Prohibido fijar un conteo numérico de binarios. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): invocación `--json` de ambos slugs con assert de delegación al tool id resuelto; assert de ausencia de deps en `Cargo.toml`; assert F5/`qa_io_contracts_ssot`; assert DA-2 en JSON; `verify-compiled-capsules` / KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje (slugs ausentes; deps APTO; selector y deps Cargo vivos). Forma exacta del invoke satélite (ops/`stdin` JSON) e ids de `io_contract` los fija Dedalo respetando **L-DELEGATE** / **L-PROVIDER** / **L-DEPS** / **L-IO**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-MEM2-02), este `clarify.md`, `objectives.md`, `memory_store_status.rs` (patrón frontera), `memory_provider_resolve.rs`, `capabilities_manifest.rs`, validaciones AUT-303 / AUT-304.

Restricciones no relajables: delegación vía `memory.provider`; sin deps store en QA; `--json` obligatorio; `io_contracts` no vacíos para ambos slugs; 0 abs host; invariante cápsulas sin conteo mágico; no reimplementar MEM2-01/06 en QA; no writes KM.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
