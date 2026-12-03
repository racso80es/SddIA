---
feature_name: aut-158-sddia-process-guard
created: "2026-12-02"
process: feature
purpose: Blueprint mecanizable — latido, watchdog de silencio y Process_Fractured en Core (sddia-process-guard + contratos)
base: main
scope: heartbeat.json + ExecutionGuardPort + Process_Heartbeat/Process_Fractured; DI MAN-30; resume AUT-154
branch_name: feat/aut-158-sddia-process-guard
persist_ref: docs/features/aut-158-sddia-process-guard
tracker_ref: AUT-158
document_id: PBI-CORE-HEARTBEAT-WATCHDOG
related:
  - AUT-154
  - MAN-30
execution_id: "dbb9dd9d-ce26-4cd7-aa48-774c534ced2f"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-158-sddia-process-guard (`AUT-158`)

Laudos bloqueados: `L-HEARTBEAT`..`L-SCOPE` (`clarify.md`). Esta spec fija nombres, firmas, layouts, buses y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Kill por wall-clock es la política operativa actual | `SddIA/engine/execute-process/src/engine/agent_runtime.rs` — `DEFAULT_TIMEOUT_SECS`/`MIN_EXECUTION_TIMEOUT_SECS`, `wait_child_with_timeout`, `kill_process_group`, `PROVIDER_TIMEOUT` |
| Paridad timeout Rust↔Python (AUT-154) | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` + `docs/fixes/aut-154-timeout-resume-deadlock/` |
| Checkpoint de `resume` = workspace + write-ahead | `.SddIA/workspaces/{process}/{execution_id}/phase_reports.json`; `execution_registry.rs` (`persist_phase_reports_atomic`, `do_resume`); **sin** tipo `checkpoint_ref` tipado hoy |
| `ProcessHeartbeat` / `ProcessFractured` / `heartbeat.json` / `ExecutionGuardPort` / `sddia-process-guard` **inexistentes** | Grep genoma `SddIA/` vacío |
| Telemetría/fractura de otro dominio (no sustituyen) | `Daemon_Heartbeat` (`events/telemetry/`); `System_Fracture_Detected` (`events/domain/`) — Kintsugi distinto de corte por silencio |
| Contratos tipados hoy | `SddIA/contracts/*.schema.json` (envelope, agent, cycle.*, evolution) — sin `Process_*` |
| Puertos Core | `sddia-core/src/ports/` = `event_manager` + `cycle_artifact_store` |
| Modelo DI a copiar | `sw-cycle-persist` (`ArtifactFsPort`/`FakeArtifactFs`); `AgentRuntimePort` en `agent_runtime.rs`; composition en adapters de `execute-process` |
| Alta crate bajo `engine/` | Glob `engine/*` en `SddIA/Cargo.toml` → `SddIA/engine/sddia-process-guard/` entra solo |

## 1. Contratos y eventos (`AC-EVENTS` / `L-HEARTBEAT` / `L-FRACTURE`)

### 1.1 DTOs en `SddIA/contracts/`

| schema id | SemVer | Fichero | DTO Rust (paridad) |
|-----------|--------|---------|--------------------|
| `sddia.process.heartbeat` | `1.0.0` | `sddia.process.heartbeat.schema.json` | `ProcessHeartbeat` |
| `sddia.process.fractured` | `1.0.0` | `sddia.process.fractured.schema.json` | `ProcessFractured` |

Registro (paridad MAN-57 / `contracts-contract.md`):

1. Structs emitibles en catálogo (`ola0_schema_catalog` + brazo `emit_*` en `verify_contracts_parity`).
2. Ficheros canónicos bajo `directories.contracts`.
3. Fila en `SddIA/contracts/contracts-contract.md`.
4. Gate: `sddia-qa verify-contracts-parity --json` → `ok: true`.

#### `ProcessHeartbeat` — campos mínimos (cerrados)

| Campo | Tipo lógico | Notas |
|-------|-------------|-------|
| `execution_id` | string | UUID de ejecución |
| `process_name` | string | Nombre canónico de proceso |
| `phase` | string | Fase activa |
| `substep` | string \| null | Subpaso / actividad |
| `status` | enum cerrado | p. ej. `running` \| `pulsing` \| `idle_io` (SemVer-estable; documentar en schema) |
| `last_activity_at` | string RFC3339 | Reloj de wall vía `ClockPort::now_utc` |
| `active_children_pids` | array\<u32\> | Árbol de hijos observados |
| `io_bytes_delta` | u64 | Delta acumulado stdout+stderr desde último pulse relevante |

#### `ProcessFractured` — campos mínimos (cerrados)

| Campo | Tipo lógico | Notas |
|-------|-------------|-------|
| `fracture_kind` | enum | `process_stalled` \| `loop_detected` \| `hard_cap_exceeded` |
| `execution_id` | string | |
| `process_name` | string | |
| `phase` | string | Última fase conocida |
| `last_heartbeat_at` | string RFC3339 | |
| `resumable` | bool | **siempre `true`** en este PBI (`L-RESUME`) |
| `checkpoint_ref` | string opaco | Ref al workspace/write-ahead (`…/workspaces/<process>/<execution_id>/` o id de registro); **no** destruir el path |
| `tail_output` | string | Últimos bytes de stdout/stderr (techo documentado en schema, p. ej. 4 KiB) |

### 1.2 Entidades EDA (Markdown + índice)

| event_type | Familia / bus | Path definición |
|------------|---------------|-----------------|
| `Process_Heartbeat` | `telemetry` → `eda://telemetry/` | `SddIA/events/telemetry/process-heartbeat.md` |
| `Process_Fractured` | `domain` → `eda://domain/` | `SddIA/events/domain/process-fractured.md` |

Reglas:

- `Process_Heartbeat` **no** viaja por bus de dominio.
- Emisión solo vía `GuardEventSinkPort` (adaptador en composition root de `execute-process`); el núcleo del guard **no** depende del cliente EDA ni de `redb`.
- Alta EDA: `entity-manager` → `emit-domain-mutation` (evitar huérfanas; SSOT `eda-coverage.json`).
- `Process_Fractured` es **distinto** de `System_Fracture_Detected` (Kintsugi). Este PBI no obliga fan-out Kintsugi; si se añade suscripción, es opt-in documentado fuera del núcleo del guard.

### 1.3 Artefacto local `heartbeat.json`

| Pieza | Valor |
|-------|-------|
| Path | `.SddIA/workspaces/<proceso>/<execution_id>/heartbeat.json` |
| Escritura | Atómica (temp + rename) vía `HeartbeatStorePort` |
| Contenido | Proyección serializable de `ProcessHeartbeat` (mismos campos) |
| Consumidores | SSE (`sddia-api-gateway` / Kalma2) y CLI — **solo lectura**; este PBI no implementa el gateway |

## 2. Crate `sddia-process-guard` (`AC-DI` / `L-DI` / `L-PORTS` / MAN-30)

### 2.1 Ubicación y registro

| Pieza | Valor |
|-------|-------|
| Path | `SddIA/engine/sddia-process-guard/` |
| Package | `sddia-process-guard` |
| Edition | `2021` |
| Workspace | Cubierto por glob `engine/*`; añadir a `default-members` si el CI lo exige para tests aislados |
| Deps de decisión | `serde`/`serde_json` + contratos tipados; **cero** `std::fs` / `std::process` / cliente EDA / `redb` / `SystemTime` / `Instant` en lógica de decisión |

Layout:

```text
SddIA/engine/sddia-process-guard/
  Cargo.toml
  src/
    lib.rs
    config.rs              # SilenceThreshold, HardCap, HeartbeatInterval
    types.rs               # reexport / newtypes alineados a ProcessHeartbeat|Fractured
    ports/
      mod.rs
      clock.rs             # ClockPort
      process_tree.rs      # ProcessTreeProbePort
      heartbeat_store.rs   # HeartbeatStorePort
      event_sink.rs        # GuardEventSinkPort
      execution_guard.rs   # ExecutionGuardPort (entrada)
    guard/
      mod.rs
      engine.rs            # decisión pulse/check_fracture
      stall.rs
      hard_cap.rs
    testing/
      mod.rs
      fake_clock.rs        # FakeClock
      fake_tree_probe.rs
      fake_heartbeat_store.rs
      fake_event_sink.rs
```

### 2.2 Configuración (umbrales)

| Parámetro | Default | Fuente |
|-----------|---------|--------|
| Umbral de silencio | **300 s** | config/`SDDIA_SILENCE_THRESHOLD_SECS` (nombre exacto fijado en implementación; documentar en `implementation.md`) |
| Intervalo telemetría forzada | **30 s** | constante de guard (pulse periódico aunque no haya IO/fase) |
| Hard cap emergencia | **14400 s** | `SDDIA_HARD_CAP_SECS` |

Política: **prohibido** timeout de pared fijo como política operativa principal (`L-HARDCAP` / fuera de alcance). El hard cap es el único techo wall-clock de emergencia del guard.

### 2.3 Puertos DI

```rust
pub trait ClockPort: Send + Sync {
    fn now_utc(&self) -> String;          // RFC3339
    fn monotonic_secs(&self) -> u64;      // monótono para silencio/hard cap
}

pub trait ProcessTreeProbePort: Send + Sync {
    fn list_active_children(&self) -> Vec<u32>;
    fn tree_is_alive(&self, pids: &[u32]) -> bool;
    fn tree_is_inert(&self, pids: &[u32]) -> bool; // sin CPU/IO relevante
    fn io_bytes_total(&self, pids: &[u32]) -> u64;
}

pub trait HeartbeatStorePort: Send + Sync {
    fn write_atomic(&self, heartbeat: &ProcessHeartbeat) -> Result<(), GuardStoreError>;
    fn read(&self) -> Result<Option<ProcessHeartbeat>, GuardStoreError>;
}

pub trait GuardEventSinkPort: Send + Sync {
    fn emit_heartbeat(&self, event: &ProcessHeartbeat) -> Result<(), GuardSinkError>;
    fn emit_fractured(&self, event: &ProcessFractured) -> Result<(), GuardSinkError>;
}

pub trait ExecutionGuardPort: Send + Sync {
    fn pulse(&mut self, input: PulseInput) -> Result<PulseOutcome, GuardError>;
    fn check_fracture(&mut self) -> Result<Option<ProcessFractured>, GuardError>;
}
```

`PulseInput` (mínimo): `execution_id`, `process_name`, `phase`, `substep`, señal de actividad (`phase_changed` \| `io_observed` \| `periodic`), opcional `tail_hint`.

`FakeClock`: avanza con `advance_secs(n)` para tests deterministas (suite &lt; 1 ms/test en núcleo).

**Composition root:** el núcleo construye el guard con inyección explícita (cero singletons). `execute-process` instancia adapters productivos (`SystemClock`, probe `/proc` o equivalente, FS atómico, sink EDA) y pasa `Box<dyn ExecutionGuardPort>` (o genérico) al motor de fases / agent-runtime.

### 2.4 Semántica de decisión

| Disparo `pulse` | Efecto |
|-----------------|--------|
| Cambio de fase | Renueva actividad; escribe `heartbeat.json`; emite `Process_Heartbeat` |
| Actividad stdout/stderr de subprocesos | Idem (actualiza `io_bytes_delta`, PIDs) |
| Cada 30 s (monotónico) | Emite/escribe aunque no haya IO (visibilidad viva) |

| `check_fracture` | Condición | `fracture_kind` |
|------------------|-----------|-----------------|
| Silencio ≥ umbral **y** árbol inerte (o sin hijos vivos con actividad) | `process_stalled` |
| Hard cap monotónico desde inicio de ejecución | `hard_cap_exceeded` |
| Heurística de bucle (si se implementa en este PBI: señal explícita del motor; si no hay oráculo listo, dejar stub documentado **sin** emitir en Ola 1 productiva) | `loop_detected` |

Antes de `process_stalled`: **obligatorio** consultar `ProcessTreeProbePort` (vivo + CPU/IO). Silencio solo con árbol activo/consumiendo → **no** fracturar; renovar observación.

Al emitir `Process_Fractured`:

- `resumable: true`
- `checkpoint_ref` apuntando al workspace/registro existente
- **Prohibido** borrar workspace, `phase_reports.json` o entradas de resume (`L-RESUME` / AUT-154)
- El corte detiene la ejecución en curso de forma ordenada (señal al runtime); no `rm -rf` del persist local de la ejecución

## 3. Integración en `execute-process` (`AC-RENEW` / `AC-STALL` / `AC-RESUME` / MAN-30)

### 3.1 Frontera MAN-30

| Permitido en `execute-process/src/` | Prohibido en `execute-process/src/` |
|-------------------------------------|-------------------------------------|
| Instanciar adapters + pasar `ExecutionGuardPort` | Lógica de umbrales/silencio/árbol/hard cap |
| Llamar `pulse()` en cambio de fase / IO hooks / tick | Embebido `SystemTime`/`Instant` para política de stall |
| Reaccionar a `Some(ProcessFractured)` (abort ordenado, envelope) | `std::fs` write de `heartbeat.json` fuera del adapter |
| Tests de cableado / integración del puerto | Dependencia directa a cliente EDA/`redb` en decision path |

La política de **timeout de pared del agent-runtime** deja de ser la defensa primaria frente a colgados: se conserva como legado degradable solo donde el hard cap / guard aún no cubra el camino; documentar migración en `implementation.md`. Fuera de alcance: redesarrollar Kalma2/gateway SSE.

### 3.2 Puntos de enganche (mínimos)

1. **Inicio de ejecución** — crear guard con config + path de workspace de la `execution_id`.
2. **Motor de fases** (`executor.rs` / phase transitions) — `pulse(phase_changed)`.
3. **Subprocesos / agent-runtime** — en activity de pipes o tick 30 s: `pulse(io_observed|periodic)`; periódicamente `check_fracture()`.
4. **Fractura** — construir envelope de fallo tipado; preservar registry/workspace; incluir `checkpoint_ref` en salida si aplica.

### 3.3 Compatibilidad `resume` (AUT-154)

| Invariante | Verificación |
|------------|--------------|
| Tras `Process_Fractured`, existe `phase_reports.json` / workspace | Test integración: filesystem del workspace intacto |
| `resume=true` + misma `execution_id` puede reentrar | Reusa camino `do_resume` existente; guard no borra write-ahead |
| `resumable` siempre true en payload de este feature | Assert en unit del guard + schema |

## 4. Oráculos mecánicos (Ola 0 — rojo antes de producto)

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| AC-RENEW | Latido se renueva en tarea larga (&gt; umbral) con actividad | `cargo test -p sddia-process-guard` (FakeClock + IO pulses) **y** test integración `-p execute-process` que ejercita `pulse` sin fractura |
| AC-STALL | Colgado → `process_stalled` por silencio (no wall largo) | Unit: FakeClock avanza ≥300 s + árbol inerte → `fracture_kind=process_stalled`; integración con hijo zombie/inerte simulado vía fake probe |
| AC-EVENTS | Heartbeat→telemetry; Fractured→domain; payload mínimo | Tests del sink fake (captura envelopes) + defs `events/telemetry/process-heartbeat.md` / `events/domain/process-fractured.md` + `verify-contracts-parity` |
| AC-RESUME | Fractura no destruye workspace/checkpoint | Test: tras `check_fracture` OK, `HeartbeatStore`/`phase_reports` siguen legibles; assert `resumable==true` + `checkpoint_ref` no vacío |
| AC-DI | Lógica en crate + puertos; sin SO/reloj/bus embebidos en decision path de `execute-process` | `cargo test -p sddia-process-guard`; gate ripgrep/`sddia-qa` que falle si `execute-process/src/` contiene implementación de umbral/stall/`SystemTime` para guard (allowlist solo adapters) |

Captura en rojo previa a materialización productiva: `docs/features/aut-158-sddia-process-guard/oracle-red.log` (`KZ-PRM-01`).

## 5. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`.

## 6. Fuera de alcance (reafirmado)

- Timeouts de pared fijos como política operativa principal.
- Acoplamiento a dominio de producto, Git o runtimes fuera del Core.
- Cliente EDA / `redb` / `std::fs` / `std::process` / `SystemTime` / `Instant` en el núcleo de decisión de `sddia-process-guard`.
- Implementación de UI SSE en `sddia-api-gateway` / Kalma2 (solo contrato consumible).
- Semillas bajo `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Sustituir o fusionar `System_Fracture_Detected` / Kintsugi.
