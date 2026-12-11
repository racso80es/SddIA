---
feature_name: aut-209-telemetry-daily-rollup-enrichment
created: "2026-12-11"
process: feature
branch_name: feat/aut-209-telemetry-daily-rollup-enrichment
persist_ref: docs/features/aut-209-telemetry-daily-rollup-enrichment
document_id: PBI-CORE-TELEMETRY-DAILY-ROLLUP-ENRICHMENT
tracker_ref: AUT-209
execution_id: "c84246f3-17d8-4f64-8186-4819413af711"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — AUT-209

Semilla refinada en Linear (`effort_est: S`). Enriquecer `WindowRollupReportDto` / `daily_rollup` con métricas ya disponibles a nivel ítem y reclasificar fricciones observadas en ventana sin romper claves existentes (`AC-4`).

## D1 — Laudos

| Ref | Laudo |
|-----|--------|
| **L-WINDOW** | Añadir `duration_ms_total`, `rework_duration_ms`, `rework_ratio`, `blocked_phases`, `by_tracker_ref` (`BTreeMap`) a `build_window_report`. |
| **L-FRICTION** | `map_friction_code` + re-normalización en `friction_pareto` para corpus `2026-12-07`: `EVOL_MATERIAL_UNREGISTERED`, `DOC_COHERENCE`, `PRE_PR_SUITE_FAIL`. |
| **L-SCHEMA** | Sincronizar `FrictionCodeDto` con `sddia.process.execution-telemetry.schema.json`. |
| **L-OUT** | Sin escrituras fuera de `.SddIA/telemetry/`; JSON retrocompatible (solo campos nuevos). |