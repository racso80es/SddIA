---
feature_name: aut-232-terminal-verdict-telemetry-relay
created: "2026-12-14"
process: bug-fix
phase: execution
branch_name: fix/aut-232-terminal-verdict-telemetry-relay
persist_ref: docs/fixes/aut-232-terminal-verdict-telemetry-relay
tracker_ref: AUT-232
agent: tekton
execution_id: "40d05fd6-d6cf-43e7-bdf8-05e9e85d444c"
phases_closed:
  - id: t0-baseline-red
    status: done
  - id: t1-telemetry-contract
    status: done
  - id: t2-executor-active
    status: done
  - id: t3-exit-rollup
    status: done
  - id: t4-verify-seal
    status: done
verdict: ok
---

# Implementation — AUT-232

## Resumen

Fix materializado en `3d80a9e9` (HEAD rama). D1–D6 vs `spec.md`: **completo**. Oráculos runtime verdes (ver `execution.md`).

## Cambios aplicados

| Fase | Archivo | Cambio |
|------|---------|--------|
| t1 | `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | `ProcessExecutionStatusDto::AwaitingAgents`. |
| t1 | `SddIA/sddia-io/src/execution_telemetry_build.rs` | `map_phase_status` / `derive_process_execution_status` (Failed > Blocked > AwaitingAgents > StoppedAfter > Completed); vacunas `aut232_*` + `derive_stop_after_global_status` (T-DER-2). |
| t1 | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | Enum `awaiting_agents`. |
| t2 | `SddIA/engine/execute-process/src/engine/executor.rs` | `idx_active_status_from_barrier` / `final_active_status_from_reports`; barreras `stop_after` ∪ `prior_agent_phase_not_executed` → `"awaiting_agents"`; test `aut232_prior_barrier_*`. |
| t3 | `SddIA/engine/sddia-telemetry-rollup/src/engine/{item,rework}.rs` | `AwaitingAgents` no blocked / no fail-block; tests. |
| t3 | `phase_terminal` / `delivery_close` | Sin mutación adicional: neutrales `t2_*`; DCC `blocked` si `validacion_ready_for_seal` falla → `exitCode != 0`. |