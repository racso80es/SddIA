---
feature_name: aut-275
created: "2026-12-16"
process: bug-fix
phase: design
branch_name: fix/aut-275
persist_ref: docs/fixes/aut-275
tracker_ref: AUT-275
execution_id: "a67cc4e4-2645-422b-a393-6e7c75708e87"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
---

# Spec — AUT-275: DA-2 en `workspace_path` / `attestation_path` (`workspace.rs` + `residual_runner.rs`)

Entrada: `objectives.md` + semilla orquestador (fuga path de host en bootstrap de workspace y envelope residual).
Fix quirúrgico en motor residual / workspace. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / rama alineados (contenido semilla; ver nota MCP) |
| Semilla orquestador (DA-2: `workspace_path`, `attestation_path` en `residual_runner.rs` + `workspace.rs`) | OK |
| Código vivo | OK — `workspace.rs` L113–175; `residual_runner.rs` suite ~L443–496 + cierre envelope ~L1256–1372; helper `diff_seal::path_for_json` / `path_str_for_json` |
| Precedente AUT-269 | OK — cinturón `executor::relativize_cycle_paths_in_data`; `workspace.rs` quedó **opcional** y sigue serializando abs |
| `plan.md` | **No emitido** — fix de serialización/persistencia en superficies existentes; sin blueprint de proceso nuevo |

## Problema

AUT-269 cerró fugas DA-2 en `refine-item`, `workspace_init.project_root` y peaje LLM, y añadió cinturón en `executor` al montar `data`. Quedan **dos orígenes** que aún **persisten y emiten** rutas absolutas de host:

1. **`workspace::bootstrap_workspace`** — tras `create_dir_all` del workspace efímero, escribe `workspace_path` con `PathBuf::to_string_lossy()` (absoluto) en `state`, `process_inputs` y el JSON de retorno. Todo proceso que arranca por residual/`executor` hereda el abs en state.
2. **`residual_runner`** — (a) suite: `child_ws.to_string_lossy()` en `child_inputs` y node reports; (b) cierre genérico: copia `state.workspace_path` abs a `data`; (c) PPR success: `attestation_path` vía `path.to_string_lossy()` o clone desde state aún abs.

Impacto: envelopes/PEC/active-executions/phase reports/attestation metadata con `<host-abs>`; fricción aduanal Argos; en 1×N, `agent_runtime` reutiliza `workspace_path` / `project_root` para MCP (`--workspace-path`, `--root`) y un literal abs o un `"."` mal anclado rompe la proyección del piloto.

## Reproducción (locked)

### A — Bootstrap

1. Invocar cualquier proceso lifecycle que llame `bootstrap_workspace` (lab `SDDIA_LAB_SKIP_GIT=1` OK) con `execution_id` fresco.
2. Inspeccionar `state["workspace_path"]` / `process_inputs["workspace_path"]` / valor de retorno.
3. El string empieza por `/` (host absoluto bajo `repo/.SddIA/workspaces/…` o template).

### B — Suite residual

1. `run_execute_suite` con suite de ≥1 nodo atómico.
2. `child_inputs.workspace_path` y `node_reports[].workspace_path` absolutos.

### C — Attestation PPR (residual)

1. Cierre `pull-request-review` success que ejecute `qa_attestation::try_write_from_ppr`.
2. `data["attestation_path"]` absoluto (o copia abs desde `state`).

Anclas de código (árbol actual):

```text
workspace.rs::bootstrap_workspace
  ws_abs = repo.join(rel) | PathBuf::from(existing)
  create_dir_all(ws_abs)                         // I/O OK
  state/inputs/out["workspace_path"] = to_string_lossy(ws_abs)  // ★ PERSIST+EMIT HOST

residual_runner.rs::run_execute_suite
  child_ws = Path(orchestrator_ws).join("node-…")
  child_inputs / report["workspace_path"] = child_ws.to_string_lossy()  // ★

residual_runner.rs::run_generic (cierre)
  data["workspace_path"] ← state (abs bootstrap)                 // ★
  data["attestation_path"] ← path.to_string_lossy() | state clone // ★
  // sin relativize_cycle_paths_in_data (a diferencia de executor)
```

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| FS vs documental | `PathBuf` abs correcto para `create_dir_all` / write. El defecto es **reasignar** ese abs a strings de state/JSON sin `path_for_json(repo, …)`. |
| AUT-269 | Cinturón solo en `executor::run` al montar `data`. Residual y bootstrap **no** lo aplican; bootstrap sigue siendo la fuente abs del state. |
| Consumidores FS | `persist_phase_reports_atomic` / `load_phase_reports` usan `Path::new(ws)` sin `repo.join`. Si state pasa a relativo, **deben** re-anclar (mismo patrón que `execution_workspace_report`). |
| Helper | `diff_seal::path_for_json` / `path_str_for_json` (AUT-269) — reutilizar; no inventar normalizer. |

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Superficies JSON/state de ciclo para `workspace_path` y `attestation_path`: ruta **relativa al `repo`** (separadores `/`). Abs solo efímero de FS. Si abs fuera de `repo` → omitir campo (`None`), no fuguar host. |
| **D2** | Origen preferido: `bootstrap_workspace` ya persiste la forma relativa (plantilla típ. `.SddIA/workspaces/{process}/{execution_id}`). Residual emite suite/attestation/data ya limpios; opcional cinturón `relativize_cycle_paths_in_data` (+ clave `attestation_path`) antes del `Ok(envelope)` residual. |
| **D3** | I/O: `let abs = if p.is_absolute() { p } else { repo.join(p) }; create_dir_all(&abs)`. No castrar consumidores: re-anclar. |
| **D4** | Vacunas `#[cfg(test)]` prefijo `aut275_`. Oráculo: `sddia-qa run-cargo-test -- -p execute-process --lib aut275`. Ola 0: `{persist}/oracle-red.log` antes del parche productivo (KZ-PRM-01). |

