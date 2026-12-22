---
feature_name: aut-330
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-330
persist_ref: docs/fixes/aut-330
tracker_ref: AUT-330
execution_id: "44115f41-caee-4dc3-b1f1-9602f41550ca"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-330

## Cambios

### D1–D2 — Proyección QA de `blocked`
- `lifecycle_flags` en `execution_status.rs`: `terminal` queda `{completed, cancelled, failed}`.
- `resumable` queda `{awaiting_agents, interrupted, blocked}`, alineado a `cli_async::run_resume`.

### D3 — Cancel intacto
- `cancellable` sigue `{running, awaiting_agents, interrupted}`.
- `blocked` permanece `cancellable: false`. `cli_async.rs` sin diff.

### D6 — Vacunas `--lib`
- `aut330_lifecycle_flags_blocked_matches_resume_gate`
- `aut330_lifecycle_flags_terminal_set_excludes_blocked`
- `aut330_execution_status_blocked_tempdir`

## Touchpoints

| Archivo | Acción |
|---------|--------|
| `SddIA/tools/sddia-qa/src/execution_status.rs` | D1–D3 + vacunas `aut330_` |
| `docs/fixes/aut-330/oracle-red.log` | Ola 0 |
| `docs/fixes/aut-330/oracle-green.log` | evidencia post-parche MCP |
| `docs/fixes/aut-330/implementation.md` | bitácora |
| `docs/fixes/aut-330/execution.md` | oráculos y veredicto |

## Conservado

- Schema `sddia.qa.execution-status.output/1.0.0`
- `process_alive`, sanitización DA-2
- `run_resume` / `run_cancel`
- vacunas `aut290_*` y `aut321_*`
- cero `docs/todos/`; cero crates prohibidos
