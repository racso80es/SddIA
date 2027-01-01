---
feature_name: bug-fix
created: "2027-01-01"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/bug-fix
persist_ref: docs/fixes/bug-fix
pbi_ref: AUT-376
tracker_ref: AUT-376
execution_id: "0c3aeaae-c1c8-46d2-a1db-94ce9c8ff819"
status: ready_for_execution
priority: high
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
norm_ref: features-documentation-pattern
related:
  - AUT-243
  - AUT-236
  - AUT-75
dedalo_verdict: ok
---

# Spec — AUT-376: aislar tres tests `--lib` destructivos de `execute-process`

Entrada: `objectives.md` + semilla `bug_summary` (`async_inputs.json`). PersistKind::Fix → `docs/fixes/bug-fix`.
Se emite `plan.md` porque el arreglo toca tres módulos de test con helpers compartidos, layout TempDir distinto por foco y oráculos de porcelain/HEAD.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `docs/fixes/bug-fix/objectives.md` | OK — misión cortada; semilla íntegra en `bug_summary`. |
| `.SddIA/workspaces/bug-fix/0c3aeaae-…/async_inputs.json` | OK — tres focos, `persist_ref`, `branch_name`, `execution_id`. |
| Fichero `AUT-376` | **No localizable** vía MCP en raíz, `docs/todos/**` ni `docs/features/`. Canal `.SddIA/state/tracker-outbound/AUT-376.jsonl`: solo eventos (`update_issue_description`, `update_issue_state`, `create_comment`). Cuerpo Linear **no materializado**. ACs anclados a la semilla + árbol. |
| `handlers/kalma2.rs` L504–526 | OK — test `kalma2_execute_plumbs_top_level_correlation_id`. |
| `handlers/tracker_stamp.rs` `with_lab` + tests nombrados | OK — `LabOutboundEnvGuard::enter(None)` + `find_repo_root()`. |
| `linear_done_gate_both_e2e.rs` `with_lab` L15–30 | OK — `SDDIA_REPO_ROOT` = repo real; store y PBI en worktree. |
| `eda_port::test_lab::{isolated_repo_with_sddia_symlink, LabOutboundEnvGuard, ParallelLabGuard, filesystem_eda}` | OK — patrón canónico (AUT-243). |
| `linear_direct_cycle_e2e.rs::with_lab` | OK — precedente TempDir + symlink `SddIA` + `SDDIA_REPO_ROOT` al lab. |
| MCP `git_status` | `?? docs/fixes/bug-fix/` |
| Corrida `--lib` en esta sesión Dedalo | **No materializada** — `run_check` no expone `cargo`/`sddia-qa`/`rg` (`CERBERO_DENY`). Ola 0 obligatoria en Ejecución (Tekton). |

## Problema

Tres tests `--lib` de `SddIA/engine/execute-process` operan sobre `find_repo_root()` (worktree real):

1. **HEAD secuestrado.** `kalma2_execute_plumbs_top_level_correlation_id` llama `run(&find_repo_root(), mode=execute, process=feature, prompt=…plumb-cid…)` **sin** mock EDA. `emit_process_event` → `write_fractal_event` → `eda_port::record_ecst` abre el store **productivo** (`with_productive_port(repo)`). Si el event-watcher de instancia está vivo, consume `Kalma2_Process_Requested` y el ciclo `feature` hace checkout de `feat/plumb-cid`. CID del test = `a1b2c3d4-e5f6-4789-a012-3456789abcde` (mismo ancla que el lab `docs/features/plumb-cid`).
2. **Store/outbound en worktree.** `tracker_stamp::with_lab` hace `LabOutboundEnvGuard::enter(None)`: activa `SDDIA_LAB_MOCK_OUTBOUND` y **no** fija `SDDIA_REPO_ROOT`. Los tests `stamp_ignores_missing_pbi_label` y `work_initiated_stamps_with_opaque_pbi_ref_only` pasan `find_repo_root()` a `stamp_event`. La cápsula Linear usa `current_dir(repo)` y persiste `.SddIA/lab-linear-store.json`; el registro anti-eco escribe `.SddIA/state/tracker-outbound/*.jsonl` bajo el repo real.
3. **Store + `docs/todos` en worktree.** `linear_done_gate_both_e2e::with_lab` fija `SDDIA_REPO_ROOT` a `find_repo_root()`, borra/recrea `.SddIA/lab-linear-store.json` en el worktree real y **no restaura** `SDDIA_REPO_ROOT` ni `LINEAR_API_TOKEN` al salir. `fixture_pbi` escribe `docs/todos/pending/PBI-TEST-AC21-BOTH.md` y el apply mueve a `docs/todos/done/`.

