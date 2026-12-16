---
feature_name: aut-262-anomalies-store-record-friction
created: "2026-12-16"
process: feature
purpose: Blueprint de ejecución — almacén atómico .SddIA/telemetry/anomalies/ y primitiva JSON sddia-qa record-friction (AUT-262)
phases:
  - id: ola0_red_oracles_anomalies
    status: done
  - id: cumulo_and_anomaly_fs_store
    status: done
  - id: sddia_qa_record_friction_cli_and_manifest
    status: done
  - id: tempdir_lib_vaccines_da2_ecryptfs
    status: done
  - id: release_kator01_gates_doc_close
    status: done
branch_name: feat/aut-262-anomalies-store-record-friction
persist_ref: docs/features/aut-262-anomalies-store-record-friction
tracker_ref: AUT-262
document_id: AUT-262
depends_on:
  - AUT-261
related:
  - AUT-257
  - AUT-261
execution_id: "4bdfc613-4d72-4edd-9ec3-73b621b823c8"
anchor_sha: "48602be3"
baseline_head: "032d2855"
effort_est: M
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-262-anomalies-store-record-friction (`AUT-262`)

Plan estructurado en 5 fases secuenciales listas para ejecución por Tekton (`--resume` en Tiempo 2), alineado 1:1 con `spec.md`, `tasks.md` y `tasks.json`.

## Fases declarativas (ejecutables por Tekton)

### 1. `ola0_red_oracles_anomalies`
- Verificar estado de rama `feat/aut-262-anomalies-store-record-friction` (`repo-baseline-status --json`) y presencia de artefactos de diseño en `persist_ref`.
- Capturar `oracle-red.log` demostrando pre-PBI:
  - Ausencia de `paths.telemetryAnomaliesRel` en `SddIA/core/cumulo.paths.json`.
  - `<sddia-qa> record-friction --json` devuelve comando desconocido (`exit != 0`).
  - Ausencia de tests `aut262_*` en `sddia-telemetry-rollup` y `sddia-qa`.

### 2. `cumulo_and_anomaly_fs_store`
- Declarar `"telemetryAnomaliesRel": "anomalies/"` bajo `paths` en `SddIA/core/cumulo.paths.json` (L127–L131).
- Crear puerto `SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs` (`AnomalyStorePort`, `AnomalyStoreError`, `RecordAnomalyObservation`, `PersistedAnomalyResult`) y exportarlo en `ports/mod.rs`.
- Crear adaptador `SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs` (`FsAnomalyStore`, `anomaly_json_filename`, `MAX_ANOMALY_FILENAME_BYTES`, `anomalies_rel_path_from_cumulo`), reutilizando `stem_for_dedupe_key` (`<= 128` B incl. `.json.tmp`), escritura atómica `.json.tmp -> rename` + `sync_all`, acumulación idempotente por `anomaly_fingerprint`, `pareto_score = occurrences * duration_ms_impacted`, `0` backfill y validación DA-2 pre-escritura.
- Re-exportar símbolos públicos en `SddIA/engine/sddia-telemetry-rollup/src/adapters/mod.rs` y `src/lib.rs`, preservando el DAG `sddia-io -> sddia-telemetry-rollup -> {execute-process, sddia-qa}`.

### 3. `sddia_qa_record_friction_cli_and_manifest`
- Crear `SddIA/tools/sddia-qa/src/record_friction.rs` con `RecordFrictionRequestDto` (`deny_unknown_fields`), validación estricta de `origin` (`BoundaryBackend` | `Agent`), entrada vía `sddia_io::read_capsule_json_from_args` / `resolve_capsule_json_with`, `output_schema()` autocontenido (`DOMAIN_BLIND`, descubrible por `AUT-257`), guardia DA-2 (`json_has_absolute_host_paths`) y emisión de `stdout` 100 % JSON puro.
- Exponer `pub mod record_friction;` en `SddIA/tools/sddia-qa/src/lib.rs`.
- Conectar `"record-friction"` en `usage()` y `match cmd` de `SddIA/tools/sddia-qa/src/main.rs`.
- Registrar `"record-friction"` y sus flags (`--json`, `--request-file <PATH>`) en `qa_command_slugs()` y `QA_CLI_FLAG_TABLE` de `SddIA/tools/sddia-qa/src/capabilities_manifest.rs`.

