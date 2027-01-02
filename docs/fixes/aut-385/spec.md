---
feature_name: aut-385
created: "2027-01-02"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-385
persist_ref: docs/fixes/aut-385
pbi_ref: AUT-385
tracker_ref: AUT-385
base: "aacd9cdb"
head: "aacd9cdb"
status: ready_for_execution
norm_ref: features-documentation-pattern
dedalo_verdict: ok
execution_id: "9443fb5c-ce4e-4d88-9d1f-7f72e8e373da"
scope: "Capsule Write/PatchState de Validacion cierra objectives ante APTO; extract_execution ignora tablas bajo ## Git y filas ajenas a tareas/fases"
---
# Spec — AUT-385: cerrar objectives desde capsule_ops y acotar extract_execution_payload_from_md

Entrada: `docs/fixes/aut-385/objectives.md` + `objectives.json` + `async_inputs.json`. PBI refinado: `.SddIA/workspaces/refine-item/aa377f5b-75e9-4b59-a886-5dd34d341245/item.refined.md`. Canal tracker: `.SddIA/state/tracker-outbound/AUT-385.jsonl` (solo operaciones). Fichero local `AUT-385` ausente. `docs/audits/AUT-385.md` ausente en esta fase.

Dedalo no produce código. Se emite `plan.md` porque el fix tiene Ola 0, dos superficies y oráculos `--lib` / cápsula. Persistencia de este expediente: **V2** (`objectives.json` presente). `spec.md` permanece solo `.md`. `plan.md` es slot pareado: el intercept MCP debe emitir el par.

Raíces: `CAP = SddIA/tools/sw-cycle-persist/src/capsule_ops.rs`; `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`; `WSS = SddIA/tools/sddia-workspace-server/src`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión capsule close + extractor Git; AC-1..AC-3 (`open`) |
| `objectives.json` | OK — mismos AC `open`; `derived.open_ids` = AC-1..AC-3 |
| Semilla `async_inputs.bug_summary` | OK — Write/PatchState Validacion → close; extractor sin tablas `## Git` |
| PBI refinado AUT-385 | OK — AC-1..AC-3; P7; KA-TOR-01; locked paths |
| Canal `AUT-385.jsonl` | OK — último `bug-fix` @ `2027-01-02T16:37:47Z`; sin cuerpo SSOT |
| Fichero PBI `AUT-385` | **Ausente** |
| Código vivo | OK — anclas abajo |
| Baseline git (MCP `git_status` + refs) | Rama `fix/aut-385`; HEAD = `main` = `origin/main` = `aacd9cdb015cd5aa5b79269705eb321a156edb97` |
| Porcelain MCP | `?? docs/fixes/aut-385/` |
| Oráculos de diseño (esta sesión) | Ver tabla de baseline |
| `plan.md` | **Emitido** (blueprint Tekton) |

### Baseline de diseño (live, sin inventar)

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa verify-process-integrity` | `verify-process-integrity: OK` |
| `sddia-qa run-cargo-test --json -- -p sw-cycle-persist --lib` | **110 passed / 0 failed / 1 ignored** |
| `sddia-qa run-cargo-test --json -- -p sw-cycle-persist-capsule` | **6 passed / 0 failed** |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` | ok |
| `sddia-qa verify-contracts-parity --json` | `ok: true`, `checked_schemas: 19` |
| `sddia-qa verify-compiled-capsules --json` | `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true` |

`cargo` directo y `rg` no están en la whitelist de `run_check`; los tests se oracularon vía `SddIA/target/release/sddia-qa`. Cero tests `aut385_*` en HEAD.

## Problema

Hay dos huecos V2 que alimentan `APTO_COHERENCE_OPEN_PHASES` (rollup `.SddIA/telemetry/rollups/2027-01-02.json`: frecuencia 4, score 28936) y bloquean la puerta P.X de AUT-374.

1. **Cierre de criteria por cápsula.** AUT-382 cableó `close_objectives_criteria_from_validacion` en `materialize_agent_slot_epoch_aware` (slot `validacion`) y en `write_validacion_v2`. El MCP `fs_write` de `validacion.md` pasa por `WSS/epoch_intercept.rs` y sí cierra. La cápsula `sw-cycle-persist` (`CapsuleOp::Write` / `CapsuleOp::PatchState` sobre `ArtifactSlot::Validacion`) escribe el store crudo y **no** invoca close. El tool MCP `sw_cycle_persist` admite `write` y `patch_state`. Resultado: `validacion.json` `global: apto` con `objectives.json` `AC-*` aún `open`; `check_open_acs` / coherencia APTO fallan salvo `patch_state` manual de objectives.

