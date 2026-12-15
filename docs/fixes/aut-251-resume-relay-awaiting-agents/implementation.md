---
feature_name: aut-251-resume-relay-awaiting-agents
created: "2026-12-15"
process: bug-fix
phase: execution
branch_name: fix/aut-251-resume-relay-awaiting-agents
persist_ref: docs/fixes/aut-251-resume-relay-awaiting-agents
tracker_ref: AUT-251
execution_id: "6079427d-7ed5-4493-a839-1c04fbca5e1a"
agent: tekton
---

# Implementation — AUT-251

## Cambio

`SddIA/engine/execute-process/src/engine/executor.rs`:

- `report_awaits_relay` detecta `simulated` | `awaiting_agents` | `awaiting` salvo `fail_soft: true`.
- `final_active_status_from_reports` persiste `awaiting_agents` en ese caso, además de las razones `stop_after` y `prior_agent_phase_not_executed`.
- `project_execution_status_fields` rellena `data.execution_status` y `data.awaiting_agents` en el sobre de `run_generic`, coherente con `derive_process_execution_status`.

`agent_runtime.rs`, `phase_terminal.rs` y `execution_telemetry_build.rs` no requieren parche: el relevo ya marca `simulated`, la pausa voluntaria sigue siendo éxito terminal, y la telemetría ya mapea `simulated` a `AwaitingAgents`.
