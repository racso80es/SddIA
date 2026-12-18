---



feature_name: aut-290-canal-1-async-lifecycle
created: "2026-12-18"
updated: "2026-12-18"
process: feature
purpose: Especificación técnica — Canal 1 Async: despacho no bloqueante + ciclo de vida status/resume/cancel por execution_id (AUT-290)
base: main
scope: >-
  execute-process --async con bootstrap atómico del índice (pid/pgid);
  harden atomic_write_json (lock+tmp único) y lookup .get(eid);
  sddia-qa execution-status fail-closed DA-2;
  execute-process --resume-execution / --cancel-execution;
  proyección F5 + vacunas Cerbero + KA-TOR-01
branch_name: feat/aut-290-canal-1-async-lifecycle
persist_ref: docs/features/aut-290-canal-1-async-lifecycle
tracker_ref: AUT-290
document_id: AUT-290
related:
  - AUT-230
  - AUT-268
  - AUT-279
  - AUT-254
refine_execution_id: "e811899e-48e3-4c0c-8c4d-c9a0bb4e31c8"
anchor_sha: "432a194e"
effort_est: M
value_class: CAPACIDAD
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
dedalo_verdict: ok
linear_url: "https://linear.app/oscar-perez/issue/AUT-290/feature-backend-ola-2-canal-1-async-ciclo-de-vida-de-ejecuciones-por"
execution_id: "180e9db9-e714-43ff-a02a-556c63f7f58a"
---
# Especificación técnica — aut-290-canal-1-async-lifecycle (`AUT-290`)

Laudos bloqueados: `L-ASYNC`…`L-NON-GOALS` (`clarify.md` / `objectives.md`). Esta spec fija superficie CLI, contratos JSON, touchpoints, oráculos y límites; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Índice activo | `.SddIA/state/active-executions.json` vía `ACTIVE_EXECUTIONS_REL`; shape `{version, executions{eid→entry}}` |
| Escritura frágil | `atomic_write_json` (`execution_registry.rs` ~L118–126): `path.with_extension("json.tmp")` → tmp fijo **sin** lock |
| Lookup Pointer | `lookup_active_execution` ~L194–202: `index.pointer("/executions/{eid}")` |
| Entry actual | `active_execution_entry` ~L252–267: `process_name`, `workspace_path`, `persist_ref`, `status`, `stop_after`, `updated_at` — **sin** `pid`/`pgid` |
| Detach legado | `cli_detach.rs`: `--detach` / allowlist / `SDDIA_CLI_DETACH`; `spawn_orphan` con `process_group(0)`; ack JSON con `pid` pero **sin** upsert fail-closed del índice antes del return |
| Hidratación | `hydrate_persist_ref_from_active_execution` + `resume_requested` (AUT-279) |
| Cancel POSIX | `process_signals::request_cooperative_cancel`; `kill_process_group` en `agent_runtime.rs` (`SIGTERM` → gracia → `SIGKILL` a `-pgid`) |
| Status RO | `sddia-qa runtime-concurrency-status --json [--execution-id]` + `collect_status` / `sanitize_value` (AUT-254); ID ausente → `entry: null` (**no** fail-closed Canal 1) |
| F5 | `qa_command_slugs()` / `qa_cli_flags_ssot()` en `capabilities_manifest.rs` |
| Ancla | SHA `432a194e`; rama `feat/aut-290-canal-1-async-lifecycle`; talla **M** |
| Colateral | AUT-268 no bloquea |

## 1. Superficie Canal 1 (decisión Dedalo / L-SURFACE)

Separación: **orquestación mutante** en `execute-process`; **lectura tipada fail-closed** en `sddia-qa`. El operador **no** lee `.SddIA/` a mano.

| Op | Binario | Invocación canónica |
|----|---------|---------------------|
| Async boot | `execute-process` | `--async --process <name> --inputs-file <path>` (o `--inputs '{…}'`) |
| Status | `sddia-qa` | `execution-status --json --execution-id <ID>` |
| Resume | `execute-process` | `--resume-execution --execution-id <ID>` (+ inputs mínimos si el contrato lo exige; hidrata `persist_ref`) |
| Cancel | `execute-process` | `--cancel-execution --execution-id <ID>` |

