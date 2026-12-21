---

feature_name: aut-268
created: "2026-12-21"
process: bug-fix
phase: design
branch_name: fix/aut-268
persist_ref: docs/fixes/aut-268
pbi_ref: AUT-268
tracker_ref: AUT-268
priority: high
effort_est: S
value_class: BLINDAJE
related:
  - AUT-232
  - AUT-251
  - AUT-312
  - EV-AUD-005
reproduced_in:
  - AUT-313
  - AUT-310
  - AUT-319
norm_ref: features-documentation-pattern
execution_id: "2e6fb86e-e327-4d38-a076-68e68b47e84d"
---
# Spec — AUT-268: preservar `blocked`/`failed` en ledger active-executions

## Misión

Preservar estados terminales **`blocked`** / **`failed`** en `execute-process` (ledger `.SddIA/state/active-executions.json` vía `final_active_status_from_reports`) en lugar de colapsarlos a **`completed`** (síntoma operativo: ejecución «cerrada» / no reanudable como si hubiera terminado bien). Reproducido en corridas AUT-313, AUT-310 y AUT-319.

Contraste sano ya existente: `phase_terminal::aggregate_execution_terminal` / `first_causal_failure` (L64–92) y `sddia_io::derive_process_execution_status` ya tratan `failed`/`blocked` como terminales de negocio; el agujero es solo el mapeo al **status del índice activo**.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / semilla blocked·failed vs completed |
| Semilla orquestador | OK — anclas `phase_terminal.rs` L64–92 + `executor.rs` `final_active_status_from_reports` L465–489 |
| Código vivo `phase_terminal.rs` | OK — `first_causal_failure` ya hard-fail `failed`\|`blocked`\|`interrupted` (sin `fail_soft`) |
| Código vivo `executor.rs` L465–489 | OK — solo `interrupted` → `awaiting_agents` → **`completed`**; **omite** `failed`/`blocked` |
| `execution_telemetry_build.rs` `derive_process_execution_status` | OK — precedencia Failed > Blocked > AwaitingAgents > StoppedAfter > Completed |
| AUT-232 / AUT-251 / AUT-312 | OK — precedentes de no-`completed` falso (relay / interrupt); no reabrir |
| Corrida `cargo test` / `sddia-qa` en esta sesión Dedalo | **No materializada** — aduana MCP no expone `cargo`/`sddia-qa` aquí; Ola 0 en Ejecución (Tekton) |

## Problema

Cuando una fase termina `blocked` (p. ej. veredicto Argos / PPR) o `failed` (handler, DI, unattended), el envelope y la telemetría pueden reflejar fallo (`aggregate_execution_terminal` → `success:false`; `derive_*` → `Failed`/`Blocked`; `data.execution_status` vía `project_execution_status_fields` usa el derive en el brazo else), pero el **ledger** se escribe con:

```text
flush_active(..., final_active_status_from_reports(...))  →  "completed"
```

Eso proyecta cierre exitoso / terminal no reanudable (`completed` ≈ `resumable:false` frente a operadores y a `--resume-execution`, que solo admite `awaiting_agents`\|`interrupted` — AUT-290/AUT-312). El operador ve «completed» pese a fases `blocked`/`failed` en `phase_reports.json`.

## Reproducción (locked)

```text
# Contraste código (sin runtime):
#   SddIA/engine/execute-process/src/engine/executor.rs
#     final_active_status_from_reports (≈L465–489):
#       interrupted → "interrupted"
#       stop_after | prior_agent… | report_awaits_relay → "awaiting_agents"
#       else → "completed"   # ← bug: traga failed/blocked
#   SddIA/engine/execute-process/src/engine/phase_terminal.rs
#     first_causal_failure (≈L64–92): status ∈ {failed,blocked,interrupted}
#       sin fail_soft → causal hard-fail (envelope OK)
#   SddIA/sddia-io/src/execution_telemetry_build.rs
#     derive_process_execution_status: Failed > Blocked > AwaitingAgents > …

# Fixture unitario (oráculo post-diseño):
reports = [
  { phase_name: "Diseño", status: "executed" },
  { phase_name: "Verificación", status: "blocked", handler: "agent-runtime" },
]
final_active_status_from_reports(&reports, false)
  # hoy:  "completed"   (BUG)
  # debe: "blocked"
```

