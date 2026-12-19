---
feature_name: cognitive-memory-capability-contracts
created: "2026-12-19"
updated: "2026-12-19"
process: feature
branch_name: feat/cognitive-memory-capability-contracts
persist_ref: docs/features/cognitive-memory-capability-contracts
pbi_ref: AUT-299
document_id: PBI-MEM-03
execution_id: "a7f8c42d-5123-4718-b16a-998aab470279"
refinement_execution_id: "562e7f41-12a3-42ca-a7df-ff00748fc789"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: cognitive-memory-capability-contracts-schemas-failclosed-f5
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-298
---

# Objetivos — cognitive-memory-capability-contracts

## Misión

Publicar los contratos Sustrato B **`memory.evolution_store`**, **`memory.pref_vector`** y **`memory.thought_graph`** (schemas con `x-sddia`, `namespace` y `trust_tier`), indexarlos 1:1, **cerrar el brazo silencioso** de `verify-capability-contracts` cuando la taxonomía declara un contrato ausente en índice y disco, y proyectar **`io_contracts` no vacíos** de la cápsula frontera de memoria en el manifiesto F5.

**Por qué:** la taxonomía ya nombra los tres contratos v1.0.0, pero el índice/disco solo cubren `pref_query`/`pref_write` y la aduana trata la ausencia como no-op. Sin schemas + fail-closed + proyección F5, el cutover de memoria (MEM-02+) no tiene frontera contractual verificable.

## Punto objetivo

> **O-MEM-03:** Los tres stems existen en disco, índice y taxonomía con SemVer idéntico e incluyen `namespace`/`trust_tier`; un hueco taxonomía↔disco↔índice falla `verify-capability-contracts`; F5 muestra `io_contracts` no vacíos para `lancedb-memory-adapter`; cápsulas saneadas y 0 DA-2.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Tres schemas Sustrato B + filas en `capability-contracts/index.md` | Implementar/mutar puerto Shared Kernel (`AUT-298` / MEM-01) |
| `namespace` + `trust_tier` (literales MEM-01) en los tres schemas | Selector de proveedor / hardcodes runtime (`PBI-MEM-02` / AUT-300) |
| Fail-closed en `verify_capability_contracts` (brazo `None => {}`) | Poda de símbolos muertos (`PBI-MEM-04`) |
| Proyección F5 `io_contracts` vía frontmatter del genoma frontera | Subcomando QA `memory-store-status` / su `io_contracts` (`PBI-MEM-05`) |
| Alineación SemVer 1.0.0 con `capability-taxonomy.md` | Reescribir `memory.pref_write` / `memory.pref_query` |
| Invariante cápsulas post-forja + 0 DA-2 | Inventar ids nuevos en taxonomía |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Tres schemas indexados y alineados | AC-1 |
| **O2** | Aduana fail-closed taxonomía↔disco↔índice | AC-2 |
| **O3** | F5 `io_contracts` no vacíos (cápsula frontera) | AC-3 |
| **O4** | Cápsulas + 0 DA-2 | AC-4 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Los tres stems existen en disco, en `index.md` y en taxonomía con la misma versión SemVer, e incluyen `namespace` y `trust_tier`. |
| **AC-2** | Un contrato de taxonomía ausente en índice y disco hace fallar `verify-capability-contracts` (deja de ser no-op). |
| **AC-3** | F5 expone `io_contracts` no vacíos para la cápsula de memoria de frontera. |
| **AC-4** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; cero DA-2. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-299** (Linear; canal `.SddIA/state/tracker-outbound/AUT-299.jsonl`) |
| Semilla | **PBI-MEM-03** refinada (`refine-item` `562e7f41-…`, verdict `refined`) |
| Dependencia | **AUT-298** / **PBI-MEM-01** cerrado (`validacion.md` APTO; literales `TrustTier`) |
| Hueco vivo | Taxonomía declara tres stems; índice/disco 0; brazo `None => {}` silencioso |
| Frontera | Genoma `lancedb-memory-adapter` `provides` los tres ids sin `io_contracts` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `a7f8c42d-5123-4718-b16a-998aab470279` |

## No objetivos

- Cablear selector de proveedor o retirar hardcodes (MEM-02).
- Poda ontológica de símbolos (MEM-04).
- Primitiva / subcomando `memory-store-status` (MEM-05).
- Mutar schemas legacy `pref_write` / `pref_query`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-298** (PBI-MEM-01) — cerrada; literales `namespace` / `trust_tier` del puerto.
- SSOT: `capability-taxonomy.md`, `capability-contracts/index.md`, forja `capability_contract`.
- Aduana: `sddia-qa` `verify-capability-contracts` + manifiesto F5.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
