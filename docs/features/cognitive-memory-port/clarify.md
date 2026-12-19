---
feature_name: cognitive-memory-port
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM-01 CognitiveMemoryPort DOMAIN_BLIND en sddia-core
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/cognitive-memory-port
persist_ref: docs/features/cognitive-memory-port
pbi_ref: AUT-298
document_id: PBI-MEM-01
execution_id: "dd88612e-8cc1-4edf-9895-793ee7cb3f78"
refinement_execution_id: "c032a0a7-5407-47a7-8500-d18be5c27168"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: cognitive-memory-port-kernel-blind-di-mock
open_decisions: 0
---

# Clarificación — cognitive-memory-port

Transcript Mayeuta (2026-12-19). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-MEM-01** / tracker **AUT-298** (`refine-item` `c032a0a7-5407-47a7-8500-d18be5c27168`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-298.jsonl`.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `cognitive-memory-port` |
| Rama | `feat/cognitive-memory-port` |
| `persist_ref` | `docs/features/cognitive-memory-port` |
| `document_id` | `PBI-MEM-01` |
| Tracker | **AUT-298** (Linear) |
| `execution_id` | `dd88612e-8cc1-4edf-9895-793ee7cb3f78` |
| Refine previo | `c032a0a7-5407-47a7-8500-d18be5c27168` — DoR feature cerrado |
| Stop planning | esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `sddia-core/src/ports/mod.rs` solo exporta `cycle_artifact_store` y `event_manager` | Lectura MCP: 0 `CognitiveMemoryPort` |
| `EventManagerPort: Send + Sync` | `SddIA/sddia-core/src/ports/event_manager/port.rs` |
| `EventManagerDiFactory` kernel-safe (builders inyectados; sin redb/fs en factory) | `event_manager_factory.rs` comentario **L-FACTORY** |
| `InMemoryEventManagerMock` + `contract_suite` existentes | `event_manager/memory_mock.rs`, `contract_suite.rs` |
| `sddia-core/Cargo.toml` deps: `sddia-io`, `semver`, `serde`, `serde_json`, `thiserror` | 0 `lancedb` / `arrow` / `tokio` |
| Crate `sddia-core-memory` ultraligero (`hex`, `serde`, `serde_json`, `sha2`) | `SddIA/core/memory/Cargo.toml` |
| `core/memory` define `KnowledgeChunk` / `VectorStore` / puertos thought-evolution | `lib.rs`, `ports.rs` — **no** el puerto Shared Kernel |
| Adaptadores LanceDB viven fuera del kernel | `SddIA/infrastructure/adapters/lancedb_*` |
| Semilla refinada exige espejo de `event_manager` + `cycle_artifact_store` | `item.refined.md` / `refine_output.json` |

Baseline citado en DoR: `5083cb60` (workspace-init recreó rama desde `main` actualizado; la ausencia del puerto se reconfirma en árbol vivo).

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Meter el puerto en `sddia-core-memory` o “ampliar VectorStore” | *Colisión de jurisdicción* | **L-KERNEL** — el puerto nace en `SddIA/sddia-core/src/ports/` (Shared Kernel). `sddia-core-memory` permanece ultraligero; no se convierte en adaptador LanceDB. |
| L-02 | Arrastrar `lancedb`/`arrow`/`tokio` al kernel vía factory | *Contaminación termodinámica* | **L-FACTORY** — `MemoryDiFactory` solo builders inyectados; Cargo de `sddia-core` sin esas deps. |
| L-03 | Mutar `sddia-io` “por comodidad” de I/O | *Alcance inflado* | **L-IO** — `sddia-io` sin diff en este PBI. |
| L-04 | Incluir selector de proveedor / schemas / poda / status | *Acreción MEM-02…05* | **L-SCOPE** — fuera explícito; sucesores, no prerequisitos. |
| L-05 | Inventar capacidad DI genómica o mutar índices Core | *DA-2 sin mandato* | **L-CRATE** — este ciclo es crate Shared Kernel + tests; 0 DA-2 / 0 `entity-manager` salvo que Dedalo demuestre necesidad contractual (hoy no). |
| L-06 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-298`; sin fichero nuevo en pending/done. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-DOMAIN** | Frontera: trait `CognitiveMemoryPort: Send + Sync` marcado **DOMAIN_BLIND** (ciego a dominio de negocio; espejo conceptual del puerto de eventos). |
| **L-ATOM** | DTO `MemoryAtom` con `namespace` y `trust_tier` cerrado a exactamente: `core_sovereign` \| `user_verified` \| `external_capsule`. |
| **L-BUDGET** | `QueryBudget` tipado en el contrato del puerto (límites de consulta verificables en suite). |
| **L-ERR** | Errores tipados propios del módulo (paridad `event_manager/error.rs`). |
| **L-MIRROR** | Layout mínimo bajo `ports/cognitive_memory/` (o nombre canónico Dedalo): `port.rs`, `error.rs`, `memory_mock.rs`, `contract_suite.rs`, factory DI; reexport en `ports/mod.rs`. |
| **L-MOCK** | `InMemoryMemoryMock` satisface `contract_suite` **sin** I/O de disco ni red. |
| **L-FACTORY** | `MemoryDiFactory` resuelve binding inyectado (rol → provider → builder); kernel-safe. |
| **L-KERNEL** | No reintroducir `VectorStore` en el Shared Kernel; no fusionar con LanceDB en este PR. |
| **L-IO** | Cero diff en `sddia-io`. |
| **L-CAPSULE** | Tras forja: invariante `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-SCOPE** | Fuera: `PBI-MEM-02` (selector/hardcodes), `PBI-MEM-03` (schemas `memory.*`), `PBI-MEM-04` (poda símbolos), `PBI-MEM-05` (`memory-store-status`). |
| **L-TRACKER** | Canal **AUT-298**; KM/TODOs solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Existe `CognitiveMemoryPort: Send + Sync` en `sddia-core` con `MemoryAtom.namespace` y `trust_tier` cerrado a los tres literales. |
| **AC-2** | `InMemoryMemoryMock` satisface la `contract_suite` sin I/O de disco ni red. |
| **AC-3** | `MemoryDiFactory` resuelve un binding inyectado; `Cargo.toml` de `sddia-core` sigue sin `lancedb` / `arrow` / `tokio`. |
| **AC-4** | `sddia-io` sin diff; invariante de cápsulas `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; 0 DA-2. |

Oráculos mecánicos (para Dedalo/plan, no inventados aquí como implementación): tests unitarios del módulo + suite contractual del mock; check de deps del crate.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje. Nombre exacto del submódulo (`cognitive_memory` vs otro slug) lo fija Dedalo respetando **L-MIRROR**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-MEM-01), este `clarify.md`, `objectives.md`.

Restricciones no relajables: DOMAIN_BLIND + Send/Sync; tres literales de `trust_tier`; factory sin deps pesadas; mock sin I/O; no tocar `sddia-io`; no absorber MEM-02…05; no convertir `sddia-core-memory` en adaptador.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
