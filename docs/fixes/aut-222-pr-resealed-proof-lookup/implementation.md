---
feature_name: aut-222-pr-resealed-proof-lookup
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-222-pr-resealed-proof-lookup
persist_ref: docs/fixes/aut-222-pr-resealed-proof-lookup
tracker_ref: AUT-222
execution_id: "8423ed3f-3a34-46a5-9e66-4893162fbfcf"
agent: tekton
---

# Implementation — AUT-222

## Cambio

En `emit_pr_presented` (`actions.rs`), toda emisión con `branch` persiste proof `pr-presented` en `pr_cycle_proofs`: `tracker_ref` explícito (AUT-218) o clave sintética `branch:{safe_branch}` cuando no hay tracker. El puente GitHub (`upsert_bridge_pr_lifecycle`) se mantiene si hay `pr_url`.

## Archivos

- `SddIA/engine/execute-process/src/engine/actions.rs`
- Testigos release: `execute-process`, `sddia-qa` (resello post-build)