---
feature_name: aut-312
created: "2026-12-21"
process: bug-fix
phase: design
branch_name: fix/aut-312
persist_ref: docs/fixes/aut-312
pbi_ref: AUT-312
tracker_ref: AUT-312
execution_id: "2345d4d3-93d8-4eb5-b0d9-4f547f36d00f"
priority: high
effort_est: S
value_class: BLINDAJE
related:
  - AUT-154
  - AUT-230
  - AUT-251
  - AUT-290
---

# Spec — AUT-312: resume tras `process_interrupted`

## Misión

En `--resume-execution`, relanzar fases `skipped` con `reason: process_interrupted` y evitar (1) marcar el ledger como `completed` con cola no ejecutada y (2) rechazar el resume con `ILLEGAL_STATE_TRANSITION`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión + `persist_ref` / rama / `execution_id` |
| Código vivo (`executor.rs`, `cli_async.rs`) | OK — anclas abajo |
| AUT-154 / AUT-230 / AUT-290 | OK — patrón resume-skip + interrupt + lifecycle CLI |

## Diagnóstico (causa raíz)

Cadena verificada en HEAD:

| Pieza | Hecho |
|-------|--------|
| Corte por señal | `skip_remaining_on_interrupt` emite cola `status: skipped`, `handler: phase-barrier`, `reason: process_interrupted`, `prior_status: interrupted` (`executor.rs`). La fase causal queda `status: interrupted` + `error_code: PROCESS_INTERRUPTED`. |
| Ledger post-corte | `flush_active(..., "interrupted")` y `final_active_status_from_reports` → `interrupted` si hay status interrupted o `cut_for_interrupt`. |
| Resume CLI | `cli_async::run_resume` solo admite ledger `awaiting_agents` \| `interrupted`; cualquier otro estado → `error_code: ILLEGAL_STATE_TRANSITION` («estado no reanudable»). |
| Resume de fases | `resume_skip_or_block` relanza `skipped` solo si `reason ∈ {stop_after, prior_agent_phase_not_executed}` (+ caso AUT-166 `forge_already_present` incompleto). **`process_interrupted` no está en esa lista** → `Ok(Some(kept))` petrifica la cola. |
| Status `interrupted` | Hoy cae al `Ok(None)` final (relanza), pero **no** está en el brazo explícito de reentrada (`in_progress` / `failed` / …). |
| Falso `completed` | Tras resume: la fase causal `interrupted` se relanza y puede pasar a `executed`; la cola sigue `skipped`+`process_interrupted`. `final_active_status_from_reports` **no** contempla ese reason → deriva **`completed`**. Un segundo `--resume-execution` (u operador que espere continuar verify/close) recibe **`ILLEGAL_STATE_TRANSITION`**. |

```text
SIGINT/SIGTERM → fase N interrupted + cola skipped(process_interrupted)
  → ledger interrupted (resume OK)
  → --resume-execution: N se re-ejecuta; cola petrificada
  → ledger completed (falso)
  → --resume-execution → ILLEGAL_STATE_TRANSITION
```

**No es** un fallo de señales AUT-230 ni del allowlist de resume AUT-290 en sí: es asimetría AUT-154 (reasons relanzables) respecto al reason introducido por AUT-230.

## Diseño

Sin forja genómica ni blueprint de proceso. Parche local en el motor + vacunas `--lib`.

### D1 — Relanzar `skipped` + `process_interrupted` (`executor.rs`)

En `resume_skip_or_block`, rama `status == "skipped"`:

| reason previo | Acción |
|---------------|--------|
| `stop_after` | `Ok(None)` — ya existe |
| `prior_agent_phase_not_executed` | `Ok(None)` — ya existe |
| **`process_interrupted`** | **`Ok(None)`** — relanzar |
| resto (`forge_already_present` legítimo, `resume_already_executed`, …) | sin cambio |

Misma seguridad que AUT-154: el bucle aplica barrera viva **antes** de `resume_skip_or_block`; `Ok(None)` solo corre sin barrera activa.

### D2 — Brazo explícito `interrupted` (`executor.rs`)

Incluir `"interrupted"` en el match de reentrada que hoy hace `Ok(None)` para `in_progress` \| `failed` \| `blocked` \| `awaiting_agents` \| `simulated`, de modo que la fase causal interrumpida quede documentada como relanzable (no depender del fall-through final).

No promover `interrupted` a `executed` por artefactos (ese camino es solo design `awaiting_agents`/`simulated`/`blocked` + `design_artifacts_ready`).

### D3 — Ledger: no `completed` con cola `process_interrupted` (`executor.rs`)

En `final_active_status_from_reports`:

1. Mantener prioridad actual: cualquier `status == interrupted` o `cut_for_interrupt` → `"interrupted"`.
2. Ampliar la rama de no-completado: si algún report tiene `reason == "process_interrupted"` → **`"interrupted"`** (no `completed`, no confundir con `awaiting_agents` de stop_after / prior_agent / relay).
3. Conservar `stop_after` / `prior_agent_phase_not_executed` / `report_awaits_relay` → `awaiting_agents`.
4. Solo entonces `completed`.

Efecto: aunque D1 fallara en un camino residual, el ledger permanece reanudable (`interrupted`) y `--resume-execution` no dispara `ILLEGAL_STATE_TRANSITION` por falso `completed`.

### D4 — CLI resume (`cli_async.rs`)

**Sin cambiar** el allowlist `awaiting_agents` \| `interrupted` (AUT-290). El fix cierra el agujero haciendo que el estado post-interrupt/resume-parcial vuelva a ser `interrupted` hasta que la cola se ejecute de verdad.

Añadir vacuna: resume con ledger `interrupted` + priors `skipped`/`process_interrupted` no es `ILLEGAL_STATE_TRANSITION` (cubre el contrato de puerta; el relanzado se cubre en `executor`).

### D5 — Tests (oráculos)

| ID | Módulo | Caso | Expectativa |
|----|--------|------|-------------|
| T1 | `executor` | `resume_skip_or_block` prior `skipped` + `process_interrupted` | `Ok(None)` |
| T2 | `executor` | prior `interrupted` (fase agente) | `Ok(None)` explícito |
| T3 | `executor` | `final_active_status_from_reports` con cola `skipped`/`process_interrupted` y sin status interrupted | `"interrupted"` (no `completed`) |
| T4 | `executor` | regresión: `stop_after` / `prior_agent_phase_not_executed` siguen `awaiting_agents` | sin cambio |
| T5 | `executor` | regresión: `forge_already_present` completo se conserva | `Ok(Some(kept))` |
| T6 | `cli_async` | ledger `completed` → resume | sigue `ILLEGAL_STATE_TRANSITION` |
| T7 | `cli_async` | ledger `interrupted` → resume permitido (puerta) | no `ILLEGAL_STATE_TRANSITION` por estado |

Prefijo de nombres: `aut312_*` (o extender `resume_skip_relanza_*`).

Oráculos Tiempo 2:

```text
sddia-qa run-cargo-test -- -p execute-process --lib executor::
sddia-qa run-cargo-test -- -p execute-process --lib cli_async::
# y/o filtro aut312_ / resume_skip
```

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `--resume-execution` con ledger `interrupted` y fases `skipped`+`process_interrupted` **relanza** esas fases (`resume_skip_or_block` → `Ok(None)`). |
| AC-2 | Tras un corte por interrupt, el ledger **no** pasa a `completed` mientras queden reports con `reason: process_interrupted`. |
| AC-3 | No se rechaza el resume con `ILLEGAL_STATE_TRANSITION` por falso `completed` derivado de cola petrificada; el allowlist AUT-290 (`awaiting_agents`\|`interrupted`) se mantiene. |
| AC-4 | Fase causal `interrupted` se relanza de forma explícita (mismo contrato que failed/blocked reentrantes). |
| AC-5 | No regresión AUT-154 (`stop_after` / `prior_agent_phase_not_executed`), AUT-166 (`forge_already_present`), AUT-251 (`awaiting_agents` por relay), AUT-290 (ILLEGAL en `running`/`completed`). |
| AC-6 | Vacunas T1–T7 verdes vía `sddia-qa run-cargo-test` `--lib`. |

## Superficies de cambio

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/executor.rs` | D1–D3 + tests T1–T5. |
| `SddIA/engine/execute-process/src/engine/cli_async.rs` | Solo tests T6–T7 de puerta (sin ampliar allowlist salvo evidencia nueva). |
| `docs/fixes/aut-312/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |

## Fuera de alcance

- Mutar genoma de proceso / forja entity-manager / `plan.md` blueprint.
- Cambiar semántica de cancel (`ILLEGAL_STATE_TRANSITION` en terminales completed/failed/blocked).
- Reabrir AUT-230 (señales/PGID) o timeout AUT-154.
- Semillas Kaizen bajo `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Reescritura de `{persist}/_agent_handoff.md`.

## Blueprint

No aplica (parche local en `executor.rs` + vacunas; opcional tests en `cli_async.rs`). **No** se materializa `plan.md`.

## Riesgos / no-regresión

- No tratar `process_interrupted` como `awaiting_agents` (confundiría relay IDE / stop_after con corte por señal).
- No permitir resume desde `completed`/`running`/`failed` reales (AUT-290 debe seguir fail-closed).
- Relanzar cola tras interrupt es intencional: verify/close deben correr; no reutilizar skip de barrera como éxito.
- Git solo vía `skill:git-manager`; evidencia nativa / PPR.
