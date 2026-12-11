---
feature_name: aut-209-telemetry-daily-rollup-enrichment
created: "2026-12-11"
process: feature
branch_name: feat/aut-209-telemetry-daily-rollup-enrichment
persist_ref: docs/features/aut-209-telemetry-daily-rollup-enrichment
document_id: PBI-CORE-TELEMETRY-DAILY-ROLLUP-ENRICHMENT
tracker_ref: AUT-209
execution_id: "c84246f3-17d8-4f64-8186-4819413af711"
---

# Objetivos — aut-209-telemetry-daily-rollup-enrichment

## Misión

El consolidado diario daily_rollup de telemetry-rollup debe incluir duration_ms_total, rework_duration_ms, rework_ratio, blocked_phases, by_tracker_ref; map_friction_code debe tipificar EVOL_MATERIAL_UNREGISTERED, DOC_COHERENCE, PRE_PR_SUITE_FAIL. Retrocompatibilidad AC-4. Tests en sddia-telemetry-rollup, sddia-io, sddia-qa.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
