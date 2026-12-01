---
feature_name: aut-154-timeout-resume-deadlock
created: "2026-12-01"
process: bug-fix
branch_name: fix/aut-154-timeout-resume-deadlock
persist_ref: docs/fixes/aut-154-timeout-resume-deadlock
pbi_ref: PBI-0cb6cd7a
tracker_ref: AUT-154
historia_ref: AUT-131
document_id: PBI-0cb6cd7a
uuid: 1b345c62-067b-436a-b3f2-ba901d54bb7b
execution_id: "e55845b3-bf82-4388-9d83-2504ec28c838"
forge_key: 33968e6e1802e2e538bf3756449000e1f9e6c23329c32846a2c0d0eb7a8b7329
delivery_mode: branch_pr
base: main
---

# Spec — AUT-154 timeout prematuro + deadlock de resume

## Problema

En `feature` / `MAN-57` (execution `bc24ded9-9588-44bc-a57c-d1aa05c62d65`):

1. **Timeout prematuro.** Fase `Ejecución` (`agent:tekton`) abortó a exactamente **600 s** (`PROVIDER_TIMEOUT` / handoff `docs/features/man-57-sddia-contracts-imprenta/_agent_handoff.md` · 2026-11-30T18:30:54Z · `timeout 600s`) con el agente aún vivo (cápsula `capsule-invoke-6bd4dad5-…` segundos antes del corte).
2. **Resume petrificado.** Tras `resume` con forja presente (`execution` → `skipped` / `forge_already_present`, `duration_ms: 5`), `verification`, `doc_closure` y `delivery_close` quedaron `skipped` + `phase-barrier` / `prior_agent_phase_not_executed` (heredado del intento 1). `active-executions.json` cerró en falso `completed` / `status_code: 0` sin cerrar la entrega.

Causa raíz verificada en código (`f18d0cda` y tramos locked abajo).

## Causa raíz

| Pieza | Hecho |
|-------|--------|
| Rust suelo | `SddIA/engine/execute-process/src/engine/agent_runtime.rs` — `MIN_EXECUTION_TIMEOUT_SECS = 2400`; `resolve_timeout_secs` (≈L495–L511) lo impone en fases `ejecuc*`. El padre espera al hijo con ese valor (`wait_child_with_timeout`, ≈L1212). |
| Python asimétrico | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` — `resolve_timeout_secs` (≈L135–L142) default **600**, override `…_EJECUCION` **sin suelo 2400**, y **no** consume un `timeout_secs` resuelto por Rust (el payload ≈L1944–L1962 no lo incluye; `build_agent_command` ≈L1025–L1039 solo propaga `ENV_DEPTH`). |
| Corte interno | `run_cli` (≈L1150–L1176) aplica `subprocess.run(..., timeout=resolve_timeout_secs(phase))` → el CLI muere a 600 s **dentro** del hijo Python aunque Rust aguardara 2400. |
| Forense perdido | `except subprocess.TimeoutExpired:` (≈L1168–L1169) devuelve `False, "", f"timeout {timeout}s"` y **descarta** `TimeoutExpired.stdout` / `.stderr`. |
| Barrier OK | `barrier_from_phase_entry`: `forge_already_present` → `None` (no arma barrera). |
| Resume defectuoso | `resume_skip_or_block` (≈L314–L322): solo `reason == "stop_after"` relanza (`Ok(None)`). `prior_agent_phase_not_executed` se **petrifica** (`Ok(Some(kept))`) aunque el bucle ya tenga `barrier_prior.is_none()` (el gate de barrera viva está *antes* del resume; ≈L891–L916). |

## Solución

Sin forja genómica ni blueprint de proceso nuevo. Tres parches locales + tests.

### L1 — Propagar y alinear timeout (`agent_runtime.rs` + prótesis)

**Rust (`agent_runtime.rs`):**

1. Tras `let timeout_secs = resolve_timeout_secs(phase_name)` (≈L1997), inyectar en el payload del CLI:
   - `timeout_secs: <u64 resuelto>`
   - `timeout_floor_applied: <bool>` (ya calculado)
2. En `build_agent_command` / spawn del hijo, exportar el valor **ya resuelto** al entorno del proceso:
   - `SDDIA_AGENT_RUNTIME_TIMEOUT_SECS=<resolved>`
   - si fase `ejecuc*`: también `SDDIA_AGENT_RUNTIME_TIMEOUT_SECS_EJECUCION=<resolved>`
3. No cambiar la semántica de `resolve_timeout_secs` Rust (suelo 2400 y tests `execution_phase_timeout_floor_2400` permanecen SSOT).

**Python (`kalma2-agent-runtime-cursor.py`):**

1. Constante `MIN_EXECUTION_TIMEOUT_SECS = 2400` (paridad Rust).
2. `resolve_timeout_secs(phase, explicit: int | None = None)` (o leer override desde caller):
   - Si `explicit` / `doc["timeout_secs"]` es entero `> 0` → usarlo (ya viene floored por Rust).
   - Else: leer env como hoy; **si** `phase` empieza por `ejecuc` y el base `< 2400` → devolver `2400`.
   - Default no-ejecuc: mantener `600` (no bloquea AUT-154; paridad opcional con Rust `DEFAULT_TIMEOUT_SECS=660` queda fuera de alcance).
3. `run_agent_phase` / `run_cli`: pasar el timeout del doc al resolver.
4. Actualizar docstring L20–L21 (default ejecuc / suelo).
5. Actualizar `SddIA/scripts/tools/test_kalma2_runtime_timeout.py::test_timeout_secs_default_and_execution_override`: hoy espera `600` en `Ejecución` → debe esperar **2400**; override env `< 2400` también floorea; override `≥ 2400` se respeta.

### L2 — Preservar stdout/stderr en `TimeoutExpired` (`run_cli`)

```text
except subprocess.TimeoutExpired as e:
    out = decode(e.stdout)   # bytes|str|None → str
    err = decode(e.stderr)
    return False, out, (err or f"timeout {timeout}s")
