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
branch: feat/aut-371-epoch-gates-v1-v2
branch_name: feat/aut-371-epoch-gates-v1-v2
feature_name: aut-371-epoch-gates-v1-v2
created: 2027-01-01
updated: 2027-01-01
process: feature
phase: Verificación
persist_ref: docs/features/aut-371-epoch-gates-v1-v2
tracker_ref: AUT-371
pbi_ref: AUT-371
execution_id: 657be651-7892-4adb-8ad4-a0c6f1f08cf8
agent: argos
norm_ref: features-documentation-pattern
evidence_source: prosthesis_subprocess
git_evidence_digest: 7bdc319f7523793e50761b84782264f4
formal_evidence_detail: 'verify-process-integrity: OK'
git_manager_invoked: true
blocking_findings: []
non_blocking_findings:
- 'ORACLE_GREEN_CARGO_DIRECT: oracle-green.log declara vacunas con cargo directo y marca BYPASS_PROVISIONAL_IDE frente al plan sddia-qa run-cargo-test; Argos re-ejecutó en vivo vía sddia-qa run-cargo-test y obtuvo verde en sw-cycle-persist --lib, filtros --lib de los módulos tocados y los 11 casos de tests/aut371_epoch_gates.rs.'
- 'RUN_CARGO_TEST_FLAG_LIMITS: sddia-qa run-cargo-test deniega --manifest-path y --test; la suite de integración se re-verificó con filtros ac1_/ac2_/ac3_ sin --lib (3+1+7 casos verdes en tests/aut371_epoch_gates.rs).'
- 'PARALLEL_LIB_FLAKE_LAB_SKIP: una corrida paralela de --lib apto_coherence falló aut176_* y pull_request_review falló aut147_handoff_infers_refactor_persist_and_records_restore; la re-ejecución serial (--test-threads=1) y una segunda corrida paralela de apto_coherence quedaron 26/26 y 37/37. Carrera de env lab-skip preexistente, no regresión V2Strict.'
- 'P7_LOC_COUNT_NOT_PRINTED: aut354_ac3_p7_line_budget pasó en vivo (total <= 109000) pero el oráculo no imprime el total; implementation.md declara 106240 / 109000.'
- 'EVOL_AUTO_SEAL_PENDING_DCC: gate-evolution --range reporta EVOL_MATERIAL_UNREGISTERED en 12 ficheros productivos; el registro de evolución corresponde al cierre DCC. Base origin/main en modo stale.'
- 'L_SEAL_VALIDACION_JSON_EXCLUDE_PBI4D: diff_seal.rs permanece inmutable; recompute_digest_excluding_validacion excluye validacion.md y no validacion.json, asimetria trazada a PBI-4d. En V2Strict, diff_digest ausente bloquea con diff_seal_v2_missing_seal.'
- 'GIT_MANAGER_CAPSULE_NOT_IN_RUN_CHECK: run_check denegó SddIA/target/release/git-manager (CERBERO_DENY); la evidencia git de esta fase usa MCP git_status (git-manager status), repo-baseline-status, verify-diff-digest y el bloque Runtime evidence (git_manager_invoked: true, digest 7bdc319f7523793e50761b84782264f4).'
- 'WORKTREE_DIRTY_DOCS_DURING_VERIFICATION: porcelain muestra 7 ficheros documentales modificados bajo persist_ref (clarify, execution, implementation, objectives, plan, spec, _agent_handoff); el HEAD auditado es a3af0144262406fa75795d595814ebe6689f4f7c.'
- 'TELEMETRY_ROLLUP_DATE_ABSENT: telemetry-rollup --date 2027-01-01 --json no encontró rollup diario; memory-store-status aggregate table_count=4, memory_atoms.lance=637 filas, sin purga.'
- 'DOCS_AUDITS_AUT371_PRESENT: docs/audits/AUT-371.md corresponde al artefacto automático llm-interaction-audit; no existe fichero PBI AUT-371 en el árbol.'
oracle_evidence:
  AC-1: validate_apto_coherence y validate_doc_closure_coherence invocan inspect_gate_epoch (detect_epoch + ReadMode::Full); ac1_apto_coherence_v2_valid_without_yaml_frontmatter, ac1_apto_coherence_v2_blocks_c2_c3_c5_and_trunk_gates y ac1_apto_coherence_v2_validacion_apto_without_execution_blocks verdes en vivo
  AC-2: ac2_fail_closed_four_integrity_errors_all_five_gates verde en vivo (MixedSchemaVersion, PairIncomplete, DerivedMismatch, StateIntegrityMismatch, NarrativeIntegrityMismatch, NotFound, InvalidRequest, Storage) en los cinco gates
  AC-3: 'ac3_parental_close_*, ac3_done_gate_v2_*, ac3_ppr_*, ac3_seal_v2_* y ac3_v1_readonly_regression_all_five_gates verdes; regresión --lib serial: apto_coherence 26/26, parental_close_gate 9/9, done_gate 15/15, pull_request_review 37/37, qa_attestation 29/29, cycle_persist 14/14'
  ORACLES: 'sddia-qa run-cargo-test: sw-cycle-persist --lib 79 passed, 0 failed, 1 ignored; aut354_ac3_p7_line_budget ok; verify-contracts-parity ok=true checked_schemas=19 errors=[]; verify-compiled-capsules success=true binary_count=43 crate_count=43 stale_count=0 missing_count=0 profiles_checked=[release, debug]'
  P7_SCOPE: gate-evolution --range lista 12 ficheros productivos; 0 en SddIA/sddia-core/, 0 en SddIA/sddia-io/, 0 en execute-process/Cargo.toml, 0 en sw-cycle-persist/Cargo.toml, 0 en diff_seal.rs, 0 en handlers/; aut354_ac3_p7_line_budget ok en vivo
