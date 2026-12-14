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
priority: high
effort_est: M
value_class: HIGIENE
delivery_mode: branch_pr
base: main
baseline_sha: "9768138e"
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-233
  - AUT-236
  - MAN-37
---

# Spec — AUT-243: aislamiento `--lib` execute-process (contención + porcelain limpio)

Entrada: `objectives.md` + semilla orquestador (focos verificados @ HEAD `9768138e`).
Esfuerzo **M / HIGIENE**. Se emite también `plan.md` (blueprint multi-ola) porque hay **un fix productivo** + **varios módulos de test** con RAII/env compartido.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / alcance higiene `--lib` |
| Semilla orquestador | OK — focos (1)–(5) nombrados; colaterales listados |
| Código vivo (`execution_workspace_report.rs`, `executor.rs`, `residual_runner.rs`, `telemetry_reactive.rs`, `linear_direct_cycle_e2e.rs`, `domain_mutation.rs`, `tracker_lifecycle_port.rs`, mutadores env citados) | OK — anclas abajo |
| `eda_port::test_lab::ParallelLabGuard` / `EventManagerTestHarness` / `LabEnvGuard` (e2e) | OK — patrón canónico a reutilizar |
| Corrida `--lib` en esta sesión Dedalo | **No materializada** — aduana shell MCP no expone `cargo`/`sddia-qa` aquí; Ola 0 obligatoria en Ejecución (Tekton) |

## Problema

`cargo test -p execute-process --lib` en paralelo:

1. **Contención intermitente** entre tests lab (p. ej. `ac7_branch_pr_full_cycle_with_comments` ↔ `ac_session_writes_daily_rollup`).
2. **Ensucia el worktree real**: `.SddIA/lab-linear-store.json`, `SddIA/core/eda-coverage.json`, `SddIA/engine/execute-process/docs/fixes/aut-233/ws/execution_report.json`, `.SddIA/telemetry/`.

Impacto: flaky CI/local, porcelain sucio, oráculos de fixes ajenos contaminados.

## Reproducción (locked)

```text
sddia-qa run-cargo-test -- -p execute-process --lib
# Contención típica (filtros):
sddia-qa run-cargo-test -- -p execute-process --lib \
  ac7_branch_pr_full_cycle_with_comments
sddia-qa run-cargo-test -- -p execute-process --lib \
  ac_session_writes_daily_rollup
```

Ola 0: capturar salida + `git status` porcelain sucio atribuible → `{persist_ref}/oracle-red.log` **antes** de editar.

## Causa raíz

### Foco 1 — `try_persist_execution_report` no ancla `workspace_path` a `repo`

| Pieza | Hecho verificado |
|-------|------------------|
| API | `execution_workspace_report.rs` L15–57: `let dir = Path::new(ws);` (L43) sin `repo`. |
| Relativo → CWD | Si `ws` es relativo (`docs/fixes/aut-233/ws`), escribe bajo el **CWD del proceso de test**, no bajo el `TempDir` del test. |
| Llamadores | `executor.rs` `finalize_process_fracture_envelope` (~L73) y cierre `run_generic` (~L1417); `residual_runner.rs` ~L1381. |
| Vacuna | `aut233_tel_1_fracture_envelope_runs_thermodynamic_and_report` (~L1471): `TempDir` + `workspace_path: "docs/fixes/aut-233/ws"` → report en árbol real `SddIA/engine/execute-process/docs/fixes/aut-233/ws/`. |

```text
state.workspace_path = "docs/fixes/…/ws" (relativo)
  → try_persist Path::new(ws)  // CWD, no repo
  → create_dir_all + write execution_report.json en worktree real
```

### Foco 2 — `telemetry_reactive` tests sobre `find_repo_root()`

| Pieza | Hecho verificado |
|-------|------------------|
| Seed FS | `seed_execution` escribe `.SddIA/telemetry/executions/<day>/…` bajo `find_repo_root()`. |
| Tests | `ac_pr_card_*`, `ac_session_writes_daily_rollup`, `ac_no_linear_cluster_*`, AUT-208/247: mutan cards/rollups/clusters del repo real; `ac_no_linear` hace `remove_dir_all(clusters)`. |
| Guard | Usan `EventManagerTestHarness` (mutex TLS EDA) pero **no** aíslan FS telemetría → contención + residuos. |

### Foco 3 — `linear_direct_cycle_e2e` sobre repo real

