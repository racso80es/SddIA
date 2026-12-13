---
feature_name: aut-246-worktree-hygiene-vscode-prbody
created: "2026-12-13"
process: feature
branch_name: feat/aut-246-worktree-hygiene-vscode-prbody
persist_ref: docs/features/aut-246-worktree-hygiene-vscode-prbody
document_id: PBI-CORE-WORKTREE-HYGIENE-VSCODE-PRBODY
tracker_ref: AUT-246
execution_id: "3757cdc3-fa9d-495d-926b-22f7ab82001b"
agent: dedalo
---

# Especificación — AUT-246

## T1 — `workspace_init.rs` + `.gitignore`

- `path_in_scope`: aceptar `.vscode` y prefijo `.vscode/`.
- `.gitignore`: ignorar `.vscode/` en raíz del repo.
- Sin relajar paths versionados fuera de `persist_ref`/peaje.

## T2 — `phase_capsules.rs`

- `resolve_pr_body_file_dir`: directorio efímero bajo `std::env::temp_dir()/sddia-pr-body/{execution_id}`.
- Purgar legado `{persist_ref}/.tmp/pr-body.md` si existe antes de escribir.
- `PrBodyFileGuard` (RAII): eliminar `pr-body.md` tras `gh pr create`.
- Conservar `is_shell_token_safe` en la ruta absoluta.

## T3 — Oráculos

- Tests: `dot_vscode_untracked_is_not_reported_as_dirty`, `pr_body_legacy_under_persist_tmp_is_removed_before_write`, ajustes kaizen pr-body.
- `cargo test -p execute-process --lib -- --test-threads=1`.