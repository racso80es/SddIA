---
feature_name: aut-359
created: "2026-12-30"
process: bug-fix
phase: design
branch_name: fix/aut-359
persist_ref: docs/fixes/aut-359
pbi_ref: AUT-359
tracker_ref: AUT-359
execution_id: "f73bce0e-1b52-43e6-8c1a-1eba9b440de9"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-344
  - AUT-75
  - AUT-312
  - AUT-321
  - AUT-268
  - AUT-336
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-359: degradar Verificación a `blocked` tras `ValidationNoApto` para que `--resume-execution` re-ejecute Argos

Entrada: `objectives.md` (misión inyectada, cuerpo completo) + semilla de runtime **AUT-359** + canal tracker `.SddIA/state/tracker-outbound/AUT-359.jsonl`. PersistKind::Fix → `docs/fixes/aut-359` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-359` → `canonical: docs/fixes/aut-359`, `legacy_alias: false`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre degradación de status al persistir `phase_reports.json`, cinturones de resume, vacunas `--lib` y rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-359`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-359 | OK — Verificación (Argos) concluye en `ValidationNoApto` (`barrier_reason validation_no_apto` en `executor.rs` ~L1505-1517); el entry status no se degrada al persistir `phase_reports.json` (~L1538-1539) y sigue `executed`; `--resume-execution` (`resume_skip_or_block` ~L619-638) salta la fase con `resume_already_executed` en vez de re-ejecutar Verificación. |
| Canal Linear AUT-359 | `.SddIA/state/tracker-outbound/AUT-359.jsonl` registra refine (2026-12-30T06:48Z) y lifecycle `bug-fix` (06:51Z). Cuerpo del issue **no** materializado como fichero local `AUT-359`. |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-359`, `legacy_alias: false`. |
| MCP `git_status` | `?? docs/fixes/aut-359/` |
| `SddIA/core/cumulo.paths.json` | OK — `fixPath=docs/fixes`. |
| `.SddIA/project.md` | OK — `tracker.provider: linear`. |
| `executor.rs` L1505-1517 | OK — tras Verificación, si `validacion_blocks_delivery_close`, arma `barrier_prior` + `barrier_reason = "validation_no_apto"`. **No** muta `entry["status"]`. |
| `executor.rs` L1538-1539 | OK — `phase_reports[idx] = entry; flush_reports(...)` persiste el status que trajo Argos (`executed` si el CLI concluyó). |
| `executor.rs` L619-638 | OK — `resume_skip_or_block`: `status == "executed"` → skip `resume_already_executed`. |
| `executor.rs` L662-706 | OK — `blocked` (fuera de Diseño) → `Ok(None)` relanza. |
| `executor.rs` L1267-1286 | OK — barrera `validation_no_apto`: `Cierre de entrega` `blocked`; `Cierre documental en rama` sí se ejecuta. |
| `lifecycle_phase_action.rs` L117-129 | OK — D7 AUT-344: `validacion.md` existe y `global` ≠ `APTO` → true. |
| `phase_capsules.rs` L1944-1951 | OK — `global != APTO` → doc_closure `executed` + `skipped` + `reason: global={g}`. |
| `cli_async.rs` L374 | OK — resume legal si ledger ∈ {`awaiting_agents`,`interrupted`,`blocked`}. AUT-321. |
| Workspace vivo `0551f3c4-…` (AUT-344, post-`NO_APTO`) | OK — Verificación `status: executed` + `lifecycle_validation.milestone: ValidationNoApto`; doc_closure `executed`/`skipped`/`reason: global=NO_APTO`; delivery `blocked`/`validation_no_apto`. `execution_report.status_code: 1`. |
| `residual_runner.rs` | OK — 0 ocurrencias de `validation_no_apto` / `validacion_blocks_delivery_close`. bug-fix genérico corre en `executor::run_generic`. |
| Oráculos de Diseño | `aut359_` → 0 tests (1404 filtrados). `aut344_` → 11 passed. `aut312_` → 6 passed. `aut268_` → 6 passed. `aut75_argos` → 2 passed. `aut290_resume` → 1 passed. `verify-compiled-capsules --json` → `success: true`, `binary_count: 42`, `crate_count: 42`, `stale_count: 0`, `missing_count: 0`. |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` v1.4.4 como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

AUT-344 arma la barrera `validation_no_apto` y bloquea `Cierre de entrega` cuando `validacion.md` no es `APTO`. El hito `ValidationNoApto` sella el tracker. El runtime de Argos, si el CLI concluye, deja la fase Verificación en `status: executed`.

El bucle de `executor::run_generic` entonces:

