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
phases:
  - id: workspace_init
    status: done
  - id: stabilization
    status: done
  - id: design
    status: done
  - id: execution
    status: done
  - id: verification
    status: pending
  - id: doc_closure
    status: pending
  - id: delivery_close
    status: pending
---

# Plan — AUT-246

| Tarea | Entregable |
|-------|------------|
| T1 | `path_in_scope` + `.gitignore` `.vscode/` |
| T2 | pr-body efímero + RAII + purge legado `.tmp/pr-body.md` |
| T3 | Tests + release `-p execute-process` / `-p sddia-qa` + sellado KA-TOR-01 + DCC |