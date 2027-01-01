---
feature_name: aut-373-persistence-v2-e2e-activation
process: feature
phase: Ejecución
agent: tekton
execution_id: "bb169870-1af0-4d82-ad3a-5bfc23e6ac2d"
persist_ref: docs/features/aut-373-persistence-v2-e2e-activation
pbi_ref: AUT-373
branch_name: feat/aut-373-persistence-v2-e2e-activation
updated: "2027-01-01"
---

# Implementation — AUT-373 (PBI-4e)

## Resumen

Génesis **v2 por defecto** (env ausente → V2; escape V1 con `cycle_schema: v1` o env falsy), escritores duales epoch-aware para slots pareados, intercept MCP en workspace-server, proyección `plan.md` en runtime, cierre de `criteria` tras PPR APTO, y suite E2E `aut373_persistence_v2_e2e.rs`. Barrera P7 respetada (sin tocar `sddia-core/` ni `sddia-io/`; sin deps nuevas en `execute-process/Cargo.toml`).

## Ficheros de producto (rama `feat/aut-373-persistence-v2-e2e-activation`, `HEAD @ d962f704`)

| Área | Fichero | Cambio |
|------|---------|--------|
| SWCP | `.../sw-cycle-persist/src/ops/epoch_io.rs` | `CyclePersistEnv`, `classify_cycle_persist_env`, default V2 |
| SWCP | `.../sw-cycle-persist/src/ops/agent_writers.rs` | **nuevo** — extractores, `materialize_agent_slot_epoch_aware`, `close_objectives_criteria_from_validacion` |
| SWCP | `.../sw-cycle-persist/src/ops/mod.rs` | exports writers |
| EP | `SddIA/engine/execute-process/src/engine/workspace_init.rs` | clasificación env tres estados |
| EP | `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | proyección `plan.md` V2 vía writers |
| EP | `SddIA/engine/execute-process/src/engine/ppr_review_verdict.rs` | `close_objectives_criteria_from_validacion` post-APTO |
| EP | `SddIA/engine/execute-process/tests/aut373_persistence_v2_e2e.rs` | **nuevo** — 12 tests AC-1..AC-3 |
| EP | `SddIA/engine/execute-process/tests/aut370_epoch_producers.rs` | firma genesis actualizada |
| WSS | `SddIA/tools/sddia-workspace-server/Cargo.toml` | dep `sw-cycle-persist` |
| WSS | `SddIA/tools/sddia-workspace-server/src/epoch_intercept.rs` | **nuevo** — intercept `fs_write`/`fs_patch` |
| WSS | `SddIA/tools/sddia-workspace-server/src/main.rs`, `server.rs` | cableado intercept |
| lock | `SddIA/Cargo.lock` | resolución dep WSS |

## Comportamiento clave

- **DD-DEFAULT:** `resolve_genesis_schema_from(None, CyclePersistEnv::Absent)` → V2; `Falsy` → V1.
- **DD-WRITERS:** V2 usa `write_pair` para `plan`/`execution`/`objectives`/`validacion`; V1 solo `.md`.
- **DD-CRITERIA-CLOSE:** tras PPR v2 APTO, `patch_state` en `objectives.json` sin mutar `objectives.md`.
- **DD-GRANT:** sin cambios de contrato de proceso; test `ac3_cycle_process_contracts_omit_seal_grant`.

## Tests dedicados WSS §8.2

Los casos `fs_write_plan_md_on_v2_emits_pair` del blueprint **no** están como tests unitarios en WSS; la lógica se valida en `sw-cycle-persist --lib` (`materialize_plan_v2_writes_pair`, etc.) y en la suite E2E.

## Expediente AUT-373

Este `persist_ref` permanece **V1** (solo `.md` de fase); no se emiten `.json` pareados aquí.