```text
Verificación Argos CLI ok → entry.status = executed
  → validacion.md global ≠ APTO → ValidationNoApto
  → barrier_reason = validation_no_apto          (AUT-344; no toca entry.status)
  → phase_reports[idx] = entry                  (sigue executed)
  → flush_reports → phase_reports.json
  → Cierre documental: executed + skipped (global=NO_APTO)
  → Cierre de entrega: blocked / validacion_not_apto
  → ledger blocked (reanudable AUT-321)
```

`--resume-execution` recorre `prior_reports` y, para Verificación, `resume_skip_or_block` ve `executed` y devuelve skip `resume_already_executed`. Argos **no** se re-invoca. El operador que corrigió el fix y reescribió `validacion.md` no puede re-verificar el mismo `execution_id`; el ciclo AUT-344 documentó exactamente esa remediación abriendo una ejecución nueva (`PRIOR_ARGOS_NO_APTO_THEN_DOC_REMEDIATION`).

Evidencia viva (`0551f3c4-4c4f-463a-88f5-cb00961e0e86`): Verificación `executed` con mensaje `Veredicto: **fail** (NO_APTO)` y `lifecycle_validation.milestone: ValidationNoApto`.

Hay un segundo salto en el mismo resume: `Cierre documental en rama` queda `executed` + `skipped` + `reason: global=NO_APTO`. Aunque Verificación se re-ejecutara y pasara a `APTO`, el resume saltaría el cierre documental por `resume_already_executed` y el gate de coherencia / archivo no volvería a correr.

## Reproducción (locked)

1. `fs_read` de `executor.rs` L1505-1539: barrera `validation_no_apto` sin mutar `entry.status`; persist inmediato.
2. `fs_read` de `executor.rs` L619-638: `executed` → `resume_already_executed`.
3. `fs_read` de `executor.rs` L662-706: `blocked` fuera de Diseño → relanzar.
4. `fs_read` workspace `0551f3c4-…/phase_reports.json`: Verificación `executed` + `ValidationNoApto`; doc_closure `reason: global=NO_APTO`; delivery `blocked`.
5. `fs_read` de `phase_capsules.rs` L1944-1951: skip `global={g}` con status `executed`.
6. `aut359_` → 0 tests. Vacuna roja de Ola 0: helper que, dado entry Verificación `executed` + predicado D7, hoy deja `executed`.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Runtime Argos | CLI ok → `status: executed` aunque `validacion.md` sea `NO_APTO` |
| Barrera AUT-344 | Arma `validation_no_apto` y bloquea DCC; no degrada Verificación |
| Persist | `phase_reports.json` copia el `executed` |
| Resume | `executed` ⇒ skip; no relee `validacion.md` |
| Doc closure | `global != APTO` persiste `executed`+`skipped`; resume también lo salta |
| Delivery | Ya `blocked`; resume sí lo relanza |
| Ledger | Ya `blocked` por delivery; el hueco es el status de Verificación, no la reanudabilidad del índice |

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | Tras armar la barrera `validation_no_apto` (bloque L1505-1517 intacto) y **antes** de `phase_reports[idx] = entry` / `flush_reports`, si `phase_name == "Verificación"` y `entry.status == "executed"`, degradar el entry: `status = "blocked"`, `reason = "validation_no_apto"`, `friction_id = "validacion_not_apto"`, `skipped = false`. Conservar `handler`, `lifecycle_validation`, `runtime_response`, `message`, `agent_ids` y el resto de campos. Prohibido degradar **antes** de `barrier_from_phase_entry`: un `blocked` prematuro armaría `prior_agent_phase_not_executed` y saltaría `Cierre documental`. |
| **D2** | Extraer helper testeable en `executor.rs` (p. ej. `degrade_verification_entry_on_validation_no_apto(entry: &mut Value)`). Solo degrada `executed`. `failed` / `blocked` / `simulated` / `awaiting_agents` / `interrupted` no se reescriben (resume ya los relanza). |
| **D3** | `global: APTO` no degrada: Verificación sigue `executed`; resume sigue `resume_already_executed`. Ausencia de `validacion.md` no dispara D7 ni D1. |
| **D4** | Cinturón de resume para reportes históricos (p. ej. `0551f3c4-…`): en `resume_skip_or_block`, **antes** del brazo `status == "executed"`, si la fase es Verificación (`phase_id == "verification"` o `name == "Verificación"`) y `validacion_blocks_delivery_close(repo, inputs)` → `Ok(None)` (relanzar). Así un `phase_reports.json` viejo con Verificación `executed` + `NO_APTO` re-ejecuta Argos. |
| **D5** | Cinturón de resume de cierre documental: **antes** del brazo `executed`, si la fase es `Cierre documental en rama` y el prior tiene `skipped == true` y `reason` string que empieza por `global=` y el token tras `=` trim uppercase ≠ `APTO` → `Ok(None)`. No relanzar `SDDIA_LAB_SKIP_PBI_ARCHIVE`, `persist_ref ausente` ni skips ajenos a `global=`. Tras re-verificar `APTO`, el resume debe volver a correr el gate de coherencia / archivo. |
| **D6** | Conservar AUT-344: predicado D7; barrera; `Cierre de entrega` `blocked` / `validacion_not_apto`; 0 invocación DCC si `NO_APTO`; `Cierre documental` sigue ejecutándose en la corrida `NO_APTO`. Resume de delivery `blocked` ya relanza (`Ok(None)`). |
| **D7** | `first_causal_failure` pasará a citar `Verificación` (primera fase `blocked`) en corridas nuevas `NO_APTO`. `execution-status.blocked_phase` puede proyectar `Verificación` en lugar de `Cierre de entrega`. Ledger terminal sigue `blocked`. Envelope `success: false` / `status_code: 1` se conserva. No reescribir AUT-336. |
| **D8** | Vacunas `--lib` prefijo `aut359_`, TempDir, 0 red, 0 mutación del workspace vivo. Nombres ≤ 128 B. Conservar `aut344_*`, `aut312_*`, `aut268_*`, `aut75_argos_*`, `aut290_resume_*`, `aut321_resume_blocked_gate_allows`. Actualizar el fixture de `aut344_validation_no_apto_barrier_blocks_delivery_close_phase` solo si el test exige Verificación `executed` como único estado post-`NO_APTO`; el constructor de delivery blocked permanece. |
| **D9** | Rebuild KA-TOR-01 de `execute-process` (debug + release). Cero genoma de proceso. Cero `docs/todos/`. `impacts_doc: false`. Git sólo `skill:git-manager`. No tocar `residual_runner.rs` (sin barrera `validation_no_apto`). No tocar `phase_capsules.rs` ni `lifecycle_phase_action.rs` salvo que un test demuestre que D7 dejó de ser el predicado. |
| **D10** | `simulated` Verificación con `NO_APTO`: D1 no aplica (status ≠ `executed`); resume ya relanza `simulated`. No cambiar el runtime Python. No reescribir `{persist}/_agent_handoff.md`. |

