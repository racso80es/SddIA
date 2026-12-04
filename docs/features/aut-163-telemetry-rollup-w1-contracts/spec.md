---
feature_name: aut-163-telemetry-rollup-w1-contracts
created: "2026-12-04"
process: feature
purpose: Blueprint mecanizable — contrato ProcessExecutionTelemetry, peaje tipado Raw_Execution_Finished v1.2.0, ledger efímero y Filtro A (LlmUsage)
base: main
scope: sddia.process.execution-telemetry + FrictionCode/LlmUsage/PhaseTelemetry; REF v1.2.0 execution_telemetry; telemetryRoot ledger; captura provider usage; MAN-30 punto mínimo
branch_name: feat/aut-163-telemetry-rollup-w1-contracts
persist_ref: docs/features/aut-163-telemetry-rollup-w1-contracts
tracker_ref: AUT-163
document_id: PBI-CORE-TELEMETRY-ROLLUP-W1-CONTRACTS
depends_on:
  - AUT-158
  - AUT-159
related:
  - MAN-30
  - MAN-47
  - MAN-27
execution_id: "0af9e8c9-a5d6-4da3-a88b-abd495536d26"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-163-telemetry-rollup-w1-contracts (`AUT-163`)

Laudos bloqueados: `L-CONTRACT`..`L-SCOPE` (`clarify.md`). Esta spec fija nombres, firmas, layouts, buses y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Peaje emite `Raw_Execution_Finished` (familia `telemetry`, `event_id` UUIDv4) + PEC en paralelo | `SddIA/engine/execute-process/src/engine/thermodynamic.rs` (`run`) |
| Exenciones peaje | `thermodynamic::is_exempt` + `THERMODYNAMIC_EXEMPT` (route-*, radamanto-batch, …) |
| Recibo cognitivo sintetiza `0` | `telemetry_receipt.rs` — `map_thermodynamic_cost` / `merge_for_peaje` usan `unwrap_or(0)` y `cognitive-degraded` si suma 0 |
| Evento peaje v1.1.0 sin `execution_telemetry` | `SddIA/events/telemetry/raw-execution-finished.md` (`version: "1.1.0"`) |
| Suscriptores REF | `SddIA/core/event-telemetry-subscriptions.json` → `radamanto-batch`, `telemetry-compliance-audit` |
| Sin schema execution-telemetry | `SddIA/contracts/` tiene heartbeat / fractured / loop-fingerprint; **no** `sddia.process.execution-telemetry.schema.json` |
| Catálogo contratos | `contracts-contract.md` + `process_schema_catalog()` en `sddia-io/src/process_guard_contracts.rs` |
| Agregador fases (éxito/código) | `phase_terminal.rs` — `aggregate_execution_terminal` / `FailedPhaseRef` / status `failed`\|`blocked` |
| `stop_after` ya observado en peaje | `thermodynamic::derive_cycle_phase` trata `reason == "stop_after"` |
| `tracker_ref` nullable | `llm_interaction_audit::resolve_tracker_ref` — keys `tracker_ref`\|`pbi_ref`\|`issue_ref` |
| `correlation_id` ya leído en peaje | `thermodynamic::run` desde `process_inputs` |
| Sin `paths.telemetryRoot` | `cumulo.paths.json` `paths` (workspacesRoot, auditsPath, …) — **sin** `telemetryRoot` |
| DTOs process tipados hoy | `sddia-io` (`ProcessHeartbeatDto` / `ProcessFracturedDto` / `LoopFingerprintDto`) + `process_emit.rs` |
| Fractura códigos libres | `sddia-process-guard` `stall.rs` / `hard_cap.rs` (`process_stalled`, `hard_cap_exceeded`); `loop_detected` AUT-159 |
| MAN-27 spike fricción | `maybe_record_friction_on_failure` → `docs/audits/` (no sustituye este contrato) |

## 1. Contratos (`AC-SCHEMA` / `L-CONTRACT` / `L-LLM` / `L-FRICTION`)

### 1.1 Schema + DTO — `ProcessExecutionTelemetry`

