---
feature_name: aut-316
created: "2026-12-21"
process: bug-fix
phase: execution
branch_name: fix/aut-316
persist_ref: docs/fixes/aut-316
pbi_ref: AUT-316
tracker_ref: AUT-316
execution_id: "f8ec2d27-141d-4eb0-b896-bf1f2cc2d1e3"
agent: tekton
---

# Implementation — AUT-316

Fix **solo `#[cfg(test)]`**: alinear fixtures Linear lab de forge con aduana AUT-294 (`project_id` obligatorio si hay `project_slug`).

## F1 — `forge_pbi/mod.rs` (`manifest_md`)

- Archivo: `SddIA/engine/execute-process/src/engine/handlers/forge_pbi/mod.rs`
- Cuando `tracker == true`, el bloque YAML añade `project_id: lab-project-uuid` (paridad con `tracker_lifecycle_port` post AUT-294).
- Propaga a los 5 tests del sexteto que usan `register_lab_project(..., true)` / `manifest_md`.
- Sin cambios en handlers productivos ni asserts.

## F2 — `forge_hu.rs` (`register_lab_project`)

- Archivo: `SddIA/engine/execute-process/src/engine/handlers/forge_hu.rs`
- Mismo campo `project_id: lab-project-uuid` en el bloque tracker cuando `tracker == true`.
- Cubre `aut50_ca5_forge_hu_returns_tracker_ref`.

## No tocado (AC-3 / AC-4)

- `linear-tracker-adapter` / `reject_project_slug_without_id` / código `LINEAR_PROJECT_ID_REQUIRED` intactos.
- Sin `#[ignore]`; sin mutación de proceso ni genoma.