## Solución

### L1 — `workspace.rs::bootstrap_workspace` (AC-1)

Tras resolver `ws_abs` y `create_dir_all`:

```text
let ws_json = diff_seal::path_for_json(repo, Path::new(&ws_abs_str))
    .unwrap_or_else(|| /* fallback: strip_prefix o rel de template */);
// insertar ws_json (no abs) en state + process_inputs + Ok(json!)
```

- Si `process_inputs.workspace_path` llega relativo: `repo.join` para FS; serializar el relativo canónico.
- Si llega absoluto bajo `repo`: FS con abs; serializar `path_for_json`.
- Si abs **fuera** de `repo`: no persistir host en state; preferir error controlado o omitir según fail-closed del handler (documentar en implementation; no inventar relativo falso).

### L2 — `residual_runner.rs` (AC-2, AC-3)

1. **Suite** (`run_execute_suite`): `child_inputs.workspace_path` y report node → `path_for_json(repo, &child_ws)` (o `path_str_for_json` sobre el abs). `create_dir_all` sigue sobre `child_ws` abs; si `orchestrator_ws` ya es relativo, anclar `repo.join(orchestrator_ws).join(node-…)` para FS.
2. **Cierre `run_generic`**: antes de `Ok(OrchestratorEnvelope)`:
   - al insertar `attestation_path`, usar `path_for_json(repo, &path)` / `path_str_for_json` sobre state;
   - aplicar `executor::relativize_cycle_paths_in_data(repo, &mut data)` **ampliado** con clave `attestation_path` (o relativizar inline si se quiere evitar tocar executor — preferible ampliar el cinturón una vez).
3. No reabrir lógica PPR de escritura de attestation en disco; solo la **serialización** documental/JSON.

### L3 — Re-anclaje FS (AC-4 / no-regresión)

Obligatorio si L1 deja `workspace_path` relativo en state (consumo compartido con `executor`):

| Call site | Cambio mínimo |
|-----------|----------------|
| `execution_registry::persist_phase_reports_atomic` / `load_phase_reports` | Aceptar resolución abs: si `ws` relativo → requiere `repo` **o** re-anclar en call sites de `executor` pasando `repo.join(ws)` ya abs al helper |
| `executor` flush/load/guard session | Pasar path FS anclado; ledger `flush_active` ya relativiza para el índice (OK) |
| `execution_workspace_report` | Ya re-ancla — sin cambio |

Preferencia Tekton: thin helper `resolve_workspace_fs(repo, ws: &str) -> PathBuf` junto a `path_for_json` (o en `workspace.rs`) y usarlo en call sites — sin ampliar semántica de negocio.

### L4 — Vacunas + Ola 0

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-BOOT-1** | Temp repo + `bootstrap_workspace` con template `.SddIA/workspaces/{process_name}/{execution_id}` | `state`/`inputs`/`out.workspace_path` relativo; **no** `starts_with('/')`; dir creado bajo `repo.join(rel)` |
| **T-SUITE-1** | `run_execute_suite` lab (o unidad con mock mínimo de nodos si el harness lo permite) | `workspace_path` en inputs hijo / node report relativo |
| **T-ATTEST-1** | Cierre residual sintético: insertar `attestation_path` abs bajo repo en rama PPR success (o unidad que ejercite el bloque L1362–1371) | `data.attestation_path` relativo (p.ej. bajo `docs/` / ruta canónica attestation) |
| **T-FS-1** | Tras bootstrap relativo, `persist_phase_reports_atomic` (vía helper/call site anclado) escribe `phase_reports.json` bajo el workspace real | fichero existe; no escribe relativo al cwd del proceso |

