---
feature_name: aut-350
created: "2026-12-27"
process: bug-fix
phase: execution
branch_name: fix/aut-350
persist_ref: docs/fixes/aut-350
pbi_ref: AUT-350
tracker_ref: AUT-350
agent: tekton
status: executed
verdict: ok
phases_closed:
  - t0_ola0_red
  - t1_exempt_local_qa
  - t2_verify_close
execution_id: "b880ec55-d798-4ad4-8f96-3f2f6ce24457"
---
# Ejecución — AUT-350

## t0_ola0_red

Estado: done. Evidencia en `docs/fixes/aut-350/oracle-red.log`. Vacuna skip `local_qa` en rojo sobre el pre-check pre-parche.

## t1_exempt_local_qa

Estado: done. `ppr_remote_ci_pre_llm_precheck` exime `local_qa` truthy (inputs o state). `local_qa` false/ausente conserva el gate. Handoff intacto. Confirmado por `fs_read` en esta reanudación.

## t2_verify_close

Estado: done. Vacunas `aut350_` (4) y regresión `aut331_` (11) / `aut295_` (5) verdes vía `sddia-qa run-cargo-test`. KA-TOR-01: `verify-compiled-capsules --json` `success: true`, `stale_count: 0`. Detalle en `oracle-green.log`.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| MCP `git_status` → git-manager | ` M pull_request_review.rs`; `?? docs/fixes/aut-350/`; `?? docs/audits/AUT-350.md` |
| Vacunas `aut350_` execute-process `--lib` | 4 passed / 0 failed |
| Regresión `aut331_` | 11 passed |
| Regresión `aut295_` | 5 passed |
| `verify-compiled-capsules --json` | success true; stale_count 0; missing_count 0; binary_count 42; crate_count 42 |
| `cargo build` debug workspace | CERBERO_DENY (`executable not in whitelist`); Tekton no invocó cargo |
| `cargo build --release` workspace | CERBERO_DENY (`executable not in whitelist`); Tekton no invocó cargo |

PBI: canal único `.SddIA/state/tracker-outbound/AUT-350.jsonl`; fichero local `AUT-350` no materializado. Contrato: `spec.md` + `plan.md` + semilla runtime.

## Veredicto

**ok** — parche `local_qa` y vacunas `--lib` materializados; oráculos gobernados (`git_status`, `run-cargo-test`, KA-TOR-01) corridos y verdes. Gate remoto intacto si `local_qa` es false o ausente.
