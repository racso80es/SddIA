---
feature_name: aut-275
created: "2026-12-16"
process: bug-fix
phase: execution
branch_name: fix/aut-275
persist_ref: docs/fixes/aut-275
tracker_ref: AUT-275
execution_id: "a67cc4e4-2645-422b-a393-6e7c75708e87"
agent: tekton
status: implemented
---

# Implementation — AUT-275: DA-2 en `workspace_path` / `attestation_path`

## Resumen

`bootstrap_workspace` persiste `workspace_path` relativo al repo. El residual emite el workspace de suite y `attestation_path` en la misma forma. El I/O sigue en `PathBuf` absoluto re-anclado con `resolve_workspace_fs`. Fuera del repo el campo se omite o el bootstrap falla cerrado, sin volcar el host.

## Superficies tocadas

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/workspace.rs` | `resolve_workspace_fs` + serialización relativa en state, inputs y retorno |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | Suite `node-*` relativa; `attestation_path` vía `path_for_json`; cinturón al cerrar `data` |
| `SddIA/engine/execute-process/src/engine/executor.rs` | Cinturón incluye `attestation_path`; flush/load/guard de phase reports re-anclados |
| `docs/fixes/aut-275/` | `spec.md`, `oracle-red.log`, `oracle-green.log`, este doc, `execution.md` |

## Decisiones

- **D1:** JSON de `workspace_path` y `attestation_path` relativo (`/`). Abs solo efímero de FS.
- **D2:** Origen en bootstrap. Cinturón `relativize_cycle_paths_in_data` también en el cierre residual.
- **D3:** `create_dir_all` sobre abs. `flush_reports` / `load_phase_reports` / guard reciben `repo.join` si el state es relativo.
- **D4:** Vacunas `aut275_*`. Sin literales de store real. Segmentos de nombre `<= 128` B.

## Vacunas

| ID | Test | Expectativa |
|----|------|-------------|
| T-BOOT-1 | `aut275_bootstrap_workspace_path_relative_to_repo` | state/inputs/out relativos; dir bajo el repo |
| T-SUITE-1 | `aut275_suite_child_workspace_path_relative` | hijo `node-*` relativo desde orquestador relativo o absoluto |
| T-ATTEST-1 | `aut275_relativize_attestation_path_belt` | `attestation_path` relativo; abs fuera del repo se omite |
| T-FS-1 | mismo test de bootstrap + `persist_phase_reports_atomic` | `phase_reports.json` bajo el workspace real |
| Fuera | `aut275_bootstrap_rejects_workspace_outside_repo` | error sin persistir host |
