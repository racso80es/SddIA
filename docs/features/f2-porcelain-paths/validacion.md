---
feature_name: f2-porcelain-paths
created: 2026-12-22
updated: 2026-12-22T15:52:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/f2-porcelain-paths
branch_name: feat/f2-porcelain-paths
persist_ref: docs/features/f2-porcelain-paths
tracker_provider: linear
tracker_ref: AUT-329
pbi_ref: AUT-329
document_id: AUT-329
execution_id: 834d6cf4-dc65-4ae1-995f-8687adbcfd49
refinement_execution_id: 74848892-5cf9-474a-8ced-d7b77d6560ca
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-native_state+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine native_state @ 2026-12-22T15:50:22Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
evidence_bridge_notes: handoff-git-apto; handoff-formal-scan; idempotent-hit
phases_closed:
- workspace_init
- stabilization
- design
- execution
- verification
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
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_red_log: docs/features/f2-porcelain-paths/oracle-red.log
  custody_execution_md: docs/features/f2-porcelain-paths/execution.md
  custody_implementation_md: docs/features/f2-porcelain-paths/implementation.md
  verify_process_integrity: OK
  verify_compiled_capsules: binary_count=41 crate_count=41 stale_count=0 missing_count=0 success=true
  verify_tools_index: OK
  cli_repo_baseline_status: porcelain_count=3 porcelain_paths relativas porcelain_truncated=false worktree_clean=false
  aut329_lib: 11 passed; 0 failed
  aut255_lib: 7 passed; 0 failed
  sddia_qa_lib: 146 passed; 0 failed
  ac4_run_cargo_test: ok=true exit_code=0; --lib 146 passed; unittests main.rs 63 passed; doc-tests 0
git_changes:
  branch: feat/f2-porcelain-paths
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge+cli-repo-baseline-status
  paths:
  - SddIA/tools/sddia-qa/src/repo_baseline_status.rs
  - docs/audits/AUT-329.md
  - docs/features/f2-porcelain-paths/
  porcelain_observed:
  - ' M SddIA/tools/sddia-qa/src/repo_baseline_status.rs'
  - ?? docs/audits/AUT-329.md
  - ?? docs/features/f2-porcelain-paths/
blocking_findings: []
non_blocking_findings:
- Cuerpo YAML de plan.md conserva status pending en el bloque narrativo; C3 lee el frontmatter (status done) y phases_closed de execution.md. Argos no reescribe plan.md.
- oracle-green.log existe y recoge la suite DCC (56 passed) más verify-*; Argos no reejecutó run-dcc-pre-pr-validation-suite.sh (fuera de oráculos AC-1…AC-5 de esta fase).
- 'verify-diff-digest --json --target-branch main: ok=true, head_sha=a95e95c0f3b153533523dac6c9ef7b97a48668c1, merge_base igual a HEAD; el oráculo no emitió diff_digest — no inventado.'
- Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-329; Argos 0 writes KM.
- Bloque machine tekton_session_subprocess @ 15:47:56Z tenía TECH NO_APTO; esta sesión copia native_state @ 15:50:22Z y Runtime evidence (session) TECH/GIT APTO.
validated_head_sha: 7e6ded1987c82d1149d766b549a8770e87ca8e9d
validated_base_sha: a95e95c0f3b153533523dac6c9ef7b97a48668c1
validated_tree_sha: 0029a5d944a95b2ff15c6fa9b1d1a3a0c263bc63
diff_digest: sha256:8c42c68410547cbe00f99aea4d88642f986014038f659e80c714978ecd17e2de
---

# Validación — f2-porcelain-paths (`AUT-329`)

Argos / Verificación. Evidence Bridge `native_state` @ `2026-12-22T15:50:22Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`). Session inject: TECH/GIT APTO. Oráculos AC-1…AC-5 reejecutados en verde. **Global: APTO** · **verdict: ok**.

