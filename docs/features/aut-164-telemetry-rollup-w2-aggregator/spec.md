---
feature_name: aut-164-telemetry-rollup-w2-aggregator
created: "2026-12-04"
process: feature
purpose: Blueprint mecanizable — agregador determinista ProcessExecutionTelemetry (consulta ítem + ventana), crate sddia-telemetry-rollup + CLI sddia-qa
base: main
scope: sddia-telemetry-rollup DI; TelemetrySourcePort/RollupOutputPort/KaizenSignalSinkPort; ClockPort reusado; p50/p90/Pareto/rework_ratio/llm coverage; sddia-qa telemetry-rollup --json
branch_name: feat/aut-164-telemetry-rollup-w2-aggregator
persist_ref: docs/features/aut-164-telemetry-rollup-w2-aggregator
tracker_ref: AUT-164
document_id: PBI-CORE-TELEMETRY-ROLLUP-W2-AGGREGATOR
depends_on:
  - AUT-163
related:
  - MAN-30
  - MAN-47
  - AUT-158
  - AUT-159
  - MAN-59
execution_id: "354b4142-9ebc-4ed3-9778-f5c3134d35f3"
refinement_execution_id: "bdb31185-1815-48bf-bbdd-b4c665e4a5d8"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-164-telemetry-rollup-w2-aggregator (`AUT-164`)

Laudos bloqueados: `L-CRATE`..`L-SCOPE` (`clarify.md`). Esta spec fija nombres, firmas, layouts JSON, composition root y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Schema Ola 1 + `x-sddia` 1.0.0 | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` (`LlmUsageSourceDto` `provider_reported`\|`unavailable`) |
| `paths.telemetryRoot` | `SddIA/core/cumulo.paths.json` → `.SddIA/telemetry/` |
| Ledger executions poblado | `.SddIA/telemetry/executions/<YYYY-MM-DD>/<execution_id>.json` (p. ej. `tracker_ref: AUT-163`, `llm_usage.source: unavailable`) |
| `ClockPort` / `FakeClock` | `SddIA/engine/sddia-process-guard/src/ports/clock.rs`; `.../testing/fake_clock.rs` — `pub mod` vía `ports`/`testing`; **no** reexport crate-root aún |
| Engine hoy | `SddIA/engine/` = `execute-process` + `sddia-process-guard` — **sin** `sddia-telemetry-rollup` |
| `default-members` | Incluye `engine/sddia-process-guard` y `tools/sddia-qa`; pendiente `engine/sddia-telemetry-rollup` |
| Precedente CLI QA | `SddIA/tools/sddia-qa/src/merge_thermo_timings.rs` + match en `main.rs`; **no** existe `telemetry-rollup` |
| `sddia-qa` deps | `Cargo.toml` → `execute-process`, `sddia-io`, …; **sin** dep a `sddia-process-guard` ni rollup |
| Fuera de tocar | `SddIA/engine/execute-process/src/` (MAN-30); umbrales AUT-158/159; `docs/audits/` / eventos dominio (Ola 3); `SddIA/tools/index.md` (sin cápsula nueva) |

## 1. Crate librería (`AC-CRATE` / `L-CRATE`)

### 1.1 Ubicación y workspace

| Pieza | Valor |
|-------|-------|
| Path | `SddIA/engine/sddia-telemetry-rollup/` |
| Package name | `sddia-telemetry-rollup` |
| Cubierto por | `members = ["engine/*"]` |
| Alta explícita | `default-members` += `"engine/sddia-telemetry-rollup"` (precedente `engine/sddia-process-guard`) |
| Tipo | librería (`[lib]`); **sin** `[[bin]]` en esta ola |

### 1.2 Frontera del núcleo

**Prohibido** en módulos de decisión/agregación (`engine`, `aggregate_*`, percentiles, Pareto, rework, llm coverage):

- `std::fs`, `std::process`
- `std::time::SystemTime`, `std::time::Instant` (y equivalentes directos)

I/O y reloj solo vía puertos inyectados. Adaptadores FS / stdout viven en composition root (`sddia-qa`) o módulo `adapters/` del crate **marcado** como no-núcleo (no usado por tests unitarios del motor).

### 1.3 Dependencias del crate

| Dep | Rol |
|-----|-----|
| `sddia-io` | DTOs `ProcessExecutionTelemetryDto` / friction / llm (Ola 1) |
| `sddia-process-guard` | **Reutilizar** `ClockPort` + `FakeClock` (`ports::clock`, `testing::fake_clock`) — no duplicar |
| `serde` / `serde_json` | DTOs de consulta/respuesta |
| `thiserror` (opcional) | errores tipados del motor |

**Prohibido**: depender de `execute-process` desde el núcleo rollup (MAN-30).

Si hace falta ergonomía, reexport mínimo aditivo en `sddia-process-guard` (`pub use ports::clock::ClockPort`; `pub use testing::fake_clock::FakeClock`) — **sin** cambiar semántica del guard.

### 1.4 Layout fuente (cerrado)

```text
SddIA/engine/sddia-telemetry-rollup/
  Cargo.toml
  src/
    lib.rs
    ports/
      mod.rs
      telemetry_source.rs      # TelemetrySourcePort
      rollup_output.rs         # RollupOutputPort
      kaizen_signal_sink.rs    # KaizenSignalSinkPort
    engine/
      mod.rs
      rollup.rs                # TelemetryRollupEngine<S,O,C,K>
      item.rs                  # consulta --tracker-ref
      window.rs                # consulta --since/--until
      percentiles.rs           # p50/p90 nearest-rank
      rework.rs                # L-REWORK
      pareto.rs                # L-PARETO
      llm_coverage.rs          # L-LLM
    types/
      mod.rs
      query.rs                 # RollupQuery enum
      report.rs                # ItemRollupReport / WindowRollupReport
    testing/
      mod.rs
      fake_telemetry_source.rs
      fake_rollup_output.rs
      fake_kaizen_signal_sink.rs
    adapters/                  # opcional en crate; o solo en sddia-qa
      mod.rs
      ledger_fs.rs             # TelemetrySourcePort ← telemetryRoot/executions
      stdout_json.rs           # RollupOutputPort ← stdout
