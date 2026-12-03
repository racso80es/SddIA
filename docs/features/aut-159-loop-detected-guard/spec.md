---
feature_name: aut-159-loop-detected-guard
created: "2026-12-03"
process: feature
purpose: Blueprint mecanizable — huella LoopFingerprint, StateDigestPort y corte loop_detected (sddia-process-guard + contratos)
base: main
scope: LoopFingerprint + record_step/check_fracture + StateDigestPort + Process_Fractured loop_detected; DI MAN-30; resume AUT-154; crate AUT-158
branch_name: feat/aut-159-loop-detected-guard
persist_ref: docs/features/aut-159-loop-detected-guard
tracker_ref: AUT-159
document_id: PBI-CORE-LOOP-GUARD
depends_on:
  - AUT-158
related:
  - AUT-154
  - MAN-30
execution_id: "624a5adc-5c9e-453a-8a8c-63e0d659fdf4"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-159-loop-detected-guard (`AUT-159`)

Laudos bloqueados: `L-FINGERPRINT`..`L-SCOPE` (`clarify.md`). Esta spec fija nombres, firmas, layouts, buses y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Crate `sddia-process-guard` existe (AUT-158) | `SddIA/engine/sddia-process-guard/` — `ExecutionGuardEngine`, `pulse`/`check_fracture`, stall/hard_cap |
| `ExecutionGuardPort` = `pulse` + `check_fracture` (sin `record_step`) | `…/ports/execution_guard.rs` |
| `GuardEventSinkPort` reutilizable | `…/ports/event_sink.rs` — `emit_heartbeat` / `emit_fractured` |
| `StateDigestPort` / `LoopFingerprint` / lógica de bucle **inexistentes** | No hay `state_digest.rs` ni `guard/loop.rs`; `GuardConfig` sin `N` ni presupuesto de iteraciones |
| `FractureKindDto::LoopDetected` ya tipado; **nunca emitido** | `sddia-io/src/process_guard_contracts.rs` + schema enum; motor solo emite `ProcessStalled` / `HardCapExceeded` |
| `ProcessFracturedDto` sin secuencia de huellas | Schema `sddia.process.fractured` 1.0.0 — campos cerrados sin `repeated_fingerprints` |
| Evento dominio ya registrado | `SddIA/events/domain/process-fractured.md` → `eda://domain/` |
| Wiring MAN-30 en `execute-process` | `engine/execution_guard/` — composition + hooks `pulse_*` / `check_fracture`; adapters clock/FS/probe/sink; **sin** digest adapter |
| Latidos ≠ progreso | `pulse` renueva actividad/stall; no registra huella de paso; debe **no** reiniciar ventana de bucle |
| Resume / checkpoint (AUT-154) | `checkpoint_ref` opaco al workspace; fractura `resumable: true`; no destruir `phase_reports.json` |
| Modelo DI a extender | Mismos fakes AUT-158 (`FakeClock`, `FakeEventSink`, …) + nuevo `FakeStateDigest` |

## 1. Contratos (`AC-EVENTS` / `AC-DI` / `L-FINGERPRINT` / `L-FRACTURE`)

### 1.1 DTO nuevo — `LoopFingerprint`

| schema id | SemVer | Fichero | DTO Rust |
|-----------|--------|---------|----------|
| `sddia.process.loop-fingerprint` | `1.0.0` | `sddia.process.loop-fingerprint.schema.json` | `LoopFingerprintDto` |

Campos **cerrados** (tupla de laudo `L-FINGERPRINT`):

| Campo | Tipo lógico | Notas |
|-------|-------------|-------|
| `phase` | string | Fase activa del proceso |
| `action_id` | string | Identificador de acción/paso |
| `exit_code` | i32 | Código de salida del paso (0 = ok) |
| `error_fingerprint` | string | Hash/opaco del error o `""` si no hay error |
| `workspace_state_digest` | string | Digest hex/opaco del estado de workspace |

Igualdad: **byte-a-byte** de los cinco campos (comparación `PartialEq` del DTO). Latidos **no** forman parte de la tupla.

Registro MAN-57 / `contracts-contract.md`:

1. Struct emitible / catálogo (`process_schema_catalog` o catálogo dedicado) + brazo paridad.
2. Fichero canónico bajo `SddIA/contracts/`.
3. Fila en `contracts-contract.md`.
4. Gate: `sddia-qa verify-contracts-parity --json` → `ok: true`.

Ubicación Rust tipada: `SddIA/sddia-io/src/process_guard_contracts.rs` (misma familia AUT-158) **o** módulo hermano reexportado; cero duplicar DTO solo en el crate guard.

### 1.2 Extensión `ProcessFractured` — SemVer `1.1.0`

Additive (campo opcional; `additionalProperties: false` se mantiene):

| Campo | Tipo | Requerido | Notas |
|-------|------|-----------|-------|
| `repeated_fingerprints` | array\<`LoopFingerprintDto`\> | **no** (opcional) | Secuencia de huellas de la ventana que disparó el corte; **obligatorio en runtime** cuando `fracture_kind == loop_detected` |

