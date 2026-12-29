---
feature_name: aut-354
created: "2026-12-29"
updated: "2026-12-29T22:20:00Z"
process: refactorization
phase: Verificación
agent: argos
agents: argos
branch: refactor/aut-354
branch_name: refactor/aut-354
persist_ref: docs/refactors/aut-354
tracker_provider: linear
tracker_ref: AUT-354
pbi_ref: AUT-354
norm_ref: features-documentation-pattern
global: APTO
verdict: pass
approval_status: apto
delivery_state: ready
pbi_archived: false
git_manager_invoked: true
git_evidence_source: argos-live-verification-post-patch
formal_execute_process: true
formal_evidence_detail: "Argos post-patch verification on 777ca912: aut354 12/12 passed (-Dwarnings), KA-TOR-01 42/42 stale=0, sddia-io 0 B, PR #676 CI 10/10 green"
git_evidence_digest: bc730490122e264d7d3ed2c567cf7683
checks:
  result: APTO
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
  DOC_ORACLE_RED_FILE: APTO
  KA_TOR_01: APTO
oracle_evidence: docs/refactors/aut-354/oracle-green.log
non_blocking_findings:
  - "P7 AC-3 excluye el directorio tests/ del crate execute-process (mismo recorte fijado en Ola 0)."
blocking_findings: []
execution_id: b07cd326-51ca-4132-95ce-1410c0e09da0
validated_base_sha: ee3675d01c4c91105fa22666a6edf24e2f882e4d
validated_head_sha: 777ca912eda95e6797cb8f2a4235bc8f91e5f6ec
validated_tree_sha: bd12581ef5d6e82a37faa78e200ed7391671ad9e
diff_digest: "sha256:c1b85da1b141c050430c1829b5017b0c4e2cce451aee3b39ce783c8fa0ba50ed"
---

# Validación — aut-354 (`AUT-354`)

Verificación fresca ejecutada por **Argos** sobre `refactor/aut-354 @ 777ca912eda95e6797cb8f2a4235bc8f91e5f6ec` tras los parches de Tekton, cerrando `KZ-PRM-06` y custodiando la evidencia empírica completa en `docs/refactors/aut-354/oracle-green.log`:

- **AC-1 (`APTO`):** `aut354_ac1_retired_shortcuts` en verde (`0` coincidencias `invoke_git_manager` bajo `SddIA/engine/`, `0` `resolve_capsule_native` en `telegram_fallback.rs`).
- **AC-2 (`APTO`):** oráculos post-parche custodiados en `docs/refactors/aut-354/oracle-green.log` (`12/12` `aut354*` en verde con `RUSTFLAGS="-Dwarnings"`): `aut354_unwrap_git_manager_preserves_offline_and_errors`, `aut354_telegram_facade_success_and_failure`, `aut354_telegram_missing_capsule_fail_soft`, `aut354_ac2_oos_telegram_invoke_tool_capsule_json_intact`, `aut354_git_manager_fallback_double_spawn`, `aut354_git_manager_fallback_markers_detected`, `aut354_rbac_allows_git_manager_with_source_control`, `aut354_rbac_denies_git_manager_without_source_control`, `aut354_empty_policies_skip_capsule_rbac_gate`, `aut354_finalize_includes_toll_on_stub`.
- **AC-3 (`APTO`):** `SddIA/sddia-io` con `0 B` de diff (`origin/main..HEAD`), `aut354_ac3_p7_line_budget` en verde, `0` nuevos handlers ni dependencias.
- **AC-4 (`APTO`):** compilación y tests con `RUSTFLAGS="-Dwarnings"` en verde (`10/10` checks CI de PR `#676` en `SUCCESS`).
- **AC-5 (`APTO`):** `verify-compiled-capsules --json` (`KA-TOR-01`) en verde (`success: true`, `42/42`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: [release, debug]`).
