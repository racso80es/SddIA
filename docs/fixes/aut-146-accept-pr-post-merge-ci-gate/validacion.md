---
feature_name: aut-146-accept-pr-post-merge-ci-gate
created: 2026-11-29
process: bug-fix
branch: fix/aut-146-accept-pr-post-merge-ci-gate
branch_name: fix/aut-146-accept-pr-post-merge-ci-gate
persist_ref: docs/fixes/aut-146-accept-pr-post-merge-ci-gate
pbi_ref: AUT-146
tracker_ref: AUT-146
execution_id: ad56a8ea-d7f4-46b6-a6aa-0ec6c3f0a605
global: APTO
checks:
  ac1_skip_hooks_merge: APTO
  ac2_merged_idempotent: APTO
  ac3_remote_ci_gate: APTO
  ac4_fail_closed_no_pr: APTO
  ac5_ci_green_from_remote: APTO
  ac6_tests_aut146: APTO
  ac7_entity_manager_contracts: APTO
git_evidence_source: skill:git-manager
validated_base_sha: 7e850dd2066ea4f4ca030949b0701ced3c592de2
validated_head_sha: e61add491d44ae7aeae3a91cb661fb0262d96f46
validated_tree_sha: 928f01575cba6265bc361672360c7a036fb6a4f3
diff_digest: sha256:572d088094e13b97647d6fce43d58caa7b443496b6244661fd4192187e55238f
---

# Validación — AUT-146

## Veredicto

global: APTO. Merge soberano con `SDDIA_SKIP_HOOKS`; idempotencia `PullRequest_Merged`; gate CI remoto fail-closed; contratos 2.1.0 / 2.4.0.

## Evidencia

| CA | Resultado |
| --- | --- |
| AC1 | `aut146_with_hooks_suppressed_sets_skip_during_merge` |
| AC2 | `aut146_merged_in_store_idempotent` |
| AC3–AC4 | `aut146_fusion_blocks_without_resolvable_pr`, `aut146_remote_ci_pending_blocks_merge` |
| AC5 | `apply_review_ci_fail_soft(..., ci_green)` desde `remote_ci_green` |
| AC6 | `cargo test -p execute-process aut146_` 4/4; `run-dcc-pre-pr-validation-suite.sh` OK |
| AC7 | `entity-manager` accept-pr 2.1.0, pull-request-review 2.4.0 |