Reglas:

- `fracture_kind: "loop_detected"` ya está en el enum 1.0.0 — **no** reabrir el enum.
- `resumable: true` + `checkpoint_ref` no vacío (AUT-154 / `L-RESUME`).
- Para `process_stalled` / `hard_cap_exceeded`, `repeated_fingerprints` se omite o va vacío.
- Actualizar `process-fractured.md` (OPTIONAL + invariante loop) y fila SemVer en `contracts-contract.md`.
- Emisión solo vía `GuardEventSinkPort::emit_fractured` → bus `eda://domain/` (sin dependencia EDA en el núcleo).

## 2. Crate `sddia-process-guard` (`AC-LOOP` / `AC-NOFIRE` / `AC-DI` / MAN-30)

### 2.1 Extensiones de layout (sobre AUT-158)

```text
SddIA/engine/sddia-process-guard/
  src/
    config.rs                 # + loop_repeat_threshold (N), max_iters_without_phase_transition
    ports/
      state_digest.rs         # NUEVO StateDigestPort
      execution_guard.rs      # + record_step / StepInput / StepOutcome
      event_sink.rs           # sin cambio de firma (reuso)
    guard/
      loop_detect.rs          # NUEVO ventana + regla de corte
      engine.rs               # integra record_step + check_fracture loop
    testing/
      fake_state_digest.rs    # NUEVO
```

**Prohibido** en lógica de decisión: `std::fs`, `std::process`, cliente EDA, `redb`, `SystemTime`/`Instant`, acoplamiento Git.

### 2.2 Configuración

| Parámetro | Default | Fuente |
|-----------|---------|--------|
| `loop_repeat_threshold` (**N**) | **3** | `GuardConfig` + env `SDDIA_LOOP_REPEAT_THRESHOLD` (lectura **solo** en composition root de `execute-process`) |
| `max_iters_without_phase_transition` | configurable (default documentado en `implementation.md`; p. ej. **50**) | idem `SDDIA_MAX_ITERS_WITHOUT_PHASE` |

### 2.3 Puertos

#### Entrada — extensión `ExecutionGuardPort`

Conservar `pulse` / `check_fracture` (AUT-158). Añadir:

```rust
pub trait ExecutionGuardPort: Send {
    fn pulse(&mut self, input: PulseInput) -> Result<PulseOutcome, GuardError>;
    fn record_step(&mut self, input: StepInput) -> Result<StepOutcome, GuardError>;
    fn check_fracture(&mut self) -> Result<Option<ProcessFracturedDto>, GuardError>;
}

pub struct StepInput {
    pub phase: String,
    pub action_id: String,
    pub exit_code: i32,
    pub error_fingerprint: String,
    pub tail_hint: Option<String>,
    /// Digest opcional precalculado por codex (p. ej. git_tree_sha). Si `Some`, el motor
    /// lo usa como `workspace_state_digest` sin llamar al puerto base en ese paso.
    pub injected_workspace_digest: Option<String>,
}

pub struct StepOutcome {
    pub fingerprint: LoopFingerprintDto,
    pub streak: u32,
    pub loop_fracture_pending: bool,
}
```

`execute-process` **solo** invoca `record_step()` / `check_fracture()` (y `pulse` heredado) sobre el puerto inyectado — cero máquina de bucles embebida (`L-PORTS` / MAN-30).

#### Salida — `StateDigestPort` (nuevo)

```rust
pub trait StateDigestPort: Send + Sync {
    fn workspace_state_digest(
        &self,
        ctx: &DigestContext,
    ) -> Result<String, DigestError>;
}

pub struct DigestContext {
    pub execution_id: String,
    pub process_name: String,
    pub workspace_ref: String, // opaco (path lógico); I/O solo en adapters
    pub phase: String,
}
```

#### Salida — `GuardEventSinkPort` (reuso AUT-158)

Sin nuevas firmas. `emit_fractured` transporta `ProcessFracturedDto` con `fracture_kind: LoopDetected` + `repeated_fingerprints`.

### 2.4 Semántica de decisión (`L-LOOP` / `L-NOFIRE`)

| Operación | Efecto sobre ventana de bucle |
|-----------|-------------------------------|
| `pulse(...)` (latido) | **No** altera streak ni huellas. Latidos solos ≠ progreso. |
| `record_step` | Calcula digest (`injected_workspace_digest` o `StateDigestPort`); construye `LoopFingerprintDto`; si igual a la última → `streak += 1`; si distinta → reinicia ventana (`streak = 1`, nueva secuencia). |
| Cambio de `workspace_state_digest` o `error_fingerprint` (o cualquier campo de la tupla) | Reinicia ventana → **no** `loop_detected` (`AC-NOFIRE`). |
| `streak >= N` (default 3) con tuplas idénticas consecutivas | Marca corte `loop_detected`; `check_fracture` emite `Process_Fractured` con `repeated_fingerprints` = secuencia de la ventana. |
| Iteraciones consecutivas **sin** transición de `phase` ≥ presupuesto | Corte inmediato `loop_detected` (aunque la tupla parcial cambie solo en campos no-fase según regla documentada: el oráculo es “sin transición de fase”). |