2. **Extractor de execution.** `extract_execution_payload_from_md` (`SWCP/ops/agent_writers.rs` L248–L270) recorre `parse_table_rows(&body)` y trata cada fila de la primera tabla como ítem. `parse_item_status` default = `Applied`; cada applied empuja `task_id` a `phases_closed`. Tablas bajo `## Git` (u otras secciones no operativas) contaminan `items_applied` y `phases_closed`. El intercept MCP (`WSS/epoch_intercept.rs` L133–L165) materializa `execution.md` con ese extractor.

Evidencia viva de contaminación (no inventada): `docs/fixes/aut-381/execution.json` proyectó la tabla `## Oráculos` a `items_applied` y `phases_closed`; `docs/fixes/aut-384/execution.json` proyectó la tabla de oráculos a `items_applied`. El PBI nombra `## Git` como ejemplo de sección no operativa; AC-2 exige que la proyección deje de incorporar filas ajenas a tareas/fases.

Nota de precisión: el PBI original afirma que `parse_table_rows` recorre **todas** las tablas. En HEAD, `parse_table_rows` se detiene al salir de la **primera** tabla. Si `## Git` es la primera tabla del cuerpo, contamina; si va después de la tabla de tareas, hoy no entra. El fix debe cubrir ambos órdenes: saltar Git y seguir hasta la tabla operativa.

## Causa raíz (HEAD `aacd9cdb`)

| Pieza | Hecho verificado |
|-------|------------------|
| `CapsuleOp::Write` | Tras `store.write`, retorna envelope. Cero close. |
| `CapsuleOp::PatchState` | Tras `store.patch_state`, retorna envelope. Cero close. |
| Helper close | `SWCP/ops/objectives_close.rs`: si `validacion.global != Apto` → `Ok(0)`; cierra criteria `Open` cuyo id coincide con check `is_closed()`; idempotente; fail-closed si falta payload. |
| Productores ya cableados | `materialize_agent_slot_epoch_aware` rama `validacion` V2; `write_validacion_v2`. AUT-382 D7 dejó la cápsula fuera a propósito. |
| MCP persist | `write` y `patch_state` son ops ordinarias (`cerbero.rs` `PERSIST_ORDINARY_OPS`). |
| Extractor | Frontmatter `phases_closed: [..]` inline + primera tabla del body. Default status `Applied`. |
| `parse_table_rows` | Primera tabla del slice; compartido con `extract_plan_payload_from_md`. |
| Intercept | `try_materialize_paired_slot` → `materialize_agent_slot_epoch_aware` → extractor. |
| Tests actuales | Cápsula: `v2_write_read_patch_seal_validate_fake_fs` solo Objectives. Lib: `extract_execution_phases_closed_from_done_rows` sin sección Git. |

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | Tras `Write` o `PatchState` exitoso de `ArtifactSlot::Validacion`, `dispatch` invoca `close_objectives_criteria_from_validacion` con el `producer.agent` y `producer.execution_id` de la op. Propaga `Err` (fail-closed). |
| **D2** | El helper ya no-op si `global != Apto`. Write/Patch de Validacion `no_apto` deja criteria `open`. Write/Patch de Objectives/Plan/Execution **no** invoca close. |
| **D3** | Idempotencia: segunda Write/Patch APTO → close `Ok(0)`; criteria ya `closed` no mutan. Conservar matching AUT-382 (solo ids con check cerrado). |
| **D4** | `extract_execution_payload_from_md` ignora tablas bajo encabezado `## Git` (prefijo, case-insensitive, sufijo permitido: `## Git (MCP …)`). La sección Git termina en el siguiente `## `. |
| **D5** | Tras excluir Git, el extractor usa la primera tabla **operativa**: cabecera cuya primera celda es `Tarea` / `Fase` / `Task` / `Phase` (case-insensitive), o filas cuyo id parece tarea (`T0`, `L0`, …). Tablas de `## Oráculos`, checks u otras filas ajenas no alimentan `items_applied` ni `phases_closed` (AC-2). |
| **D6** | No cambiar el contrato global de `parse_table_rows` (lo usa `extract_plan_payload_from_md`). El acotado vive en el extractor de execution (helper local o scan por secciones). Frontmatter `phases_closed: [..]` inline se conserva. Parse YAML lista multilínea queda fuera de alcance. |
| **D7** | `WSS/epoch_intercept.rs`: **0** cambios. Ya delega en `materialize_agent_slot_epoch_aware`. |
| **D8** | Tests AC-1 en crate `sw-cycle-persist-capsule` (`dispatch` + `FakeArtifactFs`). Tests AC-2 en `sw-cycle-persist --lib`. Prefijo `aut385_*`. |
| **D9** | Barrera P7 (AC-3): `0` LOC en `SddIA/engine/execute-process/src/`; `0` cambios en `SddIA/sddia-core/` ni `execute-process/Cargo.toml`; techo `109000`; KA-TOR-01. Superficie: `CAP` + `SWCP/ops/agent_writers.rs` (+ tests). |
| **D10** | Dedalo / Tekton / Argos **no** cierran a mano `objectives.*` de este expediente. Git de producto solo `skill:git-manager`. KM: `0` writes `docs/todos/**`. No mutar genoma `bug-fix.md`. No reescribir gates V2 ni el rollup. |

