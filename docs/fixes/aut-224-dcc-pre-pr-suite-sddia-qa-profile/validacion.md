---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_RUN_DCC_PRE_PR_SUITE: APTO
  AC2_RESOLVE_SDDIA_QA_HOOK: APTO
  AC3_DELIVERY_CLOSE_TESTS: APTO
  AC4_KA_TOR_01: APTO
branch: fix/aut-224-dcc-pre-pr-suite-sddia-qa-profile
branch_name: fix/aut-224-dcc-pre-pr-suite-sddia-qa-profile
feature_name: aut-224-dcc-pre-pr-suite-sddia-qa-profile
created: 2026-12-12
process: bug-fix
phase: verification
persist_ref: docs/fixes/aut-224-dcc-pre-pr-suite-sddia-qa-profile
tracker_ref: AUT-224
document_id: PBI-FIX-DCC-PRE-PR-SUITE-SDDIA-QA-PROFILE
execution_id: 9a341cec-d878-43f2-af6e-e0ec740fd276
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: prosthesis_subprocess
blocking_findings: []
validated_base_sha: b94d337824642db3720fbeee8811ec12cff375c6
validated_head_sha: ac9ff8868670406b2eb57d5e7e5e789b6c8e4620
validated_tree_sha: f71cd07040af1b502bd6726c3a0bec90517684bd
diff_digest: sha256:122065363086aa46d04ec65d17084a70d928d584877bd3751136755f723eabd7
---

# Validación — AUT-224 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| branch_name | `fix/aut-224-dcc-pre-pr-suite-sddia-qa-profile` |
| execution_id | `9a341cec-d878-43f2-af6e-e0ec740fd276` |

**Síntesis:** Resolución shell de `sddia-qa` alineada con `compiled_capsules.profiles` (`release` → `debug`); sin hardcode `target/debug/sddia-qa` en suite DCC pre-PR. Oráculos Tekton en `execution.md`.

## checks

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `run-dcc-pre-pr-validation-suite.sh` → `hook_common.resolve_sddia_qa` + `cargo build --release` |
| AC-2 | **APTO** | `resolve_sddia_qa` sin `mtime`; oráculo aislado release aunque debug más nuevo |
| AC-3 | **APTO** | `cargo test -p execute-process --lib delivery_close::` — 52 passed |
| AC-4 | **APTO** | `verify-compiled-capsules --json` — `41/41`, `stale_count: 0` |