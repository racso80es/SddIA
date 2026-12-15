---
feature_name: aut-269
created: "2026-12-15"
process: bug-fix
phase: execution
branch_name: fix/aut-269
persist_ref: docs/fixes/aut-269
tracker_ref: AUT-269
execution_id: "5b35b53e-6bcb-497f-bae3-0c5805a9aed3"
agent: tekton
status: implemented
---

# Implementation — AUT-269: relativizar `workspace_path` / `project_root` / `llm_process_peaje.path` (DA-2)

## Resumen

Las superficies JSON de ciclo dejan de serializar rutas absolutas de host. Se reutiliza/extiende `diff_seal::normalize_persist_ref_relative` con `path_for_json` / `path_str_for_json` (`"."` si path == repo; `None` si el abs escapa del repo). I/O FS sigue en `PathBuf` absoluto.

## Superficies tocadas

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/diff_seal.rs` | Helpers `path_for_json` / `path_str_for_json` |
| `.../handlers/refine_item/run.rs` | State + envelope: `workspace_path` / `project_root` / `refine_input_path` relativos; `envelope_status` recibe `repo` |
| `.../workspace_init.rs` | `out.project_root` relativo (revoca excepción AUT-235); `persist_ref` intacto |
| `.../llm_interaction_audit.rs` | `append_*` emiten `path` relativo vía `audit_path_for_json` |
| `.../executor.rs` | Cinturón `relativize_cycle_paths_in_data` post-toll; ledger `active-executions` con `workspace_path` relativo |
| `docs/fixes/aut-269/` | `oracle-red.log`, `oracle-green.log`, este doc + `execution.md` |

## Decisiones de forja

- **D1:** JSON/documental del trío semilla = relativo al `repo` (separadores `/`); abs solo efímero FS.
- **D2:** `path_for_json`: `"."` si coincide con repo; omitir (`None`) si abs fuera del árbol (anti-fuga host).
- **D3:** Bootstrap `workspace.rs` **no** mutado (opcional spec); L1+L3 cierran superficies observables; flush de `phase_reports` sigue con abs en state durante el bucle.
- **D4:** Vacunas `aut269_*`; oráculo `sddia-qa run-cargo-test -- -p execute-process --lib aut269`.

## Vacunas

| ID | Test | Expectativa |
|----|------|-------------|
| T-REFINE-1 | `aut269_envelope_workspace_path_relative_to_repo` | `data.workspace_path` relativo; sin `/` host |
| T-REFINE-2 | `aut269_path_for_json_project_root_dot_when_equals_repo` | `"."` / `None` fuera de repo |
| T-WSINIT-1 | `aut269_project_root_relative_with_project_binding` | `out.project_root` relativo; `persist_ref` AUT-235 OK |
| T-PEAJE-1 | `aut269_append_interaction_path_relative` | `path` = `docs/audits/AUT-269.md` |
| T-EXEC-1 | `aut269_relativize_cycle_paths_in_data_belt` | cinturón relativiza ws / project_root / peaje |
