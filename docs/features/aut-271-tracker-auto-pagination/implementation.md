---
feature_name: aut-271-tracker-auto-pagination
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Touchpoints de forja — list_issues auto-paginado (AUT-271)
branch_name: feat/aut-271-tracker-auto-pagination
persist_ref: docs/features/aut-271-tracker-auto-pagination
pbi_ref: AUT-271
tracker_ref: AUT-271
document_id: AUT-271
execution_id: "f8950a69-8a77-4f88-ba38-e9dc3552e793"
agent: tekton
phase: execution
status: executed
items:
  - SddIA/sddia-io/src/tracker_list_issues.rs
  - SddIA/sddia-io/src/lib.rs
  - SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs
  - SddIA/tools/linear-tracker-adapter/src/main.rs
  - SddIA/tools/linear-tracker-adapter.md
  - SddIA/tools/file-tracker-adapter/src/lib.rs
  - SddIA/tools/file-tracker-adapter/Cargo.toml
norm_ref: features-documentation-pattern
---

# Implementación — aut-271-tracker-auto-pagination (`AUT-271`)

## Touchpoints

| Path | Cambio |
|------|--------|
| `SddIA/sddia-io/src/tracker_list_issues.rs` | `ListIssuesParams` (defaults `paginate_all=false`, `only_open=false`, `max_pages=50`, `max_items=1000`, `first<=20`), `merged_labels`, `ListIssuesResult` |
| `SddIA/sddia-io/src/lib.rs` | `pub mod tracker_list_issues` |
| `SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs` | Passthrough de params aditivos y propagación de metadatos sin cambiar otros verbos |
| `SddIA/tools/linear-tracker-adapter/src/main.rs` | Query `state { name type }`, filtro GraphQL, bucle `paginate_all`, `state_type` aditivo, mock inline |
| `SddIA/tools/linear-tracker-adapter.md` | Contrato `list_issues` |
| `SddIA/tools/file-tracker-adapter/src/lib.rs` | Una pasada, filtros, `list_truncated` si `total_matched > max_items`, paths relativos |
| `SddIA/tools/file-tracker-adapter/Cargo.toml` | Dependencia path `sddia-io`; `tempfile` en dev |

## Fuera de este diff

Sin AUT-265, sin mutaciones de `create_issue` / `fetch_issue`, sin subir `first` por encima de 20, sin semillas en `docs/todos/`, sin reescritura obligatoria de consumidores.
