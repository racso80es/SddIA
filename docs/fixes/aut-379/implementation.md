---
feature_name: aut-379
process: bug-fix
phase: execution
agent: tekton
branch_name: fix/aut-379
persist_ref: docs/fixes/aut-379
pbi_ref: AUT-379
tracker_ref: AUT-379
execution_id: "2a98a4f8-9cbf-493a-8b73-6522eefddb4e"
tekton_verdict: ok
---

# Implementation — AUT-379

## Resumen

- **Contrato (`sddia-io`)**: `LlmPhaseUsageDto` + `by_phase: Vec<LlmPhaseUsageDto>` en `LlmUsageDto`; `SCHEMA_VERSION` permanece `1.1.0`. Schema JSON alineado en `SddIA/contracts/sddia.process.execution-telemetry.schema.json`.
- **Peaje (`sddia-aduana`)**: extractor ampliado a `/data/usage`, `/result/data/usage` y `/result/usage`; slices por fase con sello Filtro A vía `telemetry_receipt`; merge determinista `BTreeMap`; par plano `provider`/`model` derivado (un par → conservar; ≥2 pares completos distintos → `None`; sin last-wins heterogéneo).
- **Agent runtime (`execute-process`)**: `extract_observed_usage_provider` incluye `/result/usage/provider`; test `aut379_extracts_result_usage_provider`.
- **Rollup (`sddia-telemetry-rollup`)**: `aggregate_llm` alimenta `by_provider_model` desde `by_phase` si no vacío; si vacío, fallback al par plano; tests de no-duplicación global.

## Archivos tocados (producto)

| Área | Rutas |
|------|-------|
| IO / schema | `SddIA/sddia-io/src/execution_telemetry_contracts.rs`, `lib.rs`, `mem2_05_guard_tests.rs`; `SddIA/contracts/sddia.process.execution-telemetry.schema.json` |
| Aduana | `SddIA/engine/sddia-aduana/src/engine/execution_telemetry_peaje.rs` |
| Rollup | `SddIA/engine/sddia-telemetry-rollup/src/engine/llm_coverage.rs` + literales en `lib.rs`, `ledger_fs.rs`, `friction_cluster.rs`, `item.rs`, `pareto.rs`, `rework.rs`, `window.rs`, `types/memory_usage.rs` |
| Execute-process | `SddIA/engine/execute-process/src/engine/agent_runtime.rs`, `tests/telemetry_reactive.rs` |
| QA fixtures | `SddIA/tools/sddia-qa/src/lib.rs`, `telemetry_execution.rs`, `telemetry_rollup.rs` |

## Alcance respetado

- `0` cambios en `SddIA/sddia-core/`.
- `0` handlers nuevos; `0` deps nuevas en `execute-process/Cargo.toml`.
- AUT-377 / `refine-item` sin tocar; `antigravity-cli-executor` sin mutar.

## Oráculos

Ver `execution.md` (sesión Tekton) y `oracle-green.log` (corrida previa con `telemetry_reactive`, `seal-capsules`).

## P7

`aut354_ac3_p7_line_budget`: verde (LOC `execute-process/src/` ≤ 109000).
