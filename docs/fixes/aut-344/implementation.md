---
feature_name: aut-344
created: "2026-12-25"
process: bug-fix
branch_name: fix/aut-344
persist_ref: docs/fixes/aut-344
pbi_ref: AUT-344
tracker_ref: AUT-344
execution_id: "0551f3c4-4c4f-463a-88f5-cb00961e0e86"
agent: tekton
---

# Implementación — AUT-344

## T1 — Persistencia e hidratación de `project_slug`

- `execution_registry.rs`: `flush_active_execution` persiste `project_slug` usable (trim no vacío); flush posterior en blanco conserva el slug previo; `upsert_active_execution` no borra un slug ya guardado.
- Snapshot síncrono `{workspace}/async_inputs.json` la primera vez que hay workspace + inputs objeto; no pisa un snapshot async ya escrito.
- `hydrate_project_slug_from_active_execution`: `resume` + slug blank → copia el slug usable del índice (`set_if_blank`); overlay no se pisa; miss = no-op; fallo de índice = `Err`.
- `cli_async.rs` `run_resume`: tras hydrate de `persist_ref`, hydrate de `project_slug`. Async boot sella `project_slug` en la entrada del índice.

## T2 — Waiver de semillas y precuela `run_generic`

- `resume_exempt_required_keys`: con workspace inicializado, `bug-fix` → `bug_summary`; `feature` → `feature_name`; `refactorization` → `refactor_goal` + `refined_constraints`. Sin resume o sin init → `[]` (fail-closed). AUT-237 intacto.
- `executor::run_generic` y `residual_runner::run_generic`: hydrate `persist_ref` → hydrate `project_slug` → defaults → waiver → validate.

## T3 — Freno `ValidationNoApto` antes de DCC

- `lifecycle_phase_action.rs`: predicado `validacion_blocks_delivery_close` (fichero presente y `global` trim uppercase ≠ `APTO`).
- `executor.rs`: tras Verificación en cascada documental, barrera `reason=validation_no_apto`; fase `Cierre de entrega` no ejecuta DCC cuando `global` ≠ APTO.

## Vacunas `--lib`

`aut344_flush_persists_project_slug`, `aut344_flush_blank_slug_preserves_prior`, `aut344_hydrate_project_slug_on_resume`, `aut344_sync_resume_snapshot_written`, `aut344_resume_exempt_feature_and_refactor_seeds`, `aut344_both_run_generic_hydrate_slug_before_defaults`, `aut344_hydrate_slug_then_bind_or_blank_on_miss`, `aut344_run_resume_calls_hydrate_project_slug`, `aut344_no_apto_sets_delivery_gate`, `aut344_apto_does_not_block_delivery_gate`, `aut344_validation_no_apto_barrier_blocks_delivery_close_phase`.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | D1–D3, D5 + vacunas |
| `SddIA/engine/execute-process/src/engine/cli_async.rs` | hydrate slug en `run_resume`; slug en upsert async |
| `SddIA/engine/execute-process/src/engine/executor.rs` | hydrate slug pre-defaults; barrera D8 |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | hydrate slug pre-defaults |
| `SddIA/engine/execute-process/src/engine/lifecycle_phase_action.rs` | predicado D7 |
| genoma de proceso / `docs/todos/` | no tocados |
