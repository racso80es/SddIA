---
feature_name: aut-190-ppr-verify-diff-digest-gate
created: "2026-12-11"
process: feature
branch_name: feat/aut-190-ppr-verify-diff-digest-gate
persist_ref: docs/features/aut-190-ppr-verify-diff-digest-gate
tracker_ref: AUT-190
document_id: PBI-CORE-PPR-VERIFY-DIFF-DIGEST-GATE
execution_id: "481b888c-93c1-4b02-b690-a128f14a9f56"
agent: tekton
phase: execution
---

# Implementación — AUT-190

## Cambios

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/diff_seal.rs` | API `verify_diff_seal_ppr_gate`, normalización persist/HEAD |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | Gate en triaje técnico y documental |
| `SddIA/engine/execute-process/src/engine/qa_attestation.rs` | Salvaguarda pre-escritura atestación + tests |

## Invariante

`0` atestaciones `aprobado` si `validacion.md` no sella el `HEAD` auditado.