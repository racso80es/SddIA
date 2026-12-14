---
feature_name: aut-232-terminal-verdict-telemetry-relay
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-232-terminal-verdict-telemetry-relay
persist_ref: docs/fixes/aut-232-terminal-verdict-telemetry-relay
tracker_ref: AUT-232
execution_id: "40d05fd6-d6cf-43e7-bdf8-05e9e85d444c"
---

# Tasks — AUT-232

| id | status | notas |
|----|--------|-------|
| t0-baseline-red | blocked | Shell rejected; `oracle-red.log` documenta bloqueo (sin inventar rojo medido) |
| t1-telemetry-contract | done | Código en WT: `AwaitingAgents` + schema + map/derive + `aut232_*` (estático) |
| t2-executor-active | done | Código en WT: helpers active-executions + vacuna `aut232_prior_barrier_*` |
| t3-exit-rollup | done | Código en WT: rollup fixtures; phase_terminal/DCC sin mutación |
| t4-verify-seal | blocked | Shell rejected; build/seal/KA-TOR-01 no ejecutados ni commits |