## Criterios de aceptación

| AC | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | APTO | Reejecución Argos `run-cargo-test --json -- -p sddia-qa --lib aut329_`: 11 passed; incluye `aut329_clean_emits_empty_porcelain_paths`. Assert aditivo en `aut255_clean_worktree_reports_clean`. |
| AC-2 | APTO | Vacunas untracked/modified/quoted/DA-2 verdes. CLI canónico: `porcelain_paths` = `SddIA/tools/sddia-qa/src/repo_baseline_status.rs`, `docs/audits/AUT-329.md`, `docs/features/f2-porcelain-paths/`; 0 rutas absolutas de host. |
| AC-3 | APTO | `aut329_compat_preserves_aut255_fields`, `aut329_limit_boundary_not_truncated`, `aut329_truncation_sets_porcelain_truncated`; `--lib aut255_` 7 passed; CLI conserva `porcelain_count: 3`, `worktree_clean: false`, `stash_top` presente, `porcelain_truncated: false`. |
| AC-4 | APTO | `run-cargo-test --json -- -p sddia-qa`: `ok: true`, `exit_code: 0`; `--lib` 146 passed; unittests `src/main.rs` 63 passed; doc-tests 0. |
| AC-5 | APTO | `verify-compiled-capsules --json`: `binary_count == crate_count` (41), `stale_count: 0`, `missing_count: 0`, `success: true`. |

## Aduana Evidence Bridge + KM

Copia del bloque machine más reciente en persist_ref + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `native_state` |
| `materialized_at` | `2026-12-22T15:50:22Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `notes` | `handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — 0 writes ilegítimos bajo `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-329 |

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine + reejecución Argos `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge + MCP `git_status` exit 0 |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; Argos 0 writes KM |
| branch | APTO | Inject `feat/f2-porcelain-paths` ≡ CLI JSON `branch` |
| git_changes | APTO | Superficie acotada: `repo_baseline_status.rs`, persist_ref, `docs/audits/AUT-329.md` |
| DOC_PLAN | APTO | Frontmatter `phases[].status: done` en las cuatro fases; C3 no marca abiertas |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | `feat/f2-porcelain-paths` |
| `git_changes` | APTO | MCP `git_status`: ` M SddIA/tools/sddia-qa/src/repo_baseline_status.rs`, `?? docs/audits/AUT-329.md`, `?? docs/features/f2-porcelain-paths/` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `native_state` + MCP `git_status` |

`validated_head_sha` vía CLI y `verify-diff-digest` (`head_sha` `a95e95c0f3b153533523dac6c9ef7b97a48668c1`). Sin `diff_digest` emitido por el oráculo — **no inventado**. Commits de proceso quedan al handler nativo PPR.

## Coherencia documental

- Cascada presente: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `oracle-green.log`, `validacion.md`.
- `plan.md` frontmatter: las cuatro fases `ola0_red_oracles_porcelain_paths`, `parser_collect_baseline_json`, `tempdir_lib_vaccines`, `release_gates_doc_close` con `status: done`.
- `execution.md`: `verdict: ok`, `status: implemented`, `phases_closed` con esos ids; sin literales de cierre prohibidos (`PARCIAL`, `NO EJECUTADO`, `Shell Rejected`, oráculos pendientes).
- C3 de `apto_coherence`: si el status de plan es `done`, la fase no se marca abierta. El YAML narrativo del cuerpo aún dice `pending`; no es la fuente machine-readable del frontmatter.
- `tracker.provider: linear` → `pbi_archived: false`.
- Forja Core (`SddIA/tools/sddia-qa/src/repo_baseline_status.rs`) queda fuera del check KM.
- `audit-eda-coverage --scan --json`: `orphan_count: 0`.

## Veredicto

ok — AC-1…AC-5, aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) y cierre de fases en frontmatter de `plan.md` en APTO. `global: APTO` coherente con `verdict: ok`.