### 1.1 Relación con `--detach` (legado)

- `--detach` / allowlist / env `SDDIA_CLI_*` **permanecen**; no se borran en este PBI.
- Canal 1 Async es el flag **`--async`**: MUST cumplir L-REG-BOOT (índice con `pid`/`pgid` **antes** del return). Factorizar helper compartido con `cli_detach` (`spawn` + `process_group(0)`) está permitido; **prohibido** declarar AC-1 cerrado solo con el detach legado si no hace bootstrap del índice.
- Mutua exclusión operativa: si ambos `--async` y `--detach` aparecen, fail-closed con error explícito (o `--async` gana documentado en usage — preferencia: **fail-closed**).

### 1.2 Touchpoints de código (frontera estricta: `execute-process` + `sddia-qa`; `sddia-io` INTACTO)

**Invariante de frontera:** `0` cambios en `SddIA/sddia-io` (evita fan-out `38/41` crates y mantiene estable `ProcessExecutionStatusDto`). Sin nuevas dependencias externas en `Cargo.toml` (`execute-process` ya declara `libc = "0.2"`, `uuid`, `chrono`, `serde_json`, `tempfile`; `sddia-qa` ya depende de `execute-process`, `serde_json`, `uuid`, `chrono`, `tempfile`).

| Archivo / módulo | Estado hoy | Cambio propuesto |
|---|---|---|
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | `atomic_write_json` usa `.json.tmp` fijo sin lock; `lookup_active_execution` usa `index.pointer`; `active_execution_entry` omite `pid`/`pgid` | `validate_execution_id` (`[A-Za-z0-9_-]{1,64}`); `flock` exclusivo sobre `active-executions.lock` (22 B) envolviendo read-modify-write; tmp único `active-executions.<uuid>.tmp` (58 B) + `fsync` best-effort + `rename`; `lookup_active_execution` vía `.get("executions").and_then(Value::as_object).and_then(\|m\| m.get(eid))`; extender entry con `pid`/`pgid`/`async`/`cancelled_at`; `update_active_execution_fields` preservando metadatos previos |
| `SddIA/engine/execute-process/src/engine/cli_async.rs` (nuevo) + `src/engine/mod.rs` | No existe (`cli_detach.rs` no escribe índice ni soporta resume/cancel) | Despacho `--async` (`process_group(0)` + `async_inputs.json` en workspace para evitar race con purga del fichero efímero de entrada + upsert fail-closed antes de ACK), `--resume-execution` y `--cancel-execution` |
| `SddIA/engine/execute-process/src/engine/process_signals.rs` | `install_process_signal_handlers`, `request_cooperative_cancel`, `process_interrupted`, `take_interrupt_signum` | Exponer `terminate_process_group(pgid, grace) -> Result<SignalTerminationReport, String>` (guards `pgid > 1`, `pgid != own_pgid`, `SIGTERM` → poll cada 25 ms hasta `grace` → `SIGKILL` → confirmación `ESRCH`) |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | `kill_process_group(pid)` privado con `SIGTERM` + `sleep(500ms)` + `SIGKILL` | Reutilizar/delegar a `process_signals::terminate_process_group` sin alterar semántica AUT-230 |
| `SddIA/engine/execute-process/src/engine/executor.rs` | `flush_active` escribe sin `pid`/`pgid` | Preservar/inyectar `pid`/`pgid` del ejecutor en `flush_active` y respetar estado terminal `"cancelled"` |
| `SddIA/engine/execute-process/src/main.rs` | Flags `--process`, `--detach`, `--foreground`, `--inputs`, `--inputs-file` | Añadir `--async`, `--resume-execution`, `--cancel-execution`, `--execution-id <ID>`, `--grace-ms <MS>` (default `500`, rango `50..=30000`); exclusión mutua `--async` vs `--detach`/`--foreground`; JSON puro en `stdout`, diagnósticos/`[CONFIG]` en `stderr` |
| `SddIA/tools/sddia-qa/src/execution_status.rs` (nuevo) + `src/lib.rs` | No existe | Subcomando RO fail-closed `execution-status --json --execution-id <ID>` con esquema `sddia.qa.execution-status.output/1.0.0`, comprobación RO de liveness, flags `is_terminal`/`resumable`/`cancellable`, sanitización DA-2 y guardia `json_has_absolute_host_paths` |
| `SddIA/tools/sddia-qa/src/runtime_concurrency_status.rs` | `sanitize_value` privado; `--execution-id` retorna `entry: null` (AUT-254) | Elevar `sanitize_value` a `pub(crate)` para reuso; **0** cambios de comportamiento en `runtime-concurrency-status` |
| `SddIA/tools/sddia-qa/src/main.rs` | 44 subcomandos en `usage()` y `match cmd` | Registrar `execution-status` en `usage()` y `match cmd` |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | `qa_command_slugs()` (44), `QA_CLI_FLAG_TABLE`, `io_contracts: Vec::new()` en `qa_commands[]` | Añadir `"execution-status"` a `qa_command_slugs()` (45) y `F_EXECUTION_STATUS` a `QA_CLI_FLAG_TABLE`; añadir `qa_io_contracts_ssot(slug)` para poblar `qa_commands[].io_contracts` (`["sddia.qa.execution-status.output/1.0.0"]`) manteniendo `schema_version: "1.0.0"` |
| Tests `--lib` (`aut290_*`) | Ausentes | Vacunas en `TempDir`, 0 red, 0 mutación del repo real, `0` literales prohibidos por `gate-eda-unit-no-real-backend`, aserción `file_name.len() <= 128` B (`ecryptfs`) |

