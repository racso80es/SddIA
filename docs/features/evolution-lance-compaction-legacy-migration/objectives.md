---
feature_name: evolution-lance-compaction-legacy-migration
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/evolution-lance-compaction-legacy-migration
persist_ref: docs/features/evolution-lance-compaction-legacy-migration
pbi_ref: AUT-304
document_id: PBI-MEM2-06
execution_id: "f6756acd-42d8-4514-b15d-9e875c3f8b21"
refinement_execution_id: "f1eef8ab-606c-42cc-90d9-c7acf1b74fec"
norm_ref: features-documentation-pattern
status: blueprint-ready
mayeuta_verdict: ok
laudo: evolution-lance-m4-compact-import-legacy-relative
phase: Diseño de Blueprint
agents: dedalo
depends_on: []
---

# Objetivos — evolution-lance-compaction-legacy-migration

## Misión

Exponer en el **adaptador satélite** la compactación de versiones de `evolution.lance` y una migración controlada del JSON legado, **reutilizando** `import_legacy_evolution_json` con ruta relativa de cúmulo, sin ensanchar `evolution_schema` y sin borrar el JSON de origen.

**Por qué:** el import legado y su idempotencia ya viven en `lancedb_evolution_repo`, pero el `match` de `lancedb-memory-adapter` no los invoca ni compacta versiones; `count_uncompacted_versions` solo observa. Sin M4 en satélite no hay frontera ejecutable de mantenimiento sobre el sustrato evolution.

## Punto objetivo

> **O-MEM2-06:** La cápsula compacta versiones de `evolution.lance` de forma idempotente; migra JSON legado vía `import_legacy_evolution_json` con path relativo de cúmulo; el JSON origen permanece; `evolution_schema` intacto; cápsulas saneadas sin número mágico de binarios.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Op(s) de mantenimiento en `lancedb-memory-adapter` sobre `evolution.lance` | Átomos / `MemoryAtom` / tabla `memory_atoms` (MEM2-01) |
| Compactación de versiones idempotente (2ª llamada) | `memory-maintain` / orquestación MEM2-02 |
| Reutilizar `import_legacy_evolution_json` + ruta relativa `cumulo.paths.json` | Inventar `migrate_json_to_lancedb` paralelo |
| Conservar JSON de origen en disco | Borrar / mover JSON post-migración |
| Pin / API LanceDB del adaptador evolution (sin ensanchar schema) | Ensanchar `evolution_schema` |
| Invariante cápsulas post-forja (sin conteo numérico mágico) | Umbral AC = conteo vivo de `_versions` |
| Payloads/ops con rutas relativas de cúmulo | Rutas absolutas de host |
| | Selector proveedor / schemas / poda / status (MEM-02…05) |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Compactación idempotente | AC-1 |
| **O2** | Migración vía import legado + path relativo | AC-2 |
| **O3** | JSON origen intacto | AC-3 |
| **O4** | Schema evolution cerrado | AC-4 |
| **O5** | Cápsulas saneadas | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | La cápsula compacta versiones de `evolution.lance` y la segunda llamada es idempotente. |
| **AC-2** | La migración reutiliza `import_legacy_evolution_json` bajo ruta relativa de cúmulo. |
| **AC-3** | El JSON de origen permanece después de la operación. |
| **AC-4** | No se ensancha `evolution_schema`. |
| **AC-5** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-304** (Linear) |
| Semilla | **PBI-MEM2-06** refinada (`refine-item` `f1eef8ab-…`, verdict `refined`) |
| Baseline | `003a55c3` (locked_evidence DoR) |
| Import | Existe e idempotente; no cableado al satélite |
| Compactación | Ausente en adapter/repo; QA solo cuenta `_versions` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Blueprint | `spec.md` / `plan.md` (`status: blueprint-ready`; ops `evolution.compact_versions` + `evolution.import_legacy`) |
| Continuidad | Tekton: forja según `plan.md` T0–T3 |
| `execution_id` | `f6756acd-42d8-4514-b15d-9e875c3f8b21` |

## No objetivos

- Átomos / híbrida / `superseded_by` (MEM2-01).
- `memory-maintain` y dependencia declarada hacia este corte (MEM2-02).
- Selector de proveedor, schemas `memory.*`, poda, `memory-store-status` (MEM-02…05).
- Sustituir el import por una migración que borre JSON o ensanche schema.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

Ninguna bloqueante (`depends_on: []`). Sin bloqueo sobre `MemoryAtom`. El sucesor **PBI-MEM2-02** declarará dependencia porque `memory-maintain` delegará en esta operación.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