## Solución (Tekton)

### L0 — Ola 0 (oráculo rojo)

Antes de mutar producto:

1. Añadir tests `aut385_*` que fallen contra HEAD (cápsula Write/Patch Validacion APTO deja AC open; extractor con `## Git` primera tabla contamina).
2. Capturar rojo en `docs/fixes/aut-385/oracle-red.log`.
3. Reejecutar baseline de diseño y anexar.

Prohibido inventar rojo si el test ya pasa; prohibido parchear producto antes de Ola 0.

### L1 — Close en capsule Write / PatchState

En `CAP`, importar `sw_cycle_persist::ops::close_objectives_criteria_from_validacion`.

Tras `store.write` / `store.patch_state` exitoso, si `artifact == ArtifactSlot::Validacion`:

```text
close_objectives_criteria_from_validacion(fs, &persist, &producer.agent, &producer.execution_id)?;
```

El helper lee el payload ya persistido. `use_fake_fs` sigue eligiendo el mismo `fs` que la op. Si close falla, `dispatch` retorna `Err`.

### L2 — Acotar extract_execution_payload_from_md

Sustituir el `parse_table_rows(&body)` ciego por un scan que:

1. Recorra el body por líneas.
2. Active exclusión al ver `## Git` / `## Git …`.
3. Desactive exclusión en el siguiente `## `.
4. Ignore tablas en exclusión y tablas no operativas (D5).
5. Proyecte solo la tabla operativa elegida a `items_applied` / `phases_closed` (misma semántica de status/commit que hoy).

Frontmatter `phases_closed` inline sigue sembrando la lista; `sort` + `dedup` se conservan.

### L3 — Tests

Cápsula (`-p sw-cycle-persist-capsule`), filtro `aut385`:

| Test | Esperado |
|------|----------|
| `aut385_capsule_write_validacion_apto_closes_matching_criteria` | V2 + AC-1 open + Write Validacion apto → AC-1 `closed`; `objectives.md` narrative hash intacto |
| `aut385_capsule_patch_validacion_apto_closes_matching_criteria` | Validacion previa `no_apto`; PatchState a `apto` → AC-1 `closed` |
| `aut385_capsule_write_validacion_no_apto_leaves_open` | Write `no_apto` → AC-1 sigue `open` |
| `aut385_capsule_write_validacion_apto_idempotent` | Segunda Write APTO → criteria siguen `closed`; sin error |
| `aut385_capsule_write_objectives_does_not_close` | Write Objectives no dispara close |

Lib (`-p sw-cycle-persist --lib`), filtro `aut385`:

| Test | Esperado |
|------|----------|
| `aut385_git_table_first_does_not_pollute_execution_payload` | Body con `## Git` + tabla de paths **antes** de `## Tareas` → items/phases solo de tareas; ningún path Git |
| `aut385_git_table_after_tasks_does_not_pollute` | Tareas primero, `## Git` después → igual |
| `aut385_oracle_table_is_not_execution_items` | `## Oráculos` no entra en `items_applied` ni `phases_closed` |
| `aut385_frontmatter_phases_closed_inline_preserved` | `phases_closed: [L0, L1]` se conserva aunque haya tabla Git |

Regresión: `extract_execution_phases_closed_from_done_rows`; `v2_write_read_patch_seal_validate_fake_fs`; suite `aut382_*`; `sw-cycle-persist --lib` completo.

### L4 — Higiene

