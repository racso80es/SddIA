---
feature_name: telemetry-anomaly-recovery-hysteresis
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Materialización Tekton de la histéresis de recuperación (AUT-264)
branch_name: feat/telemetry-anomaly-recovery-hysteresis
persist_ref: docs/features/telemetry-anomaly-recovery-hysteresis
tracker_ref: AUT-264
document_id: AUT-264
execution_id: "5749a256-8b49-4ed5-a837-2d8273018721"
anchor_sha: "48602be3"
agent: tekton
phase: execution
status: executed
verdict: ok
norm_ref: features-documentation-pattern
---

# Implementación — telemetry-anomaly-recovery-hysteresis (`AUT-264`)

- Contrato en `SddIA/sddia-io/src/execution_telemetry_contracts.rs`: `recovered_at_utc` y `clean_windows_count` con `serde(default)`.
- Núcleo puro en `SddIA/engine/sddia-telemetry-rollup/src/engine/hysteresis.rs`: `resolve_clean_windows_threshold` (`0` → `1`), `decide_absence`, `reobserve`.
- Puerto `AnomalyStorePort`: `list_anomalies`, `persist_anomaly_update`, `apply_clean_window`.
- Adaptador `FsAnomalyStore`: lista `*.json`, persiste con `.json.tmp` + `rename` solo cuando la decisión marca `write`.
- Cero ediciones en el fagocito de fracturas y cero dependencia de su ledger.
