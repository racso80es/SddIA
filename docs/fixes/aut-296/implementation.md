---
feature_name: aut-296
created: "2026-12-19"
process: bug-fix
phase: execution
branch_name: fix/aut-296
persist_ref: docs/fixes/aut-296
pbi_ref: AUT-296
tracker_ref: AUT-296
execution_id: "23f8188d-e7c5-4ee5-bf88-fcadfc9423c4"
agent: tekton
status: implemented
---

# Implementación — AUT-296

## L1 DI en `pr_ci_status.rs` (único fichero de producto)

- Eliminados `fn env_truthy` y `fn skip_lab_gate` (literal `SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE` fuera de prod).
- `collect_pr_ci_status(..., skip_lab: bool)` propaga el bool a `assess_for_accept_merge(..., skip_lab)`.
- CLI `run` → siempre `skip_lab = false` (sin flag argv/env).
- Tests: `aut292_lab_simulated_*` usa `skip_lab=true` sin `set_var`; vacuna `aut296_cli_skip_lab_false_without_pr_is_blocked` con `false` → `blocked=true`.

## Fuera de alcance (respetado)

- Sin tocar `LEGACY_SKIP_PENDING_DI`, `accept_pr_remote_ci`, `sddia-io`, `sddia-core`, ni AUT-297.

## Oráculos

- `oracle-red.log`: gate rojo pre-fix (path L26).
- `oracle-green.log`: `ok: true`, `violation_count: 0`.
