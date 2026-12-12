---
feature_name: aut-233-process-guard-live-watchdog-proc
created: "2026-12-12"
process: bug-fix
phase: design
branch_name: fix/aut-233-process-guard-live-watchdog-proc
persist_ref: docs/fixes/aut-233-process-guard-live-watchdog-proc
document_id: PBI-FIX-PROCESS-GUARD-LIVE-WATCHDOG-PROC
tracker_ref: AUT-233
execution_id: "4410d243-fb43-411b-9054-cc8dde57554b"
priority: high
effort_est: M
value_class: BLINDAJE
baseline_sha: b73042b9
depends_on:
  - AUT-230
related:
  - AUT-193
  - AUT-154
  - AUT-159
norm_ref: features-documentation-pattern
---

# Spec — AUT-233 process-guard watchdog vivo + sonda /proc

## Misión

Corregir la integración **síncrona y ciega** de `sddia-process-guard` en `execute-process` durante `execute_phase`:

1. Sustituir `EmptyProcessTreeProbe` por sonda Linux `/proc` **solo** en el adaptador de `execute-process` (crate guard 100 % puro / `ProcessTreeProbePort`).
2. Ejecutar un **watchdog periódico vivo** mientras `execute_phase` bloquea, actualizando `heartbeat.json` con PIDs reales e `io_bytes_delta`, renovando actividad ante progreso real del subárbol.
3. Eliminar la **falsa fractura** `ProcessStalled` post-retorno cuando una fase legítima tarda `≥ silence_threshold_secs` (default 300) pero completó con progreso / `executed`.
4. Ante fractura real en vivo (`ProcessStalled` / `HardCapExceeded`): cancelación cooperativa (AUT-230, `kill_process_group`), publicación real del evento `Process_Fractured` vía `EventManagerPort` (sustituyendo el sink solo-RAM en `adapters/event_sink.rs`) y telemetría terminal obligatoria (`thermodynamic::run` + `try_persist_execution_report`), sin early-return ciego.

Sin forja genómica ni crates nuevos. `libc` ya disponible. Dependencia **AUT-230** (`process_signals`, `kill_process_group`, wait cooperativo) se reutiliza; no se reabre.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión AUT-233 / rama / `execution_id` |
| Semilla + `pbi_body` (síntoma / repro / impacto / cierre) | OK |
| Código vivo @ `b73042b9` (`fix/aut-233-…`) | OK — anclas abajo |
| AUT-230 (`process_signals`, wait+PGID, terminal interrupt) | OK — superficie lista |
| Issue Linear AUT-233 | No re-fetch — diseño anclado a semilla |

## Diagnóstico (causa raíz)

| Pieza | Hecho verificado |
|-------|------------------|
| Pulso previo | `executor.rs` L1049–1050: `pulse_phase_changed` **antes** de `execute_phase`. |
| Fase ciega | L1053–1064: `execute_phase(...)` bloquea (agente 470 s–2400 s); **cero** `pulse_periodic` / `check_fracture` durante el wait. |
| Pulso posterior | L1066–1135: solo **después** del retorno: `pulse_periodic` → `record_step` → `check_fracture`; early-return L1118–1134 si fractura. |
| Probe vacío | `composition.rs` L79–90: `EmptyProcessTreeProbe`; `proc_tree.rs` L4–23: `list_active_children=[]`, `tree_is_inert=true`, `io_bytes_total=0`. |
| Sink RAM | `SessionEventSink` (`adapters/event_sink.rs` L5–36) solo guarda en `Mutex` en RAM; no publica `Process_Fractured` en el bus EDA (`eda://domain/`, contrato `SddIA/events/domain/process-fractured.md`). |
| No renovación | `engine.rs` pulse: `ActivitySignal::Periodic` **no** renueva `last_activity_mono`; `record_step` tampoco. Solo `PhaseChanged` / `IoObserved`+delta / `StallVerdict::RenewObservation` en `check_fracture`. |
| Stall umbral | `config.rs` L18: `silence_threshold_secs: 300`; `stall.rs`: silencio ≥ umbral + árbol inerte/vacío → `Stall`. |
| Floor fase | `agent_runtime.rs` L31: `MIN_EXECUTION_TIMEOUT_SECS = 2400` ≫ 300. |
| Early-return | Fractura post-fase → `return Ok(envelope)` L1118 **sin** `thermodynamic::run` (L1269) ni `try_persist_execution_report` (L1286). |
| Cancel AUT-230 | `process_signals` + `wait_child_with_timeout` ya matan `-pgid` ante bandera; el guard **no** la levanta hoy. |

