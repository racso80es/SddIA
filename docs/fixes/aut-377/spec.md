---
feature_name: aut-377
created: "2027-01-01"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-377
persist_ref: docs/fixes/aut-377
pbi_ref: AUT-377
tracker_ref: AUT-377
status: ready_for_execution
dedalo_verdict: ok
execution_id: "7c350657-84ce-4c33-809f-31d17e0c85b9"
scope: "refine-item: propagar runtime_response de Mayeuta en execution_report.phases hacia build_peaje_execution_telemetry"
---

# Spec — AUT-377: `runtime_response` en refine-item para peaje LLM

## Problema

`refine-item` construye `execution_report.phases` vía `phases_for_terminal` sin `runtime_response`. `emit_refine_ledger` alimenta `build_peaje_execution_telemetry` con esas fases; `provider_usage_from_state` no encuentra usage y sella `llm_usage.source = unavailable` aunque Mayeuta devolvió `data.usage` o `result.usage`.

## Solución (quirúrgica)

| Touchpoint | Cambio |
|------------|--------|
| `execute-process/.../refine_item/run.rs` | Parámetro `mayeuta_runtime_response` en `phases_for_terminal`; captura desde `agent_entry` tras `invoke_agent_phase`; propagación en terminales `refined` / `needs_clarification` / fallos Mayeuta. |
| Tests `--lib` | Módulo `aut377_refine_mayeuta_runtime_usage`: `data.usage`, `result.usage`, `unavailable`, nombre ledger ≤ 128 bytes. |

Fuera de alcance: `sddia-core/`, `sddia-io/`, nuevos handlers, nuevas deps en `execute-process/Cargo.toml`.

## Criterios de cierre

- **AC-1:** Fases con `runtime_response` → ledger `provider_reported` con tokens/provider/model cuando el runtime los emite.
- **AC-2:** Tests `aut377_` verdes en `execute-process --lib`.