**Ola 0:**

```text
sddia-qa run-cargo-test -- -p execute-process --lib aut275
```

Log → `docs/fixes/aut-275/oracle-red.log`.

### L5 — Higiene de entrega

| Gate | Criterio |
|------|----------|
| Tests | `0` fallos filtro `aut275` + no romper `aut269_*` |
| DA-2 | Diff: **0** `<host-abs>` en `workspace_path` / `attestation_path` emitidos por bootstrap + residual |
| Genoma | **0** mutación Forja (`process/`, `agents/`, `norms/`, …) |
| Alcance | Touchpoints semilla (+ re-anclaje FS mínimo L3); sin rediseñar PPR/thermodynamic |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `bootstrap_workspace` persiste `workspace_path` relativo al repo en state, inputs y JSON de retorno; I/O crea el dir correcto bajo repo. | T-BOOT-1 |
| **AC-2** | Suite residual: `workspace_path` hijo / node report relativo; FS de nodos sigue funcional. | T-SUITE-1 |
| **AC-3** | Envelope residual PPR: `attestation_path` (y `data.workspace_path`) relativos; sin path host. | T-ATTEST-1 (+ cinturón) |
| **AC-4** | Con state relativo, persistencia de `phase_reports.json` / reportes de workspace no regresa a cwd ni pierde el fichero. | T-FS-1 |
| **AC-5** | Vacunas `aut275_*` verdes vía `sddia-qa run-cargo-test -- -p execute-process --lib aut275`. | comando QA |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/workspace.rs` | Serializar `workspace_path` relativo; FS con abs efímero / `repo.join` |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | Suite + attestation + data; anclar FS si orchestrator_ws relativo; tests `aut275_*` |
| `SddIA/engine/execute-process/src/engine/executor.rs` | Ampliar `relativize_cycle_paths_in_data` con `attestation_path`; re-anclar flush/load si L1 lo exige |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | Solo si se elige anclar dentro del helper (alternativa: anclar en call sites) |
| `SddIA/engine/execute-process/src/engine/diff_seal.rs` | **Sin cambio** obligatorio — solo **usar** `path_for_json` / `path_str_for_json` |
| `docs/fixes/aut-275/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores; `oracle-red.log` en Ola 0 |

## Fuera de alcance

- Reabrir AUT-235 (`persist_ref`) / AUT-269 (refine / workspace_init / peaje) salvo reutilizar helpers.
- Remediar envelopes históricos ya escritos con abs.
- Genoma / Forja / `entity-manager` / procesos `.md`.
- Semillas `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Editar `{persist}/_agent_handoff.md` (runtime).
- Redesign de `qa_attestation::try_write_from_ppr` (I/O abs OK); solo serialización en residual/cinturón.
- `pull_request_review.rs` state `attestation_path` abs: fuera de semilla; residual debe relativizar al emitir `data` (AC-3). Si Tekton ve rojo por state intermedio, fail-soft documentado en implementation — no bloquea AC si envelope sale limpio.

## Riesgos / no-regresión

- `persist_phase_reports_atomic(Path::new(rel))` sin re-anclaje escribe bajo cwd del proceso → **rompería** phase reports (L3 obligatorio).
- MCP / `agent_runtime`: si `workspace_path` relativo se pasa a `--workspace-path` sin re-anclar al repo abs, el server puede resolver mal; el runtime debe anclar con `repo.join` al construir args MCP (deuda observada con `project_root: "."` → `--root .` sobre cwd Core). **No** es touchpoint de esta semilla; señal Kaizen vía Cúmulo si el rojo de integración lo confirma.
- `path_for_json` devuelve `None` fuera de repo: omitir campo, no dejar abs.
- No debilitar dirty-worktree / attestation gates PPR.

## Dependencias

| Ítem | Relación |
|------|----------|
| `diff_seal::path_for_json` / `path_str_for_json` | reutilizar (AUT-269) |
| `executor::relativize_cycle_paths_in_data` | extender + invocar desde residual |
| AUT-269 | dejó `workspace.rs` opcional — este fix lo **cierra** |
| `execution_workspace_report` | patrón de re-anclaje a copiar |

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | AUT-275 / DA-2 `workspace_path` + `attestation_path` |
| Fugas | `workspace.rs` L133–174; `residual_runner.rs` L469/496, L1260–1272, L1362–1371 |
| Precedente | `docs/fixes/aut-269/spec.md` |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib aut275` |

## Nota blueprint

No se emite `plan.md`: cambio acotado a relativización post-I/O / persistencia de dos campos semilla (+ re-anclaje FS mínimo) y vacunas. Contrato completo (Ola 0/1, L1–L5, AC-1..5) en este `spec.md`.
