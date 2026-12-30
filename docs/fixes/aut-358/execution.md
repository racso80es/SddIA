---
feature_name: aut-358
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-358
persist_ref: docs/fixes/aut-358
tracker_ref: AUT-358
pbi_ref: AUT-358
execution_id: "fa04abf6-ca22-4d3e-93b7-5591f337f2be"
agent: tekton
phase: Ejecución
status: completed
verdict: ok
items_applied:
  - SddIA/engine/execute-process/src/engine/memory_atom_project.rs
  - docs/fixes/aut-358/oracle-red.log
  - docs/fixes/aut-358/oracle-green.log
  - docs/fixes/aut-358/implementation.md
  - docs/fixes/aut-358/execution.md
phases_closed:
  - t0_ola0_red
  - t1_upsert_storage_map
  - t2_verify_close
---

# Ejecución — AUT-358

## t0_ola0_red

Estado: done. Evidencia en `docs/fixes/aut-358/oracle-red.log`. `upsert_atom` mapeaba invoke `Err` y `exit_code != 0` a `InjectedFault`; literal `atoms.upsert capsule failed`. `aut358_` baseline 0 tests (1399 filtrados). Regresión D7 verde. Vacuna `aut358_upsert_missing_capsule_maps_storage` FAILED: `InjectedFault("cápsula tool 'lancedb-memory-adapter' no encontrada bajo SddIA/target")`. Cuerpo productivo intacto al capturar el rojo.

## t1_upsert_storage_map

Estado: done. D1–D7 materializados en `memory_atom_project.rs`: `Err(e)` y `exit_code != 0` → `Storage`; `tool_invoke_error_message`; `sanitize_da2_capsule_context`; mock `fail_write` sigue `InjectedFault`; handshake y query bounded intactos. Reanudación: `fs_read` confirma el parche ya presente; no hizo falta rematerializar.

## t2_verify_close

Estado: done. Vacunas `aut358_` 5/5 y regresión D7 verdes en esta reanudación. KA-TOR-01: `verify-compiled-capsules --json` `success: true`, `stale_count: 0`, `missing_count: 0`, `binary_count: 42`, `crate_count: 42`. Rebuild `execute-process` y `sddia-qa` (debug + release) y resellado multiperfil ejecutados en host Tekton con `CARGO_TARGET_DIR=SddIA/target` (fuera de la whitelist MCP). Cero `docs/todos/`. Detalle en `oracle-green.log`.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| MCP `git_status` → git-manager | ` M SddIA/engine/execute-process/src/engine/memory_atom_project.rs`; `?? docs/fixes/aut-358/`; `?? docs/audits/AUT-358.md` |
| Vacunas `aut358_` execute-process `--lib` | 5 passed / 0 failed |
| Regresión `episodic_` | 2 passed |
| Regresión `relative_store` | 2 passed |
| Regresión `coactivation` | 2 passed |
| `verify-compiled-capsules --json` | success true; stale_count 0; missing_count 0; binary_count 42; crate_count 42 |
| `cargo build` debug (-p execute-process -p sddia-qa) | Host Tekton: APTO (witness debug) |
| `cargo build --release` (-p execute-process -p sddia-qa) | Host Tekton: APTO (witness release) |

PBI: canal único `.SddIA/state/tracker-outbound/AUT-358.jsonl`; fichero local `AUT-358` no materializado. Contrato: `spec.md` + `plan.md` + semilla runtime. `sw_cycle_persist` → `docs/fixes/aut-358` (`legacy_alias: false`).

## AC

| ID | Estado |
|----|--------|
| AC-1 | APTO — vacuna `aut358_upsert_missing_capsule_maps_storage` |
| AC-2 | APTO — vacuna `aut358_upsert_exit_maps_storage_with_tool_message` |
| AC-3 | APTO — vacuna `aut358_upsert_storage_sanitizes_absolute_host_path` |
| AC-4 | APTO — vacuna `aut358_mock_fail_write_stays_injected_fault`; regresión D7 |
| AC-5 | APTO — `aut358_` 5/5; regresión D7; KA-TOR-01 `42/42` `stale_count: 0`; cero `docs/todos/` |

## Veredicto

**ok** — parche `Storage` DA-2 y vacunas materializados; oráculos gobernados (`git_status`, `run-cargo-test`, KA-TOR-01) corridos y verdes. Handshake y query bounded intactos.
