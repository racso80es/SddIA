---
feature_name: memory-provider-selector
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM-02 selector memory.provider / SDDIA_MEMORY_PROVIDER con precedencia MAN-36
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/memory-provider-selector
persist_ref: docs/features/memory-provider-selector
pbi_ref: AUT-300
document_id: PBI-MEM-02
execution_id: "17eedbda-914f-4e89-9975-098d7a3d4ae9"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: memory-provider-selector-man36-capability-di
open_decisions: 0
---

# Clarificación — memory-provider-selector

Transcript Mayeuta (2026-12-19). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla: **PBI-MEM-02** / tracker **AUT-300** (canal `.SddIA/state/tracker-outbound/AUT-300.jsonl`; refine-item + lifecycle feature).
Dependencia cerrada: **AUT-298** / **PBI-MEM-01** (`cognitive-memory-port`, `validacion.md` global APTO).
Provider Linear: sin copia nueva bajo `docs/todos/`. Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `memory-provider-selector` |
| Rama | `feat/memory-provider-selector` |
| `persist_ref` | `docs/features/memory-provider-selector` |
| `document_id` | `PBI-MEM-02` |
| Tracker | **AUT-300** (Linear) |
| `execution_id` | `17eedbda-914f-4e89-9975-098d7a3d4ae9` |
| Dependencia | **AUT-298** cerrado (puerto `CognitiveMemoryPort` en `main` como `pub mod`) |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Hardcode productivo `LANCEDB_ADAPTER_TOOL = "lancedb-memory-adapter"` | `SddIA/engine/execute-process/src/engine/memory_evolution_ingest_core.rs` |
| Hardcode productivo `const LANCEDB_ADAPTER_TOOL` + invocaciones | `…/handlers/user_preference.rs` |
| Literal productivo `invoke_tool_capsule_json(…, "lancedb-memory-adapter", …)` | `…/handlers/aiua_stimulus.rs` (`invoke_thought_graph`) |
| Literales en tests de binding/lab de `aiua_stimulus` | `#[cfg(test)]` — **permitidos** bajo AC-1 (fuera de alcance de cero literales) |
| Puerto MEM-01 en kernel | `SddIA/sddia-core/src/ports/cognitive_memory/` (`port`, `memory_factory`, mock, suite) |
| `ports/mod.rs` | `pub mod cognitive_memory;` **sin** `pub use cognitive_memory::*` (solo `event_manager` tiene glob) |
| SSOT bindings memoria → LanceDB | `SddIA/core/capability-bindings.md`: `memory:evolution-store`, `memory:pref-vector`, `memory:thought-graph` → `tool:lancedb-memory-adapter` |
| Resolver DI de fases | `capability_di_resolver.rs` lee `capability_di.bindings` (Cúmulo) |
| Precedencia bóveda existente | `execute-process` `core/env.rs`: global `.dev/.env` → instancia `.SddIA/.dev/.env`; SO ya fijado no se pisa salvo claves de precedencia explícitas |
| `sddia-io` | Fuera de superficie (invariante MEM-01 reafirmada) |
| AUT-298 | `docs/features/cognitive-memory-port/validacion.md` → `global: APTO` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Sustituir solo un call-site y dejar otros hardcodes | *Remedio parcial* | **L-SURFACE** — los tres archivos productivos del AC-1 dejan de contener el literal (tests de binding excluidos). |
| L-02 | Inventar un segundo mapa de proveedores fuera de `capability-bindings.md` | *SSOT duplicado* | **L-SSOT** — default canónico permanece en `capability-bindings.md`; runtime resuelve vía puerto MEM-01 + fila binding / config. |
| L-03 | Invertir precedencia (global > instancia > SO) | *Violación MAN-36* | **L-PREC** — **SO (`SDDIA_MEMORY_PROVIDER`) > instancia > global**. |
| L-04 | Reexport glob de `cognitive_memory` en `ports/mod.rs` | *Colisión de símbolos* | **L-MOD** — reutilizar `pub mod` ya en main; **prohibido** `pub use cognitive_memory::*`. |
| L-05 | Diff en `sddia-io` “para helpers de env” | *Alcance inflado* | **L-IO** — cero diff en `sddia-io`. |
| L-06 | Mutar genoma / DA-2 sin mandato | *Ruido EDA* | **L-CRATE** — 0 DA-2; si Dedalo necesita entidad, justificar en plan (hoy no). |
| L-07 | Compilar con `-p` **y** bandera de workspace, o sellar después del suite | *Termodinámica de cápsulas* | **L-BUILD** — si `execute-process` cambia: `cargo build --release -p <crate>` **sin** bandera de workspace; resellar `sddia-qa` y `sw-cycle-persist-capsule` stale con `--seal-capsules --inputs JSON` **antes** de `--lib` y **antes** de `run-dcc-pre-pr-validation-suite.sh`. |
| L-08 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-300`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Retirar hardcode `lancedb-memory-adapter` del runtime de `execute-process` en los call-sites de memoria; resolver proveedor por puerto **PBI-MEM-01** (`CognitiveMemoryPort` / factory) y `capability_di.bindings`. |
| **L-KEYS** | Selector expuesto como `memory.provider` (bóveda/config de instancia/global) y override `SDDIA_MEMORY_PROVIDER` (entorno del SO). |
| **L-PREC** | Precedencia **MAN-36**: entorno del SO → bóveda de instancia (`.SddIA/.dev/.env`) → bóveda/global / fila canónica en `capability-bindings.md`. |
| **L-SSOT** | El default `tool:lancedb-memory-adapter` **permanece** como fila SSOT en `capability-bindings.md` (AC-3); no se elimina el default documental. |
| **L-SURFACE** | Superficie de cero literales productivos: `memory_evolution_ingest_core.rs`, `handlers/user_preference.rs`, `handlers/aiua_stimulus.rs`. Tests de binding/lab pueden seguir nombrando el tool. |
| **L-PORT** | Reutilizar `SddIA/sddia-core/src/ports/cognitive_memory/` ya en main; no reintroducir el puerto ni cambiar su contrato DOMAIN_BLIND en este PBI salvo wiring de resolución. |
| **L-MOD** | Mantener `pub mod cognitive_memory` sin reexport glob. |
| **L-IO** | Cero diff en `sddia-io`. |
| **L-CAPSULE** | Tras forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; 0 DA-2. |
| **L-BUILD** | Nota de plan (Dedalo/Tekton): cambio en `execute-process` ⇒ build release `-p` sin workspace flag; reseal selectivo de cápsulas stale **antes** de tests lib y suite DCC. |
| **L-DEP** | Bloqueante: **AUT-298** (cerrado). Sucesores MEM-03…05 fuera de alcance. |
| **L-TRACKER** | Canal **AUT-300**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Cero literales `lancedb-memory-adapter` en `memory_evolution_ingest_core.rs`, `user_preference.rs` y `aiua_stimulus.rs` **fuera** de tests de binding. |
| **AC-2** | `SDDIA_MEMORY_PROVIDER` pisa la configuración de instancia y el binding global (precedencia SO ≻ instancia ≻ global). |
| **AC-3** | El default `tool:lancedb-memory-adapter` permanece solo como SSOT en `capability-bindings.md` (no como hardcode de runtime en la superficie AC-1). |
| **AC-4** | Invariante de cápsulas: `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; cero DA-2. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests de precedencia SO/instancia/global; assert de ausencia de literales en superficie productiva; sellado/KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. Semilla + Filtro A + dependencia AUT-298 bastan para DoR de estabilización. Detalle de API de resolución (helper vs factory extendida) lo fija Dedalo respetando **L-PORT** / **L-SSOT** / **L-PREC**.

---

## D6 — Handoff a Dedalo

Entradas: semilla PBI-MEM-02 / AUT-300, este `clarify.md`, `objectives.md`, puerto `cognitive_memory`, `capability-bindings.md`, call-sites listados en D1.

Restricciones no relajables: precedencia MAN-36; cero literales productivos en superficie AC-1; default solo en bindings; sin glob reexport; sin `sddia-io`; 0 DA-2; protocolo **L-BUILD** si toca `execute-process`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Precedencia MAN-36 (bóveda / entorno)
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
