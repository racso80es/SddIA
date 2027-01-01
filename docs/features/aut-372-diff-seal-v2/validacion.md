---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  P7_SCOPE: APTO
  KA-TOR-01: APTO
  CONTRACTS_PARITY: APTO
branch: feat/aut-372-diff-seal-v2
branch_name: feat/aut-372-diff-seal-v2
feature_name: aut-372-diff-seal-v2
created: 2027-01-01
updated: 2027-01-01
process: feature
phase: Verificación
persist_ref: docs/features/aut-372-diff-seal-v2
tracker_ref: AUT-372
pbi_ref: AUT-372
execution_id: ba6cedb9-8c24-452f-8b42-421d74e25de1
agent: argos
norm_ref: features-documentation-pattern
evidence_source: prosthesis_subprocess
formal_evidence_detail: 'verify-process-integrity: OK'
git_manager_invoked: true
blocking_findings: []
non_blocking_findings:
- 'ORACLE_GREEN_CARGO_DIRECT: oracle-green.log declara vacunas con cargo directo; Argos re-ejecutó en vivo vía sddia-qa run-cargo-test y obtuvo verde en sw-cycle-persist --lib, filtros --lib de los módulos tocados y los 13 casos de tests/aut372_diff_seal_v2.rs.'
- 'RUN_CARGO_TEST_FLAG_LIMITS: sddia-qa run-cargo-test deniega --test; la suite de integración se re-verificó con filtros ac1_/ac2_/ac3_/ac4_/accept_pr_v2 (4+3+2+3+1 casos verdes en tests/aut372_diff_seal_v2.rs).'
- 'ORACLE_RED_LOG_ABSENT: persist_ref no contiene oracle-red.log de Ola 0; T0 figura done en plan.md y oracle-green.log documenta el paso a verde.'
- 'P7_LOC_COUNT_NOT_PRINTED: aut354_ac3_p7_line_budget pasó en vivo (total <= 109000) pero el oráculo no imprime el total; oracle-green.log declara 106634 / 109000.'
- 'EVOL_AUTO_SEAL_PENDING_DCC: gate-evolution --range reporta EVOL_MATERIAL_UNREGISTERED en 11 ficheros productivos; el registro de evolución corresponde al cierre DCC. Base origin/main en modo stale.'
- 'CI_REMOTE_SDDIA_DIFF_DIGEST_POST_PR: el job remoto sddia-diff-digest no tiene run_id en esta fase; spec §9 / plan §5 lo reservan a la compuerta post-PR. AC-4 pre-PR queda cerrado con ac4_* y verify-diff-digest local ok.'
- 'VERIFY_DIFF_DIGEST_EMPTY_CHECKED: verify-diff-digest --json --head 365cea5e --target-branch main devolvió ok:true, checked:[], skipped:[], errors:[]; el persist aún no tiene validacion.md en HEAD (artefacto de esta fase).'
- 'GIT_MANAGER_CAPSULE_NOT_IN_RUN_CHECK: la evidencia git de esta fase usa MCP git_status (git-manager status), repo-baseline-status, verify-diff-digest y el bloque Runtime evidence (git_manager_invoked: true).'
- 'WORKTREE_DIRTY_DOCS_DURING_VERIFICATION: porcelain muestra docs/audits/AUT-372.md, persist/_agent_handoff.md, persist/implementation.md y persist/execution.md (untracked); HEAD auditado 365cea5ebf1bf8721d81fa9ea3d91a086a6a024d.'
- 'DOCS_AUDITS_AUT372_PRESENT: docs/audits/AUT-372.md corresponde al artefacto automático llm-interaction-audit; el PBI se leyó del refine 2bb45f3d-f6a0-4187-ae85-6e4ffe8f84dc (item.md / item.refined.md).'
- 'ACCEPT_PR_RS_UNCHANGED: gate-evolution no lista accept_pr.rs; L-ACCEPT queda encapsulado en diff_seal::validate_for_accept_pr_merge, que ya es epoch-aware.'
oracle_evidence:
  AC-1: recompute_digest_excluding_validacion en V2Strict excluye validacion.json e incluye {persist}/validacion.md; ac1_v2_digest_excludes_json_includes_md_and_tamper_fails, ac1_v2_mixed_schema_fails_closed_digest_and_ci, ac1_v1_digest_pathspec_unchanged y ac1_v2_sibling_v1_seal_does_not_recouple_digest verdes en vivo
  AC-2: DCC capsule_diff_seal_validacion y reseal_validacion_for_branch sellan validacion.json vía seal_or_reseal_validacion_v2 (patch_state + clear_sealed_block + seal) sin mutar validacion.md; ac2_dcc_and_reseal_seal_validacion_json_preserve_narrative, ac2_reseal_v2_after_already_sealed y ac2_worktree_allows_dirty_validacion_json_in_v2 verdes; unit tests seal_validacion_v2::* verdes en sw-cycle-persist --lib
  AC-3: presented_anchors_in_validacion v2 usa Full + producer.execution_id / payload.diff_digest; presented_event_id_from_validacion v2 devuelve None; proof .SddIA/proofs/ sigue primario; ac3_orphan_merge_v2_without_yaml_uses_envelope_anchor y ac3_orphan_merge_proof_remains_primary verdes
  AC-4: verify_diff_seal_ci lista validacion.md o validacion.json; ac4_ci_verify_v1_v2_and_fails_on_md_tamper_or_mixed, ac4_ci_pair_incomplete_json_without_md_is_error_not_skip, ac4_lab_fixture_still_skipped y accept_pr_v2_uses_epoch_aware_seal_not_yaml verdes; verify-diff-digest local ok:true; workflow sddia-index-qa.yml conserva la invocación verify-diff-digest
  ORACLES: 'sddia-qa run-cargo-test: sw-cycle-persist --lib 84 passed, 0 failed, 1 ignored; execute-process --lib diff_seal 21 passed; delivery_close 79 passed; accept_pr 48 passed; tracker_pbi_meta 10 passed; pr_cycle_proofs 2 passed; qa_attestation 29 passed; cycle_persist 14 passed; aut354_ac3_p7_line_budget ok; sddia-qa --lib 187 passed; verify-contracts-parity ok=true checked_schemas=19 errors=[]; verify-compiled-capsules success=true binary_count=43 crate_count=43 stale_count=0 missing_count=0 profiles_checked=[release, debug]'
  P7_SCOPE: gate-evolution --range lista 11 ficheros productivos; 0 en SddIA/sddia-core/, 0 en SddIA/sddia-io/, 0 en execute-process/Cargo.toml, 0 en sw-cycle-persist/Cargo.toml, 0 en handlers/, 0 en .github/workflows/sddia-index-qa.yml; aut354_ac3_p7_line_budget ok en vivo
