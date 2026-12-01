---
feature_name: aut-154-timeout-resume-deadlock
created: "2026-12-01"
process: bug-fix
branch_name: fix/aut-154-timeout-resume-deadlock
persist_ref: docs/fixes/aut-154-timeout-resume-deadlock
tracker_ref: AUT-154
execution_id: "e55845b3-bf82-4388-9d83-2504ec28c838"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-154

## Cambios

### L1 — Propagación timeout Rust → Python
- `agent_runtime.rs`: `build_agent_command` exporta `SDDIA_AGENT_RUNTIME_TIMEOUT_SECS` (y `_EJECUCION` en fases `ejecuc*`) con el valor **ya floored** (suelo 2400).
- Payload CLI incluye `timeout_secs` + `timeout_floor_applied`.
- Resultado success del adaptador CLI rellena `timeout_secs` en el entry (paridad con path timeout).
- `kalma2-agent-runtime-cursor.py`: `MIN_EXECUTION_TIMEOUT_SECS=2400`; `resolve_timeout_secs(phase, explicit=...)` aplica suelo en `ejecuc*`; `run_agent_phase` pasa `doc["timeout_secs"]` a `run_cli`.

### L2 — Forense TimeoutExpired
- `run_cli` captura `TimeoutExpired` conservando `stdout`/`stderr` parciales vía `_decode_proc_pipe`.

### L3 — Resume petrificado
- `resume_skip_or_block`: skipped con reason `prior_agent_phase_not_executed` → `Ok(None)` (igual que `stop_after`).
- `forge_already_present` / resto siguen `Ok(Some(kept))`.

### L4 — Tests
- Rust: `payload_and_child_env_propagate_execution_timeout_floor`, `resume_skip_relanza_prior_agent_phase_not_executed`, `resume_skip_keeps_forge_already_present`, `resume_skip_relanza_stop_after`.
- Python: T2–T6 en `test_kalma2_runtime_timeout.py` (suelo 2400 + preservación pipes).

## Touchpoints
| Archivo | Acción |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | timeout payload/env + test T1 |
| `SddIA/engine/execute-process/src/engine/executor.rs` | resume relaunch + T7–T9 |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | suelo + explicit + TimeoutExpired |
| `SddIA/scripts/tools/test_kalma2_runtime_timeout.py` | T2–T6 |