## 2. Contratos exactos (JSON, errores tipados, DA-2 y separación stdout/stderr)

### 2.0 Reglas transversales de contrato

- **Separación `stdout` / `stderr`:** `stdout` emite exclusivamente 1 documento JSON válido por invocación. `[CONFIG]`, trazas y `usage` van únicamente a `stderr`.
- **Validación de `execution_id`:** `1..=64` bytes ASCII `[A-Za-z0-9_-]`. Rechazo inmediato con `error_code: "INVALID_INPUT"` (`exitCode: 1`) ante vacío, `/`, `~`, `..`, espacios o longitud `> 64`.
- **Presupuesto `ecryptfs` (`<= 128` B por nombre de fichero):**
  - `active-executions.lock` = 22 B; `active-executions.<uuid_v4>.tmp` = 58 B; `phase_reports.<uuid_v4>.tmp` = 54 B; `async_inputs.json` = 17 B; `async.log` = 9 B.
- **Taxonomía cerrada de `error_code`:** `INVALID_INPUT` | `NOT_FOUND` | `ILLEGAL_STATE_TRANSITION` | `PROCESS_SIGNAL_FAILED` | `DA2_HOST_PATH_VIOLATION` | `STORE_ERROR` | `CONFLICT`.
- **Estados del ledger (`active-executions.json`):**
  - En curso / activos: `running`.
  - Pausados / reanudables: `awaiting_agents`, `interrupted`.
  - Terminales: `completed`, `cancelled`, `failed`, `blocked`.

### 2.1 Async boot (`execute-process --async`) — AC-1 / O1

Invocación: `SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --async --process <name> (--inputs '<json>' | --inputs-file <path>)`

Salida `stdout` (`OrchestratorEnvelope`, `exitCode: 0`):

```json
{
  "success": true,
  "status_code": 0,
  "data": {
    "schema_version": "1.0.0",
    "execution_id": "<id>",
    "async": true,
    "pid": 12345,
    "pgid": 12345,
    "process_name": "<name>",
    "status": "running",
    "persist_ref": "<rel-or-null>",
    "workspace_path": ".SddIA/workspaces/<name>/<id>",
    "log_path": ".SddIA/workspaces/<name>/<id>/async.log"
  },
  "execution_report": {
    "process_name": "<name>",
    "phases": [{"phase_name": "CLI async", "status": "executed", "handler": "cli-async"}]
  },
  "exitCode": 0
}
```