| schema id | SemVer | Fichero | DTO Rust |
|-----------|--------|---------|----------|
| `sddia.process.execution-telemetry` | `1.0.0` | `sddia.process.execution-telemetry.schema.json` | `ProcessExecutionTelemetryDto` |

Registro MAN-57 / `contracts-contract.md`:

1. Structs + catálogo (`process_schema_catalog` **o** catálogo hermano `execution_telemetry_schema_catalog`) + brazo `emit_*` / `verify-contracts-parity`.
2. Fichero canónico bajo `directories.contracts`.
3. Fila en `SddIA/contracts/contracts-contract.md`.
4. Gate: `sddia-qa verify-contracts-parity --json` → `ok: true`.

Dialect: JSON Schema Draft 2020-12. Cabecera vendor **`x-sddia`** (objeto en la raíz del schema; no forma parte del payload de instancia):

```json
"x-sddia": {
  "schema_id": "sddia.process.execution-telemetry",
  "version": "1.0.0",
  "family": "process",
  "emitible": true,
  "bus": "eda://telemetry/"
}
```

Paridad: el gate no debe rechazar `x-sddia` (extensión vendor). Si el emisor schemars no la genera, el fichero canónico en disco la declara y el brazo de paridad la tolera / reinyecta en el artefacto escrito (documentar en `implementation.md`).

Ubicación Rust tipada (preferida):

```text
SddIA/sddia-io/src/
  execution_telemetry_contracts.rs   # NUEVO — DTOs + enums + catálogo
  execution_telemetry_emit.rs        # NUEVO — schema_for!(…) paridad
  lib.rs                             # reexport
```

**Prohibido** en este módulo: reloj, FS, bus EDA, `std::process`.

#### Campos cerrados — `ProcessExecutionTelemetryDto`

| Campo | Tipo lógico | Required | Notas |
|-------|-------------|----------|-------|
| `event_id` | string (UUIDv4) | sí | Mismo id del envelope `Raw_Execution_Finished` |
| `execution_id` | string | sí | Desde state |
| `correlation_id` | string \| null | sí (nullable) | Desde inputs; null si ausente/vacío |
| `tracker_ref` | string \| null | sí (nullable) | `resolve_tracker_ref(inputs)` — **misma** regla; no inventar |
| `process_name` | string | sí | |
| `started_at_utc` | string RFC3339 | sí | Inicio de ejecución (state / clock inyectado en CR; **no** en el DTO builder) |
| `finished_at_utc` | string RFC3339 | sí | Instante del peaje |
| `duration_ms` | integer (≥0) | sí | Cronómetro peaje (ya calculado aguas arriba) |
| `exit_code` | integer | sí | |
| `status` | enum cerrado | sí | `completed` \| `stopped_after` \| `blocked` \| `failed` |
| `phases` | array\<`PhaseTelemetryDto`\> | sí | Proyección 1:1 ordenada de `phase_reports` |
| `friction_codes` | array\<`FrictionCodeEntryDto`\> | sí | Puede ser `[]` |
| `llm_usage` | `LlmUsageDto` | sí | Siempre presente; ver §1.3 |

`additionalProperties: false` en todos los objetos del schema.

#### `PhaseTelemetryDto`

| Campo | Tipo | Required | Notas |
|-------|------|----------|-------|
| `phase_name` | string | sí | |
| `status` | enum | sí | Mismo cerrado: `completed` \| `stopped_after` \| `blocked` \| `failed` |
| `started_at_utc` | string \| null | sí (nullable) | Solo si existe en el report; si no → null |
| `finished_at_utc` | string \| null | sí (nullable) | Idem |
| `duration_ms` | integer \| null | sí (nullable) | Idem; **nunca** inventar 0 |
| `reason` | string \| null | sí (nullable) | Literal del report (`stop_after`, lab-skip, …) |
| `friction_code` | `FrictionCodeEntryDto` \| null | sí (nullable) | Código libre de la fase mapeado; null si no hay |

#### Mapeo `phase_reports` → `PhaseTelemetry.status` (determinista)

| Condición en report | `PhaseTelemetry.status` |
|---------------------|-------------------------|
| `reason == "stop_after"` | `stopped_after` |
| `status == "blocked"` | `blocked` |
| `status == "failed"` (incl. `fail_soft`) | `failed` |
| resto (`executed`, `skipped`, `simulated`, `awaiting*`, …) | `completed` |

