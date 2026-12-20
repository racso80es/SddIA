---
feature_name: pbi-mem2-05-session-close-telemetry
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/pbi-mem2-05-session-close-telemetry
persist_ref: docs/features/pbi-mem2-05-session-close-telemetry
pbi_ref: AUT-308
document_id: PBI-MEM2-05
execution_id: "37094da9-4201-4e11-841c-00116c44ba00"
refinement_execution_id: "d707e3a2-c697-4d38-ab84-7c884e7b885d"
norm_ref: features-documentation-pattern
agent: tekton
phase: Ejecución
status: ready-for-resume
---

# Implementación — pbi-mem2-05-session-close-telemetry

## Resumen

Bloque determinista `memory_usage` en el sobre de cierre `SessionRollupEnvelopeDto` (hermano de `report`), alimentado por canal lateral `memory-queries/` desde el productor AUT-307. `ProcessExecutionTelemetryDto` 1.1.0 permanece cerrado (`deny_unknown_fields`).

## T0 — DTO + envelope

- Nuevo `SddIA/engine/sddia-telemetry-rollup/src/types/memory_usage.rs`: `SessionMemoryUsageDto`, `ContractVersionHealthDto`, `MemoryQuerySampleDto`, `aggregate_memory_samples`, `proxy_token_cost_bytes`.
- `SessionRollupEnvelopeDto.memory_usage: Option<…>` con `serde(default, skip_serializing_if)` en `daily_rollup_fs.rs`.
- Exports en `lib.rs` / `types/mod.rs`.

## T1 — Canal lateral productor

- Nuevo `adapters/memory_queries_fs.rs`: write/load bajo `telemetryRoot/memory-queries/<YYYY-MM-DD>/<id>.json` (basename ≤ 128 B; 0 abs host).
- `bounded_agent_memory.rs`: tras outcome Inject/Abstain mide duración, tokens proxy, handshake opcional y persiste muestra; Tekton skip no escribe muestra; fallo de puerto → abstención con `memory_query_error`.

## T2 — Agregación session-close

- `materialize_telemetry_session_rollup` carga muestras en ventana `[since, closed]`, agrega y asigna `memory_usage: Some(...)` (ceros si no hay muestras).
- Idempotencia `write_session` contempla el campo vía igualdad lógica JSON.

## T3 — Guardianes ledger / DOMAIN_BLIND

- `sddia-io/src/mem2_05_guard_tests.rs`: SCHEMA_VERSION 1.1.0 + rechazo de `useful_hit_rate` en DTO ejecución.
- `ledger_fs::mem2_05_tests`: histórico 1.1.0 carga en `load_executions`.
- Guards tipados en rollup: tipos de memoria no viven en el DTO de ejecución.

## Touchpoints

| Path | Cambio |
|------|--------|
| `engine/sddia-telemetry-rollup/src/types/memory_usage.rs` | nuevo |
| `engine/sddia-telemetry-rollup/src/adapters/memory_queries_fs.rs` | nuevo |
| `engine/sddia-telemetry-rollup/src/adapters/daily_rollup_fs.rs` | envelope + tests |
| `engine/sddia-telemetry-rollup/src/adapters/ledger_fs.rs` | AC-3 |
| `engine/sddia-telemetry-rollup/src/{lib,adapters/mod,types/mod}.rs` | wiring |
| `engine/execute-process/src/engine/bounded_agent_memory.rs` | samples |
| `engine/execute-process/src/engine/telemetry_reactive.rs` | aggregate close |
| `sddia-io/src/{lib.rs,mem2_05_guard_tests.rs}` | AC-2/AC-4 |

**Fuera de alcance respetado:** sin bump ledger 1.1.0; sin reopen query MEM2-04; sin tipos SE en `sddia-io`; sin `docs/todos/`.