Cadena causal:

```text
pulse_phase_changed → execute_phase (bloquea N≥300s)
  → heartbeat.json congelado (pids=[], io_delta=0)
  → retorno executed
  → pulse_periodic (Periodic no renueva) + record_step (no renueva)
  → check_fracture + EmptyProcessTreeProbe inerte
  → ProcessStalled falso → return temprano
  → omite peaje + execution_report.json
```

## Directrices (D1–D8)

| ID | Decisión |
|----|----------|
| **D1** | `sddia-process-guard` permanece puro (sin `/proc`, sin `std::fs` de SO en núcleo). Toda lectura Linux `/proc` vive en `execute-process` `execution_guard/adapters/proc_tree.rs` implementando `ProcessTreeProbePort`. |
| **D2** | Productivo Unix: `LinuxProcTreeProbe` (+ registro de raíz/PGID activo). Non-Unix / fallback tests: stub vacío explícito (renombrar o conservar `EmptyProcessTreeProbe` solo fuera de productivo Linux). |
| **D3** | Registro de hijos: `ActiveChildRegistry` (`Arc` + átomos/`Mutex`) actualizado en `agent_runtime` al spawn/reap del hijo con `setpgid`. El probe lista miembros vivos del PGID vía `/proc` (y/o descendientes del root registrado). |
| **D4** | Watchdog vivo: **no** compartir `&mut guard` con otro hilo. Patrón canónico — `execute_phase` en hilo worker + canal; el hilo orquestador hace `recv_timeout(heartbeat_interval_secs)` y en cada timeout: `pulse_periodic` + `check_fracture`. |
| **D5** | Fractura en vivo → `process_signals::test_set_interrupted` **no** (productivo): API productiva `request_cooperative_cancel()` (o `INTERRUPTED.store`) + el waiter AUT-230 hace `kill_process_group`. Prohibido I/O en signal handler; el watchdog corre en hilo orquestador (no en handler). |
| **D6** | `silence_threshold_secs` = silencio **sin progreso de árbol**, no wall-clock de fase. No igualar a `MIN_EXECUTION_TIMEOUT_SECS` (2400). Con probe real, `RenewObservation` renueva durante la fase. Cinturón: post-retorno, si `status ∈ {executed,ok,success,skipped,awaiting_agents}` **y** hubo progreso observado en la ventana de fase (io_delta>0 o pids vivos en último pulse) → renovar actividad / no emitir `ProcessStalled` por solo wall-clock (L-NOFIRE-SUCCESS). |
| **D7** | Early-return de fractura (vivo o post-fase): **antes** de retornar envelope, publicar `Process_Fractured` real vía `GuardEventSinkPort` (`EdaGuardEventSink` en `adapters/event_sink.rs` usando `sddia_eda_catalog::stamp_published_event` + `eda_port::publish_ecst(repo, "pending", &stamped)` según `SddIA/events/domain/process-fractured.md`) y ejecutar siempre `thermodynamic::run` + `try_persist_execution_report` + `flush_active(..., "failed")` + `phase_reports` coherentes (paridad telemetría AUT-230). |
| **D8** | Verificación Tiempo 2 solo `--lib` vía `sddia-qa run-cargo-test`: `-p sddia-process-guard --lib` (fakes puros) y `-p execute-process --lib execution_guard::` + `executor::` + `aut233_`. Build `RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release -p sddia-process-guard -p execute-process -p sddia-qa` (**PROHIBIDO** `--workspace`). Sellado `--seal-capsules --inputs '{"write_genome": false, "write_witness": true}'` + `KA-TOR-01` (`verify-compiled-capsules --json` exigiendo `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`, sin hardcodear recuentos fijos). Buffer §3.4: los 3 tests ajenos rojos preexistentes conocidos en `execute-process --lib` se documentan sin falsear oráculos. |

## Solución

### L1 — Sonda `/proc` (`proc_tree.rs` + registry)

Reemplazar el cableado productivo en `build_productive_guard`:

```text
EmptyProcessTreeProbe  →  LinuxProcTreeProbe::from_registry(registry)
```

Contrato del adaptador (Unix):