`reason` / timestamps / `duration_ms` se copian literales o `null` (Filtro A).

#### `status` global (`L-STATUS`)

Función **única** en `phase_terminal` (extensión, no lógica paralela en `thermodynamic`):

```rust
pub fn derive_process_execution_status(
    phase_reports: &[Value],
    state: &Value,
) -> ProcessExecutionStatusDto
```

Orden de precedencia (cerrado):

1. Si `first_causal_failure` → `blocked` o `failed` según el `status` del report causal (reusa extractor actual; `fail_soft` no es causal).
2. Else si `argos_verdict == "block"` → `blocked`.
3. Else si algún report tiene `reason == "stop_after"` → `stopped_after`.
4. Else → `completed`.

`aggregate_execution_terminal` **sigue** gobernando `exit_code` / éxito operativo; no se duplica esa semántica — solo se proyecta el enum tipado.

### 1.2 `FrictionCode` + entradas

```rust
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FrictionCodeDto {
    QaAttestationRequired,       // QA_ATTESTATION_REQUIRED
    InputValidationMissing,      // INPUT_VALIDATION_MISSING
    YamlFrontmatterInvalid,      // YAML_FRONTMATTER_INVALID
    AptoCoherenceOpenPhases,     // APTO_COHERENCE_OPEN_PHASES
    EntityAnemiaViolation,       // ENTITY_ANEMIA_VIOLATION
    ProcessFracturedStalled,     // PROCESS_FRACTURED_STALLED
    ProcessFracturedHardCap,     // PROCESS_FRACTURED_HARD_CAP
    ProcessFracturedLoop,        // PROCESS_FRACTURED_LOOP
    HeadlessShellDenied,         // HEADLESS_SHELL_DENIED
    CosmeticMdDirty,             // COSMETIC_MD_DIRTY
    EvolMaterialUnregistered,    // EVOL_MATERIAL_UNREGISTERED
    KaTor01Drift,                // KA_TOR_01_DRIFT
    Unclassified,                // UNCLASSIFIED
}

pub struct FrictionCodeEntryDto {
    pub code: FrictionCodeDto,
    /// Literal libre de origen; obligatorio conservar cuando `code == Unclassified`.
    pub raw_code: String,
}
```

Tabla de mapeo determinista (`map_friction_code(raw: &str) -> FrictionCodeEntryDto`):

| `raw_code` (entrada, case-sensitive salvo nota) | `FrictionCode` |
|-----------------------------------------------|----------------|
| `qa_attestation_required` | `QA_ATTESTATION_REQUIRED` |
| `INPUT_VALIDATION` | `INPUT_VALIDATION_MISSING` |
| `validacion_unreadable` | `YAML_FRONTMATTER_INVALID` |
| `apto_coherence_execution_blocked` | `APTO_COHERENCE_OPEN_PHASES` |
| `gate_entity_no_anemia` | `ENTITY_ANEMIA_VIOLATION` |
| `process_stalled` | `PROCESS_FRACTURED_STALLED` |
| `hard_cap_exceeded` | `PROCESS_FRACTURED_HARD_CAP` |
| `loop_detected` | `PROCESS_FRACTURED_LOOP` |
| `HEADLESS_SHELL_DENIED` | `HEADLESS_SHELL_DENIED` |
| `COSMETIC_MD_DIRTY` | `COSMETIC_MD_DIRTY` |
| `EVOL_MATERIAL_UNREGISTERED` | `EVOL_MATERIAL_UNREGISTERED` |
| `KA_TOR_01_DRIFT` | `KA_TOR_01_DRIFT` |
| cualquier otro literal | `UNCLASSIFIED` + `raw_code` intacto |

Fuentes de `raw_code` a recolectar en el builder (sin inventar):

- `failed_phase_code` / códigos en reports (`error_code`, `cerbero_*`, `di_*`, …) vía extractores existentes.
- Códigos de fractura AUT-158/159 cuando el state/envelope los exponga.
- Deduplicar por `raw_code` preservando orden de primera aparición.

### 1.3 `LlmUsage` — Filtro A (`AC-LLM-NULL` / `L-LLM` / `L-CAPTURE`)