| Gate | Criterio |
|------|----------|
| Tests | `--lib` sw-cycle-persist verde; cápsula verde; filtros `aut385` cubren L3 |
| P7 | `0` `execute-process/src`; `0` `sddia-core/`; `0` `execute-process/Cargo.toml`; `aut354_ac3_p7_line_budget` ≤ `109000` |
| KA-TOR-01 | Recompilar `sw-cycle-persist` (cápsula) y dependientes de la crate (`execute-process`, `sddia-qa`, `sddia-workspace-server`, `sddia-artifacts`) release+debug. `verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| Contratos | `verify-contracts-parity --json` → `ok: true` |
| Genoma | `0` mutación `bug-fix.md` / agents / norms |
| KM | `0` writes `docs/todos/**` |
| Persist | `implementation.md` + `execution.md` (+ json V2) + `oracle-green.log` de **este** `execution_id` |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico ejecutable (Ola 0) |
|----|----------|-------------------------------------|
| **AC-1** | Write o PatchState de `ArtifactSlot::Validacion` con `global: apto` en V2 invoca close idempotente; criteria matching dejan de estar `open` | `sddia-qa run-cargo-test --json -- -p sw-cycle-persist-capsule aut385_capsule_write_validacion_apto_closes_matching_criteria` + `aut385_capsule_patch_validacion_apto_closes_matching_criteria` + `aut385_capsule_write_validacion_apto_idempotent` |
| **AC-2** | Extractor excluye tablas `## Git` y filas ajenas a tareas/fases; tests de regresión en `sw-cycle-persist` | `--lib aut385_git_table_first_does_not_pollute_execution_payload` + `aut385_git_table_after_tasks_does_not_pollute` + `aut385_oracle_table_is_not_execution_items` |
| **AC-3** | P7 + KA-TOR-01 | `aut354_ac3_p7_line_budget`; diff 0 en `execute-process/src`, `sddia-core/`, `execute-process/Cargo.toml`; `verify-compiled-capsules --json` |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `CAP` (`capsule_ops.rs`) | Close tras Write/Patch Validacion; tests `aut385_capsule_*` pueden vivir en `main.rs` de la cápsula |
| `SddIA/tools/sw-cycle-persist/src/main.rs` | Tests de cápsula `aut385_*` |
| `SWCP/ops/agent_writers.rs` | Acotar extractor; tests `aut385_*` |
| `SWCP/ops/objectives_close.rs` | `0` preferente (helper ya apto/idempotente/fail-closed) |
| `WSS/epoch_intercept.rs` | `0` |
| `execute-process/src`, `sddia-core/`, `execute-process/Cargo.toml` | `0` |
| `docs/fixes/aut-385/` | artefactos de ciclo; Dedalo escribe `spec.md` + `plan.md` |

## Fuera de alcance

- Reescribir gates Persistencia v2 o el rollup `2027-01-02`.
- Parse YAML multilínea de `phases_closed` en frontmatter.
- Cambiar `parse_table_rows` para `extract_plan_payload_from_md`.
- Cierre manual de `objectives.*` de AUT-385 o históricos.
- Enganchar close en `write_pair` genérico (fixtures).
- Semillas Kaizen bajo `docs/todos/`.
- Push / force-push / edición de `_agent_handoff.md`.
- Mutar `sddia-core`, `execute-process/src` o genoma.

## Riesgos / no-regresión

- Tests que Write Objectives en fake fs deben seguir verdes (D2).
- `materialize` / `write_validacion_v2` ya cierran: doble close es `Ok(0)`.
- `extract_plan` no debe cambiar.
- Execution.md con solo tabla de tareas (`| Tarea | Estado |`) sigue proyectando igual.
- Porcelain `?? docs/fixes/aut-385/` es persist in-scope.
- PBI local ausente: cuerpo tomado del refine `item.refined.md`; no inventar Linear.
- `parse_table_rows` hoy solo lee la primera tabla: el test Ola 0 debe poner `## Git` **primero** para ver rojo real.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-373 | intercept MCP + extractor epoch-aware |
| AUT-382 | helper close + productores materialize / `write_validacion_v2`; cápsula quedó fuera |
| AUT-371 | coherencia APTO exige criteria closed |
| AUT-374 | puerta P.X bloqueada por `APTO_COHERENCE_OPEN_PHASES` |
| AUT-354 | P7 line budget 109000 |

## Remisiones

| Ítem | Destino |
|------|---------|
| Write / PatchState | `CAP` `CapsuleOp::Write` / `PatchState` |
| Helper close | `SWCP/ops/objectives_close.rs` |
| Extractor | `SWCP/ops/agent_writers.rs` `extract_execution_payload_from_md` L248–L270 |
| Intercept | `WSS/epoch_intercept.rs` L133–L165 |
| Gate AC abiertos | `SWCP/ops/check_open_acs.rs` `open_from_objectives_v2` |
| Rollup | `.SddIA/telemetry/rollups/2027-01-02.json` `friction_pareto` |

## Nota blueprint

Se emite `plan.md`: Ola 0 + L1–L4, oráculos y superficies. Tekton lo consume como contrato de ejecución.

## Ley aplicada

- `features-documentation-pattern`; proceso `bug-fix`; Dedalo no produce código de producto.
- Git de producto exclusivamente vía `skill:git-manager`. Evidencia de esta fase: MCP `git_status` + refs `.git` materializadas (cápsula `git-manager` no se invocó como tool; no se invocó git raw).
- KM / `docs/todos/`: esta fase no escribe semillas.
- Aduana MCP `sddia-workspace-server` para artefactos bajo `persist_ref` (`PersistKind::Fix` → `docs/fixes/aut-385`).
