---
feature_name: aut-351
created: "2026-12-29"
process: bug-fix
branch_name: fix/aut-351
persist_ref: docs/fixes/aut-351
tracker_ref: AUT-351
execution_id: "d460862a-1850-4a1a-8963-5089d5da6764"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-351

## Cambios

### D1–D4 — Índice F1 directo en refine-item y DCC
- `refine_item::run` genera `execution_id`, materializa workspace, `flush_active_execution` `running`, ejecuta el cuerpo, persiste `{ws}/phase_reports.json` y `{ws}/execution_report.json`, y flushea el estado D3 (`refined`→`completed`; `awaiting_agents`; `needs_clarification`/`conflict`/`blocked`→`blocked`; `success: false`→`failed`).
- `delivery_close::run` flushea `running` tras `normalize_dcc_execution_identity` + `bootstrap_workspace`; al cierre persiste reports y flushea `final_active_status_from_reports`.
- `trunk_direct_close` crea `.SddIA/workspaces/delivery-close-cycle/{eid}`, indexa `running` y cierra `completed`/`failed`.
- Helper AUT-335: preserva `pid`/`pgid`/`async`/`cancelled_at`; ledger `cancelled` intacto; upsert fail-soft; paths relativos.

### D5–D7 — blocking_findings al padre
- Envelope DCC: `data.blocked_phase` y `data.blocking_findings` según AUT-336 D-PHASE/D-FINDINGS; si falta `message` y hay `error`, proyecta `message:{error}`. Éxito → `null` / `[]`.
- `capsule_feature_invoke_delivery_close`: hard-fail deja de `return Err(err)`; fase `blocked` si el hijo causal está `blocked`, si no `failed`; copia `error`, `blocking_findings`, `blocked_phase`, `child_execution_id`, `delivery_close`. Fail-soft conserva `fail_soft: true` y copia findings.
- `copy_delivery_close_into_state` copia esas claves. `executor` proyecta findings de la fase causal `Cierre de entrega` al `data` padre.

### D8–D10 — envelope de error refine-item
- `mayeuta_failure` emite `Ok` con `success: false`, detalle L134, `data.execution_id`, `workspace_path` relativo y `open_questions[]` completo (o `[]`).
- Tras asignar `execution_id`, `run` no propaga `Err(String)` a `run_process`. Errores previos (`item_ref` / `project_slug`) generan UUID y `open_questions: []`.
- Caminos Ok (`refined`, `needs_clarification`, `awaiting_agents`, `conflict`, `blocked`) conservan `success: true`. AUT-135 / AUT-175 intactos.

### D11 — Vacunas `--lib`
- `aut351_refine_item_indexes_f1`
- `aut351_dcc_indexes_f1`
- `aut351_dcc_envelope_emits_blocking_findings`
- `aut351_parent_copies_child_blocking_findings`
- `aut351_mayeuta_failure_keeps_execution_id_and_questions`
- `aut351_refine_error_without_verdict_questions_empty`

## Touchpoints

| Archivo | Acción |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs` | D1, D3, D4, D8–D10 + vacunas refine |
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | D2, D4, D5 + vacunas DCC |
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | D6–D7 cápsula padre |
| `SddIA/engine/execute-process/src/engine/executor.rs` | D7 proyección findings al envelope padre |
| `docs/fixes/aut-351/oracle-red.log` | Ola 0 |
| `docs/fixes/aut-351/oracle-green.log` | evidencia post-parche MCP |
| `docs/fixes/aut-351/implementation.md` | bitácora |
| `docs/fixes/aut-351/execution.md` | oráculos y veredicto |

## Conservado

- flush executor/residual/detach AUT-335
- lector F1 AUT-336 / `execution_status.rs` (vacunas `aut336_` 11 passed)
- `normalize_dcc_execution_identity`; fail-soft DCC; `invoke_process_full`
- AUT-135 fases refine; AUT-175 inmutabilidad tracker
- cero backfill de ids históricos (`2c196db6…`, `e9cae919…` siguen `NOT_FOUND`)
- cero `docs/todos/`; cero genoma de proceso

## KA-TOR-01

Rebuild `cargo build --workspace` debug+release: **NO EJECUTADO** / **Shell Rejected** (`CERBERO_DENY: executable not in whitelist`). `verify-compiled-capsules --json` post-parche: `success: false`, `stale_count: 2` (`execute-process:source_drift`, `sddia-qa:source_drift`).