```

## 2. Puertos DI (`AC-PORTS` / `L-PORTS`)

Todos inyectados por constructor del engine. Traits `Send + Sync` (salvo sink si se documenta `RefCell` en fake; preferir `Send + Sync` + interior mutability tipo process-guard).

### 2.1 `TelemetrySourcePort`

```rust
pub trait TelemetrySourcePort: Send + Sync {
    /// Lectura determinista de registros tipados.
    /// Orden de retorno: implementaciones deben devolver en orden estable
    /// (recomendado: finished_at_utc asc, desempate execution_id asc)
    /// o el motor reordena con la misma clave antes de agregar.
    fn load_executions(&self) -> Result<Vec<ProcessExecutionTelemetryDto>, TelemetrySourceError>;
}
```

Adaptadores:

| Adapter | Ubicación | Notas |
|---------|-----------|-------|
| `LedgerFsTelemetrySource` | composition / `adapters` | Lee `.SddIA/telemetry/executions/**/*.json` vía `paths.telemetryRoot` de `cumulo.paths.json`; skip ficheros no parseables (log stderr en CR; no abortar batch) |
| `EventManagerPort` (opcional) | stub / feature futura | Contrato listo; **no** obligatorio verde en esta ola |
| `FakeTelemetrySource` | `testing/` | Vec in-memory |

### 2.2 `RollupOutputPort`

```rust
pub trait RollupOutputPort: Send + Sync {
    fn emit(&self, report: &RollupReportDto) -> Result<(), RollupOutputError>;
}
```

| Adapter | Notas |
|---------|-------|
| `StdoutJsonRollupOutput` | Serializa JSON canónico a stdout |
| `FakeRollupOutput` | Captura último/todos los reports en memoria |

### 2.3 `ClockPort` / `FakeClock` (reuso)

- Import desde `sddia_process_guard::ports::clock::ClockPort` y `...::testing::fake_clock::FakeClock`.
- Uso en Ola 2: metadatos de consulta (`generated_at_utc` / `clock_mono_secs` si se emiten) — **no** sustituye `finished_at_utc` del ledger para filtrado de ventana.
- Filtrado de ventana usa literales ISO8601 de los registros (L-WINDOW).

### 2.4 `KaizenSignalSinkPort`

```rust
pub trait KaizenSignalSinkPort: Send + Sync {
    /// Contrato reservado Ola 3 — en Ola 2 el engine **no** emite señales reales.
    fn emit_signal(&self, signal: &KaizenRollupSignalDto) -> Result<(), KaizenSignalError>;
}

