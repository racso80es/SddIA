---
feature_name: aut-237
created: "2026-12-13"
process: bug-fix
phase: execution
branch_name: fix/aut-237
persist_ref: docs/fixes/aut-237
tracker_ref: AUT-237
execution_id: "f0179f11-dad3-4104-a71a-50fc6b543ded"
agent: tekton
status: implemented
---

# Implementation — AUT-237

## Resumen

Exención condicionada de `bug_summary` en `validate_process_inputs` solo cuando `resume: true` **y** el workspace ya tiene `phase_reports.json` con array no vacío. Arranques nuevos siguen exigiendo la semilla. `bug_summary` **no** entra en `DEFAULTABLE`. Genoma `bug-fix.md` sin tocar.

## Cambios

| Archivo | Qué |
|---------|-----|
| `SddIA/engine/execute-process/src/core/resolver.rs` | `validate_process_inputs_ex(..., also_optional)`; vacunas `aut237_*` (fresh / waived / resume-sin-ctx / regresión feature) |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | `workspace_initialized_for_seed_waiver`; `resolve_workspace_path_for_seed_waiver` (preview + fallback `lookup_active_execution`); `resume_exempt_required_keys` |
| `SddIA/engine/execute-process/src/engine/workspace.rs` | `preview_workspace_path` pre-bootstrap; doc de `workspace_run_initialized` (peek superficial) |
| `SddIA/engine/execute-process/src/engine/executor.rs` | Tras defaults: `resume_exempt_required_keys` → `validate_process_inputs_ex` |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | Misma cableado de waiver pre-validate |

## Decisiones vs spec

- **D1**: `DEFAULTABLE` sin `bug_summary` — verificado.
- **D2**: waiver solo con resume + reports no vacíos (fail-closed en `[]` / ausente / inválido).
- **D3**: peek path vía `preview_workspace_path` antes de validate (no espera bootstrap).
- **D4**: API `also_optional` / `validate_process_inputs_ex` (callers sin ctx = comportamiento previo).
- **D5**: vacunas `aut237_*`; Ola 0 en `oracle-red.log` (WIP ya presente → sin rojo genuino).

## AC

| ID | Estado |
|----|--------|
| AC-1 | Cubierto por `aut237_bug_summary_required_on_fresh_start` |
| AC-2 | Cubierto por waiver + `aut237_bug_summary_waived_on_resume_with_phase_reports` |
| AC-3 | Cubierto por `aut237_bug_summary_still_required_resume_without_reports` / sin ctx |
| AC-4 | Oráculo `aut237` 6 passed |
| AC-5 | Diff: no `DEFAULTABLE` + no genoma |