| Regla | Detalle |
|-------|---------|
| Orden fail-closed | 1) validar flags (exclusión `--async` vs `--detach`/`--foreground`), `load_process_def`, `domain_authority::assert_process_allowed` y `execution_id`; 2) crear workspace relativo y persistir copia `async_inputs.json` (inmune a purga inmediata del fichero efímero `--inputs-file` por el invocador); 3) spawnear hijo con `--foreground`, `--inputs-file <ws_rel>/async_inputs.json`, `process_group(0)` (`pgid == pid`), `stdout/stderr -> async.log`; 4) **upsert fail-closed** en `.SddIA/state/active-executions.json` bajo lock exclusivo; 5) verificar DA-2 (`0` rutas absolutas de host) y emitir ACK con `exitCode: 0`. |
| Fallo en bootstrap | Si falla el upsert o DA-2 → `terminate_process_group(pgid, 500ms)` best-effort y retornar `success: false`, `error_code: "STORE_ERROR"|"DA2_HOST_PATH_VIOLATION"`, `exitCode: 1`. |
| Relación con `--detach` | `--detach` legado permanece operativo sin cambios destructivos, pero **no** sustituye `--async` ni cierra AC-1. |

### 2.2 `sddia-qa execution-status` — AC-2 / O2 / L-STATUS

Invocación: `sddia-qa execution-status --json --execution-id <ID>`

Salida éxito (`exitCode: 0`):

```json
{
  "schema_version": "1.0.0",
  "success": true,
  "execution_id": "<ID>",
  "entry": {
    "process_name": "<name>",
    "workspace_path": ".SddIA/workspaces/<name>/<ID>",
    "persist_ref": "<rel-or-null>",
    "status": "running|awaiting_agents|interrupted|completed|cancelled|failed|blocked",
    "stop_after": [],
    "pid": 12345,
    "pgid": 12345,
    "updated_at": "<ts>"
  },
  "lifecycle": {
    "process_alive": true,
    "is_terminal": false,
    "resumable": false,
    "cancellable": true
  },
  "output_schema": { "$id": "sddia.qa.execution-status.output/1.0.0" }
}
```

Salida error fail-closed (`exitCode: 1`):

```json
{
  "schema_version": "1.0.0",
  "success": false,
  "execution_id": "<ID-or-null>",
  "error_code": "INVALID_INPUT|NOT_FOUND|DA2_HOST_PATH_VIOLATION|STORE_ERROR",
  "message": "<diagnóstico sin rutas absolutas de host>",
  "output_schema": { "$id": "sddia.qa.execution-status.output/1.0.0" }
}
```

- `runtime-concurrency-status --json --execution-id <ID>` (AUT-254) conserva intacta su semántica `entry: null`.

### 2.3 `execute-process --resume-execution` — AC-3 / O3 / L-RESUME

Invocación: `SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --resume-execution --execution-id <ID> [--inputs '<json>' | --inputs-file <path>] [--async]`

| Regla | Detalle |
|-------|---------|
| Validación / Lookup | `INVALID_INPUT` si `--execution-id` ausente o inválido; `NOT_FOUND` si no existe en `active-executions.json` (`exitCode: 1`). |
| Gate de estado | Reanudable **únicamente** si `status ∈ {"awaiting_agents", "interrupted"}`. Cualquier otro estado (`running`, `completed`, `cancelled`, `failed`, `blocked`) retorna `success: false`, `error_code: "ILLEGAL_STATE_TRANSITION"`, `data.current_status`, `exitCode: 1`. |
| Hidratación | Carga base de `async_inputs.json` (si existe en `workspace_path` relativo) + merge con `--inputs`/`--inputs-file` opcionales + inyección `resume: true` y `execution_id: <ID>` + `hydrate_persist_ref_from_active_execution` (AUT-279). |
| Ejecución | Reentra `run_process` (o `cli_async` si el invocador añade `--async`) con `process_name` leído del ledger; `0` lecturas manuales de `.SddIA/` por el operador. |

### 2.4 `execute-process --cancel-execution` — AC-4 / O4 / L-CANCEL

Invocación: `SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --cancel-execution --execution-id <ID> [--grace-ms <50..30000>]`

Salida éxito (`exitCode: 0`):

```json
{
  "success": true,
  "status_code": 0,
  "data": {
    "schema_version": "1.0.0",
    "execution_id": "<ID>",
    "previous_status": "running",
    "status": "cancelled",
    "already_cancelled": false,
    "pgid": 12345,
    "process_was_alive": true,
    "signal_sent": "SIGTERM",
    "escalated_sigkill": false,
    "updated_at": "<ts>"
  },
  "exitCode": 0
}
```

