---
feature_name: telemetry-friction-cluster-anomaly-promotion
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Materializacion Tekton — promocion pending_triage y guarda Telegram (AUT-263)
branch_name: feat/telemetry-friction-cluster-anomaly-promotion
persist_ref: docs/features/telemetry-friction-cluster-anomaly-promotion
tracker_ref: AUT-263
document_id: AUT-263
execution_id: "1dd4b726-5f03-4b32-a11e-ed5e03a19993"
agent: tekton
phase: execution
status: executed
verdict: ok
norm_ref: features-documentation-pattern
---

# Implementacion — telemetry-friction-cluster-anomaly-promotion (`AUT-263`)

## Contrato y rollup

- `SddIA/sddia-io/src/execution_telemetry_contracts.rs`: `AnomalyRecord.telegram_notified_at_utc: Option<String>` retrocompatible (`skip_serializing_if`).
- `sddia-telemetry-rollup` types: `FrictionClusterConfig` serializable con defaults `3`/`24`, `normalized()` / `from_optional()`; `FrictionClusterHitDto.duration_ms_impacted`.
- `engine/friction_cluster.rs`: acumula `duration_ms_impacted` y normaliza `cfg` antes de evaluar.
- Puerto `PromoteAnomalyInput` + `record_pending_triage` / `mark_telegram_notified` en `AnomalyStorePort`; adaptador `FsAnomalyStore` con DA-2 y cota 128 B; reexport en `lib.rs`.

## Convergencia execute-process

- `telemetry_reactive.rs`: `resolve_friction_cluster_config` (inputs/env/defaults) y promocion de hits a `.SddIA/telemetry/anomalies/` via `record_pending_triage` (`0` Linear / `0` Kaizen_Alert_Required).
- `materialize_fracture_pbi.rs`: helpers `system_fracture_anomaly_observation` / `system_fracture_fingerprint`; `run` solo `pending_triage` (`linear_create_issue_called: false`).
- `materialize_ci_chronic_failure_pbi.rs`: misma puerta `pending_triage` con `severity: fracture`, `origin: gate`.
- `route_domain_core.rs`: `dispatch_fracture_telegram_with_guard` — idempotencia por `telegram_notified_at_utc` / `fingerprint`.
- `enrich_fracture_pbi_kaizen.rs`: eliminado import muerto `materialize_fracture_pbi` en `#[cfg(test)]` (rompe `-D warnings`).

## Documentacion contractual

- `SddIA/actions/observe-kaizen-friction-cluster.md`: proposito/orquestacion/limites alineados (clusters efimeros; promocion en evaluate; Telegram solo fracture; `0` Linear).
