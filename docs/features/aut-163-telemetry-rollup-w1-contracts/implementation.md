---
feature_name: aut-163-telemetry-rollup-w1-contracts
created: "2026-12-04"
process: feature
purpose: Materialización AUT-163 — ProcessExecutionTelemetry + REF v1.2.0 + ledger telemetryRoot (Filtro A)
branch_name: feat/aut-163-telemetry-rollup-w1-contracts
persist_ref: docs/features/aut-163-telemetry-rollup-w1-contracts
tracker_ref: AUT-163
document_id: PBI-CORE-TELEMETRY-ROLLUP-W1-CONTRACTS
execution_id: "0af9e8c9-a5d6-4da3-a88b-abd495536d26"
agent: tekton
phase: ejecucion
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-163-telemetry-rollup-w1-contracts (`AUT-163`)

## Resumen

Contrato `sddia.process.execution-telemetry` 1.0.0 con DTOs y builders puros en `sddia-io` (FrictionCode, LlmUsage Filtro A, proyección phases/status). Peaje `thermodynamic::run` adjunta `execution_telemetry` en REF v1.2.0 y persiste ledger atómico fail-soft bajo `paths.telemetryRoot`. Paridad `verify-contracts-parity` (14→15 schemas; `x-sddia` tolerado en gate).

## Artefactos

| Pieza | Ruta |
|-------|------|
| Schema | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` |
| DTOs / builders | `SddIA/sddia-io/src/execution_telemetry_*.rs` |
| Peaje cable | `SddIA/engine/execute-process/src/engine/execution_telemetry_peaje.rs` |
| Ledger | `SddIA/engine/execute-process/src/engine/telemetry_execution_ledger.rs` |
| Cumulo | `SddIA/core/cumulo.paths.json` (`telemetryRoot`) |
| Evento | `SddIA/events/telemetry/raw-execution-finished.md` v1.2.0 |

## MAN-30

Builders y mapeos en `sddia-io`; EP solo ensambla args, adjunta payload y adapter FS ledger.

## Filtro A

`LlmUsageDto` usa `Option` sin `unwrap_or(0)`; `build_llm_usage_from_provider` ignora recibo legado degradado.