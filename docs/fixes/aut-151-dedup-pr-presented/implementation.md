---
feature_name: aut-151-dedup-pr-presented
created: "2026-12-01"
process: bug-fix
branch_name: fix/aut-151-dedup-pr-presented
persist_ref: docs/fixes/aut-151-dedup-pr-presented
tracker_ref: AUT-151
execution_id: "71907f82-e4c9-4519-bf1d-ab804af69851"
---

# Implementation — AUT-151

## Resumen

Cierre del agujero emisor/consumidor que re-presentaba PRs ya fusionados y lanzaba PPR con `merge_already_done: true`.

## Delta

### E1 — Emisor

- `remote_pr_acceptable_for_present` en `sddia-daemon-runtime/src/github_bridge.rs`: rechaza remoto `state != open` / `merged` / `merged_at`.
- `github-bridge-watcher` `validate_pr_against_github` delega en ese predicado.
- `process_pr`: skip sin publish si el record trae señal de merge o el bus ya tiene `PullRequest_Presented` / `PullRequest_Merged` (mismo `pr_url`, fallback branch); marca `processed_pr_urls` para evitar spin.

### C1 — Router

- `should_skip_merged_retroactive` + early return `skipped-merged-retroactive` (exit 0) **antes** de `try_acquire_ppr_dedupe` / `dispatch_process`.
- Honra también `payload.merge_already_done` (costura offline / residual).

### C2 — PPR

- `execute_pull_request_review_phase` y `prep_branch`: no-op (`status: skipped`) si `merge_already_done`, sin fetch/checkout ni mutación de `validacion.md` / `_agent_handoff.md`.

## Tests

| Test | Crate |
| --- | --- |
| `aut151_remote_pr_rejects_merged_or_closed` | `sddia-daemon-runtime` |
| `aut151_process_pr_skips_when_record_merged` | `sddia-daemon-runtime` |
| `aut151_process_pr_skips_when_bus_has_presented` | `sddia-daemon-runtime` |
| `aut151_skip_merged_retroactive_predicate` | `execute-process` |
| `aut151_dispatch_skips_ppr_when_merge_already_done` | `execute-process` |
| `aut151_prep_branch_noop_when_merge_already_done` | `execute-process` |

## Archivos

- `SddIA/daemons/github-bridge-watcher/src/main.rs`
- `SddIA/sddia-daemon-runtime/src/github_bridge.rs`
- `SddIA/engine/execute-process/src/engine/route_domain_core.rs`
- `SddIA/engine/execute-process/src/engine/pull_request_review.rs`
