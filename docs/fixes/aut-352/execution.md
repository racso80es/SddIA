---
feature_name: aut-352
created: "2026-12-29"
process: bug-fix
branch_name: fix/aut-352
persist_ref: docs/fixes/aut-352
tracker_ref: AUT-352
execution_id: "43b68764-5bdc-41b0-9df3-3fd3ce78e126"
agent: tekton
phase: Ejecución
status: completed
verdict: ok
phases_closed:
  - t0_ola0_red
  - t1_cli_resume_help
  - t2_timeout_interrupted
  - t3_verify_close
---

# Execution — AUT-352

## Resumen

Parche CLI/reanudación, timeout `PROVIDER_TIMEOUT` → `interrupted` reanudable y **D8** (ledger PPR: `fail_soft` + timeout no promociona a `interrupted` en `final_active_status_from_reports` ni `cut_for_interrupt` en residual).

## t3_verify_close

Vacunas `aut352_` 11/11; regresión D10 verde; rebuild selective `execute-process` + `sddia-qa` release/debug; KA-TOR-01 verde por invariante; PR #673 actualizado vía `delivery-close-cycle`.

## Fricción relevo (no arreglada en AUT-352)

Índice huérfano `43b68764-…` (`process_not_alive` / `running`). Posible carrera de escritura tardía `kalma2-agent-runtime-cursor` post-DCC anterior; documentada para Argos.

## Veredicto

**ok** — D8 integrado, sellado y subido en rama.