Impacto: porcelain sucio, HEAD de laboratorio (`feat/plumb-cid`), contaminación de store EDA productivo, KM `docs/todos/` mutado por tests.

## Reproducción (locked)

```text
sddia-qa run-cargo-test -- -p execute-process --lib kalma2_execute_plumbs_top_level_correlation_id
sddia-qa run-cargo-test -- -p execute-process --lib stamp_ignores_missing_pbi_label
sddia-qa run-cargo-test -- -p execute-process --lib work_initiated_stamps_with_opaque_pbi_ref_only
sddia-qa run-cargo-test -- -p execute-process --lib linear_done_gate_both_e2e
```

Ola 0 (antes de editar `.rs`): capturar stdout de esos filtros + `git status --porcelain` + rama/HEAD actuales → `{persist_ref}/oracle-red.log`. Anotar si aparecen `.SddIA/lab-linear-store.json`, `docs/todos/**/PBI-TEST-AC21*`, `.SddIA/state/tracker-outbound/LAB-*` o checkout `feat/plumb-cid`.

## Causa raíz

| Foco | Pieza | Hecho verificado |
|------|-------|------------------|
| 1 | `kalma2.rs` test L504–526 | `find_repo_root()`; **sin** `filesystem_eda` / `ParallelLabGuard`. `run` → `emit_process_event` → `write_fractal_event` → `record_ecst` productivo. |
| 1 | `fractal.rs::write_fractal_event` | `stamp_published_event(repo)` + `record_ecst`. Sin mock TLS, el puerto es el Redb de instancia. |
| 1 | watcher + prompt `plumb-cid` | Evento `Kalma2_Process_Requested` / `process=feature` puede disparar init de `feat/plumb-cid` sobre el worktree real. |
| 2 | `tracker_stamp.rs::with_lab` | `LabOutboundEnvGuard::enter(None)` — `enter` solo setea `SDDIA_REPO_ROOT` si `Some`. |
| 2 | tests nombrados | `let repo = find_repo_root()`; `stamp_event(&repo, …)`. |
| 2 | `lab_state.rs::store_path` | `".SddIA/lab-linear-store.json"` relativo al cwd de la cápsula = `repo` pasado a invoke. |
| 2 | `tracker_outbound.rs` | append a `repo.join(".SddIA/state/tracker-outbound")`. |
| 3 | `linear_done_gate_both_e2e.rs::with_lab` | `find_repo_root()`; `set_var(SDDIA_REPO_ROOT, real)`; `remove_file(real/.SddIA/lab-linear-store.json)` al entrar y salir; **sin** restore de env. |
| 3 | `fixture_pbi` / `cleanup_test_pbi` | crea/borra bajo `repo/docs/todos/{pending,done}` del worktree real. |
| 3 | índice | `.SddIA/projects/lab-done-gate-both.md` → `project_root: docs/_fixtures/lab-done-gate-project-both`. |

`invoke_capsule_subprocess` hace `cmd.current_dir(repo)`: aislar exige que el `Path` de repo del test sea el TempDir, no solo la env.

## Directrices (D1–D8)

