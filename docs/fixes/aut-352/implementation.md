---
feature_name: aut-352
created: "2026-12-29"
process: bug-fix
branch_name: fix/aut-352
persist_ref: docs/fixes/aut-352
tracker_ref: AUT-352
execution_id: "43b68764-5bdc-41b0-9df3-3fd3ce78e126"
agent: tekton
phase: Ejecución
status: forge-complete
---

# Implementación — AUT-352

## D8 — Ledger PPR vs timeout fail-soft

- `executor.rs` `report_fail_soft` + `final_active_status_from_reports`: fases `interrupted`/`failed`/`blocked` con `fail_soft: true` no elevan ledger (vacuna `aut352_ppr_fail_soft_timeout_does_not_promote_ledger`).
- `residual_runner.rs` `run_generic`: `cut_for_interrupt` exige `interrupted && !fail_soft` (timeout PPR fail-soft no corta como interrupción dura).

## T1–T2 (previo, compilado y sellado)

CLI `--help` + resume `--inputs-file`; `PROVIDER_TIMEOUT` → fase `interrupted` en `agent_runtime.rs`; PPR `finish_agent_entry` conserva fail-soft.

## Oráculos

`oracle-green.log`: `aut352_` 11/11; execute-process 1388/ sddia-qa 171 tests `--lib`; KA-TOR-01 `success: true` por invariante `binary_count == crate_count`, `stale_count: 0`.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `executor.rs` | D8 ledger + vacuna |
| `residual_runner.rs` | D8 `cut_for_interrupt` |
| `main.rs`, `cli_async.rs`, `agent_runtime.rs` | T1/T2 (commit previo) |

`sddia-run.sh`, `sddia-io`, `sddia-core`, handlers/, `Cargo.toml`: sin cambios en este corte D8.