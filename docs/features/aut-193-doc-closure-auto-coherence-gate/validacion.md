---
feature_name: aut-193-doc-closure-auto-coherence-gate
created: 2026-12-12
process: feature
phase: Verificación
agent: argos
branch: feat/aut-193-doc-closure-auto-coherence-gate
branch_name: feat/aut-193-doc-closure-auto-coherence-gate
persist_ref: docs/features/aut-193-doc-closure-auto-coherence-gate
tracker_provider: linear
tracker_ref: AUT-193
document_id: PBI-CORE-DOC-CLOSURE-AUTO-COHERENCE-GATE
execution_id: 783213a2-a7f9-4655-bd84-4e39f04b5e20
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
phases_closed:
- workspace_init
- stabilization
- design
- execution
- verification
- doc_closure
- delivery_close
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: APTO
  KA_TOR_01: APTO
  F2_DOC_GATE: APTO
  F3_TECH_GATE: APTO
blocking_findings: []
non_blocking_findings: []
validated_base_sha: 6eb0274ce67fab049062c908320c8788c327b9f7
validated_head_sha: 0fe4dc8b75bab8f2c85a74606f8d3b00f2b033d2
validated_tree_sha: ee11a8df5c3d151a998a98dec5f6776a4ec34782
diff_digest: sha256:f202f0bb6997e550c9b7ab633bd5de405dfda6b0b5ee9900ad9127df7ce0e7d4
---

# Validación — AUT-193

**Global: APTO**

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `aut193_yaml_duplicate_blocks_doc_closure_without_apto` |
| AC-2 | APTO | `aut193_open_phase_blocks_doc_closure_without_apto` |
| AC-3 | APTO | `aut193_body_literal_parcial_blocks_without_apto`, `aut193_shell_rejected_blocks_doc_closure` |
| AC-4 | APTO | `aut193_coherent_structural_allows_without_apto`; regresión `ac18_linear_*` |
| AC-5 | APTO | Tests sin `global: APTO` en fixtures AC-1…AC-3 |
| AC-6 | APTO | `sddia-qa run-cargo-test -p execute-process --lib aut193_`; `verify-compiled-capsules` 41/41 |
| KA_TOR_01 | APTO | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |