---
feature_name: aut-236-execute-process-lib-fixtures
created: "2026-12-13"
process: bug-fix
phase: execution
branch_name: fix/aut-236-execute-process-lib-fixtures
persist_ref: docs/fixes/aut-236-execute-process-lib-fixtures
tracker_ref: AUT-236
execution_id: "d877daf9-3cbd-404f-9f4e-0c365e0e1361"
agent: tekton
---

# Implementation — AUT-236

## F1 — `ac17_git_still_requires_pbi_archived`

- Dejar de mutar `docs/features/linear-hu-b-05-done-gate`.
- Fixture aislado `docs/features/_fixture-ac17-git-pbi` (solo `validacion.md`), RAII `remove_dir_all` al finalizar el test.
- Conserva aserción `reason == "pbi_archived != true"`.

## F2 — `promote_verdict_after_veredicto_enables_pre_handoff_attestation`

- Reordenar montaje git: commit seed sin `validacion.md` APTO en HEAD; materializar `validacion.md` + `execution.md` después (worktree).
- Paridad con AUT-182 happy path para `verify_diff_seal_ppr_gate`.