| Método | Semántica |
|--------|-----------|
| `list_active_children` | PIDs vivos del PGID/root registrado (leer `/proc/*/stat` o `status` `NSpgid`/`PPid` según laudo L-PROC-ROOT). Excluir zombies. |
| `tree_is_alive` | Algún PID de la lista sigue existiendo en `/proc/<pid>`. |
| `tree_is_inert` | Sin progreso desde última muestra: delta IO (`/proc/<pid>/io` `read_bytes`+`write_bytes`) == 0 **y** delta CPU (`/proc/<pid>/stat` utime+stime) == 0 para todos; o lista vacía. |
| `io_bytes_total` | Suma `read_bytes+write_bytes` de los PIDs listados (0 si `/proc/.../io` no legible). |

`ActiveChildRegistry` (módulo bajo `execution_guard/`):

- `set_active_pgid(pgid: u32)` / `clear()` / `active_pgid() -> Option<u32>`
- `agent_runtime`: tras spawn con `setpgid(0,0)`, registrar `child.id()` como líder de grupo; `clear` en reap/timeout/interrupt.

Non-Unix: stub que mantiene semántica vacía (documentar: watchdog de árbol no operativo).

### L2 — Watchdog periódico vivo (`executor` + `hooks`)

Envolver la llamada a `execute_phase` (tramo L1053–1064):

```text
1. spawn hilo: resultado = execute_phase(...)
2. loop:
     match rx.recv_timeout(Duration::from_secs(cfg.heartbeat_interval_secs)):
       Ok(entry) → break con entry
       Err(Timeout) →
         pulse_periodic(session, phase)
         if check_fracture == Some(ProcessStalled|HardCapExceeded):
            request_cooperative_cancel()
            // opcional: join acotado del worker; entry puede ser interrupted/failed
       Err(Disconnected) → mapear error wait
3. join worker; continuar flujo post-fase con entry
```

- Intervalo: `GuardConfig.heartbeat_interval_secs` (default 30; override env ya vía `guard_config_from_env` si se añade `SDDIA_HEARTBEAT_INTERVAL_SECS` — opcional, no bloqueante).
- `heartbeat.json` debe mostrar `active_children_pids` no vacíos cuando el agente vive, e `io_bytes_delta` coherente cuando hay IO.
- El guard permanece en el hilo orquestador (D4).

### L3 — Anti falsa fractura post-retorno

Tras obtener `entry` (éxito o no):

1. Si status de éxito familiar: `pulse` con `ActivitySignal::PhaseChanged` (o helper `renew_after_phase_success`) **antes** de `check_fracture` stall-only path — L-NOFIRE-SUCCESS.
2. `check_fracture` sigue evaluando `HardCapExceeded` y `LoopDetected`.
3. No subir `silence_threshold_secs` a 2400 (confundiría stall con timeout de fase). Documentar jerarquía: `heartbeat_interval (30) < silence (300) < MIN_EXECUTION (2400) < hard_cap (14400)`.
4. Vacuna hermética: simular fase ≥ silence con probe vivo/no-inerte + status `executed` → **sin** `ProcessStalled`.

### L4 — Cancel cooperativa + telemetría en fractura real

| Evento | Acción |
|--------|--------|
| Watchdog ve `ProcessStalled` / `HardCapExceeded` | `request_cooperative_cancel()` → waiter AUT-230 mata `-pgid` (`kill_process_group`); fase marca `failed` + `process_fractured` / códigos existentes; `emit_fractured` publica `Process_Fractured` real. |
| Post-fase `check_fracture` dispara | Mismo envelope de fractura **con** emisión real `Process_Fractured` + `thermodynamic::run` + `try_persist_execution_report` (D7). |
| `adapters/event_sink.rs` (`EdaGuardEventSink`) | Sustituye `SessionEventSink` solo-RAM en `build_productive_guard`: conserva snapshot en memoria de sesión para inspección/tests y en `emit_fractured` construye el ECST `Process_Fractured` (`SddIA/events/domain/process-fractured.md` / `sddia.process.fractured.schema.json`), lo sella con `sddia_eda_catalog::stamp_published_event(repo, &mut stamped)` y lo publica vía `crate::engine::eda_port::publish_ecst(repo, "pending", &stamped)` (`EventManagerPort`). `emit_heartbeat` permanece liviano en `FsHeartbeatStore` + RAM (sin spam EDA periódico). |

Exponer en `process_signals` una API productiva `request_cooperative_cancel()` (store átomo) usable fuera de `#[cfg(test)]`; reutilizar el mismo átomo que AUT-230.

