---
feature_name: aut341-sddia-run-invoke-dispatch
created: "2026-12-25"
process: refactorization
agent: tekton
phase: execution-ide
persist_ref: docs/refactors/aut341-sddia-run-invoke-dispatch
tracker_ref: AUT-341
item_ref: AUT-341
branch: refactor/aut341-sddia-run-invoke-dispatch
execution_id: "44646ba9-19b9-4536-af28-e11e74f70d3c"
status: done
items:
  - sddia-run.sh
  - SddIA/scripts/common/sddia_shell_lib.sh
  - SddIA/engine/execute-process/src/main.rs
  - SddIA/engine/execute-process/src/engine/sddia_run_wrapper_tests.rs
---

# Implementation — aut341-sddia-run-invoke-dispatch

## T1 — Resolucion y despacho

- `_sddia_resolve_invoke`, `_sddia_discard_foreign_invoke_pin`, `_sddia_cli_wants_invoke` en `sddia_shell_lib.sh`.
- `sddia-run.sh` despacha `--skill|--tool|--action|--nft` a `sddia-invoke` salvo flags de orquestacion.

## T2 — Retrocompat execute-process

- `--tool` delega en `sddia_aduana::invoke_capability` (kind Tool).
- `--action` conserva `OrchestratorEnvelope`; handler nativo primero; capsula via `invoke_capability` con fallback `invoke_action`.
- `--skill` / `--nft` siguen ausentes en el CLI del orquestador.

## T3 — Tests `--lib`

Ampliacion de `sddia_run_wrapper_tests.rs`: resolve invoke release, despacho de cuatro kinds, `--process` en orquestador, skill vivo enrutado, `--tool` retrocompatible.

## P7 / aislamiento

- 0 handlers nuevos en `execute-process/src/engine/handlers/`.
- 0 casos nuevos en `match process_name`.
- 0 deps nuevas en `execute-process/Cargo.toml`.
- 0 diff `SddIA/sddia-io`, `lancedb-memory-adapter`, `invoke_git_manager*`.