Mapa locked post-fix:

| Entrada | Resultado |
|---------|-----------|
| Verificación `executed` + `validacion.md` `NO_APTO` | persist `blocked` / `validation_no_apto` / `validacion_not_apto`; barrera AUT-344 intacta |
| Verificación `executed` + `APTO` | persist `executed`; resume skip |
| Resume Verificación `blocked` | relanza Argos (`Ok(None)`) |
| Resume Verificación histórica `executed` + D7 true | relanza (D4) |
| Resume doc_closure `executed`/`skipped`/`global=NO_APTO` | relanza (D5) |
| Resume delivery `blocked` | relanza (ya vigente) |
| Argos `failed`/`blocked` de runtime | sin reescritura D1 |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` L1505-1539: barrera sin degradar status; persist `executed`.
2. `fs_read` L619-638 y L662-706.
3. `fs_read` workspace `0551f3c4-…/phase_reports.json` (Verificación `executed` + `ValidationNoApto`).
4. `aut359_` 0 tests; regresión D8 verde.
5. Vacuna roja añadida **primero**: helper/entry `executed` + D7 → hoy permanece `executed`.

Queda prohibido mutar el cuerpo productivo de `run_generic` / `resume_skip_or_block` hasta capturar ese rojo. Añadir el test en rojo forma parte de Ola 0.

### L1 — Degradar Verificación al persistir (AC-1, AC-2)

1. Helper D1–D2.
2. Call-site **después** de armar `validation_no_apto` y **antes** de persistir el entry.
3. `APTO` no llama al helper (D3).

### L2 — Cinturones de resume (AC-3, AC-4)

1. D4 en `resume_skip_or_block` para Verificación histórica `executed` + D7.
2. D5 para doc_closure `global=≠APTO`.
3. Delivery `blocked` intacto.

### L3 — Vacunas y rebuild (AC-5, AC-6)

| Vacuna | Oráculo |
|--------|---------|
| `aut359_no_apto_degrades_executed_verification` | entry `executed` → helper → `blocked` + `reason` + `friction_id`; campos runtime conservados |
| `aut359_apto_does_not_degrade_verification` | predicado D7 false → status sigue `executed` |
| `aut359_resume_blocked_verification_relaunches` | prior Verificación `blocked` → `resume_skip_or_block` `Ok(None)` |
| `aut359_resume_executed_verification_no_apto_relaunches` | TempDir `validacion.md` `NO_APTO` + prior `executed` → `Ok(None)` (D4) |
| `aut359_resume_executed_verification_apto_skips` | TempDir `APTO` + prior `executed` → skip `resume_already_executed` |
| `aut359_resume_doc_closure_global_no_apto_relaunches` | prior doc_closure `executed`/`skipped`/`global=NO_APTO` → `Ok(None)` |
| `aut359_resume_doc_closure_lab_skip_kept` | prior `reason: SDDIA_LAB_SKIP_PBI_ARCHIVE` + `executed` → skip conservado |
| `aut359_failed_verification_not_rewritten` | entry `failed` → helper no cambia status |
| regresión | `aut344_` (11), `aut312_` (6), `aut268_` (6), `aut75_argos` (2), `aut290_resume` (1) |

Comandos (host autorizado; Cerbero MCP permite `SddIA/target/release/sddia-qa`):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut359_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut344_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut312_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut75_argos
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml --workspace
cargo build --release --manifest-path SddIA/Cargo.toml --workspace
SddIA/target/release/sddia-qa verify-compiled-capsules --json
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Tras Verificación con `validacion.md` `global ≠ APTO`, el entry persistido en `phase_reports.json` tiene `status: blocked` (deja de ser `executed`) y `reason: validation_no_apto`. | Vacuna `aut359_no_apto_degrades_executed_verification`. Ola 0: hoy sigue `executed`. |
| **AC-2** | `global: APTO` no degrada Verificación. Barrera AUT-344 y delivery `blocked` se conservan cuando `NO_APTO`. | Vacunas `aut359_apto_does_not_degrade_verification` + regresión `aut344_`. |
| **AC-3** | `--resume-execution` de una corrida `NO_APTO` re-ejecuta Verificación: prior `blocked` relanza; prior histórico `executed` + D7 también relanza. No emite `resume_already_executed` en esos casos. | Vacunas `aut359_resume_blocked_verification_relaunches`, `aut359_resume_executed_verification_no_apto_relaunches`. |
| **AC-4** | Resume tras `NO_APTO` relanza `Cierre documental en rama` cuyo prior es skip `global=≠APTO`. Skip de laboratorio `SDDIA_LAB_SKIP_PBI_ARCHIVE` no se relanza. Resume con `APTO` sigue saltando Verificación `executed`. | Vacunas `aut359_resume_doc_closure_global_no_apto_relaunches`, `aut359_resume_doc_closure_lab_skip_kept`, `aut359_resume_executed_verification_apto_skips`. |
| **AC-5** | Status `failed` de Verificación no se reescribe. Ledger `blocked` sigue reanudable (AUT-321). | Vacuna `aut359_failed_verification_not_rewritten`; regresión `aut321_resume_blocked_gate_allows`. |
| **AC-6** | Vacunas `aut359_` verdes; regresión D8; rebuild `execute-process`; KA-TOR-01 `success: true` / `stale_count: 0`; cero `docs/todos/`; genoma intacto. | filtros D8; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Reordenar o reescribir la barrera AUT-344 más allá de degradar el status de Verificación y los cinturones de resume.
- Mutar `phase_capsules.rs` (skip `global={g}` puede seguir `executed`+`skipped`; D5 cubre el resume).
- Mutar `residual_runner.rs`.
- Reescribir genoma `bug-fix` / `feature` / `refactorization`.
- Cambiar el runtime Python Cursor ni el parser de veredicto Kalma2.
- Recalificar `simulated`.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_PPR_ATTESTATION_ACCEPT`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/executor.rs` | D1–D5 + vacunas `aut359_*` |
| `docs/fixes/aut-359/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** predicado D7 AUT-344; `blocked_validation_no_apto_delivery_entry`; `idx_active_status_from_barrier`; resume `executed` → skip cuando no aplica D4/D5; relanzar `blocked`/`failed`/`interrupted`; `Cierre documental` en la corrida `NO_APTO`; `residual_runner.rs`; genoma de proceso.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es `executor.rs` + esta spec.
- Efecto observable D7: `blocked_phase` de `execution-status` en corridas nuevas `NO_APTO` puede pasar a `Verificación`. No se reescribe la spec AUT-336 (auditoría).

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-359** |
| Barrera `validation_no_apto` / freno DCC | **AUT-344** |
| Hito `ValidationNoApto` | **AUT-75** |
| Resume interrupted / skipped | **AUT-312** |
| Resume ledger `blocked` | **AUT-321** |
| Ledger blocked ≠ completed | **AUT-268** |
| `execution-status.blocked_phase` | **AUT-336** |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-359** no materializado como fichero local (ni `AUT-359` ni `item.refined.md` de este ciclo en persist). El canal único leído es `.SddIA/state/tracker-outbound/AUT-359.jsonl`. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + workspace vivo AUT-344 `0551f3c4-…` + tests de regresión corridos en Diseño.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
