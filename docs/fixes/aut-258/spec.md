---
feature_name: aut-258
created: "2026-12-15"
process: bug-fix
phase: design
branch_name: fix/aut-258
persist_ref: docs/fixes/aut-258
tracker_ref: AUT-258
document_id: PBI-CORE-LIB-TEST-ISOLATION-AUT234-AUT235
execution_id: "f922bb23-bd02-4eb4-a765-c10c8bb31329"
priority: high
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-234
  - AUT-235
  - AUT-243
  - AUT-247
  - MAN-37
---

# Spec — AUT-258: aislamiento `--lib` (aut234 persist real + aut235 env RAII)

Entrada: `objectives.md` + semilla orquestador (fuga FS en `aut234_*` + carrera env en `aut235_*`).
Esfuerzo **S / HIGIENE**. Se emite también `plan.md` (blueprint multi-ola) porque hay **dos focos** en módulos distintos (`agent_runtime` + `workspace_init`) + helper RAII compartible.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / criterio TempDir≤128 B + RAII + porcelain vacío |
| Semilla orquestador | OK — focos `aut234_kalma2_prosthesis_mock_agent_phase_ok` y `aut235_*` |
| Código vivo (`agent_runtime.rs` L702–746 / L2483–2523; `workspace_init.rs` L1810–1919; `eda_port::test_lab`) | OK — anclas abajo |
| Patrones canónicos | OK — `ParallelLabGuard`, `LabOutboundEnvGuard`, `isolated_repo_with_sddia_symlink`, AUT-243 |
| Corrida `--lib` en esta sesión Dedalo | **No materializada** — aduana shell MCP no expone `cargo`/`sddia-qa` aquí; Ola 0 obligatoria en Ejecución (Tekton) |

## Problema

`cargo test -p execute-process --lib` en paralelo:

1. **`aut234_kalma2_prosthesis_mock_agent_phase_ok`** invoca `invoke_agent_phase` con el **repo real** y `persist_ref: docs/features/aut-234-kaizen-cursor-runtime-popen-stream`. Con `execution_id: "aut234-lib-integration"`, el camino productivo llama `reconcile_persist_execution_id_for_reentry`, que **reescribe** frontmatter (`execution_id`) de todos los `.md` del persist — incluido `validacion.md` versionado del worktree.
2. **`aut235_*`** mutan `SDDIA_LAB_SKIP_GIT` con restore manual al final del test (**no** RAII `Drop`) y, aunque algunos adquieren `ParallelLabGuard`, el patrón no es uniforme ni a prueba de panic → carrera / fuga de env entre tests `--lib` paralelos.

Impacto: porcelain sucio colateral (feature AUT-234), flaky `--lib`, contaminación de oráculos ajenos.

## Reproducción (locked)

```text
sddia-qa run-cargo-test -- -p execute-process --lib \
  aut234_kalma2_prosthesis_mock_agent_phase_ok
# Tras corrida: inspeccionar docs/features/aut-234-…/validacion.md
# (execution_id puede quedar "aut234-lib-integration")

sddia-qa run-cargo-test -- -p execute-process --lib aut235
# En paralelo con otros mutadores SDDIA_LAB_SKIP_GIT → flaky / env residual
```

Ola 0: capturar salida + evidencia porcelain atribuible → `{persist_ref}/oracle-red.log` **antes** de editar tests.

## Causa raíz

### Foco 1 — `aut234` ancla `repo` + `persist_ref` al árbol real

| Pieza | Hecho verificado |
|-------|------------------|
| Test | `agent_runtime.rs` L2483–2523: `repo = find_repo_root_for_tests()`; `persist_ref` = feature AUT-234 real; `execution_id` = `"aut234-lib-integration"`. |
| Reconcile | `invoke_agent_phase` L1975–1980 → `reconcile_persist_execution_id_for_reentry` L702–746: upsert `execution_id` en **todos** los `.md` del dir (excluye solo `_agent_handoff.md`). |
| Artefacto vivo | `docs/features/aut-234-kaizen-cursor-runtime-popen-stream/validacion.md` existe con `execution_id` de ciclo productivo → candidato a reescritura. |
| Mock | El wrapper `SDDIA_AGENT_RUNTIME_MOCK=1` + script real no aísla FS del reconcile previo al spawn. |
| Contraste verde | Otros tests del módulo usan `TempDir`/`std::env::temp_dir()` como `repo` y `fix("x")`/`feat("x")` sintéticos. |

```text
find_repo_root_for_tests()
  + persist_ref docs/features/aut-234-…
  + execution_id aut234-lib-integration
  → reconcile_persist_execution_id_for_reentry
  → fs::write(validacion.md / clarify.md / …)  ★ PORCELAIN
```

### Foco 2 — `aut235_*` mutan `SDDIA_LAB_SKIP_GIT` sin RAII

