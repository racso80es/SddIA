---
feature_name: aut-363
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-363
persist_ref: docs/fixes/aut-363
tracker_ref: AUT-363
execution_id: "cadad624-ecf8-4b28-a07f-25d22a16c3fd"
agent: tekton
status: executed
---

# Plan — AUT-363 (XS tiro directo)

| Fase | Estado |
|------|--------|
| t0_workspace_init | done |
| t1_gate_diagnostic | executed |
| t2_contract_prompt_parity | executed |
| t3_oracles | executed |

Oráculos: `cargo test -p execute-process aut363_`, `cargo test -p sddia-io aut140_refine_output`, `sddia-qa verify-contracts-parity --json`.