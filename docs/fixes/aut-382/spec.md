---
feature_name: aut-382
created: "2027-01-01"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-382-close-objectives-on-validacion-apto
persist_ref: docs/fixes/aut-382
pbi_ref: AUT-382
tracker_ref: AUT-382
base: "8d2a69b3"
head: "8d2a69b3"
status: ready_for_execution
norm_ref: features-documentation-pattern
dedalo_verdict: ok
execution_id: "698fbe99-6043-4ead-b7c6-b9c57688bce0"
scope: "DEUDA V2 #3: cablear close_objectives_criteria_from_validacion al materializar validacion V2 si global=apto"
---
# Spec — AUT-382: cerrar criteria de objectives al materializar validacion V2 APTO

Entrada: `docs/fixes/aut-382/objectives.md` + `objectives.json` + `async_inputs.json`. Canal tracker: `.SddIA/state/tracker-outbound/AUT-382.jsonl` (solo operaciones; sin cuerpo). Fichero local `AUT-382` ausente. `docs/audits/AUT-382.md` ausente en esta fase.

Dedalo no produce código. Se emite `plan.md` porque el fix tiene Ola 0, varios touchpoints y oráculos `--lib`. Persistencia de este expediente: **V2** (`objectives.json` presente). `spec.md` permanece solo `.md`. `plan.md` es slot pareado: el intercept MCP debe emitir el par.

Raíces: `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`; `EP = SddIA/engine/execute-process/src/engine`; `WSS = SddIA/tools/sddia-workspace-server/src`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión DEUDA V2 #3 + AC-1..AC-6 (`open`) |
| `objectives.json` | OK — mismos AC `open`; `derived.open_ids` = AC-1..AC-6 |
| Semilla `async_inputs.bug_summary` | OK — materializar validacion V2; si `global=apto`, cerrar criteria vía `close_objectives_criteria_from_validacion`; idempotente; fail-closed en `no_apto` |
| Canal `AUT-382.jsonl` | OK — último `bug-fix` @ `2027-01-01T18:59:30Z`; sin cuerpo SSOT |
| Fichero PBI `AUT-382` | **Ausente** |
| Código vivo | OK — anclas abajo |
| Baseline git (MCP `git_status` + refs) | Rama `fix/aut-382-close-objectives-on-validacion-apto`; HEAD = `main` = `origin/main` = `8d2a69b366d0f9f227afa3cd142da39382045783` |
| Porcelain MCP | `?? docs/fixes/aut-382/` |
| Oráculos de diseño (esta sesión) | Ver tabla de baseline |
| `plan.md` | **Emitido** (blueprint Tekton) |