### 4. `tempdir_lib_vaccines_da2_ecryptfs`
- Implementar tests unitarios `--lib` en `anomaly_fs.rs` (`aut262_*`) bajo `TempDir` aislado (`0` mutaciones en `.SddIA/` real y `0` literales prohibidos por `gate-eda-unit-no-real-backend`): resolución Cúmulo, escritura atómica, acumulación idempotente (`occurrences == 2`), `0` backfill, cota `<= 128` B ante `fingerprint`/`raw_code` largos, y rechazo DA-2.
- Implementar tests unitarios `--lib` en `record_friction.rs` (`aut262_*`) bajo `TempDir`: `--request-file`, stdin no-TTY, rechazo fail-closed de TTY / JSON malformado / campos desconocidos / `origin` `Engine` o `Gate`, acumulación a `occurrences == 2`, `output_schema` y `0` fugas DA-2 en disco y `stdout`.
- Ejecutar pruebas vía `sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib` y `sddia-qa run-cargo-test --json -- -p sddia-qa --lib` (incluyendo `aut272_cli_flags_parity_with_slugs`).

### 5. `release_kator01_gates_doc_close`
- Compilar release (`cd SddIA && CARGO_TARGET_DIR=$PWD/target cargo build --release -p sddia-qa`) y verificar `KA-TOR-01` (`sddia-qa verify-compiled-capsules --json`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`).
- Ejecutar gates QA: `gate-eda-unit-no-real-backend --json`, `capabilities-manifest --json` (verificando `record-friction` en `qa_commands[]`), `verify-contracts-parity --json` y `gate-no-env-bypass --json`.
- Capturar `oracle-green.log`, actualizar `plan.md` (`phases` -> `done`), `tasks.md` (`[x]`), `implementation.md`, `execution.md` y preparar cierre para Argos (`validacion.md`), asegurando `0` residuos en `/tmp/` y worktree limpio sin mutaciones accidentales en `.SddIA/` ni en `stash@{0}`.

## Tabla de tareas y dependencias

| Fase | Tareas | Depende de | Oráculo principal |
|---|---|---|---|
| `ola0_red_oracles_anomalies` | `T0.1`, `T0.2` | — | `oracle-red.log` |
| `cumulo_and_anomaly_fs_store` | `T1.1`, `T1.2`, `T1.3`, `T1.4` | `ola0_red_oracles_anomalies` | `cargo test -p sddia-telemetry-rollup --lib aut262_` |
| `sddia_qa_record_friction_cli_and_manifest` | `T2.1`, `T2.2`, `T2.3`, `T2.4` | `cumulo_and_anomaly_fs_store` | `cargo test -p sddia-qa --lib` (`aut262_` + `aut272_`) |
| `tempdir_lib_vaccines_da2_ecryptfs` | `T3.1`, `T3.2`, `T3.3` | `sddia_qa_record_friction_cli_and_manifest` | `--lib` verde con `0` mutaciones en `.SddIA/` real |
| `release_kator01_gates_doc_close` | `T4.1`, `T4.2`, `T4.3` | `tempdir_lib_vaccines_da2_ecryptfs` | `KA-TOR-01` verde + `gate-eda-unit-no-real-backend` verde + `oracle-green.log` |

## Invariantes de ejecución

- Cero rutas absolutas de host (DA-2) en código, tests, artefactos documentales, disco (`.SddIA/telemetry/anomalies/`) y `stdout`.
- Cero literales de store real en `#[cfg(test)]` (`gate-eda-unit-no-real-backend`).
- Cero backfill de histórico `.SddIA/telemetry/executions/` ni `.SddIA/telemetry/clusters/`.
- Cero cambios al contrato wire de `AUT-261` en `SddIA/sddia-io/`.
- `stash@{0}` (`ecc8dcdf`) intacto durante todo el ciclo.
