---
feature_name: aut-190-ppr-verify-diff-digest-gate
created: "2026-12-11"
process: feature
purpose: Blueprint — gate verify-diff-digest en pull-request-review (AUT-190)
branch_name: feat/aut-190-ppr-verify-diff-digest-gate
persist_ref: docs/features/aut-190-ppr-verify-diff-digest-gate
tracker_ref: AUT-190
document_id: PBI-CORE-PPR-VERIFY-DIFF-DIGEST-GATE
execution_id: "481b888c-93c1-4b02-b690-a128f14a9f56"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
---

# Especificación — AUT-190

## Control

1. Helpers en `diff_seal.rs`: `normalize_persist_ref_relative`, `resolve_audit_head_sha`, `verify_diff_seal_ppr_gate`.
2. `pull_request_review.rs`: `verify_diff_digest_ppr_from_inputs` invocado en `tech_triage` (check `verify_diff_digest`) y `documental_triage_deterministic`.
3. `qa_attestation.rs`: `try_write_from_ppr` invoca `verify_diff_seal_ppr_gate` tras resolver `head_sha` y antes de escribir JSON.

## Oráculos

- `cargo test -p execute-process --lib aut190_`
- `sddia-qa verify-compiled-capsules --json` → 41/41.