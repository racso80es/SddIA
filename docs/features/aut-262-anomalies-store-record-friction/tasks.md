---
feature_name: aut-262-anomalies-store-record-friction
created: "2026-12-16"
process: feature
phase: design
branch_name: feat/aut-262-anomalies-store-record-friction
persist_ref: docs/features/aut-262-anomalies-store-record-friction
tracker_ref: AUT-262
document_id: AUT-262
execution_id: "4bdfc613-4d72-4edd-9ec3-73b621b823c8"
anchor_sha: "48602be3"
baseline_head: "032d2855"
effort_est: M
value_class: CAPACIDAD
agent: dedalo
status: ready-for-execution
norm_ref: features-documentation-pattern
resume: true
---

# Tareas — AUT-262: Almacén atómico `.SddIA/telemetry/anomalies/` e ingesta `sddia-qa record-friction`

Lista operativa alineada 1:1 con los slugs de `plan.md:phases` (`ola0_red_oracles_anomalies`, `cumulo_and_anomaly_fs_store`, `sddia_qa_record_friction_cli_and_manifest`, `tempdir_lib_vaccines_da2_ecryptfs`, `release_kator01_gates_doc_close`).

Relevo Tekton: `resume: true`, `execution_id: 4bdfc613-4d72-4edd-9ec3-73b621b823c8`, `feature_name: aut-262-anomalies-store-record-friction`, `branch_name: feat/aut-262-anomalies-store-record-friction`, `base_branch: main`.

## Fase `ola0_red_oracles_anomalies`

- [x] **T0.1** Verificar estado base en rama `feat/aut-262-anomalies-store-record-friction` mediante `sddia-qa repo-baseline-status --json` y existencia de `objectives.md`, `clarify.md`, `spec.md`, `plan.md`, `tasks.md` y `tasks.json` bajo `persist_ref`.
- [x] **T0.2** Capturar `oracle-red.log`: ausencia de `paths.telemetryAnomaliesRel` en `SddIA/core/cumulo.paths.json`; invocación `sddia-qa record-friction --json` fallando por comando desconocido; ausencia de tests `aut262_*` en `sddia-telemetry-rollup` y `sddia-qa`.

## Fase `cumulo_and_anomaly_fs_store`

- [x] **T1.1** Añadir `"telemetryAnomaliesRel": "anomalies/"` bajo `paths` en `SddIA/core/cumulo.paths.json` (L127–L131).
- [x] **T1.2** Crear puerto `SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs` (`AnomalyStorePort`, `AnomalyStoreError`, `RecordAnomalyObservation`, `PersistedAnomalyResult`) y registrarlo en `src/ports/mod.rs`.
- [x] **T1.3** Implementar adaptador `SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs` (`FsAnomalyStore`, `anomaly_json_filename`, `MAX_ANOMALY_FILENAME_BYTES = 128`, resolución dinámica DA-2 desde Cúmulo, escritura atómica `.json.tmp -> rename` + `sync_all`, acumulación idempotente por `anomaly_fingerprint`, `pareto_score = occurrences * duration_ms_impacted`, `0` backfill y validación DA-2 pre-escritura).
- [x] **T1.4** Exportar puerto y adaptador en `SddIA/engine/sddia-telemetry-rollup/src/adapters/mod.rs` y `src/lib.rs`, preservando el DAG `sddia-io -> sddia-telemetry-rollup -> {execute-process, sddia-qa}`.

## Fase `sddia_qa_record_friction_cli_and_manifest`

- [x] **T2.1** Crear módulo `SddIA/tools/sddia-qa/src/record_friction.rs` con `RecordFrictionRequestDto` (`#[serde(deny_unknown_fields)]`), validación de `origin` (`BoundaryBackend` | `Agent`), ingesta vía `sddia_io::read_capsule_json_from_args` / `resolve_capsule_json_with`, `output_schema()` autocontenido (`DOMAIN_BLIND`, descubrible por `AUT-257`) y guardia DA-2 (`json_has_absolute_host_paths`).
- [x] **T2.2** Declarar `pub mod record_friction;` en `SddIA/tools/sddia-qa/src/lib.rs`.
- [x] **T2.3** Exponer `record-friction [--request-file <path>] --json` en `usage()` y `match cmd` de `SddIA/tools/sddia-qa/src/main.rs`.
- [x] **T2.4** Registrar `"record-friction"` en `qa_command_slugs()` y `QA_CLI_FLAG_TABLE` (`F_RECORD_FRICTION`: `--json`, `--request-file <PATH>`) dentro de `SddIA/tools/sddia-qa/src/capabilities_manifest.rs`.

## Fase `tempdir_lib_vaccines_da2_ecryptfs`

- [x] **T3.1** Añadir tests unitarios `--lib` (`aut262_*`) en `SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs` con `TempDir` aislado (`0` mutaciones en `.SddIA/` real, `0` literales prohibidos por `gate-eda-unit-no-real-backend`): resolución Cúmulo, atómica `.json.tmp -> rename`, acumulación idempotente (`occurrences == 2`), `0` backfill, cota `file_name.len() <= 128` B bajo `ecryptfs` y rechazo DA-2.
- [x] **T3.2** Añadir tests unitarios `--lib` (`aut262_*`) en `SddIA/tools/sddia-qa/src/record_friction.rs` con `TempDir` aislado: `--request-file`, stdin no-TTY, rechazo fail-closed de TTY / JSON malformado / campos desconocidos / orígenes `Engine` o `Gate`, acumulación a `occurrences == 2`, `output_schema` y `0` fugas DA-2 en disco y `stdout`.
- [x] **T3.3** Ejecutar `sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib` y `sddia-qa run-cargo-test --json -- -p sddia-qa --lib` confirmando `aut262_*` y `aut272_cli_flags_parity_with_slugs` en verde.

## Fase `release_kator01_gates_doc_close`

- [x] **T4.1** Compilar binario release afectado (`sddia-qa`) y verificar `KA-TOR-01` (`sddia-qa verify-compiled-capsules --json`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`).
- [x] **T4.2** Ejecutar `gate-eda-unit-no-real-backend --json`, `capabilities-manifest --json` (verificando `"record-friction"`), `verify-contracts-parity --json` y `gate-no-env-bypass --json`, capturando `oracle-green.log`.
- [x] **T4.3** Cerrar cascada documental (`implementation.md`, `execution.md`, actualizar `plan.md:phases` -> `done` y `tasks.md` -> `[x]`), purgar temporales `/tmp/` y validar `0` mutaciones indebidas en `.SddIA/` real y `stash@{0}` (`ecc8dcdf`) intacto.