git_changes:
- SddIA/engine/execute-process/src/engine/apto_coherence.rs
- SddIA/engine/execute-process/src/engine/cycle_persist/git_rev_resolver.rs
- SddIA/engine/execute-process/src/engine/cycle_persist/mod.rs
- SddIA/engine/execute-process/src/engine/cycle_persist/resolve.rs
- SddIA/engine/execute-process/src/engine/done_gate.rs
- SddIA/engine/execute-process/src/engine/parental_close_gate.rs
- SddIA/engine/execute-process/src/engine/pull_request_review.rs
- SddIA/engine/execute-process/src/engine/qa_attestation.rs
- SddIA/engine/execute-process/tests/aut371_epoch_gates.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/epoch_gates.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/mod.rs
- docs/audits/AUT-371.md
- docs/features/aut-371-epoch-gates-v1-v2/
validated_base_sha: 1d1a39f8798f4a03a9ee385494a9b6be44ac87cb
validated_head_sha: df5bf27acfe398b7dc7207ffc96e611d7a431aab
validated_tree_sha: 35cc1109b8c1da1d9a86b265572deb064a233744
diff_digest: sha256:c01738f6f650f83b6ddc2cc0756ed0ceb7ebd73765be76cb10eb1caac00c42ae
---

# Validación Argos — AUT-371 (`feat/aut-371-epoch-gates-v1-v2`)

## Dictamen

**`global: APTO` / `verdict: ok`** — Auditoría independiente de fase **Verificación** (`process: feature`, `execution_id: 657be651-7892-4adb-8ad4-a0c6f1f08cf8`, `persist_ref: docs/features/aut-371-epoch-gates-v1-v2`, `merge_base: 1d1a39f8`, `HEAD: a3af0144`).

La entrega implementa la regla binaria `V1ReadOnly` / `V2Strict` en los cinco gates de cierre (`apto_coherence`, `parental_close_gate`, `done_gate`, `pull_request_review`, `qa_attestation`). La detección de época pasa por `inspect_gate_epoch` → `detect_epoch`; en `V2Strict` los slots pareados se leen con `FsDualArtifactStore::read(ReadMode::Full)` y cualquier `MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch` o `StateIntegrityMismatch` bloquea fail-closed. La rama `V1ReadOnly` conserva el flujo histórico. Barrera P7: 0 cambios en `SddIA/sddia-core/`, 0 B en `SddIA/sddia-io/`, 0 handlers/deps nuevas.

## 1. Aduana Argos — Evidence Bridge + KM (R1/R2/R3)