### L5 — Vacunas (`--lib`)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-PROC-1** | Hijo `sleep` en PGID propio + registry | `list_active_children` no vacío; `tree_is_alive`; tras exit → vacío/no-alive |
| **T-PROC-2** | Hijo que escribe / genera IO | `io_bytes_total` crece; `tree_is_inert==false` con progreso |
| **T-WD-1** | Watchdog helper con fake clock/probe + “fase” lenta mock | ≥1 `pulse_periodic` / heartbeat emitido **durante** el wait |
| **T-NOFIRE-1** | Silencio ≥ threshold + probe vivo no-inerte + status executed | `check_fracture` no `ProcessStalled` |
| **T-NOFIRE-2** | Silencio ≥ threshold + Empty/inerte sin progreso | sigue `ProcessStalled` (no romper stall real) |
| **T-CANCEL-1** | Watchdog inyecta fractura durante wait mock | átomo interrupt levantado; camino kill invocado (contador/mock) |
| **T-TEL-1** | Camino fractura (vivo o post-fase) | `thermodynamic::run` y `try_persist_execution_report` ejecutados antes de retornar envelope `process_fractured` |
| **T-EVENT-1** | `EdaGuardEventSink::emit_fractured` con `EventManagerTestHarness` hermético | Publica ECST `Process_Fractured` válido (`resumable: true`, `fracture_kind`, `execution_id`, `process_name`, `phase`, `checkpoint_ref`) en `EventManagerPort` sin I/O FS |

Prefijo vacunas: `aut233_*`. Oráculos Tiempo 2 (vía `sddia-qa` resuelto desde `SddIA/core/cumulo.paths.json`):

```text
sddia-qa run-cargo-test -- -p sddia-process-guard --lib
sddia-qa run-cargo-test -- -p execute-process --lib execution_guard::
sddia-qa run-cargo-test -- -p execute-process --lib executor::
sddia-qa run-cargo-test -- -p execute-process --lib aut233_
RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release -p sddia-process-guard -p execute-process -p sddia-qa
# Sellado cápsulas: execute-process --seal-capsules --inputs '{"write_genome": false, "write_witness": true}'
# KA-TOR-01: sddia-qa verify-compiled-capsules --json -> binary_count == crate_count, stale_count: 0, missing_count: 0, success: true
```

### Buffer §3.4 — Tests ajenos rojos preexistentes en `execute-process --lib`

Al correr la suite completa `execute-process --lib` en T0, existen **3 tests ajenos rojos preexistentes** documentados desde el baseline `b73042b9` (`AUT-230`):

1. `engine::done_gate::tests::ac17_git_still_requires_pbi_archived`
2. `engine::linear_direct_cycle_e2e::tests::ac7_branch_pr_full_cycle_with_comments`
3. `engine::pull_request_review::tests::promote_verdict_after_veredicto_enables_pre_handoff_attestation`

