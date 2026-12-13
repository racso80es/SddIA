---
feature_name: aut-246-worktree-hygiene-vscode-prbody
created: "2026-12-13"
process: feature
branch_name: feat/aut-246-worktree-hygiene-vscode-prbody
persist_ref: docs/features/aut-246-worktree-hygiene-vscode-prbody
document_id: PBI-CORE-WORKTREE-HYGIENE-VSCODE-PRBODY
tracker_ref: AUT-246
execution_id: "3757cdc3-fa9d-495d-926b-22f7ab82001b"
agent: mayeuta
---

# Clarificación — AUT-246

## Fricción

- `?? .vscode/` bloquea `workspace-init` (`dirty-worktree`).
- `<persist_ref>/.tmp/pr-body.md` permanece tras DCC.

## Fuera de alcance

- `_agent_handoff.md` y higiene post-PPR (AUT-176).

## AC (resumen)

| ID | Criterio |
|----|----------|
| CA-1 | `.vscode/` no dispara `dirty-worktree` (untracked); gate sigue fail-closed fuera de alcance. |
| CA-2 | Tras `delivery-close-cycle`, `0` residuos `pr-body.md` bajo `persist_ref/.tmp`. |
| CA-3 | Tests `execute-process --lib`; KA-TOR-01 limpio. |