git_changes:
- SddIA/engine/execute-process/src/engine/cycle_persist/mod.rs
- SddIA/engine/execute-process/src/engine/delivery_close.rs
- SddIA/engine/execute-process/src/engine/diff_seal.rs
- SddIA/engine/execute-process/src/engine/pr_cycle_proofs.rs
- SddIA/engine/execute-process/src/engine/qa_attestation.rs
- SddIA/engine/execute-process/src/engine/tracker_pbi_meta.rs
- SddIA/engine/execute-process/tests/aut372_diff_seal_v2.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/fs_dual_store.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/lib.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/mod.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/seal_validacion_v2.rs
- docs/audits/AUT-372.md
- docs/features/aut-372-diff-seal-v2/
validated_base_sha: 2ada36a3340444f7fa7a725a5677cd3d512e71e7
validated_head_sha: 8aa4460997b6335b63727f409fc3062e2d675758
validated_tree_sha: 3a2ca7d00c8d7ac3b10955b09280955b50f967bc
diff_digest: sha256:a314810d72723b0baf2f9aa60f5c690133d0a25cb6c2cdb1792bda30d2630bc2
---

# Validación Argos — AUT-372 (`feat/aut-372-diff-seal-v2`)

## Dictamen

**`global: APTO` / `verdict: ok`** — Auditoría independiente de fase **Verificación** (`process: feature`, `execution_id: ba6cedb9-8c24-452f-8b42-421d74e25de1`, `persist_ref: docs/features/aut-372-diff-seal-v2`, `merge_base: 2ada36a3`, `HEAD: 365cea5e`).

