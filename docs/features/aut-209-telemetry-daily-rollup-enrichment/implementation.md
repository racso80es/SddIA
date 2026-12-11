---
feature_name: aut-209-telemetry-daily-rollup-enrichment
created: "2026-12-11"
process: feature
branch_name: feat/aut-209-telemetry-daily-rollup-enrichment
persist_ref: docs/features/aut-209-telemetry-daily-rollup-enrichment
document_id: PBI-CORE-TELEMETRY-DAILY-ROLLUP-ENRICHMENT
tracker_ref: AUT-209
execution_id: "c84246f3-17d8-4f64-8186-4819413af711"
agent: tekton
---

# Implementación — AUT-209

## Cambios

| Área | Fichero | Detalle |
|------|---------|---------|
| DTO ventana | `SddIA/engine/sddia-telemetry-rollup/src/types/report.rs` | `TrackerRefWindowSummaryDto`; campos de enriquecimiento en `WindowRollupReportDto`. |
| Agregación | `window.rs`, `item.rs` | `compute_rework` / `blocked_phases_for_runs` / `by_tracker_ref`. |
| Fricción | `pareto.rs`, `execution_telemetry_contracts.rs` | Re-mapeo `UNCLASSIFIED`; `DocCoherence`, `PrePrSuiteFail`. |
| Contrato | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | Enum ampliado. |
| CLI | `telemetry_rollup.rs` | Test forma serializada. |

## Vacunas

`sddia-io::aut209_friction_corpus_typed`, `sddia-telemetry-rollup::aut209_*`, `sddia-qa::aut209_daily_rollup_report_shape_serializes_enrichment`.