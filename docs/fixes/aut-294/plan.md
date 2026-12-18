---
feature_name: aut-294
created: "2026-12-18"
process: bug-fix
branch_name: fix/aut-294
persist_ref: docs/fixes/aut-294
tracker_ref: AUT-294
execution_id: "c85c67be-76c7-4130-8491-a84d52e387f9"
phases:
  - id: L1
    name: Inyección project_id en tracker_lifecycle_port
    status: done
  - id: L2
    name: issue_reduced expone project_id
    status: done
  - id: L3
    name: create_issue / update_issue_project eco y GraphQL String!
    status: done
  - id: L4
    name: Contrato linear-tracker-adapter.md + tests
    status: done
---

# Plan — AUT-294

Orden: **L1 → L2 → L3 → L4**.

| Fase | Trabajo |
|------|---------|
| L1 | `inject_tracker_scope` / `invoke`: `project_id` desde manifiesto si falta; no sobrescribir explícito |
| L2 | `issue_reduced`: campo `project_id` desde `project.id` |
| L3 | `run_create_issue` fail-fast slug sin id; eco GraphQL `project`; `UpdateProject` con `String!`; revalidación post-update |
| L4 | Doc adaptador v1.1.2; tests AUT-294 + ajuste `same_verb` / AUT-70 |