Orden en `check_fracture` (determinista):

1. Si ya `fractured` → `None`.
2. Hard cap (AUT-158).
3. Stall (AUT-158).
4. **Loop** (este PBI) — si `loop_fracture_pending` o evaluación de presupuesto de fase.

Al emitir `loop_detected`:

- `resumable: true`
- `checkpoint_ref` intacto (workspace/write-ahead)
- **Prohibido** borrar workspace / `phase_reports.json`
- Adjuntar `repeated_fingerprints` (longitud ≥ N o traza del presupuesto de fase)

### 2.5 Composition root / genéricos del engine

`ExecutionGuardEngine` pasa a exigir `StateDigestPort` además de `ClockPort` / `ProcessTreeProbePort` / `HeartbeatStorePort` / `GuardEventSinkPort` (inyección explícita por constructor; cero singletons).

Adapters productivos **solo** en composition root de `execute-process`:

| Adapter | Rol |
|---------|-----|
| `WorkspaceHashDigestAdapter` | Core: hash determinista del estado relevante del workspace (vía FS port / listado inyectado — **no** `std::fs` dentro del crate guard). |
| `GitTreeDigestAdapter` | Opcional codex SE: aporta `git_tree_sha` como digest; **no** vive en lógica de decisión del Core; ensamblaje condicional en CR / perfil de dominio. |
| Cadena / preferencia | Si `StepInput.injected_workspace_digest` viene informado, gana; si no, `StateDigestPort` del CR. |

## 3. Integración en `execute-process` (`AC-LOOP` / `AC-NOFIRE` / `AC-DI` / MAN-30)

### 3.1 Frontera MAN-30

| Permitido en `execute-process/src/` | Prohibido en `execute-process/src/` |
|-------------------------------------|-------------------------------------|
| Adapters digest + ensamblaje CR | Ventana N, igualdad de tuplas, regla de corte |
| Hooks `record_step` tras acción/paso | Embebido de `LoopFingerprint` decision logic |
| Reaccionar a `Some(ProcessFractured)` con `loop_detected` | `std::fs`/`std::process` en path de decisión del guard |
| Tests de cableado / integración | Dependencia EDA/Git en decision path |

### 3.2 Enganches mínimos

1. Extender `build_productive_guard` para inyectar `StateDigestPort` (+ config N / presupuesto).
2. Tras cada acción/paso material del motor (`executor` / handlers de fase): `record_step(StepInput{…})` luego `check_fracture()`.
3. Conservar `pulse_*` AUT-158; verificar en test que pulses **no** reinician streak.
4. Fractura: abort ordenado; preservar registry/workspace; envelope con `checkpoint_ref`.

### 3.3 Compatibilidad `resume` (AUT-154)

| Invariante | Verificación |
|------------|--------------|
| Tras `loop_detected`, workspace / `phase_reports.json` intactos | Test integración |
| `resumable == true` y `checkpoint_ref` no vacío | Unit + schema |
| `resume` con misma `execution_id` puede reentrar | Camino `do_resume` existente; guard no borra write-ahead |

## 4. Oráculos mecánicos (Ola 0 — rojo antes de producto)

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| AC-LOOP | N=3 repeticiones idénticas sin progreso → `loop_detected` | `cargo test -p sddia-process-guard` (FakeStateDigest fijo + 3× `record_step` iguales) **y** integración `-p execute-process` |
| AC-NOFIRE | Cambio de `workspace_state_digest` entre intentos → no dispara | Unit: digest distinto en 2º/3º paso → `check_fracture` = `None`; streak reiniciado |
| AC-EVENTS | Emisión `Process_Fractured` (`fracture_kind: loop_detected`) + huellas + `checkpoint_ref` | FakeEventSink captura payload; schema 1.1.0 + `verify-contracts-parity` |
| AC-DI | Lógica en `sddia-process-guard` vía puertos; cero máquina de bucles en `execute-process/src/` | Tests crate + gate ripgrep/`sddia-qa` (allowlist solo adapters/hooks) |

Captura en rojo previa a materialización productiva: `docs/features/aut-159-loop-detected-guard/oracle-red.log` (`KZ-PRM-01`).

## 5. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`. **No** reescribir `_agent_handoff.md`.

## 6. Fuera de alcance (reafirmado)

- Lógica de dominio de producto acoplada a Git (el adaptador `GitTreeDigestAdapter` es opcional de codex SE, no del núcleo de decisión).
- Máquina de estados de bucles embebida en `SddIA/engine/execute-process/src/`.
- Cliente EDA / `redb` / `std::fs` / `std::process` / reloj de pared en la lógica de decisión de `sddia-process-guard`.
- Semillas bajo `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta `L-FINGERPRINT`..`L-SCOPE`.
- Sustituir o fusionar `System_Fracture_Detected` / Kintsugi.
