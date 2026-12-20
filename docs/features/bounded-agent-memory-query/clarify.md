---
feature_name: bounded-agent-memory-query
created: "2026-12-20"
updated: "2026-12-20"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM2-04 consulta acotada CognitiveMemoryPort en Mayeuta/Dédalo/Argos con Tekton aislado
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/bounded-agent-memory-query
persist_ref: docs/features/bounded-agent-memory-query
pbi_ref: AUT-307
document_id: PBI-MEM2-04
uuid: ba75621c-c9a4-4d46-a1f2-e9c7e8932d45
execution_id: "39930f74-d618-4cef-a4ba-a8ea6499901b"
refinement_execution_id: "6bc50e9d-14df-4479-a0b0-57445c1d687b"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: bounded-agent-memory-query-mayeuta-dedalo-argos-tekton-isolated
open_decisions: 0
depends_on:
  - AUT-303
  - AUT-305
---

# Clarificación — bounded-agent-memory-query

Transcript Mayeuta (2026-12-20). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-MEM2-04** / tracker **AUT-307** (`refine-item` `6bc50e9d-14df-4479-a0b0-57445c1d687b`, verdict `refined`, `open_questions: []`).
Dependencias cerradas: **AUT-303** / **PBI-MEM2-01** (`cognitive-memory-atom-contracts`, `validacion.md` global APTO) y **AUT-305** / **PBI-MEM2-03** (`aut-305-memory-projectors`, `validacion.md` global APTO).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-307.jsonl`.
Baseline DoR: `003a55c3` (workspace-init recreó rama `feat/bounded-agent-memory-query` desde `main`; anclaje reconfirmado en árbol vivo).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `bounded-agent-memory-query` |
| Rama | `feat/bounded-agent-memory-query` |
| `persist_ref` | `docs/features/bounded-agent-memory-query` |
| `document_id` | `PBI-MEM2-04` |
| Tracker | **AUT-307** (Linear) |
| `execution_id` | `39930f74-d618-4cef-a4ba-a8ea6499901b` |
| Refine previo | `6bc50e9d-14df-4479-a0b0-57445c1d687b` — DoR feature cerrado |
| Dependencias | **AUT-303** (puerto/presupuesto) + **AUT-305** (átomos proyectados) — ambas APTO |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Proceso `feature` reparte fases: estabilización → `agent:mayeuta` (persiste `clarify.md`/`objectives.md`); diseño → `agent:dedalo` (consume cuerpo de `objectives.md` como `refined_requirements`); ejecución → `agent:tekton`; verificación → `agent:argos` | `SddIA/library/codexes/codex-software-engineering/process/feature.md` (fases + handoff L84–L92 del locked DoR) |
| `refined_requirements` es input defaultable del motor | `SddIA/engine/execute-process/src/core/resolver.rs` — const `DEFAULTABLE` incluye `refined_requirements` |
| Contrato `sddia.cognitive.memory` **1.1.0**: `QueryBudget` con `top_k` / `max_tokens`; trait `CognitiveMemoryPort::query_atoms` | `ports/cognitive_memory/contract.rs`, `port.rs` |
| `MemoryAtom` expone `trust_tier` tipado; anclas `source_uri` / `source_fingerprint` viven en **payload** (no campos top-level del DTO) | `contract.rs` — struct `MemoryAtom`; semilla AC-3 |
| AUT-305 forjó proyectores de **escritura** (`memory_atom_project`); el puente `CapsuleCognitiveMemoryPort` **rechaza** `query_atoms` (“not used in close projections”) | `memory_atom_project.rs` — stub `query_atoms` → `InvalidRequest` |
| No hay módulo/superficie de inyección de memoria en prompts de agentes del proceso feature (hueco vivo: consulta acotada pre-fase) | Semilla + listado `execute-process/src/engine/` (proyección/cierre ≠ query de fase) |
| Dependencias | `docs/features/cognitive-memory-atom-contracts/validacion.md` y `docs/features/aut-305-memory-projectors/validacion.md` — global **APTO** |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-307.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/6bc50e9d-14df-4479-a0b0-57445c1d687b/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Llamar `query_atoms` también en la fase execution de Tekton “por simetría” | *Contaminación de ejecución / alcance* | **L-TEKTON** — fase `execution` / `agent:tekton` **no** invoca el puerto ni `query_atoms`. |
| L-02 | Presupuesto blando o distinto por agente | *Contrato DoR roto* | **L-BUDGET** — duro y único: `top_k = 4`, `max_tokens = 800` en Mayeuta, Dédalo y Argos. |
| L-03 | Inyectar bloque vacío / placeholder cuando no hay hits | *Ruido cognitivo* | **L-ABSTAIN** — bajo umbral → prompt **sin** bloque de memoria (abstención limpia). |
| L-04 | Omitir `trust_tier` / `source_uri` / `source_fingerprint` en el fragmento | *Trazabilidad rota* | **L-PROVENANCE** — cada fragmento inyectado declara los tres (tier del átomo + anclas en payload). |
| L-05 | Abrir LanceDB / deps store en el runtime de agentes | *Contaminación termodinámica* | **L-PORT** — solo vía `CognitiveMemoryPort` / DI ya existente; sin bypasear a store. |
| L-06 | Fijar conteo mágico de binarios en ACs/docs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |
| L-07 | Emitir rutas absolutas de host en fragmentos/payloads | *DA-2* | **L-DA2** — 0 abs host; relativos/tokens de cúmulo. |
| L-08 | Reabrir MEM2-01/03 o mezclar con QA `memory-query` (AUT-306) | *Acreción* | **L-SCOPE** — consumir puerto + átomos proyectados; Canal 1 QA es eje distinto. |
| L-09 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-307`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Inyectar consulta acotada a `CognitiveMemoryPort` en estabilización (`agent:mayeuta`), diseño (`agent:dedalo`) y verificación (`agent:argos`) del proceso `feature`, con abstención limpia bajo umbral y **sin** búsqueda en ejecución Tekton. |
| **L-PHASES** | Cobertura de consulta: fases `stabilization`, `design`, `verification` únicamente (mapeo L32–L51 del proceso feature). |
| **L-BUDGET** | Presupuesto duro: `QueryBudget.top_k = 4` y `QueryBudget.max_tokens = 800` en las tres fases/agentes. |
| **L-ABSTAIN** | Si ningún átomo supera el umbral de relevancia/calidad fijado en diseño, el prompt **no** incluye bloque de memoria. |
| **L-PROVENANCE** | Cada fragmento inyectado lleva `trust_tier` + `source_uri` + `source_fingerprint` (tier del `MemoryAtom`; anclas dentro del `payload`). |
| **L-TEKTON** | `agent:tekton` / fase `execution` no llama a `query_atoms` ni al puerto para memoria de contexto. |
| **L-PORT** | Resolución y consulta exclusivamente vía `CognitiveMemoryPort` (contrato 1.1.0); no reimplementar KNN en el orquestador de agentes. |
| **L-DEP** | Bloqueantes: **AUT-303** (puerto/presupuesto) y **AUT-305** (átomos proyectados recuperables) — ambas APTO. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido conteo numérico mágico de binarios. |
| **L-DA2** | 0 rutas absolutas de host en fragmentos inyectados / evidencia de consulta. |
| **L-SCOPE** | Fuera: consulta en Tekton; reabrir MEM2-01/03; slugs QA `memory-query`/`memory-maintain` (AUT-306); selector MEM-02; schemas/poda MEM-03/04. |
| **L-TRACKER** | Canal **AUT-307**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `agent:mayeuta`, `agent:dedalo` y `agent:argos` consultan `CognitiveMemoryPort` con `top_k` 4 y `max_tokens` 800. |
| **AC-2** | Un resultado bajo umbral deja el prompt sin bloque de memoria. |
| **AC-3** | Cada fragmento inyectado lleva `trust_tier`, `source_uri` y `source_fingerprint` (payload de `MemoryAtom`). |
| **AC-4** | La fase execution de `agent:tekton` no llama a `query_atoms`. |
| **AC-5** | Cierre de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido fijar un conteo numérico de binarios. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests del hook de inyección por fase con mock `InMemoryMemoryMock` (presupuesto + abstención + provenance); assert estático/runtime de ausencia de `query_atoms` en camino Tekton; `verify-compiled-capsules` / KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje (fases del proceso feature; puerto con presupuesto; proyectores APTO; `query_atoms` aún no usado en proyección/cierre). Punto exacto del hook de inyección en el runtime de agentes, forma del umbral de relevancia y schema mínimo de `source_uri`/`source_fingerprint` en payload los fija Dedalo respetando **L-PHASES** / **L-BUDGET** / **L-ABSTAIN** / **L-PROVENANCE** / **L-TEKTON** / **L-PORT**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-MEM2-04), este `clarify.md`, `objectives.md`, `process/feature.md`, `resolver.rs` (`DEFAULTABLE`), `ports/cognitive_memory/*` (contrato 1.1.0 + `query_atoms`), `memory_atom_project.rs` (contraste escritura vs consulta), custodias AUT-303 / AUT-305.

Restricciones no relajables: consulta solo Mayeuta/Dédalo/Argos; presupuesto 4/800; abstención limpia; provenance completo; Tekton sin `query_atoms`; vía `CognitiveMemoryPort`; invariante cápsulas sin número mágico; 0 abs host; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
