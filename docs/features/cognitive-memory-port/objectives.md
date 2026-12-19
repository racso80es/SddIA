---
feature_name: cognitive-memory-port
created: "2026-12-19"
updated: "2026-12-19"
process: feature
branch_name: feat/cognitive-memory-port
persist_ref: docs/features/cognitive-memory-port
pbi_ref: AUT-298
document_id: PBI-MEM-01
execution_id: "dd88612e-8cc1-4edf-9895-793ee7cb3f78"
refinement_execution_id: "c032a0a7-5407-47a7-8500-d18be5c27168"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: cognitive-memory-port-kernel-blind-di-mock
phase: Estabilización de Requisitos
agents: mayeuta
---

# Objetivos — cognitive-memory-port

## Misión

Introducir en el Shared Kernel (`sddia-core`) el puerto **`CognitiveMemoryPort`** (`Send + Sync`, **DOMAIN_BLIND**) con DTO `MemoryAtom` (`namespace`, `trust_tier` cerrado), `QueryBudget`, errores tipados, `InMemoryMemoryMock`, `contract_suite` y `MemoryDiFactory` kernel-safe — espejo del patrón `event_manager` / `cycle_artifact_store`.

**Por qué:** hoy `ports/mod.rs` solo expone artefact store y event manager; la memoria cognitiva productiva (LanceDB / `sddia-core-memory`) no tiene frontera DI ciega en el kernel. Sin este puerto, el cutover de proveedores (MEM-02+) no tiene contrato inyectable.

## Punto objetivo

> **O-MEM:** Un consumidor del kernel obtiene `Arc<dyn CognitiveMemoryPort>` vía `MemoryDiFactory` con binding de test; el mock cumple la suite contractual sin disco ni red; `sddia-core` sigue sin deps `lancedb`/`arrow`/`tokio` y `sddia-io` no cambia.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Módulo bajo `SddIA/sddia-core/src/ports/` (port, error, mock, suite, factory) | Selector de proveedor / retirada hardcodes (`PBI-MEM-02`) |
| `MemoryAtom` + `trust_tier` ∈ {`core_sovereign`,`user_verified`,`external_capsule`} | Schemas `memory.evolution_store` / `memory.pref_vector` / `memory.thought_graph` (`PBI-MEM-03`) |
| `QueryBudget` + errores tipados | Poda de símbolos muertos (`PBI-MEM-04`) |
| `InMemoryMemoryMock` + `contract_suite` sin I/O | Primitiva `memory-store-status` (`PBI-MEM-05`) |
| `MemoryDiFactory` con builders inyectados | Convertir `sddia-core-memory` en adaptador LanceDB |
| Reexport en `ports/mod.rs` | Reintroducir `VectorStore` en el Shared Kernel |
| Invariante cápsulas post-forja | Diff en `sddia-io` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Puerto ciego en kernel | AC-1 |
| **O2** | Mock contractual sin I/O | AC-2 |
| **O3** | Factory DI kernel-safe | AC-3 |
| **O4** | Frontera IO + cápsulas + 0 DA-2 | AC-4 |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-298** (Linear; canal `.SddIA/state/tracker-outbound/AUT-298.jsonl`) |
| Semilla | **PBI-MEM-01** refinada (`refine-item` `c032a0a7-…`, verdict `refined`) |
| Espejo | `EventManagerPort` / `EventManagerDiFactory` / `InMemoryEventManagerMock` |
| Crate memoria | `sddia-core-memory` permanece ultraligero (no es este puerto) |
| Clarificaciones | `clarify.md` (laudos L-*) |

## No objetivos

- Cablear adaptadores LanceDB al nuevo puerto (MEM-02).
- Publicar schemas de memoria o poda ontológica.
- Mutar genoma vía `entity-manager` sin necesidad demostrada.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

Ninguna bloqueante (`depends_on: []`). MEM-02…05 son sucesores, no prerequisitos.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
