---
feature_name: aut-245-friction-unclassified-buckets
created: 2026-12-14
process: feature
phase: Verificación
agent: argos
branch: feat/aut-245-friction-unclassified-buckets
branch_name: feat/aut-245-friction-unclassified-buckets
persist_ref: docs/features/aut-245-friction-unclassified-buckets
tracker_provider: linear
tracker_ref: AUT-245
document_id: PBI-CORE-FRICTION-TAXONOMY-UNCLASSIFIED-BUCKETS
execution_id: f068adef-194b-4c6d-8c31-69b030f6b43a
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
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  AC-FRICTION-THREE: APTO
  AC-SCHEMA: APTO
  AC-TEST: APTO
  KA_TOR_01: APTO
blocking_findings: []
non_blocking_findings: []
validated_base_sha: 747fb33c3f5dd71aaea5c422d2591a60696ffda6
validated_head_sha: 0276c79fde9f1bba2cd7d48b907ed097281cbb14
validated_tree_sha: 626dd9af69aa123c7a08ba6883d6d8dda6a65b7e
diff_digest: sha256:4b847e25b22166f60cfb3ccac0cf51c681a94b47356cf07814e2106e4e6643df
---

# Validación — AUT-245

**Global: APTO**

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-FRICTION-THREE | APTO | `aut245_three_unclassified_rollup_buckets` (3 literales rollup 2026-12-13) |
| AC-SCHEMA | APTO | `PARENTAL_CLOSE_GATE_BLOCKED` en schema |
| AC-TEST | APTO | `oracle-green.log`: sddia-io 29/0; execute-process 1223/0 |
| KA_TOR_01 | APTO | `verify-compiled-capsules`: 41/41, `stale_count: 0` |