**Regla de tratamiento (§3.4):** Tekton los verifica y registra honestamente en `execution.md` (tabla «Rojos preexistentes») sin atribuirlos a `AUT-233`, sin falsear ni silenciar oráculos y sin modificar código ajeno para «arreglarlos de pasada». Cualquier rojo nuevo fuera de esos 3 sí bloquea el veredicto.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Crate `sddia-process-guard` sin dependencia `/proc`/SO; puerto intacto. | Review + suite guard |
| **AC-2** | Productivo Linux usa sonda `/proc` (no `EmptyProcessTreeProbe`) en `build_productive_guard`. | Review composition + T-PROC-* |
| **AC-3** | Durante `execute_phase` largo, `heartbeat.json` se actualiza con intervalo; pids/IO reales cuando el subárbol vive. | T-WD-1 + review wrap |
| **AC-4** | Fase `executed` con progreso observado no fractura post-retorno por solo `≥ silence_threshold`. | T-NOFIRE-1 |
| **AC-5** | Stall real (árbol inerte/vacío ≥ silence) sigue fracturando. | T-NOFIRE-2 |
| **AC-6** | Fractura en vivo → cancel cooperativa AUT-230 (`kill -pgid`). | T-CANCEL-1 |
| **AC-7** | Fractura real (vivo o post) publica `Process_Fractured` vía `EventManagerPort` (`adapters/event_sink.rs`) y nunca omite `thermodynamic::run` ni `try_persist_execution_report`. | T-EVENT-1 + T-TEL-1 + review |
| **AC-8** | Suites `--lib` verdes (`sddia-process-guard --lib`, `execute-process --lib execution_guard::`, `executor::`, `aut233_`) con buffer §3.4 documentado; build `--release` (`RUSTFLAGS="-D warnings"`, `CARGO_TARGET_DIR=SddIA/target`, `-p sddia-process-guard -p execute-process -p sddia-qa`, sin `--workspace`); `--seal-capsules` (`write_genome: false, write_witness: true`) + `KA-TOR-01` (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). | execution/validacion |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/execution_guard/adapters/proc_tree.rs` | `LinuxProcTreeProbe` + stub non-Unix; retirar Empty del path productivo Linux. |
| `SddIA/engine/execute-process/src/engine/execution_guard/adapters/event_sink.rs` | `EdaGuardEventSink` productivo: publica `Process_Fractured` real vía `sddia_eda_catalog::stamp_published_event` + `eda_port::publish_ecst` (sustituyendo sink solo-RAM en `composition.rs`). |
| `SddIA/engine/execute-process/src/engine/execution_guard/composition.rs` | Inyectar `LinuxProcTreeProbe` + `ActiveChildRegistry` + `EdaGuardEventSink(repo)`; opcional env heartbeat interval. |
| `SddIA/engine/execute-process/src/engine/execution_guard/hooks.rs` / sesión | API wrap watchdog / renew success; posiblemente `Arc` registry en sesión. |
| `SddIA/engine/execute-process/src/engine/execution_guard/` (nuevo registry) | `ActiveChildRegistry` compartido. |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | Registrar/limpiar PGID al spawn/reap. |
| `SddIA/engine/execute-process/src/engine/executor.rs` | Wrap `execute_phase` con watchdog; L-NOFIRE-SUCCESS; telemetría en fractura (D7). |
| `SddIA/engine/execute-process/src/engine/process_signals.rs` | `request_cooperative_cancel()` productivo. |
| `SddIA/engine/execute-process/src/engine/execution_guard/tests.rs` (+ tests en adapters) | Vacunas `aut233_*`. |
| `sddia-process-guard` | Solo si hace falta helper puro de renew / test; **sin** `/proc`. Preferir cero cambios o mínimos de API. |
| `docs/fixes/aut-233-…/{implementation,execution,validacion}.md` | Fases posteriores. |

## Fuera de alcance

- Fan-out EDA de heartbeats periódicos (`Process_Heartbeat` cada 30 s sigue en `FsHeartbeatStore` + RAM para evitar saturación del bus; únicamente `Process_Fractured` se publica en `eda://domain/`).
- Mutar genoma de proceso / forja entity-manager.
- Semillas Kaizen bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- Reescritura íntegra de `_agent_handoff.md`.
- Igualar `silence_threshold_secs` a `MIN_EXECUTION_TIMEOUT_SECS`.
- Re-ejecutar AUT-193 E2E live como oráculo (basta vacunas del patrón).
- Reabrir laudos AUT-230 (señales/PGID/terminal interrupt) salvo el fino `request_cooperative_cancel`.
- Windows process-tree real.

## Riesgos / no-regresión

- `/proc/<pid>/io` puede ser EACCES en algunos entornos → tratar como 0 IO sin panic; CPU stat como señal de progreso alternativa.
- Carreras registry spawn↔probe: registrar **antes** de publicar wait; clear en todos los caminos de salida.
- Watchdog + worker: panic/join; no dejar hilo zombie; acotar join tras cancel.
- Tests que asumen `EmptyProcessTreeProbe` en composition: actualizar.
- No confundir fallos preexistentes AUT-193/230 con `aut233_*` (nombrar en T0 si aparecen).

## Dependencias

- **AUT-230** — cancel cooperativa + kill PGID + wait sondeado (obligatoria).
- **AUT-154** — floor 2400; no romper `resolve_timeout_secs`.
- **AUT-159 / MAN-30** — DI guard / fakes; extender harness, no bifurcar motor puro.

## Evidencia locked

`executor.rs` L1049–1135, L1269–1295; `hooks.rs` (pulse/record/check); `composition.rs` L62–90; `adapters/proc_tree.rs` L4–23; `adapters/event_sink.rs` L5–36; `sddia-process-guard` `config.rs` L18, `engine.rs` pulse/record/check, `stall.rs`; `agent_runtime.rs` L31 (`MIN_EXECUTION_TIMEOUT_SECS=2400`), PGID/wait AUT-230; `process_signals.rs`; baseline tip `b73042b9` en `fix/aut-233-process-guard-live-watchdog-proc`.

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este), `plan.md`.