| Pieza | Hecho verificado |
|-------|------------------|
| Lab | `with_lab` ya usa `ParallelLabGuard` + `LabEnvGuard` + `SlugCleanupGuard`. |
| FS | `register_project` crea `_linear_e2e_*`, `.SddIA/projects/<slug>.md` y store mock en **repo real**. |
| Contención | Mientras el guard serializa e2e entre sí, **otros** tests sin guard compiten por store/env/paths compartidos. |

### Foco 4 — `domain_mutation` muta SSOT cobertura

| Pieza | Hecho verificado |
|-------|------------------|
| Test | `emit_domain_mutation_create_writes_pending` → `run(&find_repo_root(), …)`. |
| Side-effect | `upsert_entity_coverage` → `SddIA/core/eda-coverage.json` (DEFAULT_COVERAGE). |

### Foco 5 — env/store lab sin `ParallelLabGuard` / RAII incompleto

| Pieza | Hecho verificado |
|-------|------------------|
| `tracker_lifecycle_port::same_verb_input_on_file_and_linear` (~L478–530) | Opera en `find_repo_root()`; setea `SDDIA_LAB_MOCK_OUTBOUND` / `SDDIA_LAB_RESET_STORE` / `SDDIA_REPO_ROOT`; **no** restaura `SDDIA_REPO_ROOT`; crea `.SddIA/lab-linear-store.json` **sin** borrarlo; **sin** `ParallelLabGuard`. |
| Mutadores env (sin guard) | `handlers/tracker_stamp.rs` ~L1335–1360; `handlers/tracker_sync_replay.rs` ~L309–371; `materialize_fracture_pbi.rs` ~L961–988; `done_gate.rs` ~L237–243; `notify_humanized_pr_merged.rs` ~L486–507; `handlers/aiua_stimulus.rs` ~L672–834 — mutan `SDDIA_LAB_MOCK_OUTBOUND` / `SDDIA_LAB_RESET_STORE` / `LINEAR_API_TOKEN` (según módulo) **sin** `ParallelLabGuard`. |

## Directrices (D1–D8)

