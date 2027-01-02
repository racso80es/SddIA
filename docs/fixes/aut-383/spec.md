---
feature_name: aut-383
created: "2027-01-02"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-383
persist_ref: docs/fixes/aut-383
pbi_ref: AUT-383
tracker_ref: AUT-383
base: "a0c4ccd3"
head: "a0c4ccd3"
status: ready_for_execution
norm_ref: features-documentation-pattern
dedalo_verdict: ok
execution_id: "31979b96-f645-4443-bf33-7645b52b119f"
scope: "PPR --foreground: normalizar verdict y emitir qa-attestation/1.0 antes de ppr-handoff-accept-pr"
---
# Spec — AUT-383: atestación y verdict antes del handoff PPR

Entrada: `docs/fixes/aut-383/objectives.md` + `objectives.json` + `async_inputs.json`. Canal tracker: `.SddIA/state/tracker-outbound/AUT-383.jsonl` (solo operaciones; sin cuerpo). Fichero local `AUT-383` ausente. `docs/audits/AUT-383.md` ausente en esta fase.

Dedalo no produce código. Se emite `plan.md` porque el fix tiene Ola 0, varios touchpoints y oráculos en `execute-process/tests`. Persistencia de este expediente: **V2** (`objectives.json` presente). `spec.md` permanece solo `.md`. `plan.md` es slot pareado: el intercept MCP debe emitir el par.

Raíces: `EP = SddIA/engine/execute-process/src/engine`; `EPT = SddIA/engine/execute-process/tests`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión PPR `--foreground` + AC-1..AC-5 (`open`) |
| `objectives.json` | OK — mismos AC `open`; `derived.open_ids` = AC-1..AC-5 |
| Semilla `async_inputs.bug_summary` | OK — `handoff_accept_pr` antes de normalizar verdict y escribir `qa-attestation/1.0`; skip `verdict_not_aprobado` |
| Canal `AUT-383.jsonl` | OK — último `bug-fix` @ `2027-01-02T05:54:22Z`; sin cuerpo SSOT |
| Fichero PBI `AUT-383` | **Ausente** |
| Código vivo | OK — anclas abajo |
| Baseline git (MCP `git_status` + refs) | Rama `fix/aut-383`; HEAD = `main` = `origin/main` = `a0c4ccd378dbcf05642f7e230fbc97d56c075824` |
| Porcelain MCP | `?? docs/fixes/aut-383/` |
| Oráculos de diseño (esta sesión) | Ver tabla de baseline |
| `plan.md` | **Emitido** (blueprint Tekton) |

### Baseline de diseño (live, sin inventar)

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa verify-process-integrity` | `verify-process-integrity: OK` |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` | ok |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib promote_` | **9 passed / 0 failed** |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib handoff_skips_without_verdict` | ok |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib aut331_precheck_peaje_after_prep` | ok |
| `sddia-qa verify-compiled-capsules --json` | `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| `sddia-qa verify-contracts-parity --json` | `ok: true`, `checked_schemas: 19` |

`cargo` directo y `rg` no están en la whitelist de `run_check`; los tests se oracularon vía `SddIA/target/release/sddia-qa`.

## Problema

`pull-request-review` corre en `residual_runner` (`executor::handles` solo cubre `feature` / `bug-fix` / `refactorization`). `--foreground` (`SDDIA_CLI_FOREGROUND=1`) evita el detach de la allowlist PPR y ejecuta el mismo residual en proceso.

La fase **Handoff materialización** despacha `ppr-handoff-accept-pr` (`handoff_accept_pr`, `EP/pull_request_review.rs` L661–L749). El despacho a `accept-pr` exige `state.verdict == "aprobado"` (o flags `accept_pr_handoff`). Si el verdict aún no está normalizado, el handler salta con `reason: verdict_not_aprobado` y `accept_pr_handoff_status: skipped`.

La normalización terminal y el `try_write_from_ppr` de cierre viven en `EP/residual_runner.rs` L1637–L1677, **después** del bucle de fases. Ese cierre llega tarde para el handoff y para la Auditoría Genómica de `accept-pr`.

Síntoma vivo reciente (PPR AUT-382 `1310984d-…` y AUT-377): Veredicto `APTO` / `aprobado`; Handoff **sí** invocó `accept-pr` (`pre_handoff_worktree_restore` presente; `accept_pr_handoff_status: blocked`; `block_reason: fase "Auditoría Genómica" failed`). El `accept-pr` hijo falló con `qa_attestation_required: … (missing_or_unapproved_attestation)`. En `.SddIA/proofs/qa-attestations/` no hay ficheros de esos slugs. El cierre L1637 no deja una atestación usable en el instante del handoff.

