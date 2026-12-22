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
status: implemented
items:
  - id: T1-checks-details-url
    path: SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs
    change: flatten_rollup_check y classify_rollup_checks; omisión de claves ausentes
  - id: T2-ppr-pre-llm-gate
    path: SddIA/engine/execute-process/src/engine/pull_request_review.rs
    change: pre-check pre-LLM, skip_lab compartido, handoff intacto
  - id: T2-halt-cola
    path: SddIA/engine/execute-process/src/engine/residual_runner.rs
    change: peaje post-Preparación y halt PPR-específico
  - id: T3-f3-inherit
    path: SddIA/tools/sddia-qa/src/pr_ci_status.rs
    change: tests aut331_ de herencia checks[]; CLI intacto
---

# Implementation — AUT-331 ppr-ci-gate-details-url

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs` | `flatten_rollup_check` copia `detailsUrl`→`details_url` y `workflowName`→`workflow_name` solo si el string es no vacío; omite la clave si falta, es null o está en blanco; no copia `targetUrl`. `classify_rollup_checks` conserva pending/failed sobre status/conclusion del ítem crudo. `GH_PR_VIEW_JSON_FIELDS` sin cambios. Tests `aut331_flatten_*` y `aut331_existing_pending_failed_semantics_unchanged`. |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | `resolve_lab_skip_remote_pr_ci` elevado a `pub(crate)`. Peaje `ppr_remote_ci_pre_llm_precheck`: no-op en `docs-only` y `merge_already_done`; si no, `assess_for_accept_merge` con el mismo skip de laboratorio. Envelope `ppr-remote-ci-pre-llm`. `handoff_accept_pr` conserva assessment cuando `verdict_ok`. Tests `aut331_precheck_*`, `aut331_pre_llm_*`, `aut331_handoff_still_calls_assess_for_accept_merge`. |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | Tras la fase `Preparación de rama` de `pull-request-review`, se invoca el peaje. Si el report queda `blocked`, `ppr_apply_remote_ci_precheck_halt` marca el resto de la cola `skipped` con `reason: remote_ci_precheck_blocked`. El predicado AUT-150 de `accept-pr` no se reutiliza. Tests `aut331_precheck_peaje_after_prep_before_documental` y `aut331_halt_skips_review_llm_queue`. |
| `SddIA/tools/sddia-qa/src/pr_ci_status.rs` | `assessment_json` sigue emitiendo `assessment.checks`. Tests `aut331_pr_ci_status_inherits_details_url` y `aut331_checks_no_absolute_host_paths`. Sin cambio de flags CLI. |

## Contrato

- Inserción pre-LLM: peaje de runtime tras Preparación de rama y antes de Triaje documental; 0 fases nuevas en el YAML del proceso.
- `failed` / `pending` / resto `blocked` fail-closed: 0 LLM de revisión; cola skipped; `delivery_state: failed`.
- `skip_lab`: assessment unblocked; el peaje se registra y la cola LLM continúa.
- `docs-only`: el pre-check no corre.
- Handoff en CI verde: vuelve a evaluar `assess_for_accept_merge` + `resolve_lab_skip_remote_pr_ci`.
- `checks[]`: `name`/`status`/`conclusion` intactos; claves aditivas omitidas si ausentes (nunca `null`).
- F3 hereda `checks[]` ya enriquecidos.

## Fuera de alcance (respetado)

Sin nueva fase YAML; sin polling; sin REST/SDK; sin relajar merge de `accept-pr`; sin gate CI nuevo en `docs-only`; sin `docs/todos/`; sin rutas absolutas de host en JSON de checks.