Ola 0 Tekton: test rojo `aut268_*` o aserto documentado en `{persist_ref}/oracle-red.log`.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Agregador envelope | `phase_terminal::first_causal_failure` / `aggregate_execution_terminal` — **correcto** para `success`/`exit_code`. |
| Telemetría DTO | `derive_process_execution_status` — **correcto** (`Failed`/`Blocked`). |
| Sobre `data.execution_status` | `project_execution_status_fields`: si `final_status` no es `interrupted`/`awaiting_agents`, usa `execution_status_label(derived)` → puede ser `failed`/`blocked` **aunque** el ledger diga `completed`. Asimetría ledger ↔ sobre. |
| Ledger | `final_active_status_from_reports` **no** inspecciona `status ∈ {failed,blocked}`; el `else` fuerza `"completed"`. |
| Precedencia | Hoy `awaiting_agents` (p. ej. otra fase `simulated`) ganaría **antes** que un `failed` si solo se añadiera el check al final del `else` — hay que insertar failed/blocked **antes** de la rama awaiting. |

Cadena causal:

```text
fase status=blocked|failed (sin fail_soft)
  → aggregate_execution_terminal → success:false          # OK
  → derive_process_execution_status → Blocked|Failed     # OK
  → final_active_status_from_reports → "completed"       # BUG
  → flush_active(status="completed")
  → índice activo miente «cerrado OK» / no reanudable
```

**No es** un fallo de EV-AUD-005 (envelope) ni de AUT-232/251 (relay); es **hueco residual** en el clasificador del ledger tras esos laudos.

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | Extender `final_active_status_from_reports` para devolver `"failed"` / `"blocked"` cuando exista report no-`fail_soft` con ese `status`. |
| **D2** | Precedencia cerrada del ledger (alineada a derive + interrupt executor): **`interrupted` > `failed` > `blocked` > `awaiting_agents` > `completed`**. `cut_for_interrupt` / `reason: process_interrupted` siguen en el brazo interrupted (AUT-312). |
| **D3** | Respetar `fail_soft: true` (misma semántica que `report_awaits_relay` / derive / phase_terminal): no promover a failed/blocked global. |
| **D4** | **No** mutar `phase_terminal` salvo extracción opcional de helper compartido; el envelope ya es correcto. Preferencia: reutilizar predicados locales (`report_fail_soft` + match de status) o mapear desde `derive_process_execution_status` **después** del brazo interrupted (derive no conoce `interrupted` del ledger). |
| **D5** | Alcance: `executor.rs` (+ tests). **No** ampliar allowlist CLI resume (`awaiting_agents`\|`interrupted`) ni tratar `failed`/`blocked` como reanudables vía `--resume-execution` (AUT-290/AUT-312 fuera de alcance). El valor es honestidad del índice, no reabrir resume de terminales duros. |

## Solución

### F1 — Clasificador ledger (`final_active_status_from_reports`)

Pseudocódigo objetivo:

```text
fn final_active_status_from_reports(reports, cut_for_interrupt) -> &'static str {
  if cut_for_interrupt
     || any status=="interrupted"
     || any reason=="process_interrupted"
  { return "interrupted"; }

  if any (!fail_soft && status=="failed")  { return "failed"; }
  if any (!fail_soft && status=="blocked") { return "blocked"; }

  if any reason∈{stop_after, prior_agent_phase_not_executed}
     || any report_awaits_relay
  { return "awaiting_agents"; }

  "completed"
}
```

`flush_active` / call-sites sin cambio de firma.

### F2 — Sobre (solo si hace falta)

`project_execution_status_fields` ya etiqueta `failed`/`blocked` vía derive cuando `final_status` no es awaiting/interrupted. Tras F1, `final_status` coincidirá; **no** forzar cambios salvo test que demuestre desalineación (`final_status == "failed"` debe proyectar `execution_status: failed`, `awaiting_agents: false`).

