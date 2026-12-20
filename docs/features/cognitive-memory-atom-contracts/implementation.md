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
agent: tekton
phase: ide-implementation
status: implemented
---

# Implementación — cognitive-memory-atom-contracts (AUT-303)

## Touchpoints

| Área | Cambio |
|------|--------|
| `SddIA/sddia-core/src/ports/cognitive_memory/` | Contrato 1.1.0 aditivo, `pub mod` sin wildcard, mock lineage y suite M2/M3 |
| `SddIA/infrastructure/adapters/lancedb_atoms_repo/` | Crate `sddia-infrastructure-lancedb-atoms`, tabla `memory_atoms`, puerto LanceDB |
| `SddIA/tools/lancedb-memory-adapter/` | Ops `atoms.*` y dependencia al adaptador de átomos |
| `SddIA/infrastructure/adapters/index.md` + `lancedb-atoms-repo.md` | Catálogo adaptador |

## Exclusiones verificadas

- Sin diff en `SddIA/sddia-io/`.
- Sin cambios productivos en `lancedb_evolution_repo` (`evolution_schema` / tabla `evolution`).
- Sin dependencias `lancedb` / `arrow` / `tokio` en `sddia-core/Cargo.toml`.

## Build y sellado

Release selectivo `-p` sobre 41 cápsulas stale; `seal-capsules` con `write_genome: false`, `write_witness: true`; KA-TOR-01 en verde; suite DCC materializada en `oracle-green.log`.