| Estado previo | Comportamiento exacto |
|---|---|
| `cancelled` | **Idempotente (`exitCode: 0`):** `already_cancelled: true`, `signal_sent: null`, `escalated_sigkill: false`, sin reenviar señales ni reescribir innecesariamente. |
| `completed` \| `failed` \| `blocked` | **Fail-closed (`exitCode: 1`):** `error_code: "ILLEGAL_STATE_TRANSITION"`, `data.current_status`, `0` señales enviadas. |
| `running` \| `awaiting_agents` \| `interrupted` | Si `pgid > 1` (y `!= own_pgid`) y el grupo sigue vivo (verificado con `kill(-pgid, 0)` + guarda `/proc/<pid>` en Linux contra reutilización de PID): `SIGTERM` a `-pgid` → poll cada 25 ms hasta `grace_ms` (default 500 ms) → si sigue vivo `SIGKILL` a `-pgid` → confirmación `ESRCH`. Si el proceso ya había terminado (`ESRCH` o estado pausado sin proceso activo): `process_was_alive: false`, `signal_sent: null`. En ambos casos actualiza atómicamente el ledger a `status: "cancelled"` con `updated_at` fresco. |
| No-Unix | Fail-closed (`error_code: "PROCESS_SIGNAL_FAILED"`, `exitCode: 1`) cuando haya proceso activo sin soporte de grupo de procesos POSIX. |

### 2.5 Concurrencia del índice — AC-5 / O5 / L-LOCK / L-LOOKUP

| Cambio | Contrato |
|--------|----------|
| Lock exclusivo | `libc::flock(fd, libc::LOCK_EX)` sobre `.SddIA/state/active-executions.lock` (22 B `<= 128` B) envolviendo **toda** la sección crítica `load -> mutate -> atomic_write_json` en `upsert_active_execution` y `update_active_execution_fields`. |
| Temporal único | `<stem>.<uuid_v4>.tmp` en el mismo directorio (`<= 58` B `<= 128` B); **prohibido** `active-executions.json.tmp` fijo; limpieza best-effort en ruta de error. |
| Rename atómico | `write_all` + `sync_all` best-effort + `fs::rename(&tmp, path)` dentro del lock. |
| Lookup seguro | `validate_execution_id(eid)` + acceso directo `index.get("executions").and_then(Value::as_object).and_then(\|m\| m.get(eid)).cloned()` — **sin** `index.pointer(...)`. |

### 2.6 Manifiesto F5 — AC-6 / O6 / L-F5

| Artefacto | Requisitos |
|-----------|------------|
| `qa_command_slugs()` | Añadir `"execution-status"` en orden alfabético (`44` → `45` slugs). |
| `QA_CLI_FLAG_TABLE` (`qa_cli_flags_ssot`) | `("execution-status", F_EXECUTION_STATUS)` con `fl("--json", false, true, None)` y `fl("--execution-id", true, true, Some("ID"))`. |
| `qa_commands[].io_contracts` | Helper `qa_io_contracts_ssot(slug)` poblando `["sddia.qa.execution-status.output/1.0.0"]` para `execution-status` sin romper `schema_version: "1.0.0"` ni `aut272_cli_flags_parity_with_slugs`. |
| `execute-process` | Documentar `--async`, `--resume-execution`, `--cancel-execution`, `--execution-id`, `--grace-ms` en `usage` y en `SddIA/engine/execute-process/execute-process.md` si procede (verificando `audit-eda-coverage --scan --json`). |

## 2.7 Secuencia obligatoria de compilación, sellado y tests para Tekton

1. **Verificación estática separada de `--release`:**
   `cargo clippy --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa --all-targets -- -D warnings`
2. **Compilación selectiva `--release` (PROHIBIDO `--workspace`):**
   `CARGO_TARGET_DIR=$PWD/SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa`
3. **Resellado obligatorio de AMBAS cápsulas ANTES de `--lib` en paralelo:**
   `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/execute-process --seal-capsules --inputs '{"names":["execute-process","sddia-qa"],"write_genome":false,"write_witness":true}'`