### F3 — Vacunas (oráculos)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | fase `blocked` (+ executed previas) | `"blocked"`, ≠ `"completed"` |
| T2 | fase `failed` con `error_code` | `"failed"`, ≠ `"completed"` |
| T3 | `failed` + otra fase `simulated` | `"failed"` (precedencia sobre awaiting) |
| T4 | `blocked` + `prior_agent_phase_not_executed` en cola | `"blocked"` gana a awaiting |
| T5 | `failed` + `fail_soft: true` solo | `"completed"` (o awaiting si hay relay real) — no hard failed |
| T6 | regresión AUT-232/251: simulated / prior_agent → `awaiting_agents` | sin cambio |
| T7 | regresión AUT-312: `process_interrupted` → `interrupted` | sin cambio |
| T8 | (opcional) `project_execution_status_fields` con T1/T2 | `execution_status` ∈ {blocked,failed}, `awaiting_agents: false` |

Prefijo: `aut268_*`.

Oráculo Tiempo 2:

```text
sddia-qa run-cargo-test -- -p execute-process --lib executor::
# y/o filtro aut268_ / final_active_status
# regresión:
sddia-qa run-cargo-test -- -p execute-process --lib phase_terminal::
```

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Report `status: blocked` (sin `fail_soft`) ⇒ ledger `"blocked"`, nunca `"completed"`. | T1 |
| **AC-2** | Report `status: failed` (sin `fail_soft`) ⇒ ledger `"failed"`, nunca `"completed"`. | T2 |
| **AC-3** | Precedencia: failed/blocked vencen a `awaiting_agents` / relay / prior_agent. | T3–T4 |
| **AC-4** | `fail_soft` no inventa failed/blocked en el ledger. | T5 |
| **AC-5** | Sin regresión AUT-232 / AUT-251 / AUT-312 (`awaiting_agents` / `interrupted`). | T6–T7 |
| **AC-6** | Envelope `aggregate_execution_terminal` / tests `phase_terminal` siguen verdes; sin cambio contractual de success/exit salvo bug demostrado. | `phase_terminal::` |
| **AC-7** | Sin ampliar allowlist `--resume-execution`; sin blueprint / `plan.md`. | diff + esta spec |

## Superficies de cambio

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/executor.rs` | F1 en `final_active_status_from_reports`; vacunas T1–T8; ajuste mínimo F2 solo si test lo exige. |
| `docs/fixes/aut-268/` | `oracle-red.log` (Ola 0 opcional); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |

## Fuera de alcance

- Reabrir EV-AUD-005 / mutar semántica de `aggregate_execution_terminal` (salvo helper compartido no funcional).
- Permitir `--resume-execution` desde `failed`/`blocked` (AUT-290).
- Cambiar schema telemetría / DTO `ProcessExecutionStatusDto` (ya incluye Blocked/Failed).
- Forja genómica / genoma process / seeds `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Editar `_agent_handoff.md` (runtime).
- Remediar causas de negocio de AUT-313/310/319 (solo el colapso de status observado en esas corridas).

## Blueprint

No aplica (parche local en clasificador del ledger + vacunas `--lib`). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`. **No** se materializa `plan.md`.

## Riesgos / no-regresión

- No colocar failed/blocked **después** de awaiting: un mix failed+simulated quedaría `awaiting_agents` y seguiría mintiendo.
- No tratar `interrupted` como `failed` en el ledger (AUT-312 / CLI resume).
- Consumidores del índice que solo miran `completed` vs resto: pasarán a ver `failed`/`blocked` — comportamiento deseado; documentar en implementation si hay UI Kalma2 que asuma enum cerrado de 3 valores (`running`/`awaiting_agents`/`completed`).
- Git solo vía `skill:git-manager`; evidencia nativa / PPR — sin bypass raw destructivo.
- No inventar éxito de `cargo test` en fase Diseño.

## Dependencias

| Ítem | Relación |
|------|----------|
| EV-AUD-005 / `phase_terminal` | Envelope ya honesto; este fix alinea el ledger. |
| AUT-232 / AUT-251 | Ramas awaiting; no reabrir. |
| AUT-312 | Brazo interrupted + `process_interrupted`; conservar. |
| AUT-290 | Allowlist resume intacto. |

## Remisiones

| Ítem | Destino |
|------|---------|
| Ledger buggy | `executor.rs` `final_active_status_from_reports` ≈L465–489 |
| Causal envelope OK | `phase_terminal.rs` `first_causal_failure` ≈L64–92 |
| Derive telemetría | `execution_telemetry_build.rs` `derive_process_execution_status` |
| Flush índice | `executor.rs` `flush_active` + `execution_registry::active_execution_entry` |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib executor::` |
