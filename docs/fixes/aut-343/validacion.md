---
global: APTO
verdict: ok
branch: fix/aut-343
branch_name: fix/aut-343
persist_ref: docs/fixes/aut-343
tracker_ref: AUT-343
pbi_ref: AUT-343
process: bug-fix
execution_id: bf72f7a4-0fd7-48b9-bb5d-5c3cc4c47388
validated_base_sha: 857d7cf2d9eaeb863ad81f2870a5effc11c79cce
validated_head_sha: 71cdb680479b51e24dea5ad07e041b2d8c633d5b
checks:
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  KA-TOR-01: APTO
blocking_findings: []
non_blocking_findings:
  - PROVIDER_USAGE_TEST_FAILS_ON_MAIN_BASELINE
  - BUG_FIX_ORCHESTRATOR_RESUME_TERMINAL_AFTER_AGENT_TIMEOUT
  - EXECUTE_PROCESS_LIB_SUITE_NOT_RERUN_FULL
---

# Validación — AUT-343

Veredicto local **APTO** (pre-PR). Evidencia en `oracle-green.log`. CI Argos pendiente de merge.