---
feature_name: aut-209-telemetry-daily-rollup-enrichment
created: "2026-12-11"
process: feature
branch_name: feat/aut-209-telemetry-daily-rollup-enrichment
persist_ref: docs/features/aut-209-telemetry-daily-rollup-enrichment
document_id: PBI-CORE-TELEMETRY-DAILY-ROLLUP-ENRICHMENT
tracker_ref: AUT-209
execution_id: "c84246f3-17d8-4f64-8186-4819413af711"
agent: dedalo
---

# Especificación — AUT-209

## Alcance

1. `WindowRollupReportDto` (`report.rs`) + `build_window_report` (`window.rs`): campos de resumen de ventana alineados con `ItemRollupReportDto` / `L-REWORK`.
2. `TrackerRefWindowSummaryDto` embebido en `by_tracker_ref`.
3. `map_friction_code` (`execution_telemetry_contracts.rs`) y normalización en `pareto.rs` para entradas históricas `UNCLASSIFIED`.
4. Schema `sddia.process.execution-telemetry.schema.json`: `DOC_COHERENCE`, `PRE_PR_SUITE_FAIL`.

## Oráculos

- `cargo test -p sddia-io --lib aut209`
- `cargo test -p sddia-telemetry-rollup --lib aut209`
- `cargo test -p sddia-qa aut209`
- Regresión `execute-process --lib ac_session_writes_daily_rollup`

## Fuera de alcance

`AUT-179`, `AUT-171`, estimación `cost_usd_total` sin tarifa LLM.