| ID | Decisión |
|----|----------|
| **D1** | Foco 1: el test opera sobre `tempfile::TempDir` (repo temporal). `ParallelLabGuard` + mock EDA (`filesystem_eda` o `EventManagerTestHarness`). Layout mínimo: `SddIA/core/cumulo.paths.json` (copia o symlink unix de `SddIA/` vía `isolated_repo_with_sddia_symlink`). `run(&tmp, payload)` intacto en asserts de CID. Prohibido `find_repo_root()` en ese test. |
| **D2** | Foco 2: `with_lab` crea TempDir, layout lab (symlink `SddIA` + `.SddIA/` escribible), `LabOutboundEnvGuard::enter(Some(tmp.path()))`. Los dos tests nombrados usan `tmp.path()` como `repo`, no `find_repo_root()`. |
| **D3** | Como `with_lab` es helper compartido del módulo, **todo** caller mutante de `tracker_stamp::tests::with_lab` recibe el mismo TempDir (`FnOnce(&Path)` o equivalente). Tests de solo lectura de genoma (`aut75_genome_narrative_parity`, `forge_processes_keep_tracker_context_out`) pueden seguir leyendo `find_repo_root()`. Tests file-provider que ya usan `tempfile::tempdir()` no se tocan. |
| **D4** | Foco 3: `with_lab` usa TempDir aislado. Subcarpetas obligatorias: `.SddIA/`, `.SddIA/projects/lab-done-gate-both.md` (copia del índice), `docs/_fixtures/lab-done-gate-project-both/.SddIA/project.md` (copia del fixture), `docs/todos/pending`, `docs/todos/done`, `.SddIA/state/tracker-outbound`. `SddIA/` vía symlink RO (`isolated_repo_with_sddia_symlink`) para resolver cápsulas. `SDDIA_REPO_ROOT` = path del TempDir. Restore RAII de env (`LabOutboundEnvGuard` o guard local). `fixture_pbi` / asserts / cleanup solo bajo TempDir. |
| **D5** | `ac21d_no_manifest_sets_done_gate_linear` es lectura del fixture Core: puede seguir en `find_repo_root()` **o** leer la copia del TempDir. No debe escribir. |
| **D6** | Prohibido `#[ignore]`, debilitar asserts de producto, `SDDIA_LAB_SKIP_*` nuevos, o cambiar handlers productivos (`kalma2::run`, `stamp_event`, `apply_tracker_issue_changed`). Alcance = tests + helpers `#[cfg(test)]`. |
| **D7** | Escrituras lab solo bajo `.SddIA/` y `docs/` del TempDir. Prohibido escribir a través del symlink `SddIA/` (apunta al Core real). |
| **D8** | KM: Dedalo/Tekton/Argos **no** escriben `docs/todos/`. Semillas Kaizen solo Cúmulo / `Kaizen_Alert_Required`. Residuales fuera de semilla (p. ej. `kalma2_classifies_fix_heuristic`, `tracker_markdown_apply` ac14_*) no se absorben aquí. |

## Solución

### L1 — `kalma2_execute_plumbs_top_level_correlation_id`

```text
ParallelLabGuard + filesystem_eda (mock TLS)
TempDir / isolated_repo_with_sddia_symlink
run(tmp, {prompt plumb-cid, mode execute, process feature, correlation_id})
assert emitted + event_id == cid + correlation_id == cid
assert worktree real: HEAD/rama intactos; store productivo sin ese event_id
```

Sin mock, `record_ecst` seguiría el puerto productivo aunque el `Path` fuera TempDir si la bóveda resolviera mal; el mock TLS es obligatorio.

### L2 — `tracker_stamp::with_lab`