## Causa raíz (HEAD `a0c4ccd3`)

| Pieza | Hecho verificado |
|-------|------------------|
| Runner PPR | `run_process` → `residual_runner::run`. `--foreground` solo inhibe `cli_detach::should_detach`. |
| Orden de fases | Genoma PPR: … → Veredicto y bloqueo → Cosecha Kaizen → Handoff materialización. |
| Hook post-Veredicto | Residual L1426–L1482: Imprenta, `promote_ppr_verdict_after_veredicto`, y si `promoted` entonces `maybe_emit_qa_attestation_before_handoff`. |
| Resume | Residual L1361–L1371: si `do_resume` y la fase previa está `executed`, `continue` **antes** del hook L1426. Un resume tras Veredicto llega a Handoff sin promote ni emit. |
| `maybe_emit` | `EP/pull_request_review.rs` L164–L191: `try_write_from_ppr`; en `Err(_)` retorna `None` y **no** marca `qa_attestation_written`. Fail-open. |
| `handoff_accept_pr` | Gate coherencia + `ppr_v2_approval` (fail-closed → `verdict: rechazado`, `accept_pr_handoff_status: blocked`). Luego, si `state.verdict != aprobado`, skip `verdict_not_aprobado`. **No** llama a promote ni a `try_write_from_ppr`. |
| Cierre terminal | Residual L1637–L1677: si PPR `verdict.success`, fuerza `state.verdict = aprobado` y, si `!qa_attestation_written`, llama `try_write_from_ppr`. Ocurre **después** de Handoff. |
| `try_write_from_ppr` | Fail-closed: `prior_phase_failed`, `validate_apto_coherence`, `ppr_verdict_aprobado`, `pr_branch`, `verify_diff_seal_epoch_aware`, `tree_sha`. |
| Tests actuales | Orden promote/emit/handoff cubierto en `--lib` (`promote_verdict_after_veredicto_enables_pre_handoff_attestation`, `handoff_skips_without_verdict`). `EPT/` no tiene regresión de orden PPR `--foreground`. AC-4 exige `execute-process/tests`. |
| P7 | `aut354_ac3_p7_line_budget` cuenta `execute-process/src` + `Cargo.toml` y **omite** `tests/`. Techo 109000. |

