---
feature_name: qa-f3-pr-history-status
created: "2026-12-18"
process: feature
tracker_ref: AUT-292
execution_id: "71836087-ff54-41c6-a048-618fcd0a443e"
branch_name: feat/qa-f3-pr-history-status
persist_ref: docs/features/qa-f3-pr-history-status
phases:
  - id: F1_pr_ci_status
    name: "pr-ci-status — PR/CI + proofs lectura única"
    status: done
    crates:
      - sddia-qa
  - id: F2_merge_window
    name: "merge-window-status — git log --first-parent --merges"
    status: done
    crates:
      - sddia-qa
  - id: F3_f5_oracle
    name: "capabilities-manifest + tests --lib + release + KA-TOR-01"
    status: done
    crates:
      - sddia-qa
---

# Plan — qa-f3-pr-history-status (AUT-292)

Talla **S**. Alcance exclusivo `sddia-qa`. Reutiliza `accept_pr_remote_ci`, `collect_proofs_status`, `git_stdout` / DA-2 de `repo_baseline_status`.