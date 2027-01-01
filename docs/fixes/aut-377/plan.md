---
feature_name: aut-377
created: "2027-01-01"
process: bug-fix
branch_name: fix/aut-377
persist_ref: docs/fixes/aut-377
execution_id: "7c350657-84ce-4c33-809f-31d17e0c85b9"
phases: [L1, L2, L3, L4]
---

# Plan — AUT-377

| Paso | Intent | Estado |
|------|--------|--------|
| L1 | Parche `phases_for_terminal` + captura `mayeuta_runtime_response` | done |
| L2 | Tests `aut377_` en `run.rs` | done |
| L3 | `cargo test -p execute-process -p sddia-qa --lib`; KA-TOR-01 resellado | pending |
| L4 | `implementation.md`, `oracle-green.log`, `validacion.md` APTO, DCC / PR | pending |