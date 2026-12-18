---
feature_name: qa-f3-pr-history-status
created: "2026-12-18"
process: feature
branch_name: feat/qa-f3-pr-history-status
persist_ref: docs/features/qa-f3-pr-history-status
tracker_ref: AUT-292
execution_id: "71836087-ff54-41c6-a048-618fcd0a443e"
agent: tekton
status: implemented
---

# Implementation — AUT-292 F3 en sddia-qa

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/pr_ci_status.rs` | **Nuevo** — `pr-ci-status --json`; `pr_ci` vía `assess_for_accept_merge` + `proofs` vía `collect_proofs_status` |
| `SddIA/tools/sddia-qa/src/merge_window_status.rs` | **Nuevo** — `merge-window-status --json --from/--to`; `git log --first-parent --merges` |
| `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` | `git_stdout` / `sanitize_da2_subject` `pub(crate)` para reutilización |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | Slugs + `cli_flags` F5 |
| `SddIA/tools/sddia-qa/src/lib.rs` / `main.rs` | Wire CLI |

**0** cambios en `sddia-io` / `kalma2-bridge`.