---

feature_name: dual-artifact-store-core
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/dual-artifact-store-core
persist_ref: docs/features/dual-artifact-store-core
tracker_ref: AUT-326
agent: tekton
phase: implementation
execution_id: "2baa3ed9-ac20-4c13-afe0-939b44bc38b4"
---
# Implementación — dual-artifact-store-core (AUT-326)

## Touchpoints

| Área | Rutas |
|------|--------|
| Core primitivas | `SddIA/sddia-core/src/primitives/`, `jcs.rs`, `atomic_write.rs`, `lib.rs`, `Cargo.toml` |
| Puerto dual | `SddIA/sddia-core/src/ports/cycle_artifact_store/{dual_port,dual_store,envelope,derivable,contract_suite,cycle_store_factory,version_gate}.rs` + ampliaciones `error.rs`, `contract.rs`, `memory_mock.rs`, `mod.rs` |
| Norma | `SddIA/library/norms/features-documentation-pattern.md` v1.3.0 vía `entity-manager` |
| Índice normas | `SddIA/library/norms/index.md` |

## Fuera de alcance (sin diff)

`sddia-io`, `lancedb-memory-adapter`, `sw-cycle-persist`, consumidores `write_json_atomic`, `starter-kit/`.