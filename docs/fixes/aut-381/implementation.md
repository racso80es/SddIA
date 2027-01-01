---
feature_name: aut-381
process: bug-fix
phase: execution
agent: tekton
persist_ref: docs/fixes/aut-381
pbi_ref: AUT-381
execution_id: "cd5623c5-0b37-465b-ba6f-76cb2309fd8e"
---

# Implementación — AUT-381

## Cambios (L1–L3)

### `SddIA/engine/execute-process/src/engine/workspace_init.rs`

- **AC-1 / D1:** `explicit_refined_body` ignora `bug_summary` en `bug-fix` cuando hay ancla hidratable y `extract_criteria("bug-fix", …)` falla; sigue FS → `fetch_issue`. `workspace_init_mission_summary` destila misión desde `bug_summary` breve.
- **AC-2 / D4–D5:** Tras alta de rama, `workspace_init_abort` unifica rollback de rama efímera (`rollback_stranded_work_branch`) y retiro de `docs/audits/<tracker>.md` untracked creado en la corrida (`cleanup_untracked_audit_created_this_run`). Aplica a fallos en `wire_objectives_relative`, génesis V2 y fetch intermedio (muestra).
- **Helpers `pub(crate)`:** `snapshot_audit_existed_for_inputs`, `cleanup_untracked_audit_created_this_run`, `maybe_cleanup_audit_after_peaje_if_init_failed`.
- **Vacunas:** `aut381_bugfix_brief_summary_hydrates_linear_criteria`, `aut381_bugfix_summary_with_acs_skips_fetch`, `aut381_wire_objectives_failure_rolls_back_ephemeral_branch`.

### `SddIA/engine/execute-process/src/engine/executor.rs`

- **D6:** Snapshot `workspace_init_audit_existed_before` al fallar init; tras `thermodynamic::run` invoca `maybe_cleanup_audit_after_peaje_if_init_failed` (cierre y fractura).

### `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs`

- `pub(crate) fn tracker_audit_path` para rutas de limpieza (sin cambio de peaje).

## Fuera de alcance respetado

- Sin cambios en `sddia-core/`, `sddia-io/`, `execute-process/Cargo.toml`.
- `aut237_bug_summary_required_on_fresh_start` sin relajar.