pub struct KaizenRollupSignalDto {
    pub kind: String,          // cerrado futuro; Ola 2 no llama en caminos felices
    pub payload: serde_json::Value,
}
```

`FakeKaizenSignalSink` captura llamadas. El engine de Ola 2 **inyecta** el puerto pero **no** invoca `emit_signal` en consultas ítem/ventana (consumo real Ola 3). Tests verifican que el sink permanece vacío tras rollup feliz.

## 3. Motor de consulta (`AC-ITEM` / `AC-WINDOW` / `AC-EMPTY` / `AC-DET`)

### 3.1 API del engine

```rust
pub struct TelemetryRollupEngine<S, O, C, K> { /* ports */ }

impl<S, O, C, K> TelemetryRollupEngine<S, O, C, K>
where
    S: TelemetrySourcePort,
    O: RollupOutputPort,
    C: ClockPort,
    K: KaizenSignalSinkPort,
{
    pub fn new(source: S, output: O, clock: C, kaizen: K) -> Self;

    pub fn run(&self, query: RollupQuery) -> Result<RollupReportDto, RollupError>;
}

pub enum RollupQuery {
    ByTrackerRef { tracker_ref: String },
    ByWindow { since_utc: String, until_utc: String },
}
```

Flujo `run`:

1. `source.load_executions()`.
2. Filtrar según variante (L-ITEM / L-WINDOW).
3. Agregar → `RollupReportDto`.
4. `output.emit(&report)`.
5. Devolver el mismo DTO (para tests sin depender solo del fake).

Ledger vacío o sin matches → report con agregados vacíos / ceros documentados; **no** error (`AC-EMPTY`).

### 3.2 Consulta por ítem — `ByTrackerRef` (`L-ITEM` / `L-REWORK` / `L-LLM`)

Filtro: `tracker_ref == Some(ID)` (comparación exacta de string; null excluye).

Orden canónico del conjunto filtrado antes de rework: `started_at_utc` asc, desempate `execution_id` asc.

#### `rework_ratio` (L-REWORK) — fórmula fija

```text
total_duration_ms = Σ duration_ms (todas las corridas del ítem)
rework_duration_ms =
    Σ duration_ms donde status ∈ {failed, blocked}
  + Σ duration_ms de re-ejecuciones del mismo process_name
    tras la primera corrida de ese process_name en el conjunto ordenado

rework_ratio = rework_duration_ms / total_duration_ms
  si total_duration_ms == 0 → 0.0