| Pieza | Hecho verificado |
|-------|------------------|
| Tests | `aut235_persist_ref_relative_with_project_binding` / `_without_binding` / `_absolute_input_relativized_with_binding` (L1810–1919). |
| Patrón actual | `prev_skip_git = var(...).ok()` → `set_var("1")` → cuerpo → `match` restore al final. |
| Fallo DA-2 | Si el cuerpo paniquea / assert early, **no** se restaura. |
| Lock | Tienen `ParallelLabGuard`, pero el restore no es `Drop`; vecinos del mismo módulo (`workspace_init_emits_work_initiated_after_phase1` L1147) mutan la misma clave **sin** `ParallelLabGuard`. |
| Helper existente | `eda_port::test_lab::LabOutboundEnvGuard` restaura outbound/repo/token — **no** cubre `SDDIA_LAB_SKIP_GIT`. |

## Directrices (D1–D7)

| ID | Decisión |
|----|----------|
| **D1** | `aut234_*`: **prohibido** `find_repo_root_for_tests()` + `persist_ref` de feature/fix versionado. Usar **TempDir aislado** como `repo` (layout mínimo: opcional symlink `SddIA` solo si el mock/script lo exige; script `kalma2-agent-runtime-cursor.py` puede resolverse por path absoluto del árbol real **sin** pasar ese árbol como `repo` de `invoke_agent_phase`). |
| **D2** | Bajo el TempDir: crear `persist_ref` sintético canónico (p. ej. `docs/features/_fixture-aut234-mock/`) con ≥1 `.md` frontmatter **o** dejar el dir vacío y asertar que **no** se toca el persist real. Preferir seed mínimo + assert post-condición: path real `docs/features/aut-234-…/validacion.md` **byte-igual** (o ausente de mutación) tras el test. |
| **D3** | Basename del TempDir / leaf custom: `file_name` **≤ 128 bytes** (holgura ecryptfs; paridad AUT-247). Preferir `tempfile::TempDir` (nombres cortos) frente a `temp_dir().join(format!("sddia-aut234-{uuid}"))` si el leaf supera el presupuesto; assert defensivo en el test si se construye a mano. |
| **D4** | `aut235_*` (y, en el mismo diff de higiene del módulo, cualquier test tocado que mute `SDDIA_LAB_SKIP_GIT`): **`ParallelLabGuard` + RAII `Drop`** que restaure la clave (y claves hermanas tocadas en el mismo test, p. ej. `SDDIA_LAB_SKIP_WORK_INITIATED`). Extraer helper `#[cfg(test)]` en `eda_port::test_lab` (p. ej. `LabSkipGitEnvGuard` / extender patrón `restore_env_var`) — **sin** crate nuevo. |
| **D5** | Prohibido `#[ignore]`, debilitar asserts de producto AUT-235 (persist relativo), o introducir `SDDIA_LAB_SKIP_*` nuevos para ocultar fugas. |
| **D6** | Alcance = focos semilla (aut234 test + aut235_* + helper RAII). No reabrir lógica productiva de `reconcile_persist_*` ni relativización AUT-235. No forja genómica. |
| **D7** | Verificación Tiempo 2: `sddia-qa run-cargo-test -- -p execute-process --lib` en paralelo **sin** `--test-threads=1` en verde; `git status --porcelain` limpio (0 colaterales en `docs/features/aut-234-…` ni residuos lab). KM: Tekton/Argos **no** escriben `docs/todos/`. |

## Solución

### L1 — Hermetizar `aut234_kalma2_prosthesis_mock_agent_phase_ok` (AC-1, AC-2, AC-3)

1. Sustituir `repo = find_repo_root_for_tests()` por TempDir (o `isolated_repo_with_sddia_symlink` si hace falta el árbol `SddIA/` para DI/smoke MCP — laudo Tekton en `implementation.md` si el mock exige binarios).
2. Resolver path absoluto al script real `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` **solo** para el wrapper; early-return si ausente (comportamiento actual).
3. `persist_ref` sintético bajo TempDir (canónico `docs/features/…`); `execution_id` lab estable.
4. Conservar `env_lock()` + mock wrapper `SDDIA_AGENT_RUNTIME_MOCK=1`.
5. Asserts actuales (`status=executed`, `backend=mock`) + assert anti-fuga: el persist real AUT-234 no muda (hash/mtime/contenido) **o** simplemente no se usa como `repo`/`persist_ref` (evidencia por construcción + review).
6. Cleanup RAII del TempDir (Drop de `tempfile::TempDir`).

### L2 — RAII `SDDIA_LAB_SKIP_GIT` en `aut235_*` (AC-4, AC-5)

1. Añadir en `eda_port::test_lab` un guard mínimo:

```text
struct LabSkipGitEnvGuard { prev: Option<String> }
// enter: snapshot + set "1" (o remove según estímulo)
// Drop: restore_env_var("SDDIA_LAB_SKIP_GIT", prev)
```

   Variante aceptable: guard genérico `EnvVarGuard { key, prev }` reutilizable para `SDDIA_LAB_SKIP_WORK_INITIATED`.

