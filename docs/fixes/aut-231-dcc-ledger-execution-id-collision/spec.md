---
feature_name: aut-231-dcc-ledger-execution-id-collision
created: "2026-12-12"
process: bug-fix
phase: design
branch_name: fix/aut-231-dcc-ledger-execution-id-collision
persist_ref: docs/fixes/aut-231-dcc-ledger-execution-id-collision
document_id: PBI-FIX-DCC-LEDGER-EXECUTION-ID-COLLISION
tracker_ref: AUT-231
execution_id: "27db5be4-30cb-4cc3-be96-0bb50216cc87"
effort_est: S
value_class: FRICCION
---

# Spec — AUT-231 DCC / ledger execution_id

## Misión

Evitar que `delivery-close-cycle` sobrescriba `.SddIA/telemetry/executions/<day>/{execution_id}.json` del proceso padre (`feature` / `bug-fix`): `execution_id` propio en DCC, vínculo vía `correlation_id`, y salvaguarda `{execution_id}-{process_name}.json` en el escritor del ledger.

## Criterios de cierre

| ID | Criterio |
|----|----------|
| AC-1 | DCC no reutiliza `execution_id` del padre; `correlation_id` enlaza la cadena |
| AC-2 | Ledger: si existe fichero con otro `process_name`, escribir sufijo sin sobrescribir |
| AC-3 | Tests `--lib`: `telemetry_execution_ledger::`, `delivery_close::`, `sddia-telemetry-rollup --lib` |
| AC-4 | KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## Touchpoints

- `SddIA/engine/execute-process/src/engine/delivery_close.rs`
- `SddIA/engine/execute-process/src/engine/phase_capsules.rs`
- `SddIA/engine/execute-process/src/engine/invoke_orchestrator.rs`
- `SddIA/engine/execute-process/src/engine/telemetry_execution_ledger.rs`