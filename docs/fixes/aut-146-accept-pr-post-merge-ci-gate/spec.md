---
feature_name: aut-146-accept-pr-post-merge-ci-gate
created: "2026-11-29"
process: bug-fix
branch_name: fix/aut-146-accept-pr-post-merge-ci-gate
persist_ref: docs/fixes/aut-146-accept-pr-post-merge-ci-gate
tracker_ref: AUT-146
pbi_ref: AUT-146
execution_id: "ad56a8ea-d7f4-46b6-a6aa-0ec6c3f0a605"
---

# Especificación — AUT-146

## Síntoma (Linear)

`accept-pr` dispara un segundo `accept-pr` vía hook `post-merge` durante Fusión Soberana y sella `ReviewCiGreen` con `ci_green: true` fijo sin verificar checks remotos del PR.

## Criterios de aceptación

| AC | Resumen |
| --- | --- |
| AC1 | Merge con `SDDIA_SKIP_HOOKS=1`; un PPR → un `accept-pr` |
| AC2 | Idempotencia `source_branch` + `merge_commit_hash` → skip sin re-sello |
| AC3 | PR resoluble: checks pendientes/fallidos bloquean merge |
| AC4 | Sin PR resoluble → fail-closed |
| AC5 | `ci_green` desde checks reales o fail-closed |
| AC6 | Tests regresión + `cargo test -p execute-process` |
| AC7 | Contratos `accept-pr` v2.1.0 y `pull-request-review` v2.4.0 vía `entity-manager` |

## Touchpoints

`accept_pr.rs`, `accept_pr_remote_ci.rs`, `tracker_pbi_meta.rs`, `pull_request_review.rs`, `accept-pr.md`, `pull-request-review.md`, `post_merge_gate.sh` (comportamiento respetado vía skip en merge).