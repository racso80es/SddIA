---
feature_name: aut-324
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-324
persist_ref: docs/fixes/aut-324
tracker_ref: AUT-324
pbi_ref: AUT-324
execution_id: "e0df991b-c303-413b-ade2-402c973350dc"
agent: tekton
---

# Implementation — AUT-324

## Cambios

| Área | Detalle |
|------|---------|
| Genoma / índice | `context: filesystem-ops`; hash resellado vía `entity-manager` |
| Cápsula | `[[bin]] name = sw-cycle-persist`; package `sw-cycle-persist-capsule` intacto |
| QA | Slug canónico por genoma dirname en `capabilities_manifest.rs` y `verify_compiled_capsules.rs`; vacunas `aut324_*` |
| Shell | `_sddia_resolve_sw_cycle_persist_bin` + perfiles Cúmulo; hook y test reutilizan helper |

## Oráculos

Evidencia consolidada en `oracle-green.log` (KA-TOR-01 41/41, manifiesto slug `sw-cycle-persist`, tests verdes).