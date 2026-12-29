---
global: APTO
verdict: ok
checks:
  result: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  P7_SCOPE: APTO
  KA-TOR-01: APTO
branch: fix/aut-352
branch_name: fix/aut-352
feature_name: aut-352
process: bug-fix
persist_ref: docs/fixes/aut-352
tracker_ref: AUT-352
pbi_ref: AUT-352
execution_id: 43b68764-5bdc-41b0-9df3-3fd3ce78e126
agent: tekton
oracle_evidence_source: tekton_custody_oracle_green
blocking_findings: []
non_blocking_findings:
- BUGFIX_EXEC_AGENT_PROVIDER_INTERRUPTED
- MEMORY_ATOM_PROJECTION_INJECTED_FAULT_NON_BLOCKING
- EXEC_INDEX_ORPHAN_43B68764_PROCESS_NOT_ALIVE
- KALMA2_AGENT_RUNTIME_LATE_WRITE_POST_DCC_RACE_DOCUMENTED
validated_base_sha: aeddafa1b27624ede3bfa5e342165d8e829e3187
validated_head_sha: da4fe4241a4f857473c84dad6455ceb795f66665
validated_tree_sha: 1abd917b6f10844b4a21269bc34d7a7144d940d5
diff_digest: sha256:10f1be05b26499a72fa2c12b614ca77bbcf72595df1351317b3272004376e49c
---

# Validación — AUT-352 (Tekton pre-Argos)

## oracle_evidence

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `aut352_help_lists_resume_execution`; CLI `--help` lista `--resume-execution` |
| AC-2 | APTO | `aut352_resume_hydrates_execution_id_from_inputs_file` |
| AC-3 | APTO | `aut352_resume_inputs_file_requires_path`, `aut352_resume_missing_id_still_invalid`, `aut352_resume_flag_wins_over_file_id` |
| AC-4 | APTO | `aut352_provider_timeout_*`, `aut352_timeout_ledger_resumable` |
| AC-5 | APTO | `aut352_quota_stays_failed`, `aut352_ppr_timeout_keeps_fail_soft` |
| AC-6 | APTO | `oracle-green.log`; KA-TOR-01 invariante; regresión D10 |

## P7

Cero cambios en `SddIA/sddia-io`, `sddia-core`, `sddia-core-memory`, `lancedb-memory-adapter`. Cero handlers nuevos en `handlers/`. Cero dependencias nuevas en `execute-process/Cargo.toml`.