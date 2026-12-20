---
feature_name: bounded-agent-memory-query
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/bounded-agent-memory-query
persist_ref: docs/features/bounded-agent-memory-query
pbi_ref: AUT-307
document_id: PBI-MEM2-04
uuid: ba75621c-c9a4-4d46-a1f2-e9c7e8932d45
execution_id: "39930f74-d618-4cef-a4ba-a8ea6499901b"
refinement_execution_id: "6bc50e9d-14df-4479-a0b0-57445c1d687b"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: bounded-agent-memory-query-mayeuta-dedalo-argos-tekton-isolated
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-303
  - AUT-305
---

# Objetivos — bounded-agent-memory-query

## Misión

Inyectar una **consulta acotada** a **`CognitiveMemoryPort`** en las fases de estabilización (`agent:mayeuta`), diseño (`agent:dedalo`) y verificación (`agent:argos`) del proceso `feature`, con **abstención limpia** cuando ningún átomo supera el umbral, y **sin** búsqueda en la fase de ejecución de `agent:tekton`.

**Por qué:** AUT-303 dejó el puerto/presupuesto (`query_atoms`, `QueryBudget`) y AUT-305 proyecta átomos recuperables, pero el proceso feature aún reparte contexto solo por documentos (`clarify`/`objectives`/`spec`/`plan`) sin consulta cognitiva acotada. El puente de proyección rechaza `query_atoms` (solo escritura de cierre). Sin este corte, Mayeuta/Dédalo/Argos no reciben memoria acotada con provenance, y el riesgo es contaminar Tekton con búsquedas en ejecución.

## Punto objetivo

> **O-MEM2-04:** En estabilización, diseño y verificación, el runtime consulta `CognitiveMemoryPort` con `top_k=4` y `max_tokens=800`; bajo umbral no hay bloque de memoria; cada fragmento declara `trust_tier` + `source_uri` + `source_fingerprint`; Tekton no llama a `query_atoms`; cápsulas saneadas sin conteo mágico de binarios.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Consulta en fases `stabilization` / `design` / `verification` (Mayeuta, Dédalo, Argos) | Cualquier `query_atoms` en fase `execution` / Tekton |
| Presupuesto duro `top_k` 4 + `max_tokens` 800 | Presupuestos distintos por agente |
| Abstención limpia bajo umbral (sin bloque vacío) | Placeholders / stubs de memoria en prompt |
| Provenance: `trust_tier` + `source_uri` + `source_fingerprint` | Reabrir contrato átomo MEM2-01 |
| Vía `CognitiveMemoryPort` (contrato 1.1.0) | Rehacer proyectores MEM2-03 |
| Invariante cápsulas post-forja (sin número mágico); 0 abs host | Slugs QA `memory-query` / `memory-maintain` (AUT-306) |
| Consumo de átomos proyectados (AUT-305) | Selector MEM-02; schemas/poda MEM-03/04 |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Consulta acotada en tres agentes | AC-1 |
| **O2** | Abstención limpia bajo umbral | AC-2 |
| **O3** | Provenance en cada fragmento | AC-3 |
| **O4** | Tekton aislado (sin query) | AC-4 |
| **O5** | Cápsulas saneadas | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `agent:mayeuta`, `agent:dedalo` y `agent:argos` consultan `CognitiveMemoryPort` con `top_k` 4 y `max_tokens` 800. |
| **AC-2** | Un resultado bajo umbral deja el prompt sin bloque de memoria. |
| **AC-3** | Cada fragmento inyectado lleva `trust_tier`, `source_uri` y `source_fingerprint` (payload de `MemoryAtom`). |
| **AC-4** | La fase execution de `agent:tekton` no llama a `query_atoms`. |
| **AC-5** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-307** (Linear; canal `.SddIA/state/tracker-outbound/AUT-307.jsonl`) |
| Semilla | **PBI-MEM2-04** refinada (`refine-item` `6bc50e9d-…`, verdict `refined`) |
| Dependencias | **AUT-303** / MEM2-01 y **AUT-305** / MEM2-03 — ambas `validacion.md` global APTO |
| Hueco vivo | Proceso feature sin inyección de memoria; `CapsuleCognitiveMemoryPort` de proyección no usa `query_atoms` |
| Contrato | `sddia.cognitive.memory` 1.1.0 — `QueryBudget.top_k` / `max_tokens` |
| Baseline DoR | `003a55c3` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `39930f74-d618-4cef-a4ba-a8ea6499901b` |

## No objetivos

- Invocar memoria cognitiva durante la forja Tekton.
- Reabrir el diseño del puerto/adaptador átomo (MEM2-01) o de proyectores (MEM2-03) más allá de consumirlos.
- Exponer/alterar slugs Canal 1 `memory-query` / `memory-maintain` (AUT-306).
- Selector genómico, schemas Sustrato B o poda (MEM-02…04).
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-303** (PBI-MEM2-01) — cerrada APTO; puerto + presupuesto `query_atoms`.
- **AUT-305** (PBI-MEM2-03) — cerrada APTO; átomos proyectados recuperables.
- SSOT: `process/feature.md`, `resolver.rs` (`refined_requirements`), `ports/cognitive_memory/*`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
