---
feature_name: aut-312
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-312
persist_ref: docs/fixes/aut-312
tracker_ref: AUT-312
execution_id: "2345d4d3-93d8-4eb5-b0d9-4f547f36d00f"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-312

## Cambios

### D1 — Relanzar `skipped` + `process_interrupted`
- `resume_skip_or_block`: reason `process_interrupted` → `Ok(None)` (misma vía que `stop_after` / `prior_agent_phase_not_executed`).

### D2 — Brazo explícito `interrupted`
- Match de reentrada incluye `"interrupted"` junto a `in_progress` / `failed` / `blocked` / `awaiting_agents` / `simulated` → `Ok(None)`.
- No se promociona `interrupted` a `executed` por artefactos (ese camino sigue limitado a design `awaiting_agents`/`simulated`/`blocked`).

### D3 — Ledger no `completed` con cola interrupt
- `final_active_status_from_reports`: si algún report tiene `reason == "process_interrupted"` → `"interrupted"` (prioridad junto a status interrupted / `cut_for_interrupt`).
- `stop_after` / `prior_agent_phase_not_executed` / relay siguen `awaiting_agents`.

### D4 — CLI resume
- Allowlist AUT-290 sin cambio (`awaiting_agents` | `interrupted`).
- Vacunas de puerta T6–T7 en `cli_async.rs`.

### D5 — Tests
| ID | Test | Expectativa |
|----|------|-------------|
| T1 | `aut312_resume_skip_relanza_process_interrupted` | `Ok(None)` |
| T2 | `aut312_resume_relanza_interrupted_status` | `Ok(None)` |
| T3 | `aut312_final_status_process_interrupted_not_completed` | `"interrupted"` |
| T4 | `aut312_final_status_stop_after_still_awaiting_agents` | `awaiting_agents` |
| T5 | (regresión) `resume_skip_keeps_forge_already_present` | sin cambio |
| T6 | `aut312_resume_completed_is_illegal_state` | `ILLEGAL_STATE_TRANSITION` |
| T7 | `aut312_resume_interrupted_gate_allows` | no `ILLEGAL_STATE_TRANSITION` |

## Touchpoints
| Archivo | Acción |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/executor.rs` | D1–D3 + T1–T4 |
| `SddIA/engine/execute-process/src/engine/cli_async.rs` | T6–T7 |
| `docs/fixes/aut-312/implementation.md` | este artefacto |
| `docs/fixes/aut-312/execution.md` | oráculos |
