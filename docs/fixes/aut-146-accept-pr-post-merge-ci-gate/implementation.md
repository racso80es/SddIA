---
feature_name: aut-146-accept-pr-post-merge-ci-gate
created: "2026-11-29"
process: bug-fix
branch_name: fix/aut-146-accept-pr-post-merge-ci-gate
persist_ref: docs/fixes/aut-146-accept-pr-post-merge-ci-gate
tracker_ref: AUT-146
---

# Implementación — AUT-146

| AC | Cambio |
| --- | --- |
| AC1 | `with_hooks_suppressed` envuelve `git-manager` `merge` en Fusión Soberana |
| AC2 | `tracker_pbi_meta::merged_in_store` + skip en Fusión (merge_already_done) y Sello |
| AC3–AC5 | Módulo `accept_pr_remote_ci` (`gh pr view --json statusCheckRollup`); gate en Fusión y handoff PPR; `ReviewCiGreen` usa `remote_ci_green` |
| AC6 | Tests `aut146_*` (4) en `accept_pr.rs` |
| AC7 | `entity-manager` bump `accept-pr` 2.1.0, `pull-request-review` 2.4.0 |