2. En los tres `aut235_*`: `_scope = ParallelLabGuard::acquire()` + `_skip = LabSkipGitEnvGuard::set("1")` (o equivalente); eliminar el `match` restore manual.
3. Si Tekton toca `workspace_init_emits_work_initiated_after_phase1` en el mismo diff (hermano sin lock): añadir `ParallelLabGuard` + mismo RAII — documentado como higiene same-file, no ampliación de semilla.

### L3 — Verificación (Tekton / Argos)

| Paso | Comando |
|------|---------|
| Ola 0 | filtros `aut234_kalma2…` + `aut235` → `oracle-red.log` + nota porcelain `docs/features/aut-234-…` |
| Ola 1 | mismos filtros verdes |
| Regresión | `sddia-qa run-cargo-test -- -p execute-process --lib` paralelo; porcelain limpio |

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `aut234_kalma2_prosthesis_mock_agent_phase_ok` **no** usa como `repo`/`persist_ref` el árbol versionado `docs/features/aut-234-kaizen-cursor-runtime-popen-stream`. | review + TempDir |
| **AC-2** | Tras el test (y suite filtrada), `validacion.md` (y demás `.md`) del persist real AUT-234 **no** quedan reescritos por reconcile lab. | diff/status + assert |
| **AC-3** | Leaf `file_name` del TempDir/lab dir del test cumple **≤ 128 B**. | assert en test o `tempfile::TempDir` |
| **AC-4** | `aut235_*` restauran `SDDIA_LAB_SKIP_GIT` vía **RAII Drop** + `ParallelLabGuard`. | review diff |
| **AC-5** | Asserts de persist relativo AUT-235 intactos (sin absolutos de host). | filtro `aut235` |
| **AC-6** | Sin `#[ignore]`; sin cambios productivos fuera de `#[cfg(test)]` / helper test_lab. | diff |
| **AC-7** | `--lib` focos + suite `--lib` verde en paralelo; porcelain vacío de colaterales atribuibles. | `sddia-qa` + git porcelain |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | Solo test `aut234_kalma2_prosthesis_mock_agent_phase_ok` → TempDir + persist sintético |
| `SddIA/engine/execute-process/src/engine/workspace_init.rs` | Tests `aut235_*` (+ opcional hermano same-file) → RAII env |
| `SddIA/engine/execute-process/src/engine/eda_port.rs` (`test_lab`) | Helper `LabSkipGitEnvGuard` / `EnvVarGuard` |
| `docs/fixes/aut-258/` | `oracle-red.log`, `implementation.md`, `execution.md`, `validacion.md` en fases posteriores |

## Fuera de alcance

- Cambiar semántica productiva de `reconcile_persist_execution_id_for_reentry` / `invoke_agent_phase`.
- Reabrir relativización AUT-235 o aislamiento amplio AUT-243 (salvo reutilizar helpers).
- Auditar **todos** los `remove_var("SDDIA_LAB_SKIP_GIT")` del crate (solo focos + same-file hygiene explícita).
- Forja genómica / `entity-manager` / normas.
- Semillas `docs/todos/` desde Tekton/Argos.
- Editar `_agent_handoff.md` (runtime).

## Riesgos / no-regresión

- Mock prosthesis puede exigir `cumulo.paths.json` / binarios bajo `repo`: si TempDir vacío rompe DI, usar `isolated_repo_with_sddia_symlink` o seed mínimo; documentar laudo en `implementation.md` sin volver al persist real AUT-234.
- Early-return si falta el `.py`: conservar; no fingir verde del mock.
- `ParallelLabGuard` serializa mutadores env: no sustituye TempDir para porcelain del foco 1.
- Residuos preexistentes en `validacion.md` AUT-234 (si ya fueron contaminados): T0 los documenta; el fix evita **nuevas** mutaciones.

## Dependencias

| Ítem | Relación |
|------|----------|
| MAN-37 / `ParallelLabGuard` | serialización lab |
| `LabOutboundEnvGuard` | patrón RAII env a extender/espejar |
| AUT-243 | precedente aislamiento `--lib` |
| AUT-247 | presupuesto `file_name` ≤ 128 B |
| AUT-234 / AUT-235 | features/fixes cuyo persist/tests motivan la higiene |

## Remisiones

| Ítem | Destino |
|------|---------|
| Test fuga | `agent_runtime.rs` L2483–2523 |
| Reconcile | `agent_runtime.rs` L702–746; call site L1975–1980 |
| Persist real | `docs/features/aut-234-kaizen-cursor-runtime-popen-stream/validacion.md` |
| Tests env | `workspace_init.rs` L1810–1919 (`aut235_*`) |
| Helper lab | `eda_port.rs` `test_lab` L521–756 |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib` |

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este), `plan.md`.
