---
feature_name: aut-359
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-359
persist_ref: docs/fixes/aut-359
pbi_ref: AUT-359
tracker_ref: AUT-359
agent: tekton
execution_id: "f73bce0e-1b52-43e6-8c1a-1eba9b440de9"
phase: Ejecución
status: forge-partial
norm_ref: features-documentation-pattern
related:
  - AUT-344
  - AUT-75
  - AUT-312
  - AUT-321
  - AUT-268
  - AUT-336
items:
  - SddIA/engine/execute-process/src/engine/executor.rs
  - docs/fixes/aut-359/oracle-red.log
  - docs/fixes/aut-359/oracle-green.log
  - docs/fixes/aut-359/implementation.md
  - docs/fixes/aut-359/execution.md
---

# Implementación — AUT-359

## T0 — Ola 0 oráculos en rojo

Evidencia en `docs/fixes/aut-359/oracle-red.log`. Barrera `validation_no_apto` persistía Verificación `executed`. Resume saltaba con `resume_already_executed`. Workspace vivo `0551f3c4-…`: Verificación `executed` + `ValidationNoApto`; doc_closure `global=NO_APTO`. `aut359_` baseline 0 tests. Vacuna `aut359_no_apto_degrades_executed_verification` FAILED: left `executed`, right `blocked`. Cuerpo de `run_generic` / `resume_skip_or_block` intacto al capturar el rojo.

## T1 — Degradar Verificación al persistir (D1–D3)

- Helper `degrade_verification_entry_on_validation_no_apto`: solo reescribe `executed` → `blocked`, `reason=validation_no_apto`, `friction_id=validacion_not_apto`, `skipped=false`.
- Conserva `handler`, `lifecycle_validation`, `runtime_response`, `message`, `agent_ids`.
- Call-site en `run_generic`: después de armar `barrier_reason = "validation_no_apto"` y antes de `phase_reports[idx] = entry` / `flush_reports`.
- `global: APTO` no dispara D7 ni el helper. `failed` / `blocked` / `simulated` / `awaiting_agents` / `interrupted` no se reescriben.

## T2 — Cinturones de resume (D4–D6)

- D4: en `resume_skip_or_block`, antes del brazo `executed`, Verificación (`verification` / `Verificación`) + `validacion_blocks_delivery_close` → `Ok(None)`.
- D5: `Cierre documental en rama` con prior `skipped` y `reason` `global=` cuyo token trim uppercase ≠ `APTO` → `Ok(None)`.
- Skip de laboratorio `SDDIA_LAB_SKIP_PBI_ARCHIVE` y Verificación `executed` + `APTO` siguen `resume_already_executed`.
- Delivery `blocked` / `validacion_not_apto` intacto. Predicado D7 AUT-344 intacto. `Cierre documental` sigue ejecutándose en la corrida `NO_APTO`.

## T3 — Vacunas `--lib`

| Vacuna | Oráculo |
|--------|---------|
| `aut359_no_apto_degrades_executed_verification` | helper degrada `executed` y conserva campos runtime; orden barrera → degrade → persist |
| `aut359_apto_does_not_degrade_verification` | TempDir `APTO` → D7 false; status sigue `executed` |
| `aut359_resume_blocked_verification_relaunches` | prior `blocked` → `Ok(None)` |
| `aut359_resume_executed_verification_no_apto_relaunches` | TempDir `NO_APTO` + prior `executed` → `Ok(None)` |
| `aut359_resume_executed_verification_apto_skips` | TempDir `APTO` + prior `executed` → `resume_already_executed` |
| `aut359_resume_doc_closure_global_no_apto_relaunches` | prior `global=NO_APTO` → `Ok(None)` |
| `aut359_resume_doc_closure_lab_skip_kept` | prior `SDDIA_LAB_SKIP_PBI_ARCHIVE` → skip conservado |
| `aut359_failed_verification_not_rewritten` | helper no reescribe `failed` |

Oráculos MCP `run_check` + `SddIA/target/release/sddia-qa`:

- `aut359_` `--lib`: 8 passed / 0 failed
- `aut344_`: 11 passed
- `aut312_`: 6 passed
- `aut268_`: 6 passed
- `aut75_argos`: 2 passed
- `aut290_resume`: 1 passed
- `aut321_resume_blocked_gate_allows`: 1 passed

## KA-TOR-01 y rebuild

`sddia-qa verify-compiled-capsules --json`: `success: false`, `stale_count: 2` (`execute-process:source_drift`, `sddia-qa:source_drift`), `binary_count: 40`, `crate_count: 42`, `missing_count: 0`.

`cargo build` debug y release vía MCP `run_check`: `CERBERO_DENY: executable not in whitelist` — **NO EJECUTADO (Shell Rejected)**. Este agente no invocó cargo. AC-6 queda abierto hasta rebuild gobernado de `execute-process` (debug + release) y KA-TOR-01 `stale_count: 0`.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/execute-process/src/engine/executor.rs` | D1–D5 + vacunas `aut359_*` |
| `docs/fixes/aut-359/oracle-red.log` | Ola 0 |
| `docs/fixes/aut-359/oracle-green.log` | post-parche |
| `docs/fixes/aut-359/implementation.md` | este artefacto |
| `docs/fixes/aut-359/execution.md` | cierre de fases |
| `residual_runner.rs` / `phase_capsules.rs` / `lifecycle_phase_action.rs` / genoma / `docs/todos/` | no tocados |

PBI: canal único `.SddIA/state/tracker-outbound/AUT-359.jsonl`; fichero local `AUT-359` no materializado. PersistKind::Fix → `docs/fixes/aut-359`.
