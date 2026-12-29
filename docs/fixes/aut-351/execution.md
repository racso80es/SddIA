---
feature_name: aut-351
created: "2026-12-29"
process: bug-fix
phase: execution
branch_name: fix/aut-351
persist_ref: docs/fixes/aut-351
pbi_ref: AUT-351
tracker_ref: AUT-351
agent: tekton
status: executed
verdict: ok
phases_closed:
  - t0_ola0_red
  - t1_f1_index_direct
  - t2_parent_blocking_findings
  - t3_refine_error_envelope
  - t4_verify_close
execution_id: "d460862a-1850-4a1a-8963-5089d5da6764"
---
# Ejecución — AUT-351

## t0_ola0_red

Estado: done. Evidencia en `docs/fixes/aut-351/oracle-red.log`. Rojo capturado antes de mutar handlers: despacho temprano sin flush F1; F1 históricos `NOT_FOUND`; índice 0 refine-item y 0 DCC; cápsula padre `Err(err)`; `mayeuta_failure` L134 `Err`; vacuna `aut351_refine_item_indexes_f1` FAILED.

## t1_f1_index_direct

Estado: done. `refine_item::run` y `delivery_close::run` (incl. `trunk_direct_close`) flushean `running` y el estado de cierre. Persisten `phase_reports.json` y `execution_report.json`. Paths relativos. Helper `flush_active_execution` AUT-335. Confirmado por `fs_read` en esta reanudación.

## t2_parent_blocking_findings

Estado: done. DCC emite `blocked_phase` y `blocking_findings`. Cápsula padre copia el array completo, `blocked_phase` y `child_execution_id`. Hard-fail ya no colapsa a `Err(string)`. Fail-soft conserva `fail_soft: true` y copia findings. Executor proyecta findings de `Cierre de entrega` causal al `data` padre.

## t3_refine_error_envelope

Estado: done. `mayeuta_failure` y demás errores post-`execution_id` emiten `Ok(envelope)` con `data.execution_id` y `open_questions[]` completo. Caminos Ok refine intactos.

## t4_verify_close

Estado: done. Vacunas `aut351_` (6) y regresión `aut335_` (8) / `aut175_` (6) / `envelope_phases_tests` (9) / `aut336_` (11) verdes vía `sddia-qa run-cargo-test`. KA-TOR-01: `verify-compiled-capsules --json` `success: true`, `stale_count: 0`. F1 históricos siguen `NOT_FOUND`. Cero `docs/todos/`. Detalle en `oracle-green.log`.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| MCP `git_status` → git-manager | baseline reanudación: porcelain vacío (`worktree_clean: true`, rama `fix/aut-351`, HEAD `510646cf`); post-persist: ` M docs/fixes/aut-351/execution.md`, ` M docs/fixes/aut-351/implementation.md`, ` M docs/fixes/aut-351/oracle-green.log` |
| Vacunas `aut351_` execute-process `--lib` | 6 passed / 0 failed |
| Regresión `aut335_` | 8 passed |
| Regresión `aut175_` | 6 passed |
| Regresión `envelope_phases_tests` | 9 passed |
| `execute-process` `--lib` | 1377 passed; 1 ignored |
| `sddia-qa` `aut336_` | 11 passed |
| `sddia-qa` `--lib` | 171 passed |
| `verify-compiled-capsules --json` | success true; stale_count 0; missing_count 0; binary_count 42; crate_count 42 |
| `cargo build` debug workspace | CERBERO_DENY (`executable not in whitelist`); Tekton no invocó cargo |
| `cargo build --release` workspace | CERBERO_DENY (`executable not in whitelist`); Tekton no invocó cargo |
| F1 `2c196db6…` / `e9cae919…` | `NOT_FOUND` (cero backfill) |

PBI: canal único `.SddIA/state/tracker-outbound/AUT-351.jsonl`; fichero local `AUT-351` no materializado. Contrato: `spec.md` + `plan.md` + semilla runtime. `sw_cycle_persist` → `docs/fixes/aut-351` (`legacy_alias: false`).

## AC

| ID | Estado |
|----|--------|
| AC-1 | APTO — vacuna `aut351_refine_item_indexes_f1` |
| AC-2 | APTO — vacuna `aut351_dcc_indexes_f1` |
| AC-3 | APTO — vacunas `aut351_dcc_envelope_emits_blocking_findings`, `aut351_parent_copies_child_blocking_findings` |
| AC-4 | APTO — vacunas envelope error refine |
| AC-5 | APTO — `aut351_` 6/6; regresión; KA-TOR-01 `42/42` `stale_count: 0`; cero `docs/todos/` |

## Veredicto

**ok** — parche F1/findings/envelope materializado; oráculos gobernados (`git_status`, `run-cargo-test`, KA-TOR-01) corridos y verdes. Lector F1 y fail-soft DCC intactos.