1. `let lab = isolated_repo_with_sddia_symlink();` (o TempDir + seed `cumulo.paths.json` + symlink).
2. `LabOutboundEnvGuard::enter(Some(lab.root.as_path()))` — cumple la semilla (`Some(tmp.path())`).
3. Conservar `filesystem_eda`, lock IOTA y `SDDIA_LAB_SIMULATE_IOTA`.
4. `stamp_ignores_missing_pbi_label` y `work_initiated_stamps_with_opaque_pbi_ref_only`: `stamp_event(lab_root, …)`.
5. Resto de callers mutantes de `with_lab` en el mismo módulo: mismo `lab_root` (D3).
6. Drop: TempDir borra store/jsonl; guard restaura env.

Si un caller de cápsula exige manifiesto Core (`repo_is_core` / `.SddIA/project.md`), copiar al TempDir `.SddIA/project.md` y `.SddIA/projects/core.md` desde el worktree (lectura). Fallback lab (`lab_tracker_fallback`) cubre mock outbound si el manifiesto falta; Tekton documenta el laudo si algún assert de sello depende del `state_map` Core.

### L3 — `linear_done_gate_both_e2e::with_lab`

Patrón `linear_direct_cycle_e2e::with_lab`:

```text
ParallelLabGuard
isolated_repo_with_sddia_symlink
copiar índice + fixture both + mkdir docs/todos/{pending,done} + tracker-outbound
LabOutboundEnvGuard::enter(Some(tmp))  // o LabEnvGuard equivalente con restore
install mock EDA
f(tmp)
wipe store del TempDir; restore env; Drop TempDir
```

`ac21_merge_stamp_then_apply_archives_without_manual_pbi_move` y `ac21b_stamp_outbound_suppresses_poll_echo` dejan de llamar `find_repo_root()` para mutar.

Vacuna porcelain (recomendada): tras el filtro del módulo, el worktree real no gana `.SddIA/lab-linear-store.json` ni `PBI-TEST-AC21*` atribuibles a esta suite; HEAD ≠ `feat/plumb-cid` por causa de L1.

### L4 — Verificación (Tekton / Argos)

