---
feature_name: aut-305-memory-projectors
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/aut-305-memory-projectors
persist_ref: docs/features/aut-305-memory-projectors
pbi_ref: AUT-305
document_id: PBI-MEM2-03
execution_id: "dee3b5b7-5dab-4f65-afb4-5c33df003cff"
refinement_execution_id: "d6df734e-97a5-4b77-9fb9-329e950a413b"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: aut-305-memory-projectors-native-domain-atoms
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-303
---

# Objetivos — aut-305-memory-projectors

## Misión

Proyectar anomalías convergidas del `AnomalyStorePort` a átomos **`episodic_memory`** y la co-activación pasiva de ficheros, contratos y cápsulas a átomos **`capability_usage`**, ambos vía **`CognitiveMemoryPort`** (con **`superseded_by`** en reemisión), e introducir un primer proyector de dominio **`software-engineering`** fuera del kernel `sddia-core`.

**Por qué:** tras AUT-303 el contrato de átomos (híbrida + upsert con lineage) está APTO, pero `execute-process` solo resuelve proveedor e ingiere evolución (`Vector_Memory_Indexed`); el store de anomalías permanece puerto de fichero sin proyección a átomos. Sin proyectores nativo/dominio, la ola 2 no deja rastro cognitivo consultable por el puerto.

## Punto objetivo

> **O-MEM2-03:** Al cierre de ejecución, una anomalía convergida y la co-activación pasiva producen átomos tipados por colección vía `CognitiveMemoryPort` (con lineage en reemisión); el proyector de dominio no contamina el Shared Kernel; `--lib` verde con mock sin LanceDB; payloads con clave de store relativa; cápsulas saneadas.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Proyector nativo: anomalía convergida → `episodic_memory` + `superseded_by` | Reabrir / reimplementar contrato átomo MEM2-01 (salvo consumo) |
| Proyector nativo: co-activación pasiva ficheros/contratos/cápsulas → `capability_usage` | Compactación / migración sobre `evolution.lance` (M4) |
| Proyector dominio `software-engineering` fuera de `sddia-core` (cadenas opacas) | Selector / hardcodes MEM-02; schemas MEM-03; poda MEM-04; `memory-store-status` MEM-05 |
| Tests `--lib` con `InMemoryMemoryMock` (0 LanceDB) | Tipos de dominio en Shared Kernel |
| Payload de índice con clave de store relativa | Rutas absolutas de host en payload |
| Invariante cápsulas post-forja (sin conteo numérico mágico) | Materializar PBI en `docs/todos/` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Episodios desde anomalías convergidas + lineage | AC-1 |
| **O2** | Uso de capacidad desde co-activación pasiva | AC-2 |
| **O3** | Dominio opaco fuera del kernel | AC-3 |
| **O4** | Oráculo `--lib` con mock sin LanceDB | AC-4 |
| **O5** | Store key relativa en payload | AC-5 |
| **O6** | Cápsulas saneadas | AC-6 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Una anomalía convergida del `AnomalyStorePort` genera un átomo `episodic_memory` con `superseded_by` cuando se reemite. |
| **AC-2** | La co-activación pasiva de ficheros, contratos y cápsulas genera átomos `capability_usage` por el mismo `CognitiveMemoryPort`. |
| **AC-3** | El proyector `software-engineering` no añade tipos de dominio a `sddia-core`. |
| **AC-4** | Los tests `--lib` contra `InMemoryMemoryMock` cubren ambos proyectores sin I/O de LanceDB. |
| **AC-5** | El payload de índice usa una clave de store relativa (cero rutas absolutas de host). |
| **AC-6** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-305** (Linear; canal `.SddIA/state/tracker-outbound/AUT-305.jsonl`) |
| Semilla | **PBI-MEM2-03** refinada (`refine-item` `d6df734e-…`, verdict `refined`) |
| Dependencia | **AUT-303** / **PBI-MEM2-01** — `validacion.md` **APTO**; contrato `1.1.0` |
| Hueco vivo | `execute-process` resuelve proveedor e ingiere evolución; sin proyectores a átomos; `AnomalyStorePort` sin proyección |
| Contraste VMI | `publish_vector_memory_indexed` aún emite `store_path` absoluto — AC-5 exige clave relativa en este corte |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `dee3b5b7-5dab-4f65-afb4-5c33df003cff` |

## No objetivos

- Reabrir el diseño del puerto/adaptador átomo (MEM2-01) más allá de consumirlo.
- Selector de proveedor, schemas Sustrato B, poda o `memory-store-status` (MEM-02…05).
- Compactación/migración M4 sobre `evolution.lance`.
- Tipos de dominio en `sddia-core`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-303** (PBI-MEM2-01) — contrato + adaptador átomos; mock kernel para `--lib`.
- Puerto Shared Kernel `CognitiveMemoryPort` / `InMemoryMemoryMock`.
- `AnomalyStorePort` (lectura de anomalías convergidas).
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
