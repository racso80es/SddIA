---
feature_name: aut-305-memory-projectors
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/aut-305-memory-projectors
persist_ref: docs/features/aut-305-memory-projectors
pbi_ref: AUT-305
tracker_ref: AUT-305
document_id: PBI-MEM2-03
execution_id: "dee3b5b7-5dab-4f65-afb4-5c33df003cff"
agent: tekton
phase: ide-implementation
status: ready-for-resume
resume: true
phases_closed:
  - T0-native-projector-module
  - T1-coactivation-capability
  - T2-close-hook
  - T3-sw-memory-projector
  - T4-lib-oracles
  - T5-verify-ac-capsules
---

# Ejecución — aut-305-memory-projectors (`AUT-305`)

## Tiempo 2 (IDE Tekton)

| Fase | Resultado |
|------|-----------|
| T0 | `memory_atom_project`: `Recovered` → `episodic_memory`, `relative_lancedb_store_key` |
| T1 | `PassiveCoactivationSnapshot` → `capability_usage` |
| T2 | Hook fail-soft en `residual_runner` / `executor` |
| T3 | Crate `sw-memory-projector` + wiring |
| T4 | `--lib`: 2 tests SE + 6 tests nativo (`InMemoryMemoryMock`) |
| T5 | Release `-p execute-process`; seal 41/41; KA-TOR verde; DCC suite exit 0 |

## Oráculos

Detalle en `oracle-green.log`. Puente JSON: `atoms.upsert` / `atoms.query` (satélite `lancedb-memory-adapter`).

## Handoff `--resume`

`execution_id: dee3b5b7-5dab-4f65-afb4-5c33df003cff`, `branch_name: feat/aut-305-memory-projectors`, `persist_ref: docs/features/aut-305-memory-projectors`, `item_ref: AUT-305`, `tracker_ref: AUT-305`, `feature_name: aut-305-memory-projectors`, `project_slug: core`, `stop_after: []`.

## Pendiente post-resume

PR gobernado hasta `delivery_close`; sin merge en este turno.