La entrega habilita el sellado criptográfico v2 (PBI-4d, hallazgos `WZ-E3-01` y `WZ-E3-02`): en `V2Strict` el digest excluye `validacion.json` e incluye `{persist}/validacion.md`; DCC y reseal escriben `validacion.json` con `patch_state` + `seal` y convergen `sealed.payload_sha256 == integrity.state_sha256` sin mutar la narrativa; CI y `accept-pr` verifican sello epoch-aware; las anclas `orphan_merge` v2 no exigen YAML. Barrera P7: 0 cambios en `SddIA/sddia-core/`, 0 B en `SddIA/sddia-io/`, 0 handlers/deps nuevas.

## 1. Aduana Argos — Evidence Bridge + KM (R1/R2/R3)

| Check | Resultado | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copiado del bloque `Runtime evidence (machine)` (`schema: kalma2-agent-runtime-evidence/v1`, `source: prosthesis_subprocess`, `formal_execute_process: true`, `formal_evidence_detail: "verify-process-integrity: OK"`, `notes: handoff-git-apto`). Corroborado en vivo vía MCP `run_check`: `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copiado del bloque `Runtime evidence (machine)` (`git_manager_invoked: true`). Corroborado vía MCP `git_status` y `sddia-qa repo-baseline-status --json` (`branch: feat/aut-372-diff-seal-v2`, `head_full: 365cea5ebf1bf8721d81fa9ea3d91a086a6a024d`). `verify-diff-digest --json --head 365cea5e… --target-branch main` → `ok: true`, `merge_base: 2ada36a3340444f7fa7a725a5677cd3d512e71e7`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | `0` escrituras ilegítimas bajo `docs/todos/**` atribuibles a esta entrega: porcelain de `git_status` y `repo-baseline-status` sin rutas `docs/todos/`; `docs/todos/pending` vacío; `gate-evolution --range` sin ficheros KM. |

## 2. Matriz de Criterios de Aceptación (AC-1..AC-4)

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1** | **APTO** | `recompute_digest_excluding_validacion` bifurca por `detect_epoch`. En `V2Strict` excluye `{persist}/validacion.json` y `docs/{features,fixes,refactor,refactors}/**/validacion.json`, enumera `validacion.md` ajenos e incluye `{persist}/validacion.md`. `MixedSchemaVersion` falla cerrado. Tests `ac1_*` verdes en vivo. |
| **AC-2** | **APTO** | Helper `seal_or_reseal_validacion_v2` en `sw-cycle-persist`: `patch_state`, `clear_sealed_block` si hay `sealed`, `seal`, relectura `Full` con convergencia y `narrative_sha256` intacto. DCC commitea `{persist}/validacion.json` vía `skill_git_invoke`. Reseal v2 hace `git add` de `.json`. Tests `ac2_*` y `seal_validacion_v2::*` verdes. |
| **AC-3** | **APTO** | `presented_anchors_in_validacion` en `V2Strict` lee envelope `Full` y acepta `producer.execution_id` no vacío o `payload.diff_digest`. `presented_event_id_from_validacion` v2 devuelve `None`. Proof `pr-presented` sigue primario. Tests `ac3_orphan_merge_*` verdes. |
| **AC-4** | **APTO** | `list_persist_refs_with_validacion` reconoce `validacion.md` o `validacion.json`. CI v2 no omite persist por falta de YAML. Tamper de `validacion.md` y `PairIncomplete` van a `errors`. Job `sddia-diff-digest` conserva `sddia-qa verify-diff-digest --json --head --target-branch`. Tests `ac4_*` y `accept_pr_v2_*` verdes; `verify-diff-digest` local `ok: true`. |

## 3. Re-verificación independiente (Argos vía MCP `run_check`)

- `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`.
- `sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`.
- `sddia-qa verify-compiled-capsules --json` → `success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: ["release", "debug"]`.
- `sddia-qa verify-diff-digest --json --head 365cea5ebf1bf8721d81fa9ea3d91a086a6a024d --target-branch main` → `ok: true`, `merge_base: 2ada36a3340444f7fa7a725a5677cd3d512e71e7`.
- `sddia-qa run-cargo-test --json -- -p sw-cycle-persist --lib` → `exit_code: 0`, **84 passed; 0 failed; 1 ignored** (incluye `ops::seal_validacion_v2`).
- `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` → `exit_code: 0`, **1 passed**.
- Filtros `--lib`: `diff_seal` 21/21, `delivery_close` 79/79, `accept_pr` 48/48, `tracker_pbi_meta` 10/10, `pr_cycle_proofs` 2/2, `qa_attestation` 29/29, `cycle_persist` 14/14.
- Integración `tests/aut372_diff_seal_v2.rs` vía filtros `ac1_` / `ac2_` / `ac3_` / `ac4_` / `accept_pr_v2` (13 casos: 4+3+2+3+1) → todos `ok`.
- `sddia-qa run-cargo-test --json -- -p sddia-qa --lib` → **187 passed; 0 failed**.
- Lectura observacional P.X (solo lectura): `memory-store-status --json` (`table_count: 4`, `memory_atoms.lance: 644` filas; sin purga). `telemetry-rollup --date 2027-01-01 --json` materializó rollup diario.

## 4. Auditoría documental bajo `docs/features/aut-372-diff-seal-v2/`

- `objectives.md`, `clarify.md`, `spec.md`, `plan.md` (`T0..T6` en `done`), `implementation.md`, `execution.md` y `oracle-green.log` presentes y coherentes con AUT-372 (PBI-4d).
- PBI leído en `.SddIA/workspaces/refine-item/2bb45f3d-f6a0-4187-ae85-6e4ffe8f84dc/item.refined.md` (canal único AUT-372).
- Sello diff (`validated_tree_sha`, `diff_digest`): pendiente de la fase posterior de cierre DCC; esta validación registra `validated_base_sha` y `validated_head_sha` obtenidos de `verify-diff-digest`.

## 5. Hallazgos bloqueantes

Ninguno.

## 6. Hallazgos no bloqueantes

1. `ORACLE_GREEN_CARGO_DIRECT`: `oracle-green.log` registra vacunas con cargo directo; Argos re-verificó en vivo con `sddia-qa run-cargo-test`.
2. `RUN_CARGO_TEST_FLAG_LIMITS`: `run-cargo-test` deniega `--test`; la suite de integración se cubrió con filtros `ac1_`/`ac2_`/`ac3_`/`ac4_`/`accept_pr_v2`.
3. `ORACLE_RED_LOG_ABSENT`: no hay `oracle-red.log` en el persist_ref.
4. `P7_LOC_COUNT_NOT_PRINTED`: el oráculo P7 pasó sin imprimir el total; `oracle-green.log` declara `106634 / 109000`.
5. `EVOL_AUTO_SEAL_PENDING_DCC`: `gate-evolution --range` señala `EVOL_MATERIAL_UNREGISTERED` en 11 ficheros productivos (sello DCC).
6. `CI_REMOTE_SDDIA_DIFF_DIGEST_POST_PR`: el check remoto queda para post-PR; AC-4 pre-PR está verde en local.
7. `VERIFY_DIFF_DIGEST_EMPTY_CHECKED`: el persist aún no tiene `validacion.md` en HEAD.
8. `GIT_MANAGER_CAPSULE_NOT_IN_RUN_CHECK`: evidencia git por MCP `git_status` + runtime evidence.
9. `WORKTREE_DIRTY_DOCS_DURING_VERIFICATION`: 4 rutas documentales aparecen en porcelain durante la auditoría.
10. `DOCS_AUDITS_AUT372_PRESENT`: `docs/audits/AUT-372.md` es el artefacto `llm-interaction-audit`.
11. `ACCEPT_PR_RS_UNCHANGED`: L-ACCEPT encapsulado en `diff_seal::validate_for_accept_pr_merge`.