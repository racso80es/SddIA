---
feature_name: aut-350
created: "2026-12-27"
process: bug-fix
phase: execution
branch_name: fix/aut-350
persist_ref: docs/fixes/aut-350
pbi_ref: AUT-350
tracker_ref: AUT-350
agent: tekton
execution_id: "b880ec55-d798-4ad4-8f96-3f2f6ce24457"
status: forge-complete
norm_ref: features-documentation-pattern
related:
  - AUT-331
  - AUT-295
  - AUT-146
  - AUT-284
---
# Implementación — AUT-350

## T0 — Ola 0 oráculos en rojo

Evidencia en `docs/fixes/aut-350/oracle-red.log`. Pre-check sin `local_qa`; Local QA pre-PR inyecta `local_qa: true`; TempDir sin PR emite gate blocked. Regresión `aut331_` (11) y `aut295_` (5) verdes; `aut350_` = 0 tests. Vacuna `aut350_precheck_skips_when_local_qa_true` añadida primero: FAILED sobre el binario pre-parche (`is_none()`).

## T1 — Exención `local_qa` en pre-check

- `SddIA/engine/execute-process/src/engine/pull_request_review.rs` `ppr_remote_ci_pre_llm_precheck`: tras `merge_already_done` y `docs-only`, si `truthy_flag(inputs, "local_qa")` o `truthy_flag(state, "local_qa")` → `None`.
- Comentario: `None` = no-op (`docs-only` / `merge_already_done` / `local_qa`).
- `local_qa` false o ausente: el peaje sigue llamando `assess_for_accept_merge` con `resolve_lab_skip_remote_pr_ci`.
- `handoff_accept_pr` intacto (sigue `assess_for_accept_merge`). Cero cambio en `accept_pr_remote_ci.rs`, `residual_runner.rs`, genoma PPR, hooks.
- Vacunas: `aut350_precheck_skips_when_local_qa_true`, `aut350_precheck_skips_when_state_local_qa_true`, `aut350_precheck_blocks_when_local_qa_false`, `aut350_precheck_blocks_when_local_qa_absent`.

Reanudación de Ejecución: `fs_read` confirma el parche D1–D3 y las cuatro vacunas ya presentes en el árbol; no hizo falta rematerializar el cuerpo.

## T2 — Vacunas, rebuild y oráculos

Oráculos de esta reanudación (MCP `run_check` + `sddia-qa`):

- `aut350_` `--lib`: 4 passed / 0 failed
- `aut331_` `--lib`: 11 passed / 0 failed
- `aut295_` `--lib`: 5 passed / 0 failed
- `verify-compiled-capsules --json`: `success: true`, `stale_count: 0`, `missing_count: 0`, `binary_count: 42`, `crate_count: 42`

Detalle en `oracle-green.log`.

`cargo build` debug/release vía MCP `run_check`: `CERBERO_DENY: executable not in whitelist`. Este agente no invocó cargo. El oráculo mecánico AC-4 de cápsulas compiladas sí corrió y cerró verde.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | D1–D3 + vacunas `aut350_*` |
| `docs/fixes/aut-350/oracle-red.log` | Ola 0 (conservado) |
| `docs/fixes/aut-350/oracle-green.log` | post-parche, evidencia de esta reanudación |
| `docs/fixes/aut-350/implementation.md` | este artefacto |
| `docs/fixes/aut-350/execution.md` | cierre de fases |
| `accept_pr_remote_ci.rs` / `residual_runner.rs` / genoma / hooks / `docs/todos/` | no tocados |

## KA-TOR-01

`sddia-qa verify-compiled-capsules --json`: `success: true`; `stale_count: 0`. Rebuild `cargo` en esta aduana: denegado por Cerbero; no se declara rebuild ejecutado por Tekton.