Consecuencia: AC-1 exige que, en PPR `--foreground`, el verdict quede normalizado y `qa-attestation/1.0` exista **antes** del despacho `ppr-handoff-accept-pr`. Hoy el productor durable del handoff no está garantizado: el hook post-Veredicto se salta en resume, `maybe_emit` traga el error de escritura, y el cierre L1637 es posterior al handoff.

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | Inmediatamente **antes** de `execute_phase` de `Handoff materialización` en residual PPR, invocar un helper único `ensure_ppr_attestation_before_handoff`. Ese helper localiza la entrada `Veredicto y bloqueo` en `phase_reports`, llama `promote_ppr_verdict_after_veredicto` y, si promote es verdadero, llama `try_write_from_ppr`. Cubre carrera completa, `--foreground` y resume que saltó el hook L1426. |
| **D2** | Conservar el hook post-Veredicto L1426–L1482 como emisión temprana (Cosecha ve la atestación). El helper D1 es idempotente: si `qa_attestation_written` ya es verdadero y el fichero existe, no reescribe. |
| **D3** | En el camino D1, `try_write_from_ppr` es fail-closed: si promote fue verdadero y la escritura falla, **no** despachar `accept-pr`. Marcar `accept_pr_handoff: false`, `accept_pr_handoff_status: blocked`, conservar el error en `accept_pr_block_reason`. El skip silencioso de `maybe_emit` (`Err(_) => None`) deja de ser el último productor antes del handoff. |
| **D4** | Fail-closed AC-2 se conserva: Veredicto `blocked`/`failed`, `argos_verdict: block`, triaje documental bloqueado, prior phases no clear, `validate_apto_coherence` o `ppr_v2_approval` en error/`Ok(Some(false))` → promote falso; handoff no aprueba. Coherencia/V2 en `handoff_accept_pr` siguen sellando `verdict: rechazado` y `accept_pr_handoff_status: blocked`. Verdict no aprobado sin esos fallos sigue en skip `verdict_not_aprobado`. |
| **D5** | El cierre L1637–L1677 puede permanecer como fallback idempotente **después** de las fases. Deja de ser el primer productor de verdict/atestación. Si D1 ya escribió, el terminal no reescribe. Prohibido emitir eventos nuevos (AC-3). |
| **D6** | `--foreground` y el hijo detach (`SDDIA_CLI_FOREGROUND=1`) usan el mismo residual. Cero rama CLI nueva. Cero handler nuevo. Cero `match process_name` nuevo: reutilizar el `if process_name == "pull-request-review"` ya presente en residual, añadiendo solo la guarda de fase Handoff. |
| **D7** | Exportar el helper D1 como `pub` en `EP/pull_request_review.rs` para que `EPT/` (crate de integración) pueda oracularlo. `handoff_accept_pr` puede seguir privado; el test de handoff observa el efecto vía helper + API pública ya existente, o vía un `pub fn` fino de despacho si hace falta leer `reason` / `accept_pr_handoff_status`. Preferir el mínimo de visibilidad. |
| **D8** | AC-4: tests de regresión **solo** bajo `EPT/` (`aut383_*.rs`). Cubrir camino feliz (orden: verdict aprobado + fichero `qa-attestation/1.0` presentes **antes** de evaluar el predicado de handoff) y camino fail-closed (promote falso / coherencia / V2 → sin atestación aprobado; handoff blocked o skipped según D4). Los `--lib` AUT-136/182 permanecen como regresión, sin sustituir AC-4. |
| **D9** | Barrera P7 (AC-5): `0` cambios en `SddIA/sddia-core/`; `0` B en `SddIA/sddia-io/`; `0` handlers nuevos; `0` deps nuevas en `execute-process/Cargo.toml`; `0` `match process_name` nuevo; `aut354_ac3_p7_line_budget` ≤ `109000`. Lógica nueva mínima en `EP/pull_request_review.rs` + llamada en `EP/residual_runner.rs`. Tests en `EPT/` no cuentan para P7. |
| **D10** | Dedalo / Tekton / Argos **no** cierran a mano `objectives.*` de este expediente. Git de producto solo `skill:git-manager`. KM: `0` writes `docs/todos/**`. No mutar genoma `bug-fix.md` ni `pull-request-review.md`. |

## Solución (Tekton)

### L0 — Ola 0 (oráculo rojo)

Antes de mutar producto:

1. Añadir `EPT/aut383_ppr_attestation_order.rs` con tests `aut383_*` que fallen contra HEAD (resume sin hook; emit fail-open; ausencia de atestación antes del predicado de handoff).
2. Capturar rojo en `docs/fixes/aut-383/oracle-red.log`.
3. Reejecutar baseline de diseño (tabla arriba) y anexar.

Prohibido inventar un rojo si el test ya pasa; prohibido parchear producto antes de Ola 0.

### L1 — Helper pre-handoff

En `EP/pull_request_review.rs`:

```text
pub fn ensure_ppr_attestation_before_handoff(repo, state, inputs, phase_reports) -> Result<(), String>
  localizar Veredicto y bloqueo en phase_reports; si ausente → Ok(()) sin promover
  promoted = promote_ppr_verdict_after_veredicto(...)
  si !promoted → Ok(())   // D4: handoff aplicará skip/block existente
  si qa_attestation_written && fichero presente → Ok(())
  try_write_from_ppr(...)?;  // D3: Err se propaga
  marcar qa_attestation_written + attestation_path
```

Si Veredicto no está en reports (stop_after temprano), el helper no inventa aprobación.

### L2 — Cablear residual antes de Handoff

En `EP/residual_runner.rs`, dentro del `for` de fases, **antes** de `execute_phase`, cuando `process_name == "pull-request-review"` y `phase_name == "Handoff materialización"`:

1. `state["phase_reports"] = phase_reports`.
2. Llamar `ensure_ppr_attestation_before_handoff`.
3. Si `Err`, no ejecutar el handler de handoff; empujar report `blocked` con `handler: ppr-handoff-accept-pr`, `accept_pr_handoff_status: blocked`, `block_reason`; `continue`/`break` fail-closed.
4. Si `Ok`, seguir al `execute_phase` actual.

El hook L1426 permanece. El terminal L1637 permanece como fallback idempotente (D5).

### L3 — Tests `EPT` (AC-4)

Filtro `aut383` en `sddia-qa run-cargo-test --json -- -p execute-process --test aut383_ppr_attestation_order`. Escenarios mínimos:

| Test | Esperado |
|------|----------|
| `aut383_ensure_before_handoff_sets_verdict_and_writes_attestation` | Fixture git + persist APTO + reports Veredicto executed + prior clear + `state.verdict` ausente → helper deja `verdict=aprobado` y escribe `.SddIA/proofs/qa-attestations/<slug>.json` schema `qa-attestation/1.0` |
| `aut383_resume_skip_veredicto_still_attests_before_handoff` | Reports con Veredicto ya `executed` (simula resume L1363 `continue`) y state sin verdict → helper produce el mismo efecto D1 **antes** de cualquier despacho handoff |
| `aut383_happy_path_attestation_exists_before_handoff_predicate` | Tras helper, el predicado `state.verdict == aprobado` es verdadero y el fichero de atestación existe; `reason` no sería `verdict_not_aprobado` |
| `aut383_fail_closed_blocked_veredicto_does_not_attest` | Veredicto `blocked` o `argos_verdict=block` → helper no escribe atestación; verdict no pasa a `aprobado` |
| `aut383_fail_closed_coherence_or_v2_blocks` | `validate_apto_coherence` o `ppr_v2_approval` en fallo → sin atestación aprobado; el camino de handoff sella `verdict: rechazado` y `accept_pr_handoff_status: blocked` |
| `aut383_try_write_err_after_promote_does_not_dispatch` | Promote verdadero + `try_write` en error → helper `Err`; residual no invoca `accept-pr` |

Regresión `--lib`: `promote_verdict_after_veredicto_enables_pre_handoff_attestation`, `handoff_skips_without_verdict`, `maybe_emit_skips_when_promote_false_despite_stale_validacion`, `ka_ppr_1_missing_attestation_aborts`.

### L4 — Higiene

