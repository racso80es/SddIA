---
feature_name: aut-373-persistence-v2-e2e-activation
process: feature
phase: Ejecución
agent: tekton
execution_id: "bb169870-1af0-4d82-ad3a-5bfc23e6ac2d"
persist_ref: docs/features/aut-373-persistence-v2-e2e-activation
pbi_ref: AUT-373
---

# Implementation — AUT-373

## T1 Dominio `sw-cycle-persist`

- `CyclePersistEnv` + `classify_cycle_persist_env`; `resolve_genesis_schema_from` default V2 si env ausente (escape V1 solo con `Falsy`).
- Nuevo `ops/agent_writers.rs`: extractores `plan`/`execution`, `materialize_agent_slot_epoch_aware`, `close_objectives_criteria_from_validacion`, `try_parse_paired_slot_md`.
- Tests `--lib` §8.1 de `spec.md`.

## T2 Cableado productivo

- `workspace_init.rs`: clasificación env tres estados.
- `agent_runtime.rs`: proyección `plan.md` epoch-aware en V2.
- `ppr_review_verdict.rs`: cierre criteria tras PPR APTO.
- `sddia-workspace-server`: dep `sw-cycle-persist`, `epoch_intercept.rs`, intercept `fs_write`/`fs_patch`.

## T3/T4 Pruebas

- `tests/aut373_persistence_v2_e2e.rs`: AC-1..AC-3 (filtros `ac1_`, `ac2_`, `ac3_`).
- Regresión `aut370_epoch_producers` (firma genesis).

## P7

- Sin cambios en `sddia-core/` ni `sddia-io/`; sin deps nuevas en `execute-process/Cargo.toml`.
- Oráculo `aut354_ac3_p7_line_budget` verde.

## Pendiente explícito

- **T5/T6 KA-TOR-01**: `verify-compiled-capsules` requiere rebuild+sello release/debug de los 5 binarios (no ejecutado en esta sesión).
