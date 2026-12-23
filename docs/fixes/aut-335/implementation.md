---
feature_name: aut-335
created: "2026-12-23"
process: bug-fix
branch_name: fix/aut-335
persist_ref: docs/fixes/aut-335
tracker_ref: AUT-335
execution_id: "e8730eb9-668c-4abb-9f2b-755317e87b9f"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-335

## Cambios

### D1–D2 — Upsert fail-closed en cli-detach
- `cli_detach.rs`: `validate_execution_id` tras resolver el id; `register_detach_execution` indexa `running` + `pid`/`pgid` (`async` ausente) **antes** del ACK.
- Fallo de store → `terminate_process_group(pid, 500)` y `Err` (sin ACK `success: true`).
- `workspace_path` relativo vía `path_str_for_json`.

### D3–D5 — Flush residual con paridad executor
- Helper compartido `execution_registry::flush_active_execution` (preserva `pid`/`pgid`/`async`/`cancelled_at`; respeta ledger `cancelled`; upsert fail-soft).
- `executor::flush_active` delega en ese helper; semántica intacta.
- `residual_runner::run_generic`: flush `running` tras `bootstrap_workspace`; flush de cierre con `final_active_status_from_reports`.
- `execute-suite`: flush `running` tras bootstrap; `completed`/`failed` al cierre; `failed` si la suite falta o el frontmatter es ilegible.

### D9 — Vacunas `--lib`
- `aut335_detach_registers_running_with_pid` (`cli_detach`)
- `aut335_detach_upsert_fail_closed` (`cli_detach`)
- `aut335_residual_run_generic_indexes_execution` (`residual_runner::run` TempDir + helper registry)
- `aut335_residual_flush_preserves_pid_pgid` (`residual_runner::run` preserva pid/pgid y ledger `cancelled` + helper registry)
- `aut335_execution_status_lookup_after_residual` (lookup post-run ≠ `None`)

## Touchpoints

| Archivo | Acción |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/cli_detach.rs` | D1–D2 + vacunas detach |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | D3–D5 + vacunas residual `run` |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | helper `flush_active_execution` + vacunas helper |
| `SddIA/engine/execute-process/src/engine/executor.rs` | delegación a helper compartido |
| `docs/fixes/aut-335/oracle-red.log` | Ola 0 |
| `docs/fixes/aut-335/oracle-green.log` | evidencia post-parche MCP |
| `docs/fixes/aut-335/implementation.md` | bitácora |
| `docs/fixes/aut-335/execution.md` | oráculos y veredicto |

## Conservado

- `cli_async.rs` boot `--async` fail-closed
- allowlist detach PPR; PEC `awaiting_agents` + `detach: true`
- `bootstrap_workspace` + `SDDIA_DETACHED_EXECUTION_ID`
- contrato F1 `execution-status` / `lookup_active_execution`
- cero backfill de ids históricos; cero `docs/todos/`; cero rewrite del índice vivo
