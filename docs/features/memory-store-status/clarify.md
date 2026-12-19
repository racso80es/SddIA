---
feature_name: memory-store-status
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM-05 primitiva sddia-qa memory-store-status --json sin lancedb en el binario QA
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/memory-store-status
persist_ref: docs/features/memory-store-status
pbi_ref: AUT-302
document_id: PBI-MEM-05
execution_id: "4dc13535-b4ee-429c-aebf-a6d2d05aa26d"
refinement_execution_id: "6673efbe-916a-4b5f-8dde-c87f78ddd12a"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: memory-store-status-qa-ro-m5-no-lancedb
open_decisions: 0
depends_on:
  - AUT-298
---

# Clarificación — memory-store-status

Transcript Mayeuta (2026-12-19). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-MEM-05** / tracker **AUT-302** (`refine-item` `6673efbe-916a-4b5f-8dde-c87f78ddd12a`, verdict `refined`, `open_questions: []`).
Dependencia cerrada: **AUT-298** / **PBI-MEM-01** (`cognitive-memory-port`, `validacion.md` global APTO).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-302.jsonl`.
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `memory-store-status` |
| Rama | `feat/memory-store-status` |
| `persist_ref` | `docs/features/memory-store-status` |
| `document_id` | `PBI-MEM-05` |
| Tracker | **AUT-302** (Linear) |
| `execution_id` | `4dc13535-b4ee-429c-aebf-a6d2d05aa26d` |
| Refine previo | `6673efbe-916a-4b5f-8dde-c87f78ddd12a` — DoR feature cerrado |
| Dependencia | **AUT-298** cerrado (puerto `CognitiveMemoryPort` en kernel) |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `qa_command_slugs()` **no** incluye `memory-store-status` | `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` L26–L74 |
| `qa_io_contracts_ssot` solo cubre `execution-status` y `sanitized-config`; resto → `Vec::new()` | mismo archivo L550–L555; proyección L827–L835 |
| `sddia-qa/Cargo.toml` deps: sin `lancedb` / `arrow` / `tokio` | L15–L32 (serde/jsonschema/chrono/…; 0 store vectorial) |
| Store productivo detrás de `tool:lancedb-memory-adapter` | `SddIA/core/capability-bindings.md`: `memory:evolution-store` / `memory:pref-vector` / `memory:thought-graph` |
| Puerto MEM-01 en kernel | `SddIA/sddia-core/src/ports/cognitive_memory/` (`port`, factory, mock, suite) |
| `CognitiveMemoryPort` hoy: `handshake_version` / `upsert` / `get` / `query` / `delete` — **sin** método de status/salud M5 | `port.rs` |
| AUT-298 | `docs/features/cognitive-memory-port/validacion.md` → `global: APTO` |
| Semilla | `item.refined.md` PBI-MEM-05; campos M5 y AC-1…4 locked |

Baseline citado en DoR: `5083cb60` (ausencia del slug reconfirmada en árbol vivo).

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Declarar `lancedb`/`arrow`/`tokio` en `sddia-qa` “para leer tablas” | *Contaminación termodinámica* | **L-DEPS** — `Cargo.toml` de QA permanece sin esas deps (AC-2). |
| L-02 | Extender `CognitiveMemoryPort` con campos Lance (`.lance`, ANN, bytes) | *Violación DOMAIN_BLIND* | **L-HEALTH** — payload M5 es de frontera; adquisición vía metadatos/invoke de cápsula satélite (`tool:lancedb-memory-adapter` detrás del binding). El puerto AUT-298 no absorbe forma Lance; Dedalo no añade métodos M5 al trait salvo justificación que preserve ceguera (hoy no hay status en el puerto). |
| L-03 | Compactar / mutar el store desde el subcomando | *Alcance inflado / mutación* | **L-RO** — solo lectura; 0 compactación, 0 write al store. |
| L-04 | Dejar `qa_io_contracts_ssot` vacío para el slug | *Frontera F5 hueca* | **L-IO** — poblar SSOT del slug; F5 debe proyectar `io_contracts` no vacío (AC-3). |
| L-05 | Crash o `success: false` cuando el store está vacío/ausente | *Fragilidad operativa* | **L-EMPTY** — store vacío/ausente → `success: true` con reporte explícito (no crash). |
| L-06 | Absorber selector de proveedor o schemas | *Acreción MEM-02/03* | **L-SCOPE** — fuera; relacionados, no este PR. |
| L-07 | Emitir rutas absolutas de host en JSON | *DA-2* | **L-DA2** — 0 abs host; tokens/relativos al repo. |
| L-08 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-302`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Exponer primitiva Canal 1 `sddia-qa memory-store-status --json` de **solo lectura** que reporte el estado del memory store (campos M5) sin importar el store en el binario QA. |
| **L-CMD** | Registrar slug `memory-store-status` en `qa_command_slugs` y en el `match` de `sddia-qa` (paridad con otros `*-status`). |
| **L-M5** | Contrato JSON incluye al menos: proveedor activo; tablas `.lance`; versiones sin compactar; bytes lógicos; modelo/dimensión; índices ANN. Más `success` y campos de higiene que Dedalo fije sin erosionar M5. |
| **L-EMPTY** | Store vacío o ausente → `success: true` + reporte explícito (no panic / no fallo fatal por ausencia). |
| **L-RO** | 0 mutaciones del store; 0 compactación; 0 writes LanceDB desde este subcomando. |
| **L-DEPS** | Prohibido añadir `lancedb`, `arrow` o `tokio` a `SddIA/tools/sddia-qa/Cargo.toml`. |
| **L-HEALTH** | Salud/status M5 se obtiene **sin** linkear el adaptador en QA: vía metadatos o invoke de la cápsula satélite (`tool:lancedb-memory-adapter` / binding SSOT). AUT-298 es dependencia de frontera DI/wiring; **no** se ensancha el trait con forma Lance en este PBI. |
| **L-SSOT** | Store real permanece detrás de filas `memory:*` → `tool:lancedb-memory-adapter` en `capability-bindings.md`; este PBI no retira ni cambia el default documental. |
| **L-IO** | Ampliar `qa_io_contracts_ssot` para `memory-store-status` (dejar de devolver vector vacío); id de contrato lo fija Dedalo (`sddia.qa.memory-store-status.output/…` o paridad con peers). |
| **L-F5** | Manifiesto F5 / `capabilities-manifest` incluye el slug con `io_contracts` no vacío. |
| **L-DA2** | 0 rutas absolutas de host en la salida JSON. |
| **L-CAPSULE** | Tras forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; 0 DA-2. |
| **L-SCOPE** | Fuera: compactar/mutar store; selector proveedor (`PBI-MEM-02` / AUT-300); schemas capacidad (`PBI-MEM-03` / AUT-299); poda símbolos (`PBI-MEM-04` / AUT-301). |
| **L-DEP** | Bloqueante: **AUT-298**. MEM-02/03 relacionadas y fuera de alcance. |
| **L-TRACKER** | Canal **AUT-302**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `sddia-qa memory-store-status --json` existe; con store vacío o ausente responde `success: true` con reporte explícito (no crash) y lista los campos M5 (proveedor activo, tablas `.lance`, versiones sin compactar, bytes lógicos, modelo/dimensión, índices ANN). |
| **AC-2** | `Cargo.toml` de `sddia-qa` sigue sin `lancedb` / `arrow` / `tokio`. |
| **AC-3** | F5 incluye el slug `memory-store-status` y `io_contracts` no vacío para ese slug. |
| **AC-4** | 0 rutas absolutas de host en la salida; invariante de cápsulas `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; 0 DA-2. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): invocación `--json` con store ausente/vacío; assert de ausencia de deps en `Cargo.toml`; assert F5/`qa_io_contracts_ssot`; assert DA-2 en JSON; sellado/KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje. Detalle de API satélite vs helper QA y el id exacto del `io_contract` lo fija Dedalo respetando **L-HEALTH** / **L-DEPS** / **L-IO**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-MEM-05), este `clarify.md`, `objectives.md`, `capabilities_manifest.rs`, `capability-bindings.md`, puerto `cognitive_memory` (sin método status).

Restricciones no relajables: solo lectura; campos M5; empty→`success: true`; sin deps store en QA; salud vía cápsula satélite (no Lance en trait kernel); `io_contracts` no vacío; 0 abs host; 0 DA-2; no absorber MEM-02/03/04.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
