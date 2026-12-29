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
status: forge-complete
norm_ref: features-documentation-pattern
related:
  - AUT-335
  - AUT-336
  - AUT-135
  - AUT-175
  - MAN-34
---
# Implementación — AUT-351

## T0 — Ola 0 oráculos en rojo

Evidencia conservada en `docs/fixes/aut-351/oracle-red.log`. `run_process` despachaba `refine-item` y `delivery-close-cycle` sin `flush_active_execution`. F1 históricos `2c196db6…` y `e9cae919…` → `NOT_FOUND`. Índice 0+0. Cápsula padre L2337 `return Err(err)`. `mayeuta_failure` L134 `Err(detail)`. `aut335_` 8 passed; vacuna `aut351_refine_item_indexes_f1` FAILED antes del parche.

## T1 — Índice F1 refine-item y DCC

- `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`: tras crear workspace, `flush_refine_index` `running`; al cierre persiste `{ws}/phase_reports.json` y `{ws}/execution_report.json`; flush D3 (`refined`→`completed`; `awaiting_agents`; `needs_clarification`/`conflict`/`blocked`→`blocked`; `success: false`→`failed`). Paths relativos. Helper `flush_active_execution` AUT-335.
- `SddIA/engine/execute-process/src/engine/delivery_close.rs`: flush `running` tras `normalize_dcc_execution_identity` + `bootstrap_workspace`; al cierre persiste reports y flushea `final_active_status_from_reports`. `trunk_direct_close` crea `.SddIA/workspaces/delivery-close-cycle/{eid}`, indexa `running` y cierra `completed`/`failed`.
- Lector `execution-status` intacto. Cero backfill de ids históricos.

Reanudación de Ejecución: `fs_read` confirma D1–D4 ya presentes en el árbol; no hizo falta rematerializar el cuerpo.

## T2 — Propagar blocking_findings al padre

- Envelope DCC: `data.blocked_phase` y `data.blocking_findings` según AUT-336 D-PHASE/D-FINDINGS (`friction_id:{v}`, `reason:{v}`, `message:{v}`; si falta `message` y hay `error`, `message:{error}`). Éxito → `null` / `[]`.
- `capsule_feature_invoke_delivery_close`: hard-fail deja de `return Err(err)`; fase `blocked` si el hijo causal está `blocked`, si no `failed`; copia `error`, `blocking_findings`, `blocked_phase`, `child_execution_id`, `delivery_close`. Fail-soft conserva `fail_soft: true` y copia findings.
- `copy_delivery_close_into_state` copia esas claves. `executor` proyecta findings de la fase causal `Cierre de entrega` al `data` padre.

## T3 — Envelope error refine-item

- `mayeuta_failure` emite `Ok` con `success: false`, detalle L134, `data.execution_id`, `workspace_path` relativo y `open_questions[]` completo (o `[]`).
- Tras asignar `execution_id`, `run` no propaga `Err(String)` a `run_process`. Errores previos (`item_ref` / `project_slug`) generan UUID y `open_questions: []`.
- Caminos Ok (`refined`, `needs_clarification`, `awaiting_agents`, `conflict`, `blocked`) conservan `success: true`. AUT-135 / AUT-175 intactos.

## T4 — Vacunas, rebuild y oráculos

Oráculos de esta reanudación (MCP `run_check` + `sddia-qa`):

- `aut351_` `--lib`: 6 passed / 0 failed
- `aut335_` `--lib`: 8 passed / 0 failed
- `aut175_` `--lib`: 6 passed / 0 failed
- `envelope_phases_tests`: 9 passed / 0 failed
- `execute-process` `--lib`: 1377 passed / 0 failed / 1 ignored
- `aut336_` `--lib` sddia-qa: 11 passed / 0 failed
- `sddia-qa` `--lib`: 171 passed / 0 failed
- `verify-compiled-capsules --json`: `success: true`, `stale_count: 0`, `missing_count: 0`, `binary_count: 42`, `crate_count: 42`

Detalle en `oracle-green.log`.

`cargo build` debug/release vía MCP `run_check`: `CERBERO_DENY: executable not in whitelist`. Este agente no invocó cargo. El oráculo mecánico KA-TOR-01 de cápsulas compiladas sí corrió y cerró verde.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs` | D1, D3, D4, D8–D10 + vacunas refine |
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | D2, D4, D5 + vacunas DCC |
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | D6–D7 cápsula padre |
| `SddIA/engine/execute-process/src/engine/executor.rs` | D7 proyección findings al envelope padre |
| `docs/fixes/aut-351/oracle-red.log` | Ola 0 (conservado) |
| `docs/fixes/aut-351/oracle-green.log` | post-parche, evidencia de esta reanudación |
| `docs/fixes/aut-351/implementation.md` | este artefacto |
| `docs/fixes/aut-351/execution.md` | cierre de fases |
| lector `execution_status.rs` / genoma / `docs/todos/` | no tocados |

## Conservado

- flush executor/residual/detach AUT-335
- lector F1 AUT-336
- `normalize_dcc_execution_identity`; fail-soft DCC; `invoke_process_full`
- AUT-135 fases refine; AUT-175 inmutabilidad tracker
- cero backfill (`2c196db6…`, `e9cae919…` siguen `NOT_FOUND`)
- cero `docs/todos/`; cero genoma de proceso

## KA-TOR-01

`sddia-qa verify-compiled-capsules --json`: `success: true`; `stale_count: 0`. Rebuild `cargo` en esta aduana: denegado por Cerbero; no se declara rebuild ejecutado por Tekton.