4. **Tests unitarios `--lib` y puertas QA:**
   - `sddia-qa run-cargo-test --json -- -p execute-process --lib aut290_`
   - `sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut290_`
   - `sddia-qa gate-eda-unit-no-real-backend --json` (0 literales prohibidos de store real en `#[cfg(test)]`)
   - `sddia-qa verify-compiled-capsules --json` (`KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`)
   - `sddia-qa capabilities-manifest --json` (confirmar `45/45` `qa_commands[].cli_flags` + `execution-status` con `io_contracts`)
   - Aserción explícita `file_name.len() <= 128` B (`ecryptfs` `143` B) en todo test que cree ficheros de runtime/lock/tmp/telemetría.

## 3. Algoritmos (pseudocódigo Ola 1)

### 3.1 `--async`

```text
eid ← inputs.execution_id.trim() o Uuid::new_v4()
child ← spawn(self_exe, args_sin_--async, env FOREGROUND=1, process_group(0))
pid ← child.id(); pgid ← pid  # líder
entry ← { pid, pgid, status: "running", process_name, persist_ref, workspace_path_rel, updated_at, … }
upsert_active_execution(repo, eid, entry)?   # fail-closed
emit_ack({ execution_id: eid, async: true, pid, pgid, … }); exit 0
```

### 3.2 `atomic_write_json` endurecido

```text
lock ← exclusive_lock(path.with_extension("json.lock"))
tmp ← unique_tmp_beside(path)
write(tmp, pretty_json); fsync_best_effort(tmp)
rename(tmp, path)
release(lock)
```

### 3.3 Cancel

```text
entry ← lookup.get(eid)? else fail-closed
pgid ← entry.pgid as u32
kill(-pgid, SIGTERM); sleep(grace); if alive { kill(-pgid, SIGKILL) }
upsert status=cancelled (+ campos existentes preservados)
```

## 4. Criterios de aceptación ↔ oráculos mecánicos (KZ-PRM-01)

| AC | Oráculo mecánico | Expectativa verde |
|----|------------------|-------------------|
| **AC-1** | Test `--lib` `aut290_async_boot_*` (TempDir): mock/spawn controlado o helper inyectable; assert orden upsert→ack; JSON con `execution_id`/pid/pgid | entry en índice antes del return simulado; `exit_code==0` |
| **AC-2** | `aut290_execution_status_*` + invocación `execution-status --json --execution-id` | éxito sanitizado; ID ausente → `rc≠0`; 0 abs host |
| **AC-3** | `aut290_resume_*` | solo `awaiting_agents`/`interrupted`; hidrata `persist_ref`; otros estados fail-closed |
| **AC-4** | `aut290_cancel_*` (Unix) | cadena señales al `-pgid`; ledger `cancelled`; sin hijos del grupo |
| **AC-5** | `aut290_registry_concurrency_*` | N writers concurrentes; JSON válido; 0 pérdida de claves; 0 colisión en tmp fijo |
| **AC-6** | `aut290_manifest_*` + `capabilities-manifest --json` | slug/flags/`io_contracts` presentes |
| **AC-7** | `sddia-qa run-cargo-test -- -p execute-process --lib aut290_` (+ `-p sddia-qa --lib aut290_`); `verify-compiled-capsules --json` | Cerbero verde; KA-TOR-01: `binary_count == crate_count`, `stale_count:0`, `missing_count:0`, `success:true` |

**Ola 0:** capturar `oracle-red.log` bajo `persist_ref` demostrando ausencia/rojo de `aut290_*` y de `execution-status` **antes** de mutar genoma productivo.

## 5. Fuera de alcance (L-NON-GOALS)

- HTTP/SSE, `kalma2-bridge`, UI.
- Refactor amplio de `sddia-io::ProcessExecutionStatusDto`.
- Eliminar `--detach` legado.
- Semillas Kaizen bajo `docs/todos/`.
- AUT-268 (preservación `blocked`) salvo que un test demuestre necesidad mínima.

## 6. Ley de ejecución

- Git solo `skill:git-manager`.
- Persistencia piloto solo MCP `sddia-workspace-server`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo primero (`KZ-PRM-01`); baseline hermético Ola 0 (`KZ-PRM-03`) en `execution.md` por Tekton.
- Verdad objetiva: sin corrida autorizada → no inventar APTO.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla M); handoff a Tekton vía `plan.md`.
