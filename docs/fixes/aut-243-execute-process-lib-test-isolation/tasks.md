---
feature_name: aut-243-execute-process-lib-test-isolation
created: "2026-12-14"
process: bug-fix
phase: design
branch_name: fix/aut-243-execute-process-lib-test-isolation
persist_ref: docs/fixes/aut-243-execute-process-lib-test-isolation
tracker_ref: AUT-243
document_id: PBI-CORE-EXECUTE-PROCESS-LIB-TEST-ISOLATION
execution_id: "cdd6b078-4e43-44a4-af0a-b55ef7c16b9d"
effort_est: M
value_class: HIGIENE
baseline_sha: "9768138e"
agent: dedalo
status: ready-for-execution
norm_ref: features-documentation-pattern
---

# Tareas — AUT-243: aislamiento `--lib` de `execute-process`

Lista operativa de tareas alineada 1:1 con los slugs de `plan.md:phases` (`t0-baseline-red`, `t1-persist-report-anchor`, `t2-telemetry-domain-tempdir`, `t3-lab-env-guards`, `t4-verify-close`).

## Fase `t0-baseline-red`

- [x] **T0.1** Verificar baseline en rama `fix/aut-243-execute-process-lib-test-isolation` (anclada en `9768138e`) y ejecutar corrida inicial en paralelo sin `--test-threads=1` vía `sddia-qa run-cargo-test -- -p execute-process --lib`, capturando evidencia y delta de `git status --porcelain` en `docs/fixes/aut-243-execute-process-lib-test-isolation/oracle-red.log`. *(evidencia histórica `/tmp/aut243_oracle_run1.log`; Shell vivo bloqueado)*

## Fase `t1-persist-report-anchor`

- [x] **T1.1** Actualizar `try_persist_execution_report` en `SddIA/engine/execute-process/src/engine/execution_workspace_report.rs` (L15–L57) para aceptar `repo: &Path` y resolver `workspace_path` relativo mediante `repo.join(ws)` preservando rutas absolutas (`Path::new(ws).is_absolute()`).
- [x] **T1.2** Actualizar todos los llamadores productivos en `SddIA/engine/execute-process/src/engine/executor.rs` (L73 y L1417) y `SddIA/engine/execute-process/src/engine/residual_runner.rs` (L1381).
- [x] **T1.3** Añadir test unitario en `execution_workspace_report.rs` verificando anclaje relativo a `TempDir` (sin escribir bajo CWD) y reforzar `aut233_tel_1_fracture_envelope_runs_thermodynamic_and_report` (`executor.rs` L1471–L1510) afirmando que `execution_report.json` se crea dentro del `TempDir` y no en `SddIA/engine/execute-process/docs/fixes/aut-233/ws/`.

## Fase `t2-telemetry-domain-tempdir`

- [x] **T2.1** Aislar los tests de escritura en FS de `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs` (L358–L769: `ac_pr_card_writes_only_under_telemetry_cards`, `ac_session_writes_daily_rollup`, `ac_no_linear_cluster_emits_domain_not_alert`, `emit_session_closed_publishes_event`, `aut208_t_flat_1_*`, `aut208_t_wrap_1_*`, `aut208_t_e2e_1_*`, `aut247_*`) mediante helper `TempDir` con `SddIA/core/cumulo.paths.json` mínimo y `.SddIA/telemetry/` aislado, conservando `EventManagerTestHarness` y sin tocar ni borrar `.SddIA/telemetry/` del repositorio real.
- [x] **T2.2** Aislar `emit_domain_mutation_create_writes_pending` en `SddIA/engine/execute-process/src/engine/domain_mutation.rs` (L279–L298) mediante `TempDir` con `SddIA/core/cumulo.paths.json`, seed escribible `SddIA/core/eda-coverage.json` y catálogo de eventos de solo lectura (`SddIA/events/`), garantizando `0` mutaciones en `SddIA/core/eda-coverage.json` del repositorio real.

## Fase `t3-lab-env-guards`

- [x] **T3.1** Aislar `SddIA/engine/execute-process/src/engine/linear_direct_cycle_e2e.rs` (L23–L119, L394–L633: `LabEnvGuard`, `with_lab`, `register_project`, `ac7`–`ac10` y `ac7_panic_*`) en `TempDir` con symlink de solo lectura `SddIA -> real_repo/SddIA` y `.SddIA/` propio (aprovechando `lab_state.rs` L16–L20 con `.current_dir(repo)`), manteniendo `ParallelLabGuard`, slugs únicos y restauración RAII completa de `SDDIA_REPO_ROOT`, `SDDIA_LAB_MOCK_OUTBOUND` y `LINEAR_API_TOKEN` sin dejar `_linear_e2e_*`, `.SddIA/projects/*` ni `.SddIA/lab-linear-store.json` en el worktree real.
- [x] **T3.2** Aislar y serializar `same_verb_input_on_file_and_linear` en `SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs` (L478–L530) bajo `ParallelLabGuard` + `TempDir`/RAII completo (restaurando `SDDIA_REPO_ROOT`, `SDDIA_LAB_MOCK_OUTBOUND`, `SDDIA_LAB_RESET_STORE` y eliminando toda escritura residual de `.SddIA/lab-linear-store.json` y manifiestos temporales en el repo real).
- [x] **T3.3** Serializar con `ParallelLabGuard` y restauración RAII completa todos los mutadores de `SDDIA_LAB_MOCK_OUTBOUND` / `SDDIA_LAB_RESET_STORE` / `LINEAR_API_TOKEN` detectados sin guarda compartida: `SddIA/engine/execute-process/src/engine/handlers/tracker_stamp.rs` (L1335–L1360, sustituyendo `LAB_OUTBOUND_ENV` local por `ParallelLabGuard`), `handlers/tracker_sync_replay.rs` (L309–L371), `materialize_fracture_pbi.rs` (L961–L988), `done_gate.rs` (L237–L243), `notify_humanized_pr_merged.rs` (L486–L507) y `handlers/aiua_stimulus.rs` (L672–L834).

## Fase `t4-verify-close`

- [ ] **T4.1** Ejecutar el oráculo obligatorio en paralelo **sin** `--test-threads=1`: `cargo test -p execute-process --lib` (y vía `sddia-qa run-cargo-test -- -p execute-process --lib`) logrando 100 % en verde y confirmando `git status --porcelain` limpio tras la suite (`0` ficheros colaterales modificados o untracked). **BLOCKED: Shell Rejected**
- [ ] **T4.2** Compilar selectivamente en `--release` con `RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release -p execute-process -p sddia-qa` (**PROHIBIDO** `--workspace`), resellar cápsulas vía `execute-process --seal-capsules --inputs '{"names":["execute-process","sddia-qa"],"write_genome":false,"write_witness":true}'` y verificar paridad `KA-TOR-01` por invariante (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). **BLOCKED**
- [x] **T4.3** Consolidar `implementation.md`, `execution.md` (cerrando literalmente los 5 slugs `t0-baseline-red`, `t1-persist-report-anchor`, `t2-telemetry-domain-tempdir`, `t3-lab-env-guards`, `t4-verify-close` en `phases_closed` sin literales prohibidos) y auditar `validacion.md` (Argos), purgando `_agent_handoff.md` antes de `delivery-close-cycle`, con `0` rutas absolutas de host (DA-2), `0` ficheros en `docs/todos/` y `0` `git push` manual. *(docs Tekton listos; `validacion.md` pendiente Argos post-verde)*