```rust
#[serde(rename_all = "snake_case")]
pub enum LlmUsageSourceDto {
    ProviderReported,
    Unavailable,
}

pub struct LlmUsageDto {
    pub source: LlmUsageSourceDto,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    pub cost_usd: Option<f64>,
}
```

Reglas cerradas:

| Situación | Resultado |
|-----------|-----------|
| No hay `usage` de proveedor **ni** `thermodynamic_cost` con tokens numéricos presentes | `source: unavailable`; **todos** los campos token/coste `null` |
| Proveedor informa enteros literales (`usage` antigravity / cápsula) | `source: provider_reported`; campos = literales; `total_tokens` solo si el proveedor lo da **o** si input+output están ambos presentes (suma aritmética de literales, no estimación de missing) |
| Solo uno de input/output presente | Ese campo `Some`; el otro `null`; `total_tokens` `null` si no viene del proveedor |
| `cost_usd` ausente | `null` — **prohibido** estimar |

**Prohibido** alimentar este DTO desde `telemetry_receipt::map_thermodynamic_cost` / `merge_for_peaje` (legado `unwrap_or(0)` / `cognitive-degraded`). El recibo v1.1.0 puede seguir adjuntándose al payload REF por compat; **no** es SSOT del contrato tipado.

Builder puro:

```rust
pub fn build_llm_usage_from_provider(
    usage: Option<&Value>,           // antigravity / capsule usage object
    thermodynamic_cost: Option<&Value>,
) -> LlmUsageDto
```

Solo considera claves presentes como número (`as_u64` / `as_f64`); ausencia → no rellenar con 0.

## 2. Transporte — `Raw_Execution_Finished` v1.2.0 (`AC-EMIT` / `AC-COMPAT` / `L-TRANSPORT`)

### 2.1 Def evento

Actualizar `SddIA/events/telemetry/raw-execution-finished.md`:

| Campo frontmatter | Valor |
|-------------------|-------|
| `version` | `1.2.0` |
| `contract` | alinear a events-contract vigente |

OPTIONAL nuevo:

- `execution_telemetry` — objeto conforme a `sddia.process.execution-telemetry` **1.0.0**.

REQUIRED / OPTIONAL previos (`asset_id`, `exit_code`, `duration_ms`, `process_name`, `telemetry_receipt`, …) **sin** ruptura. Suscriptores toleran el campo opcional (sin reescritura funcional de `radamanto-batch` / `telemetry-compliance-audit`).

### 2.2 Emisión (`L-EMIT` / MAN-30)

Punto mínimo en `thermodynamic::run` cuando `!is_exempt(process_name)`:

1. Construir `event_id` (UUIDv4) como hoy.
2. Invocar builder puro `build_process_execution_telemetry(...)` (crate contratos / módulo IO + helpers `phase_terminal`) con inputs ya resueltos (ids, timestamps, `phase_reports`, usage acumulado, exit/duration).
3. Adjuntar `payload.execution_telemetry = <dto serializado>`.
4. Conservar `attach_to_ref_payload` (recibo legado) en paralelo.
5. Escribir fractal `eda://telemetry/` vía camino existente (`write_fractal_event`); **prohibido** emitir este peaje tipado a `eda://domain/`.
6. PEC (`Process_Execution_Completed`) permanece; no es sustituto del contrato.

Frontera MAN-30:

| Permitido en `execute-process/src/` | Prohibido en `execute-process/src/` |
|-------------------------------------|-------------------------------------|
| Ensamblar args + llamar builder puro + adjuntar al payload | Reimplementar mapeo FrictionCode / LlmUsage / status |
| Adapter ledger FS (atomic write) fall-soft | Paths hardcodeados (usar `cumulo.paths.json`) |
| Tests cableado peaje | Estimar tokens/coste; `unwrap_or(0)` hacia el DTO tipado |

## 3. Ledger efímero DA-2 (`AC-LEDGER` / `L-LEDGER`)

### 3.1 Cumulo

Añadir en `SddIA/core/cumulo.paths.json` → `paths`:

```json
"telemetryRoot": ".SddIA/telemetry/"
```