| Check | Resultado | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copiado del bloque `Runtime evidence (machine)` (`schema: kalma2-agent-runtime-evidence/v1`, `source: prosthesis_subprocess`, `formal_execute_process: true`, `formal_evidence_detail: "verify-process-integrity: OK"`). Corroborado en vivo vía MCP `run_check`: `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copiado del bloque `Runtime evidence (machine)` (`git_manager_invoked: true`, `git_evidence_digest: "7bdc319f7523793e50761b84782264f4"`). Corroborado vía MCP `git_status` y `sddia-qa repo-baseline-status --json` (`branch: feat/aut-371-epoch-gates-v1-v2`, `head_short: a3af0144`). `verify-diff-digest --json` → `ok: true`, `merge_base: 1d1a39f8798f4a03a9ee385494a9b6be44ac87cb`, `head_sha: a3af0144262406fa75795d595814ebe6689f4f7c`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | `0` escrituras ilegítimas bajo `docs/todos/**` atribuibles a esta entrega: `docs/todos/pending` vacío; porcelain de `git_status` y `repo-baseline-status` sin rutas `docs/todos/`; `gate-evolution --range` sin ficheros KM. |

## 2. Matriz de Criterios de Aceptación (AC-1..AC-3)

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1** | **APTO** | `validate_apto_coherence` y `validate_doc_closure_coherence` parsean `PersistRef` e invocan `inspect_gate_epoch` antes del flujo v1. En `V2Strict` delegan en `evaluate_apto_coherence_v2` / `evaluate_doc_closure_v2` sobre snapshot `ReadMode::Full`, sin exigir frontmatter YAML en `validacion.md`. C2/C3/C5/troncales se evalúan sobre DTO v2. Tests `ac1_*` verdes en vivo. |
| **AC-2** | **APTO** | `inspect_gate_epoch` propaga `CycleArtifactStoreError` tipado. El test `ac2_fail_closed_four_integrity_errors_all_five_gates` cubre los cuatro modos normativos más narrativa/not_found/storage/invalid_request en apto_coherence, parental, done_gate (`pre_push_check` ya no degrada a `DoneGate::Git`), PPR y qa_attestation. |
| **AC-3** | **APTO** | `parental_close_gate` resuelve `.json` de `PAIRED_SLOTS`, evalúa AC v2 y `claims_success` desde `global_apto`. `done_gate` inspecciona época y falla cerrado en v2. `ppr_verdict_aprobado` y promote/triaje/handoff ignoran `state.verdict` en v2. Sello v2 vía `verify_diff_seal_epoch_aware`. Fixture `ac3_v1_readonly_regression_all_five_gates` verde. |

## 3. Re-verificación independiente (Argos vía MCP `run_check`)

- `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`.
- `sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`.
- `sddia-qa verify-compiled-capsules --json` → `success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: ["release", "debug"]`.
- `sddia-qa verify-diff-digest --json` → `ok: true`, `merge_base: 1d1a39f8798f4a03a9ee385494a9b6be44ac87cb`, `head_sha: a3af0144262406fa75795d595814ebe6689f4f7c`.
- `sddia-qa run-cargo-test --json -- -p sw-cycle-persist --lib` → `exit_code: 0`, **79 passed; 0 failed; 1 ignored** (incluye los 6 unit tests de `ops::epoch_gates`).
- `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` → `exit_code: 0`, **1 passed**.
- Filtros `--lib` seriales (`--test-threads=1`): `apto_coherence` 26/26, `parental_close_gate` 9/9, `done_gate` 15/15, `pull_request_review` 37/37, `qa_attestation` 29/29, `cycle_persist` 14/14.
- Integración `tests/aut371_epoch_gates.rs` vía filtros `ac1_` / `ac2_` / `ac3_` (11 casos: 3+1+7) → todos `ok`.
- `sddia-qa gate-entity-no-anemia --json --if-touched` → `ok: true`, `violation_count: 0`.
- `sddia-qa gate-allowlist-ratchet --json` → `ok: true`, `violations: []`.
- Lectura observacional P.X (solo lectura): `memory-store-status --json` (`table_count: 4`, `memory_atoms.lance: 637` filas; sin purga). `telemetry-rollup --date 2027-01-01 --json` no materializó rollup diario.

## 4. Auditoría documental bajo `docs/features/aut-371-epoch-gates-v1-v2/`

- `objectives.md`, `clarify.md`, `spec.md`, `plan.md` (`T0..T5` en `done`), `implementation.md`, `execution.md` y `oracle-green.log` presentes y coherentes con AUT-371 (PBI-4c).
- Sello diff (`validated_tree_sha`, `diff_digest`): pendiente de la fase posterior de cierre DCC; esta validación registra `validated_base_sha` y `validated_head_sha` obtenidos de `verify-diff-digest`.

## 5. Hallazgos bloqueantes

Ninguno.

## 6. Hallazgos no bloqueantes

1. `ORACLE_GREEN_CARGO_DIRECT`: `oracle-green.log` registra vacunas con cargo directo (`BYPASS_PROVISIONAL_IDE`); Argos re-verificó en vivo con `sddia-qa run-cargo-test`.
2. `RUN_CARGO_TEST_FLAG_LIMITS`: `run-cargo-test` deniega `--manifest-path` y `--test`; la suite de integración se cubrió con filtros `ac1_`/`ac2_`/`ac3_`.
3. `PARALLEL_LIB_FLAKE_LAB_SKIP`: una corrida paralela de `--lib` falló tests v1 (`aut176_*`, `aut147_*`); la re-ejecución serial quedó verde.
4. `P7_LOC_COUNT_NOT_PRINTED`: el oráculo P7 pasó sin imprimir el total; `implementation.md` declara `106240 / 109000`.
5. `EVOL_AUTO_SEAL_PENDING_DCC`: `gate-evolution --range` señala `EVOL_MATERIAL_UNREGISTERED` en 12 ficheros productivos (sello DCC).
6. `L_SEAL_VALIDACION_JSON_EXCLUDE_PBI4D`: exclusión de `validacion.json` en el digest queda para PBI-4d; v2 sin sello falla cerrado.
7. `GIT_MANAGER_CAPSULE_NOT_IN_RUN_CHECK`: `run_check` no admite la cápsula `git-manager`; evidencia git por MCP `git_status` + runtime evidence.
8. `WORKTREE_DIRTY_DOCS_DURING_VERIFICATION`: 7 documentos del persist_ref aparecen modificados en porcelain durante la auditoría.
9. `TELEMETRY_ROLLUP_DATE_ABSENT`: no hay rollup diario para `2027-01-01`.
10. `DOCS_AUDITS_AUT371_PRESENT`: `docs/audits/AUT-371.md` es el artefacto `llm-interaction-audit`.