---
feature_name: aut-345
created: "2026-12-25"
process: bug-fix
phase: execution
branch_name: fix/aut-345
persist_ref: docs/fixes/aut-345
pbi_ref: AUT-345
tracker_ref: AUT-345
agent: tekton
status: executed
verdict: ok
phases_closed:
  - t0_ola0_red
  - t1_watcher_reclassify
  - t2_ppr_attest_hook
  - t3_detach_b1_b2
  - t4_death_reason_status
  - t5_verify_close
execution_id: "5fb312ce-c3c4-475f-9c58-6113efe01e46"
---
# Ejecución — AUT-345

## t0_ola0_red

Estado: done. Evidencia en `docs/fixes/aut-345/oracle-red.log`.

## t1_watcher_reclassify

Estado: done. Clasificador SSOT en `qa_profile.rs`; despacho PPR usa `resolve_dispatch_qa_profile` sobre `payload.branch` vs `origin/main`.

## t2_ppr_attest_hook

Estado: done. Cinturón D5 en ambos `run_generic`; D6 en `try_write_from_ppr`; D7 en hook (`delta_paths_vs_main`, vacío → `active`).

## t3_detach_b1_b2

Estado: done. `SDDIA_DETACHED_CORRELATION_ID` + rewrite de inputs; bootstrap hidrata correlación; `main.rs` marca failed pre-fase en el hijo detach.

## t4_death_reason_status

Estado: done. `execution_status.rs` proyecta `death_reason` si `running && !process_alive` (sin rutas de host; clave siempre presente).

## t5_verify_close

Estado: done. Vacunas `aut345_` (12) y regresión `aut335_` / `aut336_` / `aut178_` verdes vía `cargo test --lib`. Rebuild release de `execute-process` y `sddia-qa`; sellado release + debug; KA-TOR-01 verde (`stale_count: 0`). Detalle en `oracle-green.log`.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| Vacunas `aut345_` execute-process `--lib` | 10 passed / 0 failed |
| Vacunas `aut345_` sddia-qa `--lib` | 2 passed / 0 failed |
| Regresión `aut335_` | 8 passed |
| Regresión `aut336_` | 11 passed |
| Regresión `aut178_` | 5 passed |
| `verify-compiled-capsules --json` | success true; binary_count 42; stale_count 0 |
| Sellado release + debug | count_ok 2 cada uno |

## Veredicto

**ok** — forja indexada; oráculos citados verdes en `oracle-green.log`.