Bump documental de `version` del cumulo según política del repo (patch/minor del SSOT topológico).

Layout:

```text
.SddIA/telemetry/
  executions/
    <YYYY-MM-DD>/
      <execution_id>.json    # ProcessExecutionTelemetryDto serializado
```

Fecha = UTC del `finished_at_utc` (día calendario).

### 3.2 Semántica I/O

| Pieza | Valor |
|-------|-------|
| Escritura | Atómica (temp + rename) |
| Fallo | Log `[THERMODYNAMIC-TOLL-EMERGENCY]` + flag en resultado peaje; **no** altera `exit_code` del proceso |
| Resolución ruta | Solo vía `paths.telemetryRoot` (mismo patrón que `auditsPath`) |
| Puerto (recomendado) | `TelemetryLedgerPort::persist_execution(&ProcessExecutionTelemetryDto) -> Result<(), _>` con fake en tests; adapter FS solo en composition / módulo peaje |

## 4. Captura de usage real (`L-CAPTURE`)

| Fuente | Uso |
|--------|-----|
| `antigravity-cli-executor` campo `usage` | Preferente cuando presente en salidas de cápsula / state |
| `thermodynamic_cost` de cápsulas con `tokens_in`/`tokens_out` **presentes** | Solo literales → `provider_reported` |
| Ausencia total | `unavailable` + nulls |

Acumulación multi-cápsula: sumar **solo** campos `Some` reportados; si **ninguna** cápsula reportó → `unavailable`. No usar el merge legado con ceros.

Estado de acumulación: preferir clave dedicada en state (p. ej. `provider_llm_usage_samples[]`) poblada en el camino de cápsulas **sin** pasar por `unwrap_or(0)`. Si en esta ola el cableado de captura queda limitado al peaje final leyendo samples ya presentes, documentar gap residual en `implementation.md` — pero los tests unit del builder cubren ambos oráculos AC-LLM-NULL.

## 5. Oráculos mecánicos (Ola 0 — rojo antes de producto)

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| AC-SCHEMA | Schema + `x-sddia` + paridad | Ausencia schema → fallo; post-T1 `sddia-qa verify-contracts-parity --json` `ok: true` |
| AC-EMIT | No exento → REF v1.2.0 con `execution_telemetry` válido | Test integración peaje: payload contiene bloque; valida contra schema; `tracker_ref`/`correlation_id` cuando inputs los traen |
| AC-LLM-NULL | Sin usage → unavailable+null; con usage → provider_reported literal | `cargo test` builder LlmUsage (nunca `0` sintético) |
| AC-FRICTION | Tabla §1.2 + desconocido→UNCLASSIFIED | Unit table-driven `map_friction_code` |
| AC-PHASES | `stop_after` / `blocked` | Unit `derive_process_execution_status` + proyección `phases[]` |
| AC-LEDGER | Atomic fail-soft; I/O fail no cambia exit | Test fake ledger + chaos/`THERMODYNAMIC-TOLL-EMERGENCY` sin mutar exit |
| AC-COMPAT | radamanto-batch / telemetry-compliance-audit verdes con v1.2.0 | Suite existente / smoke con payload extendido |
| AC-GATES | `gate-entity-no-anemia` `violation_count: 0`; `audit-eda-coverage --scan` `orphan_count: 0` | Gates CI / sddia-qa al cierre |

Captura en rojo previa a materialización productiva: `docs/features/aut-163-telemetry-rollup-w1-contracts/oracle-red.log` (`KZ-PRM-01`).

## 6. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`. **No** reescribir `_agent_handoff.md`.

## 7. Fuera de alcance (reafirmado)

- Agregación, percentiles, CLI (Ola 2).
- Eventos dominio `Session_Closed` / `Kaizen_Friction_Cluster_Detected` (Ola 3).
- Reescritura funcional de `radamanto-batch` / `telemetry-compliance-audit` (solo tolerancia al opcional).
- Proceso `evolution-audit` / bloque D MAN-47 como consumidor implementado.
- Emisión del peaje tipado a `eda://domain/`.
- Sustituir o borrar `telemetry_receipt` v1.1.0 en esta ola.
- Semillas `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta `L-CONTRACT`..`L-SCOPE`.