```

Nota de doble conteo: una corrida `failed`/`blocked` que además sea re-ejecución de `process_name` **cuenta una sola vez** en `rework_duration_ms` (unión de conjuntos; implementar como marca por `execution_id`).

#### Salida — `ItemRollupReportDto`

| Campo | Tipo | Regla |
|-------|------|-------|
| `query_kind` | `"tracker_ref"` | literal |
| `tracker_ref` | string | ID pedido |
| `runs_total` | u64 | nº corridas filtradas |
| `total_duration_ms` | i64 | Σ |
| `rework_duration_ms` | i64 | L-REWORK |
| `rework_ratio` | f64 | L-REWORK; serialización estable (§3.5) |
| `blocked_phases` | array\<{process_name, phase_name, count}\> | fases con `status == blocked`; orden: `process_name` asc, `phase_name` asc |
| `friction_codes` | array\<{code, raw_code?, count}\> | conteo por `code` (y `raw_code` si `UNCLASSIFIED`); orden: `count` desc, `code` asc, `raw_code` asc |
| `llm_usage` | objeto L-LLM | ver §3.4 |
| `generated_at_utc` | string | `clock.now_utc()` (metadato; no entra en filtros) |

### 3.3 Consulta por ventana — `ByWindow` (`L-WINDOW` / `L-PCTL` / `L-PARETO`)

Filtro: `finished_at_utc ∈ [since, until]` cerrado en ambos extremos. Parseo UTC estricto (RFC3339 / ISO8601 con `Z` o offset numérico). Registros con timestamp inválido → omitir (no abortar).

#### Percentiles `p50` / `p90` (L-PCTL)

Sobre muestra ordenada ascendente de `duration_ms` (i64):

```text
idx(p) = floor((n - 1) * p)   // p ∈ {0.5, 0.9}
valor  = sorted[idx]
```

Cubrir en tests: `n=1`, `n` par, `n` impar. Muestra vacía → objeto/serie vacía (no error).

Agrupaciones:

- `by_process_name`: key = `process_name`
- `by_phase_name`: key = `phase_name` sobre **todas** las fases de corridas en ventana cuyo `duration_ms` de fase no sea null; si `phase.duration_ms` es null → omitir esa fase de la muestra (Filtro A).

Cada grupo: `{ "n", "p50_ms", "p90_ms" }` omitiendo p50/p90 si `n==0`.

Orden de claves de grupo: lex asc.

#### Pareto fricciones (L-PARETO)

Por cada `code` (usar `FrictionCode` enum string; para `UNCLASSIFIED` agrupar también por `raw_code`):

```text
frequency = nº apariciones en friction_codes[] de corridas en ventana
duration_ms_impacted = Σ duration_ms de corridas que contienen ese código
score = frequency * duration_ms_impacted
```

Orden: `score` desc; empate → `code` asc; empate → `raw_code` asc.

#### Salida — `WindowRollupReportDto` (contrato MAN-47 bloque D)

| Campo | Tipo | Regla |
|-------|------|-------|
| `query_kind` | `"window"` | literal |
| `since_utc` / `until_utc` | string | eco de la query |
| `runs_total` | u64 | corridas en ventana |
| `duration_percentiles` | objeto | `by_process_name`, `by_phase_name` |
| `friction_pareto` | array | L-PARETO |
| `llm_usage` | objeto L-LLM | agregación sobre corridas en ventana |
| `generated_at_utc` | string | clock |

**Prohibido** en este contrato: campo `est_cost_usd` estimado / sintético. `cost_usd` solo como suma de literales `provider_reported` no-null (dentro de `llm_usage`).

Documento consumible por MAN-47: esta sección §3.3 + shape JSON estable; no se implementa ETL `evolution-audit` aquí.

### 3.4 Agregación `llm_usage` (L-LLM / Filtro A)

```text
provider_reported_count = nº corridas con llm_usage.source == provider_reported
unavailable_count       = nº con source == unavailable
runs_total              = nº corridas del conjunto filtrado
coverage = provider_reported_count / runs_total
  si runs_total == 0 → 0.0