```

- Contrato de retorno intacto: `(ok, stdout, stderr_or_msg)`.
- Alcance obligatorio: `run_cli` (corte empírico MAN-57).
- Otros `TimeoutExpired` del mismo fichero (evidence / chat infer) **fuera de alcance** salvo diff trivial.

### L3 — Relanzar skipped petrificados (`executor.rs`)

En `resume_skip_or_block`, rama `status == "skipped"`:

| reason previo | Acción |
|---------------|--------|
| `stop_after` | `Ok(None)` — ya existe |
| `prior_agent_phase_not_executed` | **`Ok(None)`** — relanzar |
| resto (`forge_already_present`, `resume_already_executed`, …) | `Ok(Some(kept))` — sin cambio |

**Seguridad:** si hay barrera viva, el bucle (≈L891–L906) ya hace `continue` con `phase-barrier` **antes** de llamar a `resume_skip_or_block`. Por tanto `Ok(None)` para `prior_agent_phase_not_executed` solo corre cuando `barrier_prior.is_none()` (p. ej. tras `forge_already_present` en `execution`).

No alterar `barrier_from_phase_entry` ni el skip `forge_already_present`.

### L4 — Tests de regresión

| ID | Dónde | Caso | Expectativa |
|----|-------|------|-------------|
| T1 | `agent_runtime.rs` | Payload/env del hijo incluye `timeout_secs` floored para `Ejecución` | ≥ assert en invoke mock / env del `Command` (extender suite existente del floor 2400) |
| T2 | `test_kalma2_runtime_timeout.py` | `resolve_timeout_secs("Ejecución")` sin env | `2400` |
| T3 | idem | env EJECUCION=`1800` | `2400` (suelo) |
| T4 | idem | env EJECUCION=`3600` | `3600` |
| T5 | idem | `explicit=2400` / doc override | se respeta |
| T6 | `test_kalma2_runtime_timeout.py` o helper | `TimeoutExpired` con stdout/stderr parciales en `run_cli` | no se descartan |
| T7 | `executor.rs` | prior: `execution=failed` → resume → `forge_already_present`; priors de verify/close con `prior_agent_phase_not_executed` | `resume_skip_or_block` → `Ok(None)` para esas fases; no petrificar |
| T8 | `executor.rs` | prior skipped `forge_already_present` | sigue `Ok(Some(kept))` |
| T9 | `executor.rs` | prior skipped `stop_after` | sigue `Ok(None)` |

Oráculos: `cargo test -p execute-process --lib` (filtros `resolve_timeout` / `resume_skip` / nombres nuevos) y `python3 SddIA/scripts/tools/test_kalma2_runtime_timeout.py`.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| CA1 | El `timeout_secs` resuelto por Rust (suelo 2400 en `ejecuc*`) llega al adaptador Python (payload y/o env del hijo) y la prótesis no corta el CLI a 600 s por defecto en `Ejecución`. |
| CA2 | `resolve_timeout_secs` Python aplica el mismo suelo 2400 a fases `ejecuc*` cuando no hay override explícito ≥ 2400. |
| CA3 | `run_cli` ante `TimeoutExpired` conserva cola de `stdout`/`stderr` parciales. |
| CA4 | `resume_skip_or_block` relanza (`Ok(None)`) skipped con `prior_agent_phase_not_executed` cuando no hay barrera viva; verify/doc_closure/delivery_close pueden ejecutarse tras `forge_already_present`. |
| CA5 | Skipped con `forge_already_present` / `resume_already_executed` no se relanzan. |
| CA6 | Tests T1–T9 en verde con evidencia citada en `validacion.md`. |
| CA7 | Caso empírico MAN-57: no se exige re-ejecutar el feature live; basta regresión unitaria del patrón timeout+resume. |

## Fuera de alcance

- Re-ejecutar `feature`/`MAN-57` end-to-end en vivo.
- Cambiar genomas / `entity-manager` / forja de procesos.
- Unificar `DEFAULT_TIMEOUT_SECS` Rust (660) vs Python (600) fuera de `ejecuc*`.
- Alterar agregación terminal `phase_terminal` / `status_code` global (cubierto por otros fixes).
- Reescribir `{persist}/_agent_handoff.md` entero.
- Semillas Kaizen en `docs/todos/` (solo `agent:cumulo` / evento).

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | Inyectar `timeout_secs` (+ floor flag) en payload; exportar env resuelto al hijo; test propagación. |
| `SddIA/engine/execute-process/src/engine/executor.rs` | `resume_skip_or_block` relanza `prior_agent_phase_not_executed`; tests T7–T9. |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | Suelo 2400; preferir `timeout_secs` del doc; preservar pipes en `TimeoutExpired`. |
| `SddIA/scripts/tools/test_kalma2_runtime_timeout.py` | Actualizar + ampliar T2–T6. |
| Documental bajo `docs/fixes/aut-154-timeout-resume-deadlock/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |

## Nota blueprint

No se emite `plan.md`: fix quirúrgico sin blueprint genómico; este `spec.md` es el contrato suficiente para Tekton.
