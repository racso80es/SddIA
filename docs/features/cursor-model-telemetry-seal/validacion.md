---
feature_name: cursor-model-telemetry-seal
created: 2026-12-29
updated: 2026-12-29T20:45:00Z
process: feature
phase: Verificación
agent: tekton
agents: tekton
branch: feat/cursor-model-telemetry-seal
branch_name: feat/cursor-model-telemetry-seal
persist_ref: docs/features/cursor-model-telemetry-seal
tracker_provider: linear
tracker_ref: AUT-346
pbi_ref: AUT-346
document_id: PBI-CORE-UBUF-4-CURSOR-MODEL-TELEMETRY-SEAL
execution_id: 7df7c609-4c64-475b-a2ee-b42f9aa6ff9a
refinement_execution_id: a3532db5-0c94-427e-80f7-b83c3b7ca468
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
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
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_green_log: docs/features/cursor-model-telemetry-seal/oracle-green.log
  custody_execution_md: docs/features/cursor-model-telemetry-seal/execution.md
  custody_implementation_md: docs/features/cursor-model-telemetry-seal/implementation.md
  verify_compiled_capsules: OK — binary_count==crate_count; stale_count=0; missing_count=0; success=true
  ka_tor_01_custody: profiles_checked release+debug; ver oracle-green.log
blocking_findings: []
non_blocking_findings:
- Testigos sddia-invoke re-sellados solo para cerrar source_drift ajeno al blast radius funcional (witness write_genome false).
- Smoke telemetry-rollup sobre AUT-353 sin pares sellados no ejercita cubos no vacíos; cubierto por tests aut346 mixtos.
validated_base_sha: a682f9e886c28ee56c9694d337c001c87054aec5
validated_head_sha: 44343fdd031c0b02ff2f60f9bef77d466e163e03
validated_tree_sha: e1496b15d4d16443f77d53466b13948d5ed9ed51
diff_digest: sha256:75fccf37a7435969cdfe5a3745557e233dbd490ab892b29e6cb6bcdab10a2578
---

# Validación — cursor-model-telemetry-seal (`AUT-346`)

**Global: APTO** · **verdict: ok**. Evidencia empírica en `oracle-green.log` y custodia `execution.md` / `implementation.md`.

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `test_kalma2_runtime_llm_usage.py` 10/10; `py_compile`; argv sin `--model` |
| AC-2 | APTO | `aut346` execute-process 4/4 + sddia-aduana 4/4; sin copia de `resolved_model` local |
| AC-3 | APTO | `by_provider_model` aditivo; rollup 1/1 + sddia-qa proyección 2/2 |
| AC-4 | APTO | `0 B` sddia-io; 0 handlers; 0 deps nuevas; sin tocar core/memory/lancedb |
| AC-5 | APTO | `--lib` 1392+173+88; `verify-compiled-capsules` success true |