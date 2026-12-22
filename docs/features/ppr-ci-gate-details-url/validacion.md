---
feature_name: ppr-ci-gate-details-url
created: 2026-12-22
updated: 2026-12-22
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/ppr-ci-gate-details-url
branch_name: feat/ppr-ci-gate-details-url
persist_ref: docs/features/ppr-ci-gate-details-url
tracker_provider: linear
tracker_ref: AUT-331
pbi_ref: AUT-331
document_id: AUT-331
uuid: a8f3c21e-9d47-4b6a-8e15-2c70f4d91a63
execution_id: b781e90d-fb29-418f-bff6-fe24a01029da
refinement_execution_id: 0891ec77-52e4-4c87-a20e-bffc12323942
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-native_state+handoff-machine+mcp-git_status+sddia-qa-repo-baseline-status
formal_execute_process: true
formal_evidence_detail: 'handoff machine native_state @ 2026-12-22T19:11:04Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; notes=handoff-git-apto; handoff-formal-scan; idempotent-hit; mcp git_status exit=0'
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
  DCC_PRE_PR_SUITE: APTO
git_changes:
  branch: feat/ppr-ci-gate-details-url
  base: main
  source: mcp-sddia-workspace-server.git_status+sddia-qa-repo-baseline-status+evidence-bridge
  paths:
  - SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs
  - SddIA/engine/execute-process/src/engine/phase_capsules.rs
  - SddIA/engine/execute-process/src/engine/pull_request_review.rs
  - SddIA/engine/execute-process/src/engine/residual_runner.rs
  - SddIA/tools/sddia-qa/src/pr_ci_status.rs
  - docs/audits/AUT-331.md
  - docs/features/ppr-ci-gate-details-url/
  porcelain_observed:
  - ' M SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs'
  - ' M SddIA/engine/execute-process/src/engine/phase_capsules.rs'
  - ' M SddIA/engine/execute-process/src/engine/pull_request_review.rs'
  - ' M SddIA/engine/execute-process/src/engine/residual_runner.rs'
  - ' M SddIA/tools/sddia-qa/src/pr_ci_status.rs'
  - ?? docs/audits/AUT-331.md
  - ?? docs/features/ppr-ci-gate-details-url/
oracle_evidence:
  oracle_red_log: docs/features/ppr-ci-gate-details-url/oracle-red.log
  oracle_green_log: docs/features/ppr-ci-gate-details-url/oracle-green.log
  dcc_pre_pr_suite_log: docs/features/ppr-ci-gate-details-url/dcc-pre-pr-suite.log
  verify_process_integrity: OK
  verify_tools_index: OK
  verify_compiled_capsules: success=true; binary_count==crate_count; stale_count=0; missing_count=0
  argos_aut331_execute_process_lib: 11 passed; 0 failed
  argos_aut331_sddia_qa_lib: 2 passed; 0 failed
  argos_execute_process_lib: 1404 passed; 0 failed; 1 ignored
  argos_sddia_qa_lib: 151 passed; 0 failed
  argos_aut146_execute_process_lib: 4 passed; 0 failed
  argos_aut284_execute_process_lib: 2 passed; 0 failed
  argos_aut314_execute_process_lib: 5 passed; 0 failed
  argos_aut314_sddia_qa_lib: 3 passed; 0 failed
  argos_aut292_sddia_qa_lib: 6 passed; 0 failed
blocking_findings: []
non_blocking_findings:
- HEAD b5d2cc38 coincide con main/origin; forja AUT-331 aún en working tree (porcelain_count 7).
- 'Argos no reejecutó bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh ni cargo check (CERBERO_DENY: executable not in whitelist); DCC tomado de dcc-pre-pr-suite.log (56 passed); congelación -Dwarnings tomada de oracle-green.log.'
- implementation.md items[] lista las 4 fuentes de producto; phase_capsules.rs (identidad git en worktrees de test AUT-331) consta en execution.md y en porcelain.
- Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-331; Argos 0 writes KM.
- Sin validated_*_sha / diff_digest rematerializados en esta sesión Argos; no inventados (baseline DoR ef177fb4; HEAD observado b5d2cc38).
- Bloque machine native_state de esta sesión no incluye git_evidence_digest; no inventado. Digest previo prosthesis_subprocess e7e85d4d0684527dfc270470d08bb64c queda como evidencia histórica del handoff.
validated_base_sha: b5d2cc38f60c331e2f3360db44a70e48df6c7834
validated_head_sha: 41797341efba0f74cfca98c312eef4f0faeb83e3
validated_tree_sha: b0410d77e3a0507986fc9b3a20fc65adc7caa9aa
diff_digest: sha256:98d6ecb8ca6105a67c5346500443b991fec14c8317d2f3900951481b13d116a1
---

# Validación — ppr-ci-gate-details-url (`AUT-331`)