| Gate | Criterio |
|------|----------|
| Tests | `sddia-qa run-cargo-test --json -- -p execute-process --test aut383_ppr_attestation_order` verde; regresión `--lib` de los filtros de arriba |
| P7 | `0` `sddia-core/`; `0` B `sddia-io/`; `0` handlers/deps; `0` `match process_name` nuevo; `aut354_ac3_p7_line_budget` |
| KA-TOR-01 | Recompilar `execute-process` (y dependientes tocados) release+debug; `verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| Contratos | `verify-contracts-parity --json` → `ok: true` |
| Telemetría | AC-3: el helper y el cableado residual no llaman emisores EDA nuevos; `0` eventos extra atribuibles al fix |
| Genoma | `0` mutación `bug-fix.md` / `pull-request-review.md` / agents / norms |
| KM | `0` writes `docs/todos/**` |
| Persist | `implementation.md` + `execution.md` (+ json V2) + `oracle-green.log` de **este** `execution_id` |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico ejecutable (Ola 0) |
|----|----------|-------------------------------------|
| **AC-1** | En PPR `--foreground`, normalizar `state.verdict` y emitir `qa-attestation/1.0` vía `try_write_from_ppr` **antes** del despacho `ppr-handoff-accept-pr` | `sddia-qa run-cargo-test --json -- -p execute-process --test aut383_ppr_attestation_order aut383_ensure_before_handoff_sets_verdict_and_writes_attestation` + `aut383_resume_skip_veredicto_still_attests_before_handoff` + `aut383_happy_path_attestation_exists_before_handoff_predicate` |
| **AC-2** | Fail-closed ante veredicto bloqueado/rechazado/no aprobado o fallo `validate_apto_coherence` / `ppr_v2_approval`: `verdict` rechazado cuando aplique el gate de handoff; `accept_pr_handoff_status` `blocked` o skip `verdict_not_aprobado` según D4; sin atestación aprobado | `--test aut383_ppr_attestation_order aut383_fail_closed_blocked_veredicto_does_not_attest` + `aut383_fail_closed_coherence_or_v2_blocks` + `aut383_try_write_err_after_promote_does_not_dispatch` |
| **AC-3** | Cero eventos extra en `events.redb` (Telemetría v1.1.0) | Diff de producto sin llamadas nuevas a emisores EDA; L4 no introduce `write_fractal_event` / publish en el helper |
| **AC-4** | Tests de regresión en `execute-process/tests` (camino feliz orden + handoff; camino fail-closed) | suite `--test aut383_ppr_attestation_order` |
| **AC-5** | P7 Cero Engorde | `aut354_ac3_p7_line_budget`; diff `0` en `sddia-core/` y `sddia-io/`; `0` handlers/deps; `0` `match process_name` nuevo; KA-TOR-01 |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `EP/pull_request_review.rs` | Helper público D1; `try_write` fail-closed en ese camino; tests `--lib` solo si hace falta visibilidad |
| `EP/residual_runner.rs` | Llamada D1 inmediatamente antes de `execute_phase` de Handoff; report blocked si el helper falla |
| `EPT/aut383_ppr_attestation_order.rs` | Tests AC-4 (nuevo) |
| `EP/qa_attestation.rs` | `0` preferente (`try_write_from_ppr` ya es el emisor) |
| `EP/cli_detach.rs`, `src/main.rs` | `0` (`--foreground` ya entra al residual) |
| `execute-process/Cargo.toml` | `0` deps; el test de integración usa el auto-descubrimiento de `tests/*.rs` |
| `SddIA/sddia-core/`, `sddia-io/`, genoma PPR / bug-fix | `0` |
| `docs/fixes/aut-383/` | artefactos de ciclo; Dedalo escribe `spec.md` + `plan.md` |

## Fuera de alcance

- Relajar Auditoría Genómica de `accept-pr` o `lab_skip_ppr_attestation`.
- Reescribir el sello `diff_digest` / drift `validated_head_sha` (AUT-190 / V2 seal).
- Cambiar la allowlist detach de PPR.
- Forzar `accept_pr_handoff_status: consumed` cuando `accept-pr` falle.
- Cierre manual de `objectives.*` de AUT-383.
- Semillas Kaizen bajo `docs/todos/`.
- Push / force-push / edición de `_agent_handoff.md`.
- Mutar `sddia-core`, `sddia-io` o genoma.

## Riesgos / no-regresión

- `handoff_skips_without_verdict` debe seguir verde: sin promote, el skip `verdict_not_aprobado` se conserva.
- `maybe_emit_skips_when_promote_false_despite_stale_validacion` se conserva: validacion APTO stale no autoriza emit si promote es falso.
- Docs-only y `SDDIA_LAB_SKIP_ACCEPT_PR_HANDOFF` siguen saltando handoff **después** de D1; D1 no fusiona.
- El fallback L1637 no debe volver a ser el primer write; si D1 ya marcó `qa_attestation_written`, el terminal no duplica.
- Resume que ya ejecutó Handoff no re-despacha `accept-pr`.
- Porcelain `?? docs/fixes/aut-383/` es persist in-scope.
- PBI local ausente: no inventar cuerpo Linear.
- PPR recientes AUT-382/377: Handoff blocked por atestación ausente en accept-pr; este fix ataca esa precondición, no el merge en sí.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-134 | Atestación antes de Fase 7; restore pre-handoff |
| AUT-136 | `promote_ppr_verdict_after_veredicto` alinea `state.verdict` |
| AUT-141 | Imprenta `validacion.md` + gates terminales PPR |
| AUT-150 | `accept-pr` exige `qa-attestation/1.0` |
| AUT-182 | Emit solo si promote honró prior phases clear |
| AUT-190 | `try_write_from_ppr` verifica diff seal |
| AUT-354 | P7 line budget 109000 |

## Remisiones

| Ítem | Destino |
|------|---------|
| Handoff | `EP/pull_request_review.rs` `handoff_accept_pr` L661 |
| Promote / maybe_emit | mismo fichero L120 / L164 |
| Hook post-Veredicto | `EP/residual_runner.rs` L1426–L1482 |
| Resume skip | `EP/residual_runner.rs` L1361–L1371 |
| Cierre terminal | `EP/residual_runner.rs` L1637–L1677 |
| Emisor | `EP/qa_attestation.rs` `try_write_from_ppr` |
| Gate accept-pr | `EP/qa_attestation.rs` `validate_for_accept_pr` |
| Runner | `EP/mod.rs` `run_process` → `residual_runner::run` |
| Foreground | `EP/cli_detach.rs` `DetachPolicy::should_detach` |

## Nota blueprint

Se emite `plan.md`: Ola 0 + L1–L4, oráculos y superficies. Tekton lo consume como contrato de ejecución.

## Ley aplicada

- `features-documentation-pattern`; proceso `bug-fix`; Dedalo no produce código de producto.
- Git de producto exclusivamente vía `skill:git-manager`. Evidencia de esta fase: MCP `git_status` + refs `.git` materializadas (cápsula `git-manager` no está en whitelist `run_check`; no se invocó git raw).
- KM / `docs/todos/`: esta fase no escribe semillas.
- Aduana MCP `sddia-workspace-server` para artefactos bajo `persist_ref` (`PersistKind::Fix` → `docs/fixes/aut-383`).
