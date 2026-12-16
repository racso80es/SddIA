---
feature_name: aut-262-anomalies-store-record-friction
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Materializacion Tekton del almacen de anomalias y record-friction (AUT-262)
branch_name: feat/aut-262-anomalies-store-record-friction
persist_ref: docs/features/aut-262-anomalies-store-record-friction
tracker_ref: AUT-262
document_id: AUT-262
execution_id: "4bdfc613-4d72-4edd-9ec3-73b621b823c8"
anchor_sha: "48602be3"
baseline_head: "032d2855"
agent: tekton
phase: execution
status: executed
verdict: ok
norm_ref: features-documentation-pattern
---

# Implementacion — aut-262-anomalies-store-record-friction (`AUT-262`)

- `SddIA/core/cumulo.paths.json`: `paths.telemetryAnomaliesRel` = `anomalies/`.
- `sddia-telemetry-rollup`: `AnomalyStorePort`, `FsAnomalyStore`, `anomalies_rel_path_from_cumulo`, cota `MAX_ANOMALY_FILENAME_BYTES` 128, escritura `.json.tmp` con `sync_all` y `rename`, acumulacion idempotente, cero backfill.
- Contratos `AUT-261` en `sddia-io` sin cambios.
- `sddia-qa`: modulo `record_friction`, despacho `record-friction` y registro en `qa_command_slugs` / `QA_CLI_FLAG_TABLE`.
- DAG preservado: `sddia-io` -> `sddia-telemetry-rollup` -> `execute-process` y `sddia-qa`.
