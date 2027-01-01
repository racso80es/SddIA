---
feature_name: aut-377
process: bug-fix
branch_name: fix/aut-377
persist_ref: docs/fixes/aut-377
execution_id: "7c350657-84ce-4c33-809f-31d17e0c85b9"
---

# Implementación — AUT-377

## Diff producto

- `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`: `mayeuta_phase_entry`, parámetro `mayeuta_runtime_response` en `phases_for_terminal`, captura tras `invoke_agent_phase`, propagación en terminales y `refine_error_envelope` / `mayeuta_failure`.
- Tests `aut377_refine_mayeuta_runtime_usage` (3 casos + aserción nombre ledger ≤ 128 bytes).

## LOC execute-process (P7)

`107353` líneas en `src/**/*.rs` (excl. `tests/`), presupuesto `109000` — OK (`aut354_ac3_p7_line_budget`).

## Oráculos

Ver `oracle-green.log`.