### Baseline de diseño (live, sin inventar)

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa verify-process-integrity` | `verify-process-integrity: OK` |
| `sddia-qa run-cargo-test --json -- -p sw-cycle-persist --lib` | **98 passed / 0 failed / 1 ignored** |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` | ok |
| `sddia-qa verify-compiled-capsules --json` | `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| `sddia-qa verify-contracts-parity --json` | `ok: true`, `checked_schemas: 19` |

`cargo` directo y `rg` no están en la whitelist de `run_check`; los tests se oracularon vía `SddIA/target/release/sddia-qa`.

## Problema

En Persistencia V2, `check_open_acs` / `open_acs_v2` tratan `objectives.json` `criteria.status == open` como AC abierto. La génesis deja todos los `AC-*` en `open`. AUT-373 introdujo `close_objectives_criteria_from_validacion` y un test E2E que **invoca el helper a mano** tras `write_validacion_v2`. El productor de ciclo **no** cierra criteria al materializar `validacion`.

Síntoma vivo: AUT-381 llegó a `validacion.json` `global: apto` con checks `AC-*` apto; `objectives.json` solo quedó `closed` porque Tekton parcheó a mano (`producer.agent = tekton:governed-close-after-argos-apto`). `objectives.md` de esa rama sigue mostrando `open`. Sin cableado automático, `evaluate_apto_coherence_v2` puede fallar `AcPartial` aunque Argos haya dictaminado APTO.

## Causa raíz (HEAD `8d2a69b3`)

| Pieza | Hecho verificado |
|-------|------------------|
| Helper | `SWCP/ops/agent_writers.rs` `close_objectives_criteria_from_validacion`: lee objectives+validacion; cierra `Open` cuyo `id` coincide con check `outcome.is_closed()` (`apto` / `not_applicable`); si `closed_count==0` retorna `Ok(0)` sin `patch_state`; si hay cierres, `patch_state` (no reescribe `objectives.md`). **No consulta `validacion.global`.** |
| Materialize agente | `materialize_agent_slot_epoch_aware` slot `validacion` en `ExpedienteCensus::V2`: exige `validacion.json`, `write_pair` de payload existente + narrativa nueva, **return sin close**. |
| Productor PPR | `write_validacion_v2` (`SWCP/ops/epoch_io.rs`): `write_pair` de validacion y retorna payload. **No invoca close.** |
| PPR execute-process | `EP/ppr_review_verdict.rs`: tras `ppr_v2_apply_after_verdict`, si `global` APTO llama close con `let _ = ...` (**fail-open**: traga el error). No cubre la ruta MCP de Argos. |
| Intercept MCP | `WSS/epoch_intercept.rs` `try_materialize_paired_slot` delega en `materialize_agent_slot_epoch_aware`. Escritura de `validacion.md` en V2 no cierra criteria. |
| E2E AUT-373 | `ac1_*_v2_full_cycle_*` llama `write_validacion_v2` y **después** `close_objectives_criteria_from_validacion` a mano. `ac2_ppr_apto_closes_matching_criteria` siembra validacion con `write_pair` y llama close a mano. |
| Test lib existente | `close_criteria_matches_closed_checks_preserves_narrative_hash`: cubre matching + `patch_state`; no cubre auto-invoke, `NO_APTO`, ni ausencia de objectives. |
| Cápsula ELF `Write` | `tools/sw-cycle-persist` `CapsuleOp::Write` es store crudo; no es el productor de ciclo. |

Consecuencia: AC-1 exige que **`sw-cycle-persist` invoque automáticamente** el helper al materializar el slot `validacion` en V2 con APTO. Hoy esa invocación no existe en la crate de dominio.

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | Tras materializar `validacion` en `ExpedienteCensus::V2` con `global == Apto`, `sw-cycle-persist` invoca `close_objectives_criteria_from_validacion` y **propaga** su `Err`. Productores de ciclo: `materialize_agent_slot_epoch_aware(..., "validacion", ...)` y `write_validacion_v2`. |
| **D2** | `close_objectives_criteria_from_validacion` consulta `validacion.global`. Si `NoApto`, retorna `Ok(0)` **sin** mutar `objectives.json` (AC-2). No cierra criteria aunque algún check suelto esté `apto`. |
| **D3** | Matching se conserva: solo criteria `Open` cuyo `id` coincide con un check `is_closed()` (`Apto` / `NotApplicable`). `global=Apto` es precondición, no autoriza cerrar ids sin check cerrado. |
| **D4** | Idempotencia: criteria ya `Closed` (o ningún match) → `Ok(0)`, sin `patch_state`, sin error (AC-3). Doble invocación PPR (`write_validacion_v2` + llamada residual en `ppr_review_verdict`) es inocua. |
| **D5** | Fail-closed (AC-4): ausencia de `objectives`/`validacion`, envelope corrupto, `MixedSchemaVersion` o fallo de `patch_state` → `Err` explícito. Lectura de ambos payloads **antes** del early-return `NoApto`, para que un expediente V2 sin `objectives` no se degrade a no-op. |
| **D6** | Conservar `patch_state`: no reescribir `objectives.md`; `narrative_sha256` intacto. El SSOT de `status` es `objectives.json`. La divergencia visual md/json de la tabla queda residual; no se amplía alcance. |
| **D7** | **No** enganchar close en `write_pair` genérico ni en `CapsuleOp::Write`. Esos caminos siembran fixtures; el productor de ciclo es D1. Censo `New`/`V1`: materialize sigue escribiendo solo `.md` y no cierra. |
| **D8** | **0 LOC** preferente en `execute-process/src`. El `let _ = close_...` de PPR puede permanecer: si `write_validacion_v2` ya cerró fail-closed, PPR ve el error en `ppr_v2_apply_after_verdict`; la llamada posterior es idempotente. Prohibido añadir handlers o deps. |
| **D9** | Barrera P7 (AC-6): `0` cambios en `SddIA/sddia-core/`; `0 B` en `SddIA/sddia-io/`; `0` handlers ni dependencias nuevas en `execute-process`; `aut354_ac3_p7_line_budget` ≤ `109000`. Lógica y tests nuevos en `SWCP` `--lib`. |
| **D10** | Dedalo / Tekton / Argos **no** cierran a mano `objectives.*` de este expediente. Git de producto solo `skill:git-manager`. KM: `0` writes `docs/todos/**`. No mutar genoma `bug-fix.md`. |

## Solución (Tekton)

### L0 — Ola 0 (oráculo rojo)

Antes de mutar producto:

1. Añadir tests `--lib` `aut382_*` que fallen contra HEAD (auto-cierre ausente; `NO_APTO` hoy cerraría matches si se llama al helper; falta de objectives).
2. Capturar rojo en `docs/fixes/aut-382/oracle-red.log`.
3. Reejecutar baseline de diseño (tabla arriba) y anexar.

Prohibido inventar un rojo si el test ya pasa; prohibido parchear producto antes de Ola 0.

### L1 — Endurecer el helper

En `close_objectives_criteria_from_validacion`:

1. `read_payload` Full de `objectives` y `validacion` (errores se propagan).
2. Si `validacion.global != GlobalVerdictV2::Apto` → `Ok(0)` sin mutar.
3. Resto igual: match por id + `is_closed()`; `Ok(0)` si nada que cerrar; si no, `patch_state`.

### L2 — Auto-invoke en productores V2 de validacion

Helper interno sugerido (nombre libre, misma crate):

```text
fn close_criteria_if_validacion_apto(fs, persist, agent, execution_id) -> Result<(), String>
  close_objectives_criteria_from_validacion(...)?;  // Ok(0) en NoApto / idempotente
  Ok(())
```

Cablear **después** de `write_pair` exitoso:

- `materialize_agent_slot_epoch_aware` rama `"validacion"` + censo V2.
- `write_validacion_v2` (cubre `ppr_v2_run` / `bug-fix` y `feature`).

Si close falla, el productor retorna `Err` (fail-closed). No rollback de validacion salvo que el store ya lo haga.

### L3 — Tests `--lib` (AC-5)

Filtro `aut382` en `sw-cycle-persist --lib`. Escenarios mínimos:

| Test | Esperado |
|------|----------|
| `aut382_materialize_validacion_v2_apto_closes_matching_criteria` | materialize `validacion` V2 + payload APTO + check AC-1 apto → AC-1 `closed`; narrative hash de objectives intacto |
| `aut382_write_validacion_v2_apto_closes_matching_criteria` | `write_validacion_v2` global apto cierra sin llamada manual |
| `aut382_close_no_apto_leaves_criteria_open` | global `no_apto` (aunque un check esté apto) → todos los `AC-*` siguen `open`; `Ok(0)` |
| `aut382_close_idempotent_already_closed_ok_0` | segunda invocación → `Ok(0)`; envelope objectives no muta (mismo `state_sha256` o bytes) |
| `aut382_close_missing_objectives_is_err` | validacion V2 sin `objectives.json` → `Err` |
| `aut382_materialize_validacion_v1_does_not_close` | censo V1: solo `.md`; no aparece `objectives.json` |

Regresión: `close_criteria_matches_closed_checks_preserves_narrative_hash` sigue verde. Suite AUT-373 E2E: la llamada manual a close queda idempotente; no debe romper `check_open_acs` vacío.

### L4 — Higiene

| Gate | Criterio |
|------|----------|
| Tests | `sddia-qa run-cargo-test --json -- -p sw-cycle-persist --lib` verde; filtro `aut382` cubre L3; regresión `-p execute-process --test aut373_persistence_v2_e2e` si el filtro de nombre lo permite |
| P7 | `0` `sddia-core/`; `0 B` `sddia-io/`; `0` handlers/deps `execute-process`; `aut354_ac3_p7_line_budget` |
| KA-TOR-01 | Recompilar dependientes de `sw-cycle-persist` (`sw-cycle-persist`, `execute-process`, `sddia-qa`, `sddia-artifacts`, `sddia-workspace-server`) en release+debug; `verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| Contratos | `verify-contracts-parity --json` → `ok: true` |
| Genoma | `0` mutación `bug-fix.md` / agents / norms |
| KM | `0` writes `docs/todos/**` |
| Persist | `implementation.md` + `execution.md` (+ json V2) + `oracle-green.log` de **este** `execution_id` |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Al materializar `validacion` en `ExpedienteCensus::V2` con `global=APTO`, `sw-cycle-persist` invoca automáticamente `close_objectives_criteria_from_validacion` y los `AC-*` matching pasan a `closed` en `objectives.json` | `sddia-qa run-cargo-test --json -- -p sw-cycle-persist --lib aut382_materialize_validacion_v2_apto_closes_matching_criteria` + `aut382_write_validacion_v2_apto_closes_matching_criteria` |
| **AC-2** | Si el veredicto materializado es `NO_APTO`, close no cierra ningún criterio; los `AC-*` permanecen `open` | `--lib aut382_close_no_apto_leaves_criteria_open` |
| **AC-3** | Invocación idempotente: `AC-*` ya cerrados → `Ok(0)` sin mutar ni error | `--lib aut382_close_idempotent_already_closed_ok_0` |
| **AC-4** | Rutas `bug-fix` / `feature` V2 fail-closed ante fallo de persistencia/esquema o ausencia de `objectives` | `--lib aut382_close_missing_objectives_is_err`; productor propaga `Err` |
| **AC-5** | `cargo test -p sw-cycle-persist --lib` (vía `sddia-qa run-cargo-test`) cubre cierre APTO, idempotencia y `NO_APTO` | suite `--lib` + filtro `aut382` |
| **AC-6** | Barrera P7 íntegra | `aut354_ac3_p7_line_budget`; diff 0 en `sddia-core/` y `sddia-io/`; 0 handlers/deps nuevas; KA-TOR-01 |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SWCP/ops/agent_writers.rs` | Guard `global==Apto` en close; auto-invoke tras materialize `validacion` V2; tests `aut382_*` |
| `SWCP/ops/epoch_io.rs` | Auto-invoke tras `write_validacion_v2` |
| `SWCP/ops/mod.rs` | Solo si hace falta reexport; preferible 0 |
| `EP/ppr_review_verdict.rs` | **0** preferente (D8) |
| `WSS/epoch_intercept.rs` | **0** (ya llama materialize) |
| `tools/sw-cycle-persist` `CapsuleOp::Write` | **0** (D7) |
| `SddIA/sddia-core/`, `sddia-io/`, `execute-process/Cargo.toml`, `bug-fix.md` | **0** |
| `docs/fixes/aut-382/` | artefactos de ciclo; Dedalo escribe `spec.md` + `plan.md` |

## Fuera de alcance

- Reescribir `objectives.md` al cerrar criteria (D6).
- Cierre manual de `objectives.*` de AUT-382 o de históricos (AUT-381).
- Enganchar close en `write_pair` / cápsula `Write`.
- Convertir expedientes V1.
- Relajar matching para cerrar todos los criteria solo porque `global=apto`.
- Semillas Kaizen bajo `docs/todos/`.
- Push / force-push / edición de `_agent_handoff.md`.
- Mutar `sddia-core`, `sddia-io` o genoma.

## Riesgos / no-regresión

- Tests que siembran `validacion` APTO con `write_pair` y asumen criteria `open` hasta close manual siguen válidos (D7).
- E2E AUT-373 llama close a mano tras `write_validacion_v2`: tras D1 esa llamada es `Ok(0)`.
- `let _ = close` en PPR sigue fail-open **solo** para esa llamada residual; el productor V2 ya no depende de ella.
- `patch_state` deja `objectives.md` con `open` en la tabla: gates leen json; no “arreglar” el md a mano.
- Porcelain `?? docs/fixes/aut-382/` es persist in-scope.
- PBI local ausente: no inventar cuerpo Linear.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-370 | productores V2, `write_validacion_v2` |
| AUT-371 | `open_acs_v2` / coherencia APTO exige criteria closed |
| AUT-373 | helper close + intercept MCP + E2E que hoy cierra a mano |
| AUT-381 | documentó DEUDA V2 #3 y el cierre manual post-Argos |
| AUT-241 | `NotApplicable` cuenta como check cerrado |

## Remisiones

| Ítem | Destino |
|------|---------|
| Helper close | `SWCP/ops/agent_writers.rs` `close_objectives_criteria_from_validacion` |
| Materialize validacion | mismo fichero, rama `"validacion"` de `materialize_agent_slot_epoch_aware` |
| Productor PPR V2 | `SWCP/ops/epoch_io.rs` `write_validacion_v2` / `ppr_v2_run` |
| Fail-open PPR | `EP/ppr_review_verdict.rs` `let _ = close_objectives_criteria_from_validacion` |
| Intercept MCP | `WSS/epoch_intercept.rs` `try_materialize_paired_slot` |
| Gate AC abiertos | `SWCP/ops/epoch_gates.rs` `open_acs_v2` |
| E2E cierre manual | `execute-process/tests/aut373_persistence_v2_e2e.rs` |

## Nota blueprint

Se emite `plan.md`: Ola 0 + L1–L4, oráculos y superficies. Tekton lo consume como contrato de ejecución.

## Ley aplicada

- `features-documentation-pattern`; proceso `bug-fix`; Dedalo no produce código de producto.
- Git de producto exclusivamente vía `skill:git-manager`. Evidencia de esta fase: MCP `git_status` + refs `.git` materializadas (cápsula `git-manager` no está en whitelist `run_check`; no se invocó git raw).
- KM / `docs/todos/`: esta fase no escribe semillas.
- Aduana MCP `sddia-workspace-server` para artefactos bajo `persist_ref` (`PersistKind::Fix` → `docs/fixes/aut-382`).
