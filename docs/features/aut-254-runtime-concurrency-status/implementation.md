---
feature_name: aut-254-runtime-concurrency-status
created: "2026-12-15"
process: feature
purpose: Materialización Tekton — runtime-concurrency-status --json en sddia-qa (AUT-254)
branch_name: feat/aut-254-runtime-concurrency-status
persist_ref: docs/features/aut-254-runtime-concurrency-status
tracker_ref: AUT-254
document_id: PBI-CORE-RUNTIME-CONCURRENCY-STATUS
execution_id: "96980ffd-bdd1-479f-bf94-c8e9051bb59d"
agent: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-254-runtime-concurrency-status (`AUT-254`)

## Resumen

Subcomando de solo lectura `runtime-concurrency-status --json` (filtro opcional `--execution-id <ID>`) en `sddia-qa`: contrato JSON `DOMAIN_BLIND` / DA-2 con sondas RO de procesos mutantes/benignos, binarios bajo `SddIA/target/debug/`, `.git/index.lock` e índice `active-executions`, sin mutar disco/Git/procesos.

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/runtime_concurrency_status.rs` | **Nuevo** — `run`, `collect_status`/`assemble`, tablas tokens §3.2, sanitize DA-2, vacunas `aut254_*` TempDir |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod runtime_concurrency_status;` |
| `SddIA/tools/sddia-qa/src/main.rs` | `use sddia_qa::runtime_concurrency_status`; línea en `usage()`; brazo `match` `"runtime-concurrency-status"` |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | Opción A: `pub const ACTIVE_EXECUTIONS_REL` + `pub fn load_active_index` (semántica intacta) |
| `docs/features/aut-254-runtime-concurrency-status/oracle-red.log` | Ola 0 rojo documentado |

## Contrato JSON (campos)

`success`, `mutating_active[]` (`token`/`pid`), `debug_target_active[]` (`token`/`pid`/`rel`), `benign_daemons[]` (`token`/`pid`), `git_index_lock`, `active_executions` (`count`/`ids` o `execution_id`/`entry`), `safe_to_mutate`.

## Fuera de alcance (respetado)

Mutar `.SddIA/state/` / Git / procesos; reescritura Guardrail F1; hardcodes de conteos/rutas abs host; semillas `docs/todos/`; tocar `cumulo.paths.json`.
