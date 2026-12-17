# Implementación — AUT-284

## L1 `accept_pr_remote_ci.rs`

- Eliminada lectura productiva de `SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE`.
- `assess_remote_pr_ci(repo, pr_url, skip_lab: bool)` y `assess_for_accept_merge(..., skip_lab: bool)`.

## L2 Composición

- `accept_pr.rs` y `pull_request_review.rs`: `resolve_lab_skip_remote_pr_ci` (inputs/state truthy → env legacy en caller listado en `LEGACY_SKIP_PENDING_DI`).

## L3 Gate

- Sin cambios en `LEGACY_SKIP_PENDING_DI`.

## Oráculos

- `oracle-red.log`: gate rojo pre-fix (Ola 0).
- `oracle-green.log`: `ok: true`, `violation_count: 0`.