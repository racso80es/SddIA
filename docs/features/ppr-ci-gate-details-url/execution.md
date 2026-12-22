---
feature_name: ppr-ci-gate-details-url
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/ppr-ci-gate-details-url
persist_ref: docs/features/ppr-ci-gate-details-url
pbi_ref: AUT-331
document_id: AUT-331
tracker_ref: AUT-331
uuid: a8f3c21e-9d47-4b6a-8e15-2c70f4d91a63
execution_id: "b781e90d-fb29-418f-bff6-fe24a01029da"
norm_ref: features-documentation-pattern
agent: tekton
phase: Ejecución
verdict: relay-complete
status: executed
items_applied:
  - SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs
  - SddIA/engine/execute-process/src/engine/pull_request_review.rs
  - SddIA/engine/execute-process/src/engine/residual_runner.rs
  - SddIA/tools/sddia-qa/src/pr_ci_status.rs
  - docs/features/ppr-ci-gate-details-url/oracle-red.log
  - docs/features/ppr-ci-gate-details-url/oracle-green.log
  - docs/features/ppr-ci-gate-details-url/implementation.md
  - docs/features/ppr-ci-gate-details-url/execution.md
phases_closed:
  - T0-ola0-red-oracles
  - T1-checks-details-url
  - T2-ppr-pre-llm-gate
  - T3-f3-inherit-and-verify
phases_open: []
---

# Ejecución — AUT-331

| Fase | Estado | Nota |
|------|--------|------|
| T0-ola0-red-oracles | done | Tests `aut331_*` en rojo; `oracle-red.log` capturado antes del producto |
| T1-checks-details-url | done | `flatten_rollup_check` / `classify_rollup_checks`; filtros `aut331_` en verde |
| T2-ppr-pre-llm-gate | done | Peaje post-Preparación, halt 0 LLM, skip_lab y docs-only; handoff conserva call-site |
| T3-f3-inherit-and-verify | done | Suite `cargo test -p execute-process -p sddia-qa`, `RUSTFLAGS=-Dwarnings cargo check --lib`, release `-p`, sello cápsulas, KA-TOR-01 41/41; `oracle-green.log` |

## Baseline hermético (T0.1)

Evidencia vía `sddia-qa repo-baseline-status --json` al cierre del relay IDE.

| Ítem | Resultado |
|------|-----------|
| Rama / HEAD | `feat/ppr-ci-gate-details-url` (working tree con forja AUT-331) |
| Porcelain | fuentes + expediente feature + `docs/audits/AUT-331.md` |
| Raíz | sin `.events`, `orchestration`, `telemetry` ni `_lab` en el diff de producto |

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| Ola 0 `aut331_` | rojo inicial — `oracle-red.log` |
| `cargo test -p execute-process -p sddia-qa` | ok — execute-process lib 1404 passed; aut331_* y regresiones en verde |
| `RUSTFLAGS="-Dwarnings" cargo check --lib -p execute-process -p sddia-qa` | ok |
| Release `-p execute-process -p sddia-qa` | ok |
| `execute-process --seal-capsules` (`execute-process`, `sddia-qa`) | ok — 2 sealed |
| KA-TOR-01 | ok — 41/41, stale 0, missing 0, success true |
| `oracle-green.log` | materializado bajo `persist_ref` |

## Trazabilidad AC

| AC | Evidencia | Cierre |
|----|-----------|--------|
| AC-1 | `aut331_precheck_respects_lab_skip` + peaje post-prep | tests ok |
| AC-2 | `aut331_pre_llm_zero_invocations_on_failed` / `_on_pending` + halt | tests ok |
| AC-3 | `aut331_handoff_still_calls_assess_for_accept_merge` | tests ok |
| AC-4 | `aut331_flatten_*` + `aut331_pr_ci_status_inherits_details_url` | tests ok |
| AC-5 | regresiones `aut146_`/`aut284_`/`aut314_`/`aut292_` | tests ok |
| AC-6 | suite + KA-TOR-01 + sello + `oracle-green.log` | evidencia lista para Verificación |

`validacion.md` lo materializa Argos en Verificación / cierre documental.

## Nota desbloqueo Vía B (AUT-331 / AUT-281 / AUT-321)

En `phase_capsules.rs`, tests `t_auto_1_auto_seal_writes_and_commits_evolution_only` y `t_aut244_consecutive_evolution_write_single_commit`: `git config user.name` / `user.email` en worktree bajo `target/aut213-worktrees` y `target/aut244-worktrees` (aislado del árbol principal) antes de `capsule_evolution_write_before_digest`, para evitar `Author identity unknown` bajo `.env_clear()` del prosthesis MCP sin `HOME` ni `GIT_*`.

## Veredicto relay

Evidencia técnica T0–T3 cerrada; suite y KA-TOR-01 41/41 tras fix; reanudación `feature` para Verificación y entrega.