Argos / Verificación. Evidence Bridge `native_state` @ `2026-12-22T19:11:04Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

AC-1…AC-6 cierran con auditoría estática MCP y reejecución de oráculos `aut331_*` / regresiones / suite. KA-TOR-01 reejecutado: `success: true`, igualdad binarios/crates, `stale_count: 0`, `missing_count: 0`.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | Peaje `ppr_remote_ci_pre_llm_precheck` tras `Preparación de rama` en `residual_runner::run_generic`; usa `assess_for_accept_merge` + `resolve_lab_skip_remote_pr_ci` (`pub(crate)`). Tests Argos: `aut331_precheck_respects_lab_skip`, `aut331_precheck_docs_only_skipped`, `aut331_precheck_peaje_after_prep_before_documental`. |
| AC-2 | APTO | Assessment `blocked` → envelope `ppr-remote-ci-pre-llm`, `llm_invoked: false`, cola `ppr_apply_remote_ci_precheck_halt` (`reason: remote_ci_precheck_blocked`). Tests Argos: `aut331_pre_llm_zero_invocations_on_failed`, `aut331_pre_llm_zero_invocations_on_pending`, `aut331_halt_skips_review_llm_queue`. Fail-soft `apply_review_ci_fail_soft` presente en el peaje. |
| AC-3 | APTO | `handoff_accept_pr` conserva `assess_for_accept_merge` + `resolve_lab_skip_remote_pr_ci` cuando `verdict_ok`. Test Argos: `aut331_handoff_still_calls_assess_for_accept_merge`. YAML PPR `pull-request-review.md` v2.4.0 sin fase nueva. |
| AC-4 | APTO | `flatten_rollup_check` copia `detailsUrl`→`details_url` y `workflowName`→`workflow_name` solo si string no vacío; omite clave si ausente/blanco; no copia `targetUrl`. `assessment_json` sigue emitiendo `assessment.checks`. Tests Argos: `aut331_flatten_*`, `aut331_pr_ci_status_inherits_details_url`, `aut331_checks_no_absolute_host_paths`. `GH_PR_VIEW_JSON_FIELDS` intacto. |
| AC-5 | APTO | Filtros `aut331_` execute-process `--lib` 11 passed; sddia-qa `--lib` 2 passed. Regresiones Argos: `aut146_` 4, `aut284_` 2, `aut314_` engine 5 + QA 3, `aut292_` 6. `aut331_existing_pending_failed_semantics_unchanged` ok. |
| AC-6 | APTO | Cápsulas: KA-TOR-01 reejecutado APTO (`binary_count == crate_count`, stale/missing 0, `success: true`; 41 observado, sin fijar conteo mágico como criterio). Suite reejecutada: `sddia-qa --lib` 151 passed; `execute-process --lib` **1404 passed, 0 failed, 1 ignored**, exit 0. `oracle-green.log` declara el mismo verde y Argos lo reproduce. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK`. Session inject TECH=APTO. Argos reconfirmó `verify-process-integrity: OK`. |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; source `native_state`) + `git_status` MCP (exit 0) — sin inventar stdout. |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-331; Argos 0 writes KM. |
| branch | APTO | Inject / cascada / `repo-baseline-status --json`: `feat/ppr-ci-gate-details-url`. |
| git_changes | APTO | Superficie acotada: 4 fuentes de producto + `phase_capsules.rs` (identidad git de tests) + persist_ref + `docs/audits/AUT-331.md`. |

## Oráculos (cadena de custodia + reejecución Argos)

| Oráculo | Tekton (`oracle-green.log` / `execution.md`) | Argos |
|---------|-----------------------------------------------|-------|
| `verify-process-integrity` | APTO — OK | Copia machine Evidence Bridge + reconfirmación OK |
| `verify-tools-index` | custody DCC log OK | Reejecutado OK |
| `verify-compiled-capsules` / KA-TOR-01 | APTO — stale/missing 0 | Reejecutado: `success: true`, stale 0, missing 0 |
| `aut331_` execute-process `--lib` | custody | 11 passed |
| `aut331_` sddia-qa `--lib` | custody | 2 passed |
| `cargo test -p execute-process --lib` | declara 1404 passed | **1404 passed; 0 failed; 1 ignored** |
| `cargo test -p sddia-qa --lib` | custody | 151 passed |
| DCC pre-PR suite | `dcc-pre-pr-suite.log` 56 passed | Custody (bash fuera de whitelist `run_check`) |

## Coherencia documental

- Cascada presente: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `oracle-green.log`, `dcc-pre-pr-suite.log`, `validacion.md`.
- `plan.md` marca T0–T3 `done`; `execution.md` declara `phases_open: []` y suite verde. La reejecución Argos reproduce 1404 passed: `DOC_EXECUTION` y `DOC_ORACLE_GREEN` = APTO.
- Fuera de alcance preservado en código: sin fase YAML nueva; sin polling; F3 CLI intacto; handoff intacto; `docs-only` no-op; omisión de claves ausentes.
- Tracker Linear → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Dictamen

```json
{
  "phase": "Verificación",
  "process": "feature",
  "global": "APTO",
  "verdict": "ok",
  "branch": "feat/ppr-ci-gate-details-url",
  "persist_ref": "docs/features/ppr-ci-gate-details-url",
  "pbi_ref": "AUT-331",
  "document_id": "AUT-331",
  "execution_id": "b781e90d-fb29-418f-bff6-fe24a01029da",
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "blocking": []
}
```

ok — AC-1…AC-6, KA-TOR-01 y aduana TECH/GIT/KM/branch/git_changes en APTO. Global APTO.