---
feature_name: aut-225-friction-prefix-telemetry
created: 2026-12-12
process: feature
phase: Verificación
agent: argos
branch: feat/aut-225-friction-prefix-telemetry
branch_name: feat/aut-225-friction-prefix-telemetry
persist_ref: docs/features/aut-225-friction-prefix-telemetry
tracker_provider: linear
tracker_ref: AUT-225
document_id: PBI-CORE-FRICTION-PREFIX-TELEMETRY
execution_id: 083b95e8-e467-4fb3-bb4b-03cadf3121d6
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
  AC-FRICTION-MAP: APTO
  AC-PARETO-ROLLUP: APTO
  AC-SCHEMA: APTO
  AC-TEST: APTO
  KA_TOR_01: APTO
  AUT-223: APTO
blocking_findings: []
non_blocking_findings: []
validated_base_sha: 83221034068a1bcfb3746310165d370d5bdedef4
validated_head_sha: fb48a3ac1eff3b4a8e2a7d7de95505c0287939c1
validated_tree_sha: 1d7cf27993f96b418f2285f0c8fd9545aff4d3ee
diff_digest: sha256:16eef636d9a54e9a8219470d6347089bbaaa6c16734e2cc8a1ec5e3869ec0548
---

# Validación — AUT-225

**Global: APTO**

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-FRICTION-MAP | APTO | Cuatro prefijos + bordes en `aut225_four_prefixes_and_edges` |
| AC-PARETO-ROLLUP | APTO | `aut225_rollup_20261211_friction_pareto_zero_unclassified`: UNCLASSIFIED freq 0/7 |
| AC-SCHEMA | APTO | `DIRTY_WORKTREE_UNCLOSED`, `REVIEW_VERDICT_CONTRACT_INVALID` en schema |
| AC-TEST | APTO | `cargo test -p sddia-io -p sddia-telemetry-rollup`: 50 passed |
| KA_TOR_01 | APTO | `verify-compiled-capsules`: 41/41, `stale_count: 0` |
| AUT-223 | APTO | `verify-capability-contracts` 18/18; `all_repo_capability_contracts_carry_valid_identity` PASS |