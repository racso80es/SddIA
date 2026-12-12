---
feature_name: aut-222-pr-resealed-proof-lookup
created: "2026-12-12"
process: bug-fix
phase: design
branch_name: fix/aut-222-pr-resealed-proof-lookup
persist_ref: docs/fixes/aut-222-pr-resealed-proof-lookup
document_id: PBI-FIX-PR-RESEALED-PROOF-LOOKUP
tracker_ref: AUT-222
execution_id: "8423ed3f-3a34-46a5-9e66-4893162fbfcf"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-222 proof Presented por rama tras reseal

## Misión

`emit_pr_presented` debe dejar proof durable en `pr_cycle_proofs` cuando solo hay `branch` (sin `tracker_ref` ni obligación de `pr_url`), para que `presented_event_id_for_branch` / `emit_pr_resealed_after_branch_reseal` correlacionen `PullRequest_Resealed` → `PullRequest_Presented` (AUT-218 intacto con `tracker_ref` real).

## Criterios de cierre

| ID | Criterio |
|----|----------|
| AC-1 | `cargo test -p execute-process --lib emit_resealed_links_presented_event_id` verde |
| AC-2 | Proofs AUT-218 con `tracker_ref` explícito sin regresión |
| AC-3 | KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## Touchpoints

- `SddIA/engine/execute-process/src/engine/actions.rs` (`emit_pr_presented`)