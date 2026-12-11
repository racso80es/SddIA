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
phases:
  - id: workspace_init
    status: done
  - id: stabilization
    status: done
  - id: design
    status: done
  - id: execution
    status: done
  - id: verification
    status: pending
  - id: doc_closure
    status: pending
  - id: delivery_close
    status: pending
---

# Plan — AUT-209

| Tarea | Entregable | AC |
|-------|------------|-----|
| T1 | `WindowRollupReportDto` + `build_window_report` | Campos de resumen diario presentes |
| T2 | `map_friction_code` + schema + `pareto` normalize | Menos `UNCLASSIFIED` en corpus |
| T3 | Vacunas `aut209_*` + regresión session rollup | 0 fallos; KA-TOR-01 |