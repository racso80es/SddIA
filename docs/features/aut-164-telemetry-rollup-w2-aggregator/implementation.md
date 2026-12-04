---
feature_name: aut-164-telemetry-rollup-w2-aggregator
created: "2026-12-04"
process: feature
purpose: Materialización AUT-164 Ola 2 — sddia-telemetry-rollup + CLI sddia-qa telemetry-rollup
branch_name: feat/aut-164-telemetry-rollup-w2-aggregator
persist_ref: docs/features/aut-164-telemetry-rollup-w2-aggregator
tracker_ref: AUT-164
document_id: PBI-CORE-TELEMETRY-ROLLUP-W2-AGGREGATOR
execution_id: "354b4142-9ebc-4ed3-9778-f5c3134d35f3"
agent: tekton
phase: ejecucion
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-164-telemetry-rollup-w2-aggregator (`AUT-164`)

## Resumen

Crate librería `sddia-telemetry-rollup` bajo `SddIA/engine/` con motor DI (`TelemetrySourcePort` / `RollupOutputPort` / `ClockPort` reusado / `KaizenSignalSinkPort`). Consultas `ByTrackerRef` y `ByWindow` con fórmulas L-REWORK / L-PCTL / L-PARETO / L-LLM (Filtro A). Composition root en `sddia-qa telemetry-rollup --json`. Sin fila en `tools/index.md`. Cero mutación `execute-process/src/` (MAN-30).

## Artefactos

| Pieza | Ruta |
|-------|------|
| Crate | `SddIA/engine/sddia-telemetry-rollup/` |
| default-members | `SddIA/Cargo.toml` += `engine/sddia-telemetry-rollup` |
| Reexport Clock | `sddia-process-guard` → `ClockPort` / `FakeClock` |
| CLI módulo | `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` |
| Dispatch | `SddIA/tools/sddia-qa/src/main.rs` + deps Cargo |
| Ledger adapter | `adapters/ledger_fs.rs` vía `paths.telemetryRoot` |
| SystemClock | `adapters/system_clock.rs` (solo CR/adapters) |

## Puertos / DI

- `TelemetrySourcePort::load_executions`
- `RollupOutputPort::emit`
- `ClockPort` / `FakeClock` desde `sddia-process-guard` (sin duplicar)
- `KaizenSignalSinkPort` inyectado; **no** emitido en caminos felices (Ola 3)
- Fakes: `FakeTelemetrySource`, `FakeRollupOutput`, `FakeKaizenSignalSink`

## CLI

```text
sddia-qa telemetry-rollup --tracker-ref <ID> --json
sddia-qa telemetry-rollup --since <ISO8601> --until <ISO8601> --json
```

Envelope: `{ "exitCode": 0, "report": …, "success": true }` (claves ordenadas). `--json` obligatorio.

## Invariantes

- Núcleo `src/engine/**`: sin `std::fs` / `std::process` / `SystemTime` / `Instant`
- Sin `est_cost_usd` estimado; sin estimar `unavailable`
- Sin cápsula nueva / sin `tools/index.md`
- Oráculo rojo pre-forja: `oracle-red.log`
