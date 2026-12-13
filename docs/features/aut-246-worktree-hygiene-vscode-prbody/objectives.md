---
feature_name: aut-246-worktree-hygiene-vscode-prbody
created: "2026-12-13"
process: feature
branch_name: feat/aut-246-worktree-hygiene-vscode-prbody
persist_ref: docs/features/aut-246-worktree-hygiene-vscode-prbody
document_id: PBI-CORE-WORKTREE-HYGIENE-VSCODE-PRBODY
tracker_ref: AUT-246
execution_id: "3757cdc3-fa9d-495d-926b-22f7ab82001b"
---

# Objetivos — aut-246-worktree-hygiene-vscode-prbody

## Misión

Kaizen AUT-246: excluir .vscode/ del dirty-worktree en workspace-init; escribir/limpiar pr-body.md sin residuos en persist_ref/.tmp. Locked: workspace_init.rs path_in_scope/dirty_paths_outside_scope; phase_capsules resolve_pr_body_file_dir/write_pr_body_file; .gitignore si aplica. Fuera de alcance: _agent_handoff.md y post-PPR (AUT-176). Tests unitarios execute-process --lib.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
