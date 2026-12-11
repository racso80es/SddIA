---
feature_name: aut-191-diff-seal-rename-invariance
created: "2026-12-11"
process: bug-fix
branch_name: fix/aut-191-diff-seal-rename-invariance
persist_ref: docs/fixes/aut-191-diff-seal-rename-invariance
tracker_ref: AUT-191
execution_id: "9b40acc0-657f-409e-806b-45c8cd4437a5"
---

# Implementation — AUT-191

## H1 — Política explícita (AC-1)

`SddIA/engine/execute-process/src/engine/diff_seal.rs`: `recompute_digest_excluding_validacion` antepone `-c diff.renames=false` al invocar `git diff`.

## H2 — Vacuna (AC-3)

Test `aut191_recompute_digest_invariant_across_diff_renames_config`: repo temporal con movimiento tipo rename; digest idéntico con `diff.renames` en `false`, `true` y `copies`.

## Fuera de alcance

Sin cambios en consumidores (`delivery_close`, `verify_diff_digest`, `accept_pr`); un solo punto de cálculo.