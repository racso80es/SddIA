---
feature_name: aut341-sddia-run-invoke-dispatch
created: "2026-12-25"
process: refactorization
branch_name: refactor/aut341-sddia-run-invoke-dispatch
persist_ref: docs/refactors/aut341-sddia-run-invoke-dispatch
tracker_ref: AUT-341
pbi_ref: AUT-341
execution_id: "44646ba9-19b9-4536-af28-e11e74f70d3c"
items_applied:
  - T0
  - T1
  - T2
  - T3
  - T4
phases_closed:
  - T0
  - T1
  - T2
  - T3
  - T4
agent: tekton
phase: ejecucion
status: done
---

# Execution — aut341-sddia-run-invoke-dispatch

## Baseline hermetico Ola 0 (KZ-PRM-03)

- F2: rama `refactor/aut341-sddia-run-invoke-dispatch`, head `0573b26d`.
- Raiz: `.events` ABSENT, `orchestration` ABSENT, `telemetry` ABSENT, `_lab` ABSENT.
- `systemctl --user list-units 'sddia-*'`: 6 units loaded active running.
- oracle-red: `--skill`/`--nft` → argumento desconocido.

## T0

Ola 0 capturada en `oracle-red.log`.

## T1

`sddia-run.sh` y `sddia_shell_lib.sh` resuelven y despachan capacidades a `sddia-invoke`.

## T2

`execute-process --tool|--action` permanece; delegacion a `sddia-aduana`.

## T3

Tests wrapper `--lib` verdes, incluidos despacho y retrocompat.

## T4

Oraculos verdes, `gate-no-env-bypass` ok, sello release+debug, KA-TOR-01 invariante cumplido. Detalle en `oracle-green.log`.
