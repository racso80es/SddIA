---
feature_name: aut-246-worktree-hygiene-vscode-prbody
created: 2026-12-13
process: feature
phase: Verificación
agent: argos
branch: feat/aut-246-worktree-hygiene-vscode-prbody
branch_name: feat/aut-246-worktree-hygiene-vscode-prbody
persist_ref: docs/features/aut-246-worktree-hygiene-vscode-prbody
tracker_provider: linear
tracker_ref: AUT-246
document_id: PBI-CORE-WORKTREE-HYGIENE-VSCODE-PRBODY
execution_id: 3757cdc3-fa9d-495d-926b-22f7ab82001b
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
phases_closed:
- workspace_init
- stabilization
- design
- execution
- verification
- doc_closure
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  CA-1: APTO
  CA-2: APTO
  CA-3: APTO
  KA_TOR_01: APTO
blocking_findings: []
non_blocking_findings: []
validated_base_sha: 12a00bd7a8e0015109bed0af5c4d9294ca91835e
validated_head_sha: ceb3cf587ce3191e645bea32d620b1f8ef79725f
validated_tree_sha: 8e845696673e65bc251b200cebe223c091643c42
diff_digest: sha256:ff8e6205d10faf2f0ad7c5d13bd8200922db26bacb400cd441a543e2a984e7e1
---

# Validación — AUT-246

**Global: APTO**

| AC | Estado | Evidencia |
|----|--------|-----------|
| CA-1 | APTO | `dot_vscode_untracked_is_not_reported_as_dirty`; `.gitignore` `.vscode/`; `.vscode/` restaurado sin porcelain |
| CA-2 | APTO | `pr_body_legacy_under_persist_tmp_is_removed_before_write`; `PrBodyFileGuard` + temp `sddia-pr-body/` |
| CA-3 | APTO | `cargo test -p execute-process --lib`: 1222/0; `verify-compiled-capsules`: 41/41, `stale_count: 0` |