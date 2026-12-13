---
feature_name: aut-229-agent-relay-unattended-fail-fast
created: "2026-12-13"
process: bug-fix
phase: execution
branch_name: fix/aut-229-agent-relay-unattended-fail-fast
persist_ref: docs/fixes/aut-229-agent-relay-unattended-fail-fast
tracker_ref: AUT-229
execution_id: "a9b02752-8ec1-414f-a184-535051e32a73"
agent: tekton
---

# Implementation — AUT-229

## H1 — Enrutamiento relay

- `is_configured_for`: con `SDDIA_AGENT_RELAY_IDE` activo retorna `true` para que `executor` no caiga en `enrich_simulated_agent_entry` con nota engañosa.
- `invoke_agent_phase` (rama relay): resuelve `llm_provider` / `resolved_model` vía `AgentRuntimeDiFactory::resolve` (p. ej. `antigravity` desde `.SddIA/llm-runtime.local.json`); mantiene `handler: agent-runtime`, `status: simulated`, nota `SDDIA_AGENT_RELAY_IDE=1; relevo IDE`.

## H2 — Tests

- `configured_for_true_when_relay_active_without_runtime_command`
- `relay_flag_forces_simulated_even_with_command` (assert `llm_provider: antigravity`, `handler: agent-runtime`)
- `fail_fast_without_command_fails_closed_not_simulated`
- `aut229_relay_active_is_configured_for_enables_agent_runtime_path` (módulo `executor`)

## H3 — Build y sellado

- `cargo build --release -p execute-process -p sddia-qa` (`RUSTFLAGS="-D warnings"`)
- `execute-process --seal-capsules` con `write_witness: true`, `write_genome: false`