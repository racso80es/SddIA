---
feature_name: aut341-sddia-run-invoke-dispatch
created: 2026-12-25
process: refactorization
phase: Verificacion
agent: argos
branch: refactor/aut341-sddia-run-invoke-dispatch
branch_name: refactor/aut341-sddia-run-invoke-dispatch
persist_ref: docs/refactors/aut341-sddia-run-invoke-dispatch
tracker_ref: AUT-341
pbi_ref: AUT-341
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-RUN-ROUTING
execution_id: 44646ba9-19b9-4536-af28-e11e74f70d3c
refinement_execution_id: 1a8b033b-093a-4c00-8238-9e67a7d6c11c
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
pbi_archived: false
AC-1: APTO
AC-2: APTO
AC-3: APTO
AC-4: APTO
AC-5: APTO
oracle_evidence: docs/refactors/aut341-sddia-run-invoke-dispatch/oracle-green.log
checks:
- id: AC-1
  name: AC-1
  result: APTO
- id: AC-2
  name: AC-2
  result: APTO
- id: AC-3
  name: AC-3
  result: APTO
- id: AC-4
  name: AC-4
  result: APTO
- id: AC-5
  name: AC-5
  result: APTO
- id: gate_no_env_bypass
  name: gate_no_env_bypass
  result: APTO
- id: ka_tor_01
  name: ka_tor_01
  result: APTO
git_changes:
- sddia-run.sh
- SddIA/scripts/common/sddia_shell_lib.sh
- SddIA/engine/execute-process/src/main.rs
- SddIA/engine/execute-process/src/engine/sddia_run_wrapper_tests.rs
- docs/audits/AUT-341.md
- docs/refactors/aut341-sddia-run-invoke-dispatch/
blocking_findings: []
non_blocking_findings:
- sddia-invoke emite THERMODYNAMIC-TOLL-EMERGENCY aduana ports not installed
- cargo test --lib con SDDIA_LLM_ACTIVE_PROVIDER=cursor contamina aut293 roundtrip
validated_base_sha: 0573b26d108d86417eb0113202a2c4dc55ffc053
validated_head_sha: 82c0c9810679136539e8261469c8cab74a196b69
validated_tree_sha: e5d7fea34de7756fdbf2d04230476ac39fa73848
diff_digest: sha256:b29b5000cedead1efcfbd27239c69a0b8565c0c92b03b4428d8f65f7cc31a7d2
---

# Validacion — aut341-sddia-run-invoke-dispatch (AUT-341)

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `./sddia-run.sh --skill|--tool|--action|--nft` responde JSON de `sddia-invoke`. Tests wrapper de despacho ok. |
| AC-2 | APTO | `--parse-frontmatter` exit 0; fixture `--process` permanece en orquestador. |
| AC-3 | APTO | `execute-process --tool|--action` conserva flags; `--tool` delega `invoke_capability`. |
| AC-4 | APTO | `--lib` execute-process 1339, sddia-invoke 16, sddia-qa 162; diff sddia-io vacio. |
| AC-5 | APTO | KA-TOR-01 success true; binary_count == crate_count; stale_count 0; missing_count 0. |