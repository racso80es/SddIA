---
feature_name: aut-358
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-358
persist_ref: docs/fixes/aut-358
tracker_ref: AUT-358
execution_id: "fa04abf6-ca22-4d3e-93b7-5591f337f2be"
agent: tekton
phase: Ejecución
status: forge-complete
norm_ref: features-documentation-pattern
related:
  - AUT-305
  - AUT-303
  - AUT-298
items:
  - SddIA/engine/execute-process/src/engine/memory_atom_project.rs
  - docs/fixes/aut-358/oracle-red.log
  - docs/fixes/aut-358/oracle-green.log
  - docs/fixes/aut-358/implementation.md
  - docs/fixes/aut-358/execution.md
---

# Implementación — AUT-358

## T0 — Ola 0 oráculos en rojo

Evidencia conservada en `docs/fixes/aut-358/oracle-red.log`. `upsert_atom` mapeaba invoke `Err` y `exit_code != 0` a `InjectedFault`; literal `atoms.upsert capsule failed`. `aut358_` baseline 0 tests. Regresión D7 verde. Vacuna `aut358_upsert_missing_capsule_maps_storage` FAILED antes del parche de mapping.

## T1 — D1–D5 `upsert_atom` a `Storage` + DA-2

Reanudación de Ejecución: `fs_read` confirma D1–D7 ya presentes en el árbol; no hizo falta rematerializar el cuerpo.

- Import de `tool_invoke_error_message` junto a `invoke_tool_capsule_json`.
- Helpers `sanitize_da2_capsule_context`, `map_upsert_invoke_err`, `map_upsert_capsule_exit`.
- `invoke_tool_capsule_json` `Err(e)` → `CognitiveMemoryError::Storage` con contexto DA-2 de `e`.
- `cap.exit_code != 0` → `Storage` con forma locked `atoms.upsert exit_code={code} {msg}` usando el extractor.
- Tokens de host absoluto (`/`, `~/`, drive Windows) se sustituyen por `[path]`; tope 512; vacío → `atoms.upsert capsule failed`.
- Serde del átomo sigue `InvalidRequest`. Éxito (`exit_code == 0`) conserva lectura de `result.id` / `atom_id` / `previous_id`.

## Conservado (D6–D7, D10)

- `handshake_version` del puerto cápsula sigue `InjectedFault`.
- `get_atom` / `query_atoms` / `delete_atom` siguen `InvalidRequest` «not used in close projections».
- Mock `fail_write` sigue `InjectedFault("fail_write enabled")`.
- Fail-soft de `run_close_projections`; `project_recovered_anomalies` / `project_passive_coactivation` siguen `map_err(|e| e.to_string())`.
- Adaptador Lance, `lancedb-memory-adapter` y `bounded_agent_memory` `query_atoms` intactos.

## T2 — Vacunas `--lib`

| Vacuna | Oráculo |
|--------|---------|
| `aut358_upsert_missing_capsule_maps_storage` | TempDir sin cápsula → `Storage`; Display no empieza por `injected fault` |
| `aut358_upsert_exit_maps_storage_with_tool_message` | helper `exit_code=7`, body `error: lance lock` → `Storage` contiene `7` y `lance lock` |
| `aut358_upsert_storage_sanitizes_absolute_host_path` | helpers invoke/exit con `/tmp/da2-host` y `~/da2-host` → `[path]`; no filtra el token absoluto |
| `aut358_mock_fail_write_stays_injected_fault` | mock `fail_write` → `InjectedFault` |
| `aut358_upsert_storage_redacts_windows_and_secrets` | cobertura extra DA-2 Windows/secretos; verde |

Oráculos de esta reanudación (MCP `run_check` + `sddia-qa`):

- `aut358_` `--lib`: 5 passed / 0 failed
- `episodic_`: 2 passed
- `relative_store`: 2 passed
- `coactivation`: 2 passed
- `verify-compiled-capsules --json`: `success: true`, `stale_count: 0`, `missing_count: 0`, `binary_count: 42`, `crate_count: 42`

Detalle en `oracle-green.log`.

`cargo build` debug/release vía MCP `run_check`: `CERBERO_DENY: executable not in whitelist` (Shell Rejected / NO EJECUTADO). Este agente no invocó cargo. El oráculo mecánico KA-TOR-01 de cápsulas compiladas sí corrió y cerró verde.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/execute-process/src/engine/memory_atom_project.rs` | D1–D5 + vacunas `aut358_*` |
| `docs/fixes/aut-358/oracle-red.log` | Ola 0 (conservado) |
| `docs/fixes/aut-358/oracle-green.log` | post-parche, evidencia de esta reanudación |
| `docs/fixes/aut-358/implementation.md` | este artefacto |
| `docs/fixes/aut-358/execution.md` | cierre de fases |
| Lance / `lancedb-memory-adapter` / genoma `bug-fix` / `docs/todos/` | no tocados |

## KA-TOR-01

`sddia-qa verify-compiled-capsules --json`: `success: true`; `stale_count: 0`. Rebuild `cargo` en esta aduana: denegado por Cerbero; no se declara rebuild ejecutado por Tekton.
