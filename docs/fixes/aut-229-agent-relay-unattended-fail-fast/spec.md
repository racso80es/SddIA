---
feature_name: aut-229-agent-relay-unattended-fail-fast
created: "2026-12-13"
process: bug-fix
phase: design
branch_name: fix/aut-229-agent-relay-unattended-fail-fast
persist_ref: docs/fixes/aut-229-agent-relay-unattended-fail-fast
tracker_ref: AUT-229
document_id: PBI-FIX-RELAY-DIAGNOSTIC-UNATTENDED
execution_id: "a9b02752-8ec1-414f-a184-535051e32a73"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-229 relay IDE y unattended_policy fail_fast

## Misión

Corregir el enrutamiento de fases `agent:*` cuando `SDDIA_AGENT_RELAY_IDE=1` y el fallo cerrado bajo `unattended_policy=fail_fast` sin comando CLI.

## Criterios de cierre (issue)

| ID | Criterio |
|----|----------|
| AC-1 | Con `SDDIA_AGENT_RELAY_IDE=1`, `executor` invoca `invoke_agent_phase`; `phase_reports` llevan `handler: agent-runtime`, `note` de relevo IDE, `status: simulated`, `llm_provider` real (no `"sin SDDIA_AGENT_RUNTIME_COMMAND"`). |
| AC-2 | Con `unattended_policy=fail_fast` y `command` ausente, `invoke_agent_phase` → `status: failed`, `error_code: ERR_PROVIDER_UNATTENDED_UNSUPPORTED` (sin degradar a `enrich_simulated_agent_entry`). |
| AC-3 | Tests `cargo test -p execute-process --lib` en `agent_runtime::` y `executor::`. |
| AC-4 | KA-TOR-01: `41/41`, `stale_count: 0`, `missing_count: 0`. |

## Touchpoints

- `SddIA/engine/execute-process/src/engine/agent_runtime.rs` (`is_configured_for`, `invoke_agent_phase` relay, adapters fail_fast)
- `SddIA/engine/execute-process/src/engine/executor.rs` (rama `agent:*`)