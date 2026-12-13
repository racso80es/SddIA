---
feature_name: aut-246-worktree-hygiene-vscode-prbody
created: "2026-12-13"
process: feature
branch_name: feat/aut-246-worktree-hygiene-vscode-prbody
persist_ref: docs/features/aut-246-worktree-hygiene-vscode-prbody
document_id: PBI-CORE-WORKTREE-HYGIENE-VSCODE-PRBODY
tracker_ref: AUT-246
execution_id: "3757cdc3-fa9d-495d-926b-22f7ab82001b"
agent: tekton
---

# Implementación — AUT-246

## Cambios

| Área | Detalle |
|------|---------|
| `workspace_init.rs` | Exención `.vscode/` en `path_in_scope`; test `dot_vscode_untracked_is_not_reported_as_dirty`. |
| `.gitignore` | Entrada `.vscode/`. |
| `phase_capsules.rs` | pr-body en temp del SO; `PrBodyFileGuard`; purge legado `persist_ref/.tmp/pr-body.md`; tests. |
| Testigos | Sellado `execute-process` + `sddia-qa` (witness). |