tokens_prompt_total     = Σ input_tokens  solo provider_reported con Some
tokens_completion_total = Σ output_tokens solo provider_reported con Some
cost_usd_total          = Σ cost_usd      solo provider_reported con Some
```

**Prohibido** estimar tokens/coste de `unavailable`. Campos de totales ausentes si no hay ningún literal (usar `null` o omitir — preferir `null` explícito para claves estables).

Shape:

```json
"llm_usage": {
  "provider_reported_count": 0,
  "unavailable_count": 0,
  "coverage": 0.0,
  "tokens_prompt_total": null,
  "tokens_completion_total": null,
  "cost_usd_total": null
}
```

### 3.5 Determinismo y serialización (`AC-DET` / `L-OUT`)

| Regla | Valor |
|-------|-------|
| Claves JSON | ordenadas (structs serde con orden de campos fijo **o** `BTreeMap` en mapas abiertos) |
| Arrays | orden canónico documentado arriba |
| f64 | sin notación científica ad-hoc; usar serialización serde_json default sobre valores finitos; tests fijan literales (`0.0`, `0.5`, …) |
| Byte-a-byte | dos `run` + `emit` sobre misma fuente → mismo string JSON |
| Envelope CLI | ver §4 — incluir `exitCode: 0` / `success: true` en el wrapper del binario |

## 4. CLI — `sddia-qa telemetry-rollup` (`AC-ITEM` / `AC-WINDOW` / `AC-INDEX` / `L-CLI`)

### 4.1 Vía única

Subcomando nuevo en `SddIA/tools/sddia-qa` (precedente `merge-thermo-timings-report`):

```text
sddia-qa telemetry-rollup --tracker-ref <ID> --json
sddia-qa telemetry-rollup --since <ISO8601> --until <ISO8601> --json
```

| Flag | Regla |
|------|-------|
| `--json` | **Obligatorio** para salida máquina; sin él → usage + exit ≠ 0 |
| `--tracker-ref` xor (`--since` + `--until`) | Mutuamente excluyentes; ambos modos a la vez → error usage |
| Falta de flags de modo | error usage |

### 4.2 Composition root (binario)

En `SddIA/tools/sddia-qa/src/`:

- Nuevo módulo `telemetry_rollup.rs` (parser flags + wire adapters + llama engine).
- `main.rs`: `mod telemetry_rollup;` + brazo match `"telemetry-rollup"` + línea en `usage()`.
- `Cargo.toml`: deps `sddia-telemetry-rollup`, `sddia-process-guard` (clock real o fake según necesidad; producción usa clock wall vía adapter fino **en el binario**, no en el núcleo — p. ej. `SystemClock` implementando `ClockPort` **solo** en `sddia-qa` / adapter del rollup crate bajo `adapters/`).

`SystemClock` (único sitio permitido con reloj OS): composition root / adapters — **nunca** en `engine/`.

Ledger path: resolver `telemetryRoot` desde `SddIA/core/cumulo.paths.json` + sufijo `executions/`.

### 4.3 Envelope JSON CLI

```json
{
  "success": true,
  "exitCode": 0,
  "report": { /* ItemRollupReportDto | WindowRollupReportDto */ }
}
```

Claves ordenadas. Vacío → `report` con agregados vacíos + `exitCode: 0`.

### 4.4 Index / cápsulas

- **No** alta en `SddIA/tools/index.md`.
- **No** cápsula JSON I/O v2 dedicada (MAN-59 disponible; no usada como cápsula nueva).
- `verify-compiled-capsules --json` sin regresión (`stale_count: 0` si aplica al cambio de miembros/binarios ya indexados).

## 5. Oráculos mecánicos

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-CRATE | Crate en `engine/` + `default-members`; núcleo sin FS/process/SystemTime/Instant | `cargo metadata` / grep miembros; `cargo test -p sddia-telemetry-rollup`; gate estático opcional (rg prohibidos en `src/engine`) |
| AC-PORTS | DI + fakes + Clock reusado | Suite in-memory construye engine con fakes |
| AC-ITEM | CLI tracker-ref + campos L-ITEM/REWORK/LLM | `sddia-qa telemetry-rollup --tracker-ref AUT-163 --json` sobre ledger fixture → exit 0 + shape |
| AC-WINDOW | CLI since/until + p50/p90 + Pareto; sin `est_cost_usd` estimado | CLI + assert claves; contrato §3.3 |
| AC-EMPTY | Fuente vacía → agregados vacíos exit 0 | FakeTelemetrySource `vec![]` + CLI ledger vacío |
| AC-DET | Dos runs → byte-idéntico | Test motor: serialize twice `assert_eq!` |
| AC-TEST | <1 ms/test; percentiles/rework/Pareto/LLM | `cargo test -p sddia-telemetry-rollup` |
| AC-INDEX | Sin fila nueva tools/index; verify-compiled-capsules ok | `verify-tools-index` + `verify-compiled-capsules --json` |
| AC-ALIGN | 0 LLM; DI; diff sin `execute-process/src/` | Diff gate MAN-30; no calls LLM |

Captura en rojo previa a materialización productiva: `docs/features/aut-164-telemetry-rollup-w2-aggregator/oracle-red.log` (`KZ-PRM-01`) — ausencia de crate/subcomando.

## 6. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`. **No** reescribir `_agent_handoff.md`.

## 7. Fuera de alcance (reafirmado)

- Eventos de dominio / suscriptores / `docs/audits/` (Ola 3).
- Síntesis causal, LanceDB, watermark `evolution-audit` (MAN-47; solo contrato ventana como fuente).
- Mutar umbrales AUT-158 / AUT-159.
- Lógica nueva bajo `SddIA/engine/execute-process/src/`.
- Cápsula JSON I/O v2 / entrada en `tools/index.md`.
- Sustituir salud `radamanto-batch` / `process_telemetry_file`.
- Invocar `KaizenSignalSinkPort` en caminos felices (reservado Ola 3).
- Semillas `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta `L-CRATE`..`L-SCOPE`.