| Paso | Comando |
|------|---------|
| Ola 0 | filtros de Reproducción → `oracle-red.log` + porcelain/HEAD |
| Ola 1 | mismos filtros en verde |
| Regresión | `sddia-qa run-cargo-test -- -p execute-process --lib` en paralelo (sin `--test-threads=1`) + porcelain sin residuos de estos tres focos |
| P7 | `aut354_ac3_p7_line_budget` ≤ 109000. Si el neto de tests inline lo supera: mover `#[cfg(test)]` de los módulos tocados a `engine/execute-process/tests/` **sin** subir el umbral. |

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `kalma2_execute_plumbs_top_level_correlation_id` no llama `find_repo_root()`; `run` usa TempDir; mock EDA activo; asserts de CID intactos. | review + `--lib kalma2_execute_plumbs_top_level_correlation_id` |
| **AC-2** | Tras AC-1, HEAD/rama del worktree real no pasan a `feat/plumb-cid` por ese test; el `event_id` CID no aparece en el store productivo atribuible al test. | porcelain + rama vía `skill:git-manager` / evidencia nativa; no inventar |
| **AC-3** | `tracker_stamp::with_lab` usa TempDir y `LabOutboundEnvGuard::enter(Some(…))`. | review |
| **AC-4** | `stamp_ignores_missing_pbi_label` y `work_initiated_stamps_with_opaque_pbi_ref_only` operan sobre el TempDir; asserts de sello/no-op intactos. | `--lib` filtros nombrados |
| **AC-5** | Tras AC-4 (y callers mutantes D3), el worktree real no recibe `.SddIA/lab-linear-store.json` ni jsonl `LAB-*` nuevos atribuibles a esos tests. | porcelain post-filtro |
| **AC-6** | `linear_done_gate_both_e2e::with_lab` opera solo sobre TempDir con las subcarpetas D4; env restaurado en Drop (incl. `SDDIA_REPO_ROOT`). | review + `--lib linear_done_gate_both_e2e` |
| **AC-7** | Tras AC-6, no quedan `PBI-TEST-AC21*` ni store lab atribuibles en `docs/todos/` / `.SddIA/` del worktree real. | porcelain |
| **AC-8** | Sin `#[ignore]`; sin cambios de handlers productivos; `--lib` de los focos verde; P7 ≤ 109000. | diff + `sddia-qa` + `aut354_ac3_p7_line_budget` |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/kalma2.rs` | Test L504+: TempDir + mock EDA |
| `SddIA/engine/execute-process/src/engine/handlers/tracker_stamp.rs` | `with_lab` TempDir + `enter(Some)`; tests nombrados + callers mutantes |
| `SddIA/engine/execute-process/src/engine/linear_done_gate_both_e2e.rs` | `with_lab` + tests mutantes sobre TempDir; restore env |
| `docs/fixes/bug-fix/` | `oracle-red.log`, `implementation.md`, `execution.md`, `validacion.md` en fases posteriores |

Helpers existentes a reutilizar (sin crate nuevo): `eda_port::test_lab::{isolated_repo_with_sddia_symlink, LabOutboundEnvGuard, ParallelLabGuard, filesystem_eda}`.

## Fuera de alcance

- Reabrir AUT-243 más allá de reutilizar helpers.
- Aislar **todos** los `find_repo_root()` del crate (`kalma2_classifies_fix_heuristic`, `kalma2_fallback_without_llm_cli`, `tracker_markdown_apply` ac14_*, etc.).
- Cambiar `kalma2::run`, watcher, o el lab `docs/features/plumb-cid`.
- Forja genómica / entity-manager / normas.
- Semillas `docs/todos/` desde Dedalo/Tekton/Argos.
- Reescritura de `_agent_handoff.md`.
- Subir `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0`.

## Riesgos / no-regresión

- TempDir sin symlink `SddIA` rompe `resolve_capsule` / `stamp_published_event` si el test invoca cápsula o sello de catálogo → usar `isolated_repo_with_sddia_symlink`.
- `with_lab` de `tracker_stamp` compartido: si solo se cambian los dos tests nombrados y el helper sigue en `enter(None)` + `find_repo_root()`, el porcelain sigue sucio. D3 cierra ese hueco.
- `stamp_ignores_missing_pbi_label` espera `stamped == true` (Delivery_Committed trunk_direct): el TempDir debe permitir invoke lab de `linear-tracker-adapter` (nativo, AUT-29).
- `work_initiated_*` espera no-op « sellado en origen » (AUT-75): no depende del store, pero hoy igual entra en `with_lab` contaminante.
- `linear_done_gate` apply usa `file_tracker_adapter` sobre `docs/todos` del `repo` argumento — debe ser TempDir.
- Residuos preexistentes en worktree se documentan en Ola 0; no atribuirlos al fix ni limpiar historia ajena en el diff.
- P7: tests inline cuentan. Si no hay margen, migrar a `tests/`.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-243 | helpers TempDir / `LabOutboundEnvGuard` / `isolated_repo_with_sddia_symlink`; `tracker_stamp::with_lab` recibió guard pero **sigue** en `enter(None)` + repo real |
| AUT-75 | no-op de `Work_Initiated` en stamp |
| AUT-29 | lab Linear exige cápsula nativa |
| MAN-37 | `ParallelLabGuard` / mock EDA |

## Remisiones

| Ítem | Destino |
|------|---------|
| Test kalma2 | `handlers/kalma2.rs` L504–526 |
| Emisión | `handlers/kalma2.rs::emit_process_event`; `fractal.rs::write_fractal_event` |
| with_lab stamp | `handlers/tracker_stamp.rs` (~`fn with_lab`) |
| Guard env | `eda_port.rs::LabOutboundEnvGuard::enter` |
| E2E both | `linear_done_gate_both_e2e.rs` L15–30 |
| Store lab | `linear-tracker-adapter/src/lab_state.rs::store_path` |
| Precedente | `linear_direct_cycle_e2e.rs::with_lab` |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib` |

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este), `plan.md`.
