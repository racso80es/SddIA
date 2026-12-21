---

feature_name: aut-268
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-268
persist_ref: docs/fixes/aut-268
tracker_ref: AUT-268
agent: tekton
phase: Ejecución
execution_id: "2e6fb86e-e327-4d38-a076-68e68b47e84d"
---
# Implementation — AUT-268

## Cambios

### F1 — Clasificador ledger (`final_active_status_from_reports`)
- Extiende el mapeo a `active-executions.json` para devolver `"failed"` / `"blocked"` cuando exista report **sin** `fail_soft` con ese `status`.
- Precedencia cerrada (D2): **`interrupted` > `failed` > `blocked` > `awaiting_agents` > `completed`**.
- `fail_soft: true` no promueve a failed/blocked global (D3); misma semántica que `report_awaits_relay` / `phase_terminal`.
- Sin cambio de firma; `flush_active` / call-sites intactos.

### F2 — Sobre
- `project_execution_status_fields` sin mutación: con `final_status` alineado, el brazo else ya proyecta `execution_status` vía `derive_process_execution_status` (`failed`/`blocked`, `awaiting_agents: false`). Cubierto por T8.

### F3 — Vacunas
| ID | Test | Expectativa |
|----|------|-------------|
| T1 | `aut268_blocked_phase_persists_blocked_not_completed` | `"blocked"` ≠ `"completed"` |
| T2 | `aut268_failed_phase_persists_failed_not_completed` | `"failed"` ≠ `"completed"` |
| T3 | `aut268_failed_beats_simulated_awaiting` | `"failed"` gana a awaiting |
| T4 | `aut268_blocked_beats_prior_agent_awaiting` | `"blocked"` gana a prior_agent |
| T5 | `aut268_fail_soft_failed_does_not_promote` | `"completed"` |
| T6 | regresión `aut232_*` / `aut251_*` | `awaiting_agents` sin cambio |
| T7 | regresión `aut312_final_status_*` | `interrupted` / `awaiting_agents` |
| T8 | `aut268_project_fields_blocked_and_failed` | sobre `blocked`/`failed`, `awaiting_agents: false` |

### Fuera de alcance (respetado)
- No mutar `phase_terminal` / envelope EV-AUD-005.
- No ampliar allowlist `--resume-execution` (AUT-290).
- Sin `plan.md` / blueprint.

## Touchpoints
| Archivo | Acción |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/executor.rs` | F1 + vacunas T1–T5/T8 |
| `docs/fixes/aut-268/implementation.md` | este artefacto |
| `docs/fixes/aut-268/execution.md` | oráculos |
