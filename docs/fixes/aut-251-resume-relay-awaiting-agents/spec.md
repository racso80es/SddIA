---
feature_name: aut-251-resume-relay-awaiting-agents
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-251-resume-relay-awaiting-agents
persist_ref: docs/fixes/aut-251-resume-relay-awaiting-agents
tracker_ref: AUT-251
execution_id: "6079427d-7ed5-4493-a839-1c04fbca5e1a"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-251: awaiting_agents en sobre y ledger

## Misión

Cuando `Verificación` queda `simulated` en `resume` + relevo IDE, el ledger `.SddIA/state/active-executions.json` y el `OrchestratorEnvelope` deben exponer espera de relevo. `success` / `exitCode` de pausa voluntaria se conservan.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `executor.rs` `final_active_status_from_reports` | `awaiting_agents` si hay fase `simulated` / `awaiting_agents` / `awaiting` sin `fail_soft` |
| `executor.rs` cierre de `run_generic` | `data.execution_status` y `data.awaiting_agents` alineados con el ledger y `derive_process_execution_status` |
| `agent_runtime.rs` | Sin cambio: el relevo ya sella `status: simulated` |
| `phase_terminal.rs` | Sin cambio: `simulated` no es fallo |
| `execution_telemetry_build.rs` | Sin cambio: `simulated` ya deriva `AwaitingAgents` |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `Verificación` `simulated` sin `prior_agent_phase_not_executed` no persiste `completed` |
| AC-2 | El sobre proyecta `execution_status: awaiting_agents` y `awaiting_agents: true` |
| AC-3 | Tests `aut251_*`, `aut232_*` y `phase_terminal` siguen verdes |
| AC-4 | KA-TOR-01 `41/41`, `stale_count: 0`, `missing_count: 0` tras sellado |
