---
feature_name: cognitive-memory-atom-contracts
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/cognitive-memory-atom-contracts
persist_ref: docs/features/cognitive-memory-atom-contracts
pbi_ref: AUT-303
document_id: PBI-MEM2-01
execution_id: "047370a6-c2b1-4cbf-ab86-157ac81fda45"
refinement_execution_id: "4e130896-d1fd-4ab8-84ce-4fe9426c2a9f"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: cognitive-memory-atom-contracts-hybrid-upsert-superseded
phase: Estabilización de Requisitos
agents: mayeuta
depends_on: []
---

# Objetivos — cognitive-memory-atom-contracts

## Misión

Materializar en el **adaptador satélite** el contrato `CognitiveMemoryPort` para **búsqueda híbrida** con presupuesto duro (`top_k`, `max_tokens`, filtros) y **upsert idempotente** que conserva el átomo anterior vía `superseded_by`, manteniendo intacto el esquema de `evolution.lance`.

**Por qué:** el Shared Kernel ya expone `MemoryAtom` / `QueryBudget` / `CognitiveMemoryPort`, pero `lancedb-memory-adapter` solo despacha ops evolution/preferences/thought; el mock sustituye por `id` sin lineage; el KNN de evolución solo impone `limit`. Sin M2+M3 en satélite, no hay frontera ejecutable de átomos con presupuesto y supersesión.

## Punto objetivo

> **O-MEM2-01:** La cápsula resuelve `query_atoms` con presupuestos y filtros duros; el upsert por `atom_id` es idempotente con `superseded_by`; los átomos viven en tabla distinta de `evolution`; el mock refleja los campos nuevos sin I/O; payloads con rutas relativas de cúmulo; cápsulas saneadas.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Extensión aditiva `MemoryAtom` / `QueryBudget` (`domain`, `collection`, `status` activo, `superseded_by`, `top_k`, `max_tokens`) compatible `^1.0.0` | Compactación / migración JSON legado sobre `evolution.lance` (**M4**) |
| Búsqueda híbrida: filtro duro **antes** del KNN; `trust_tier` obligatorio en consulta | Selector de proveedor / hardcodes (**PBI-MEM-02** / AUT-300) |
| Upsert idempotente por `atom_id` con lineage `superseded_by` | Schemas Sustrato B `memory.*` / fail-closed F5 (**PBI-MEM-03**) |
| Tabla nueva de átomos en el adaptador satélite | Poda de símbolos (**PBI-MEM-04**) |
| `InMemoryMemoryMock` alineado a campos nuevos (sin I/O) | Primitiva `memory-store-status` (**PBI-MEM-05**) |
| Payloads con rutas relativas de cúmulo | Mutar `evolution_schema` / meter átomos en `evolution.lance` |
| Invariante cápsulas post-forja (sin conteo numérico mágico) | Rutas absolutas de host |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Query híbrida con presupuesto y filtros duros | AC-1 |
| **O2** | Upsert idempotente con `superseded_by` | AC-2 |
| **O3** | Sustrato átomo ≠ `evolution.lance` | AC-3 |
| **O4** | Mock contractual sin I/O | AC-4 |
| **O5** | Payloads relativos de cúmulo | AC-5 |
| **O6** | Cápsulas saneadas | AC-6 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | La cápsula resuelve `query_atoms` con `top_k`, `max_tokens` y filtros duros `namespace`, `domain`, `collection`, `status` activo y `trust_tier`. |
| **AC-2** | El upsert por `atom_id` es idempotente y escribe `superseded_by` conservando el átomo anterior. |
| **AC-3** | `evolution_schema` permanece el de `LanceDbEvolutionAdapter`; los átomos viven en otra tabla. |
| **AC-4** | `InMemoryMemoryMock` acepta los campos nuevos sin I/O. |
| **AC-5** | Los payloads del adaptador usan rutas relativas de cúmulo. |
| **AC-6** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-303** (Linear; canal `.SddIA/state/tracker-outbound/AUT-303.jsonl`) |
| Semilla | **PBI-MEM2-01** refinada (`refine-item` `4e130896-…`, verdict `refined`) |
| Baseline | `003a55c3` (locked_evidence DoR) |
| Kernel | Puerto + DTO existen; sin campos M2/M3 ni binding satélite en factory de test |
| Satélite | 8 ops no-cognitivas; thought/evolución solo `limit`; `evolution_schema` cerrado |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `047370a6-c2b1-4cbf-ab86-157ac81fda45` |

## No objetivos

- M4 (compactación / migración sobre `evolution.lance`).
- Selector de proveedor o retirada de hardcodes (MEM-02).
- Publicar schemas `memory.*` o poda ontológica (MEM-03/04).
- Primitiva / subcomando `memory-store-status` (MEM-05).
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

Ninguna bloqueante (`depends_on: []`). El puerto Shared Kernel (MEM-01 / AUT-298) ya está en árbol; MEM-02…05 son ejes distintos, no prerequisitos de este corte.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
