---
feature_name: bug-fix
process: bug-fix
phase: ejecucion
agent: tekton
pbi_ref: AUT-376
execution_id: "0c3aeaae-c1c8-46d2-a1db-94ce9c8ff819"
branch_name: fix/bug-fix
persist_ref: docs/fixes/bug-fix
---

# Implementation — AUT-376

## Cambios

### L1 — `handlers/kalma2.rs`
`kalma2_execute_plumbs_top_level_correlation_id`: `filesystem_eda` + `isolated_repo_with_sddia_symlink`; `run` sobre TempDir (sin `find_repo_root` en el test). Asserts CID sin cambio.

### L2 — `handlers/tracker_stamp.rs`
- `with_lab`: `FnOnce(&Path)`, TempDir vía `isolated_repo_with_sddia_symlink`, `LabOutboundEnvGuard::enter(Some(lab))`.
- `seed_core_lab_manifest`: copia lectura `.SddIA/project.md` y `.SddIA/projects/core.md` del Core al lab (invoke Linear / `PROJECT_NOT_REGISTERED: core`).
- 16 callers mutantes: `with_lab(|repo| …)` sin `find_repo_root()`; tests de solo lectura (`aut75_genome_narrative_parity`, `forge_processes_keep_tracker_context_out`) intactos.

### L3 — `linear_done_gate_both_e2e.rs`
Patrón `linear_direct_cycle_e2e`: `LabEnvGuard` con restore de `SDDIA_REPO_ROOT` y `SDDIA_TRACKER_MARKDOWN_APPLY_SKIP_GIT`, `seed_lab_layout` (índice + fixture both + todos + outbound), `with_lab(|repo| …)`.

## Laudo
`stamp_ignores_missing_pbi_label` requirió manifiesto Core en TempDir; documentado como copia RO desde worktree en `seed_core_lab_manifest`.

## Fuera de alcance
Handlers productivos sin cambios; sin `docs/todos/` escritos por Tekton.