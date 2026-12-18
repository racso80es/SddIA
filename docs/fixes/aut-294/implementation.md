---
feature_name: aut-294
created: "2026-12-18"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-294
persist_ref: docs/fixes/aut-294
tracker_ref: AUT-294
execution_id: "c85c67be-76c7-4130-8491-a84d52e387f9"
agent: tekton
---

# Implementation — AUT-294

## Resumen

Cierra la fuga `project_id` entre `tracker_lifecycle_port` y `linear-tracker-adapter` para alinear refine-item con `tracker_stamp` (misma aduana multi-proyecto).

## Cambios

### L1 — `tracker_lifecycle_port.rs`

- `inject_tracker_scope`: tras inyectar `project_slug`, resuelve `tracker_config_for_inputs` y añade `project_id` si ausente/null/vacío.
- Tests: `inject_project_id_from_manifest_without_overwriting_explicit`; manifest linear en `same_verb` con `project_id: lab-project-uuid`.

### L2 — `issue_reduced`

- Campo JSON `project_id` desde `node.pointer("/project/id")`.

### L3 — `run_create_issue` / `run_update_issue_project`

- `reject_project_slug_without_id` → `LINEAR_PROJECT_ID_REQUIRED`.
- Create: fragmento GraphQL `project { id }`; mismatch fail-closed; respuesta incluye `project_id`.
- Update project: `$projectId: String!`; post-mutación `ensure_issue_in_project`; `project_id` efectivo en ACK.
- Lab `create_issue`: misma aduana y eco de `project_id`.

### L4 — Documentación

- `SddIA/tools/linear-tracker-adapter.md` v1.1.2: contrato DTO y códigos de error.

## Fuera de alcance (intacto)

- `sddia-io`, AUT-285, `OrchestratorEnvelope` / `execution_id` en errores.