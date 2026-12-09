---
feature_name: aut-204-refine-item-linear-seal-race
created: "2026-12-09"
process: bug-fix
phase: execution
branch_name: fix/aut-204-refine-item-linear-seal-race
persist_ref: docs/fixes/aut-204-refine-item-linear-seal-race
tracker_ref: AUT-204
document_id: PBI-CORE-REFINE-ITEM-LINEAR-SEAL-RACE
execution_id: "30eaeb00-6fb1-4e3f-bf48-8128e9d2b427"
agent: tekton
related:
  - AUT-194
---

# Implementation — AUT-204 refine-item Linear seal race

## Resumen

Eliminada la carrera post-sellado: `seal_refined_todo_at_origin` ya no reescribe `description` remota tras el `update_issue_description(sealed)` de `refine-item`. La transición a Todo queda limitada a estado + comentario (`DescriptionSync::Skip`).

## Cambios por archivo

### `SddIA/engine/execute-process/src/engine/handlers/tracker_stamp.rs`

- **L2 / AC-1:** enum `DescriptionSync { Sync, Skip }`.
- `stamp_todo_transition(..., description_sync)` solo invoca `sync_item_tracker_column_remote` cuando `Sync`.
- `seal_refined_todo_at_origin` (remoto) pasa `DescriptionSync::Skip`.
- Callers históricos / dead paths de `stamp_event` conservan `DescriptionSync::Sync` (no cambiar el default a Skip global).
- File-sink sin cambio de semántica (sigue estampando columna en fichero).
- Vacunas `--lib`:
  - `aut204_stale_column_sync_would_clobber_sealed_body` (T1/T2 — demuestra el clobber de sync stale).
  - `aut204_refine_patch_preserves_todo_refined_and_locked` (T1/T2 — sealed preserva `todo` + `refined` + `refinement_execution_id` + locked).
  - `aut204_origin_seal_skips_remote_description_sync` (T3 — 0 `update_issue_description` en outbound lab tras seal-at-origin).

### `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`

- **L1 / AC-1:** se conserva un único `update_issue_description(..., sealed)`.
- Comentario AUT-204 en el call site: `seal_refined_todo_at_origin` no debe re-fetch→patch description.
- Sin segundo write de description.

### `item_lifecycle_frontmatter.rs`

- Sin cambio semántico (`yaml_patch_refinement_refined` ya fija `tracker_column: todo`).

## Fuera de alcance (respetado)

- Renderer DoR de `mayeuta`.
- Saneamiento retroactivo de issues en `Done`.
- Semillas `docs/todos/`.
- Reescritura íntegra de `_agent_handoff.md`.
