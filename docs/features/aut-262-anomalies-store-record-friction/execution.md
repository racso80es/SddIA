---
feature_name: aut-262-anomalies-store-record-friction
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Cierre de forja Tekton — almacén anomalies/ y record-friction (AUT-262)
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
items_applied:
  - ola0_red_oracles_anomalies
  - cumulo_and_anomaly_fs_store
  - sddia_qa_record_friction_cli_and_manifest
  - tempdir_lib_vaccines_da2_ecryptfs
  - release_kator01_gates_doc_close
phases_closed:
  - ola0_red_oracles_anomalies
  - cumulo_and_anomaly_fs_store
  - sddia_qa_record_friction_cli_and_manifest
  - tempdir_lib_vaccines_da2_ecryptfs
  - release_kator01_gates_doc_close
norm_ref: features-documentation-pattern
---

# Ejecución — aut-262-anomalies-store-record-friction (`AUT-262`)

## Fases

| id | status |
|----|--------|
| ola0_red_oracles_anomalies | done |
| cumulo_and_anomaly_fs_store | done |
| sddia_qa_record_friction_cli_and_manifest | done |
| tempdir_lib_vaccines_da2_ecryptfs | done |
| release_kator01_gates_doc_close | done |

## Evidencia

- Ola 0: `telemetryAnomaliesRel` ausente; `record-friction --json` exit 1 (`comando desconocido`); `aut262_fn_count` 0. Registro en `oracle-red.log`.
- Cúmulo: `paths.telemetryAnomaliesRel` = `anomalies/`. Puerto `AnomalyStorePort` y adaptador `FsAnomalyStore` con escritura atómica, acumulación por fingerprint y `pareto_score = occurrences * duration_ms_impacted`.
- CLI: `sddia-qa record-friction [--request-file <path>] --json`. Manifiesto: slug `record-friction` con `--json` y `--request-file`.
- `--lib` `sddia-telemetry-rollup`: 45 passed, 0 failed, 6 `aut262_*`.
- `--lib` `sddia-qa`: 51 passed, 0 failed, `aut272_cli_flags_parity_with_slugs` y 4 `aut262_record_friction_*`.
- Release selectivo: `cargo build --release -p sddia-telemetry-rollup -p sddia-qa -p execute-process` con `RUSTFLAGS=-D warnings`. Exit 0.
- Sellado: `--seal-capsules` names `sddia-qa` y `execute-process`, `write_genome` false, `write_witness` true. `count_ok` 2, `count_err` 0.
- KA-TOR-01 post-sellado: `binary_count` 41, `crate_count` 41, `stale_count` 0, `missing_count` 0, `success` true.
- `gate-eda-unit-no-real-backend --json`: `ok` true, `violation_count` 0, `scanned_files` 384.
- `verify-contracts-parity --json`: `ok` true.
- `capabilities-manifest --json`: `record-friction` en `qa_commands[]` con `cli_flags` `--json` y `--request-file`.
- `gate-no-env-bypass --json`: exit 1, `violation_count` 1 en `SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs` linea 18. Fuera del touch list de AUT-262 (presente en la linea base).