| ID | Decisión |
|----|----------|
| **D1** | Fix productivo mínimo en `try_persist_execution_report`: resolver path con `repo` — si `ws` es absoluto úsalo; si es relativo → `repo.join(ws)`. Actualizar firmas/llamadores (`executor`, `residual_runner`). **No** cambiar semántica de peaje/exención. |
| **D2** | Tests que escriben telemetría/cobertura/store: preferir **`TempDir` + layout mínimo** (`.SddIA/`, `SddIA/core/cumulo.paths.json` si hace falta) frente a `find_repo_root()`. |
| **D3** | Toda mutación de env lab (`SDDIA_LAB_*`, `SDDIA_REPO_ROOT`, `LINEAR_API_TOKEN`) bajo **`ParallelLabGuard` + RAII** que restaure **todas** las claves tocadas (incl. `SDDIA_REPO_ROOT`) y limpie store lab. Reutilizar/extraer patrón `LabEnvGuard` de `linear_direct_cycle_e2e` a helper `#[cfg(test)]` compartido si reduce duplicación **sin** crear crate nuevo. |
| **D4** | E2E Linear que requieran cápsulas del Core: pueden seguir anclando cápsulas al repo de build, pero **side-effects FS** (índice proyecto, `_linear_e2e_*`, store) deben ser slug UUID + cleanup RAII a prueba de panic; idealmente `SDDIA_REPO_ROOT` → TempDir cuando el grafo lo permita. Si TempDir rompe invoke de cápsula, documentar en `implementation.md` el laudo y mantener porcelain-clean AC. |
| **D5** | Prohibido `#[ignore]`, debilitar asserts de producto, o silenciar fallos con `SDDIA_LAB_SKIP_*` nuevos. |
| **D6** | Alcance = focos (1)–(5) + mutadores listados. No reabrir AUT-233/236 salvo vacuna T-TEL path. No forja genómica. |
| **D7** | Verificación Tiempo 2 vía `cargo test -p execute-process --lib` ejecutado **EN PARALELO sin `--test-threads=1`** al 100 % en verde y validado vía `sddia-qa run-cargo-test -- -p execute-process --lib`, seguido de `git status --porcelain` limpio (`0` colaterales modificados o untracked). Build selectivo en `--release` con `RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release -p execute-process -p sddia-qa` (**PROHIBIDO** `--workspace`), resellado `execute-process --seal-capsules --inputs '{"names":["execute-process","sddia-qa"],"write_genome":false,"write_witness":true}'`, paridad `KA-TOR-01` por invariante (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`), purga pre-DCC de `_agent_handoff.md` y `0` `git push` manual. |
| **D8** | KM: Tekton/Argos **no** escriben `docs/todos/`; semillas Kaizen solo Cumulo / `Kaizen_Alert_Required`. |

## Solución

### L1 — Anclar `execution_report` a `repo` (productivo)

```text
try_persist_execution_report(repo, …, workspace_path, …)
  dir = if Path::new(ws).is_absolute() { PathBuf::from(ws) } else { repo.join(ws) }
```

- Actualizar llamadas en `executor.rs` (fracture + cierre genérico) y `residual_runner.rs`.
- Vacuna: extender `aut233_tel_1_*` — assert `repo.join("docs/fixes/aut-233/ws/execution_report.json").is_file()` **y** que el path bajo CWD del crate **no** se cree (o cleanup residual preexistente documentado en T0).
- Test unitario nuevo en `execution_workspace_report::tests`: TempDir repo + ws relativo → solo escribe bajo repo.

### L2 — Hermetizar `telemetry_reactive::tests`

1. Helper `telemetry_lab_repo() -> TempDir` con `.SddIA/telemetry/{executions,cards,rollups,clusters}` + `cumulo.paths.json` mínimo si los adapters lo exigen.
2. Sustituir `find_repo_root()` en tests de escritura FS por ese TempDir.
3. Mantener `EventManagerTestHarness` para publish EDA.
4. Conservar asserts de negocio (card path, rollup estable, no Linear, AUT-208/247).

### L3 — `linear_direct_cycle_e2e` porcelain-clean + anti-contención

1. Conservar `ParallelLabGuard`.
2. Aislar FS mediante `TempDir` con symlink de solo lectura `SddIA -> real_repo/SddIA` (resolviendo binarios y catálogo del Core) y directorio `.SddIA/` escribible propio dentro del `TempDir`: dado que `linear-tracker-adapter/src/lab_state.rs` L16–20 resuelve `PathBuf::from(".SddIA/lab-linear-store.json")` respecto al `.current_dir(repo)` inyectado por `capsules.rs`, esto aísla `_linear_e2e_*`, `.SddIA/projects/<slug>.md` y `.SddIA/lab-linear-store.json` fuera del worktree real sin romper la invocación de cápsulas. Si en alguna plataforma el symlink no aplicara, aplicar laudo D4 con slugs UUID + `SlugCleanupGuard` y `LabEnvGuard` a prueba de panic.
3. `LabEnvGuard` / cleanup: restaurar `SDDIA_REPO_ROOT`, `SDDIA_LAB_MOCK_OUTBOUND` y `LINEAR_API_TOKEN`, y limpiar `.SddIA/lab-linear-store.json` del directorio lab en `Drop`.
4. AC: tras suite e2e filtrada y completa en paralelo, ausencia total de `_linear_e2e_*`, `.SddIA/projects/linear-e2e-*` y `.SddIA/lab-linear-store.json` en el worktree real.

### L4 — `domain_mutation` sin tocar SSOT real

1. `TempDir` + `EventManagerTestHarness`.
2. Layout mínimo en `TempDir`: `SddIA/core/cumulo.paths.json`, seed escribible `SddIA/core/eda-coverage.json` y enlace/copia de solo lectura de `SddIA/events/` (necesario para `validate_domain_mutation_event` y `sddia_eda_catalog::stamp_published_event`).
3. Assert éxito + `event_uri` + cobertura actualizada dentro del `TempDir`; **no** mutar `SddIA/core/eda-coverage.json` del Core.

### L5 — Env lab + `tracker_lifecycle_port` + mutadores listados

1. `same_verb_input_on_file_and_linear` (rama linear): `ParallelLabGuard` + RAII env completo + wipe `lab-linear-store.json` + cleanup índice/manifiesto slug.
2. Cada sitio citado (tracker_stamp, tracker_sync_replay, materialize_fracture_pbi, done_gate, notify_humanized_pr_merged, aiua_stimulus): envolver mutación env con guard + restore; si el test ya restaura parcialmente, completar claves faltantes y serializar con `ParallelLabGuard`.
3. Preferir un helper único `LabEnvGuard` / `EnvRestoreGuard` en módulo test compartido (`eda_port::test_lab` o `engine::test_support`) para no divergir.

### L6 — Verificación (Tekton / Argos)

| Paso | Comando |
|------|---------|
| Ola 0 | `--lib` (o filtros foco) → `oracle-red.log` + nota porcelain |
| Ola 1 | filtros L1–L5 verdes |
| Regresión | `sddia-qa run-cargo-test -- -p execute-process --lib` — sin flaky de contención atribuible; porcelain limpio de residuos lab listados |

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `try_persist_execution_report` ancla paths relativos a `repo`; paths absolutos intactos. | review + test módulo + `aut233_tel_1` |
| **AC-2** | Tests `telemetry_reactive` de escritura FS **no** mutan `.SddIA/telemetry/` del repo real. | TempDir + diff/status |
| **AC-3** | `ac_session_writes_daily_rollup` y e2e `ac7_*` no se pisan (estable en paralelo/`--test-threads` default). | `--lib` repetido / filtros |
| **AC-4** | `emit_domain_mutation_create_writes_pending` no modifica `SddIA/core/eda-coverage.json` del Core. | TempDir + status |
| **AC-5** | `same_verb_input_on_file_and_linear` restaura env (incl. `SDDIA_REPO_ROOT`) y no deja `lab-linear-store.json` residual. | review + post-test FS |
| **AC-6** | Mutadores env listados en semilla usan `ParallelLabGuard` + restore completo. | review diff |
| **AC-7** | Sin `#[ignore]`; sin cambios de producto fuera de anclaje path report (L1) y helpers `#[cfg(test)]`. | diff |
| **AC-8** | `execute-process --lib` verde en focos; residuos lab de la semilla ausentes tras la suite filtrada. | `sddia-qa` + git porcelain |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `…/execution_workspace_report.rs` | Firma + join a `repo`; test relativo |
| `…/executor.rs` | Pasar `repo` a `try_persist_*`; endurecer `aut233_tel_1` |
| `…/residual_runner.rs` | Pasar `repo` a `try_persist_*` |
| `…/telemetry_reactive.rs` | Tests → TempDir |
| `…/linear_direct_cycle_e2e.rs` | Slug UUID / TempDir laudo / cleanup |
| `…/domain_mutation.rs` | Test → TempDir |
| `…/tracker_lifecycle_port.rs` | Guard + restore + wipe store |
| `…/handlers/tracker_stamp.rs` | Guard/RAII env |
| `…/handlers/tracker_sync_replay.rs` | Guard/RAII env |
| `…/materialize_fracture_pbi.rs` | Guard/RAII env |
| `…/done_gate.rs` | Guard/RAII env |
| `…/notify_humanized_pr_merged.rs` | Guard/RAII env |
| `…/handlers/aiua_stimulus.rs` | Guard/RAII env |
| `…/eda_port.rs` (`test_lab`) u helper test | Opcional: `LabEnvGuard` compartido |
| `docs/fixes/aut-243-…/` | `oracle-red.log`, `implementation.md`, `execution.md`, `validacion.md` en fases posteriores |

## Fuera de alcance

- Reabrir lógica productiva AUT-233 (watchdog/probe) salvo path report.
- AUT-236 fixtures done_gate/PPR (ajenos).
- Forja genómica / entity-manager / normas.
- Semillas `docs/todos/` desde Tekton/Argos.
- Reescritura íntegra de `_agent_handoff.md`.
- Aislar **todos** los `find_repo_root()` del crate (solo focos semilla).

## Riesgos / no-regresión

- Workspaces productivos ya absolutos bajo `.SddIA/workspaces/…` deben seguir funcionando (rama `is_absolute`).
- TempDir + adapters telemetría: falta `cumulo.paths.json` → fallos `telemetryRoot ausente`; seed mínimo obligatorio.
- E2E Linear + TempDir puede romper resolve de cápsulas → aplicar D4 sin fingir hermeticidad total.
- `ParallelLabGuard` serializa: no elimina necesidad de TempDir para porcelain; evita carreras env/TLS.
- Residuos preexistentes en worktree (aut-233/ws, telemetry) pueden existir **antes** del fix: T0 los documenta; limpieza solo de lo atribuible a tests tocados.

## Dependencias

| Ítem | Relación |
|------|----------|
| MAN-37 / `ParallelLabGuard` | patrón serialización lab |
| AUT-233 T-TEL-1 | vacuna que expone el CWD leak |
| AUT-236 | precedente fixtures-only; este fix es más ancho (productivo + hygiene) |

## Remisiones

| Ítem | Destino |
|------|---------|
| Persist report | `execution_workspace_report.rs` L15–57 |
| Llamadores | `executor.rs` ~L73 / ~L1417; `residual_runner.rs` ~L1381 |
| Telemetría tests | `telemetry_reactive.rs` L358–769 |
| Linear e2e | `linear_direct_cycle_e2e.rs` L23–119 / L394–633 |
| Coverage | `domain_mutation.rs` L279–298; `eda_coverage.rs` DEFAULT |
| Lifecycle env | `tracker_lifecycle_port.rs` ~L478–530 |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib` |

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este), `plan.md`, `tasks.md`.
