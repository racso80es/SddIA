---
process: bug-fix
tracker_ref: AUT-367
execution_id: "167054cd-255e-45f7-8616-1685f1b130e3"
branch_name: fix/aut-367
persist_ref: docs/fixes/aut-367
agent: tekton
---

# Ejecución — AUT-367

## Tareas

| Tarea | Estado |
|-------|--------|
| T0 oracle-red.log | hecho |
| T1 relative_anchor (+ mod.rs) | hecho |
| T2 bounded_agent_memory D3/D4 + tests | hecho |
| T3 memory_atom_project D5/D6 + tests | hecho |
| T4 vacunas aut367_ (6/6) + regresión --lib | hecho |
| T5 rebuild KA-TOR-01 execute-process + sddia-qa | hecho |

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `run-cargo-test -p execute-process --lib aut367_` | ok (6/6) |
| `run-cargo-test -p execute-process --lib` | ok (incl. `aut354_ac3_p7_line_budget`, 108998 ≤ 109000) |
| `run-cargo-test -p sddia-telemetry-rollup --lib` | ok |
| `run-cargo-test -p sddia-qa --lib` | ok |
| `verify-compiled-capsules --json` | ok (`stale_count: 0`, `binary_count == crate_count`) |
| E2E `useful_hit_rate > 0.0` | ok (`aut367_e2e_projected_file_atom_crosses_evidence`) |

Detalle en `oracle-green.log`.