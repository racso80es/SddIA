---
feature_name: aut-158-sddia-process-guard
created: 2026-12-02
updated: 2026-12-02T19:10:00Z
process: feature
phase: Verificación
agent: tekton
agents: tekton,argos
branch: feat/aut-158-sddia-process-guard
branch_name: feat/aut-158-sddia-process-guard
persist_ref: docs/features/aut-158-sddia-process-guard
tracker_ref: AUT-158
document_id: PBI-CORE-HEARTBEAT-WATCHDOG
execution_id: dbb9dd9d-ce26-4cd7-aa48-774c534ced2f
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
phases_closed:
- ola0-red-oracles-and-hermetic-baseline
- contracts-events-process-heartbeat-fractured
- crate-ports-fakes-guard-core
- wire-execute-process-execution-guard
- integration-tests-resume-di-close
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-RENEW: APTO
  AC-STALL: APTO
  AC-EVENTS: APTO
  AC-RESUME: APTO
  AC-DI: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_EVOLUTION: APTO
  EDA_COVERAGE_PROCESS_EVENTS: APTO
  ORACLE_CARGO_SESSION: APTO
  VERIFY_CONTRACTS_PARITY_SESSION: APTO
oracle_evidence:
  cargo_test_sddia_process_guard_lib: 5 passed; 0 failed
  cargo_test_execute_process_execution_guard: 6 passed; 0 failed
  verify_contracts_parity: ok=true checked_schemas=12
  verify_compiled_capsules: binary_count=41 stale_count=0 missing_count=0
  audit_eda_coverage_orphan_count: 0
  oracle_green_log: docs/features/aut-158-sddia-process-guard/oracle-green.log
blocking_findings: []
non_blocking_findings:
- SINK_EDA_FANOUT_OPTIN
validated_base_sha: 4b95853a17984e84e49920041c5f9d66f01967ff
validated_head_sha: 9c79ebed595a6ee51cadca42c2ba3f3b13963338
validated_tree_sha: e702e35ad51ad241b2e0ca8bc9b57f85d94e57f2
diff_digest: sha256:d5b0aa6f2be83ba29a06698d9b19aed7f32fb0c7b95f2a7d089e1c9b2c1713f2
---

# Validación — aut-158-sddia-process-guard (`AUT-158`)

Remediación Tekton con oráculos locales materializados (`oracle-green.log`) antes de `delivery-close-cycle`. **Global: APTO**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-RENEW | APTO | `ac_renew_*` unit + integración `execution_guard` |
| AC-STALL | APTO | `ac_stall_*` + `stall.rs` |
| AC-EVENTS | APTO | schemas, defs MD, sink fake tests; `audit-eda-coverage` orphan 0 |
| AC-RESUME | APTO | `resumable: true`, workspace gate `.SddIA/workspaces/` |
| AC-DI | APTO | crate `sddia-process-guard` + adapters `execution_guard/` |

## Oráculos de sesión (Tekton)

Ver `oracle-green.log` y comprobaciones de esta sesión: tests focalizados verdes, `verify-contracts-parity` OK, paridad 41/41 sin stale.