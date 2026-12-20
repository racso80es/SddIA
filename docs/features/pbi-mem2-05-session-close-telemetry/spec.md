---
feature_name: pbi-mem2-05-session-close-telemetry
created: "2026-12-20"
updated: "2026-12-20"
process: feature
base: main
scope: "Bloque determinista de uso de memoria en SessionRollupEnvelopeDto al cierre de sesión; canal lateral de muestras desde productor AUT-307; ProcessExecutionTelemetryDto 1.1.0 intacto"
branch_name: feat/pbi-mem2-05-session-close-telemetry
persist_ref: docs/features/pbi-mem2-05-session-close-telemetry
pbi_ref: AUT-308
document_id: PBI-MEM2-05
execution_id: "37094da9-4201-4e11-841c-00116c44ba00"
refinement_execution_id: "d707e3a2-c697-4d38-ab84-7c884e7b885d"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: session-close-memory-telemetry-envelope-not-ledger
depends_on:
  - AUT-307
tracker_channel: ".SddIA/state/tracker-outbound/AUT-308.jsonl"
---

# Especificación técnica — pbi-mem2-05-session-close-telemetry

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM2-05** / canal **AUT-308** (refine `d707e3a2-…`, verdict `refined`). Dependencia: **AUT-307** / **PBI-MEM2-04** (`bounded-agent-memory-query`, `validacion.md` global APTO).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `ProcessExecutionTelemetryDto` | `deny_unknown_fields`, `SCHEMA_VERSION` **1.1.0**; campos hasta `llm_usage` — **0** métricas de memoria | **No** tocar (**L-LEDGER-CLOSED** / AC-2) |
| `LedgerFsTelemetrySource::load_executions` | JSON que no parsea → **skip** | Meter memoria en ledger = pérdida histórica (**L-COMPAT** / AC-3) |
| `SessionRollupEnvelopeDto` | `session_id`, `since_utc`, `closed_at_utc`, `report` — **sin** bloque memoria | Destino del bloque (**L-ENVELOPE**) |
| `materialize_telemetry_session_rollup` | Construye envelope + `DailyRollupFsOutput::write_session` | Punto de agregación al cierre |
| `bounded_agent_memory` (AUT-307) | `Inject`/`Abstain`; enriquecer payload; **0** muestras persistidas ni duración/tokens/hit-rate | Extender productor con **canal lateral** (no reabrir consulta) (**L-SOURCE**) |
| `token_cost` / `CONTRACT_VERSION` | Proxy tokens + `sddia.cognitive.memory` **1.1.0** en contrato | Tokens inyectados + salud de versiones DOMAIN_BLIND |
| CLI `telemetry-session-close` (AUT-170) | Pipeline emit → materialize → friction | Sin canales nuevos (**L-CHANNEL**) |
| Baseline DoR | `003a55c3` | Ancla refine-item |

## 1. Contexto y decisión

Al cierre de sesión, emitir un bloque determinista de uso de memoria en el **sobre** `SessionRollupEnvelopeDto` / `rollups/<date>.json`, alimentado por muestras del productor MEM2-04, **sin** ensanchar el ledger de ejecuciones 1.1.0.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — bloque en cierre de ciclo/sesión |
| Destino | **L-ENVELOPE** — sobre de cierre, no ledger |
| Métricas | **L-METRICS** — hit rate, tokens, duración, abstención, salud versiones |
| Ledger | **L-LEDGER-CLOSED** / **L-NO-BUMP** — DTO 1.1.0 cerrado |
| Compat | **L-COMPAT** — ledger histórico sigue cargando |
| Fuente | **L-SOURCE** — contadores desde AUT-307; no reimplementar query |
| DOMAIN_BLIND | **L-DOMAIN-BLIND** — 0 tipos SE en `sddia-io` |
| Canal | **L-CHANNEL** — session-close / daily rollup existente |
| Cápsulas | **L-CAPSULE** — igualdad binarios/crates; stale/missing 0 |
| DA-2 | **L-DA2** — 0 abs host |
| Alcance | **L-SCOPE** — fuera bump ledger, reopen MEM2-04 query, MEM-02…04, AUT-306 |
| Tracker | **L-TRACKER** — AUT-308; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  Q["bounded_agent_memory\nquery_bounded_atoms"] --> OUT["Inject | Abstain"]
  Q --> SMP["append MemoryQuerySampleDto\ntelemetryRoot/memory-queries/<date>/"]
  HS["handshake_version opcional\nCONTRACT_VERSION 1.1.0"] --> SMP
  CLOSE["materialize_telemetry_session_rollup\nSession_Closed"] --> AGG["aggregate_memory_usage\nventana since..closed"]
  SMP --> AGG
  AGG --> ENV["SessionRollupEnvelopeDto\n+ memory_usage hermano de report"]
  ENV --> FS["DailyRollupFsOutput::write_session\nrollups/<date>.json"]
  LED["ProcessExecutionTelemetryDto 1.1.0"] -.->|intactos deny_unknown_fields| SKIP["no campos memoria"]
```

Reglas de capas:

1. **`sddia-io`:** **intactos** `ProcessExecutionTelemetryDto` / schemas de ejecución 1.1.0; **0** tipos del bloque de memoria; **0** tipos dominio SE (**AC-2** / **AC-4**).
2. **`sddia-telemetry-rollup`:** DTO del bloque + agregación + campo opcional en `SessionRollupEnvelopeDto`; escritura atómica existente.
3. **`execute-process` / productor AUT-307:** emitir **muestras** laterales al consultar (duración, outcome, tokens, handshake); **no** reabrir presupuesto/fases/Tekton-skip de MEM2-04.
4. **Prohibido:** meter campos en ledger de ejecuciones; bump schema 1.1.0; cron/Telegram/Kalma2; rutas absolutas host; conteos mágicos de binarios.

## 3. Forma del bloque en el sobre (**L-ENVELOPE** / **L-METRICS** / AC-1)

### 3.1 Decisión Dedalo — hermano de `report`

```rust
// sddia-telemetry-rollup (NO sddia-io)
pub struct SessionRollupEnvelopeDto {
    pub session_id: String,
    pub since_utc: String,
    pub closed_at_utc: String,
    pub report: WindowRollupReportDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_usage: Option<SessionMemoryUsageDto>,
}
```

- **Hermano** de `report` (no anidado en `WindowRollupReportDto`) para no contaminar consultas `ByWindow` / cards que reutilizan el report sin sesión.
- `Option` + `default` → rollups históricos sin el campo siguen deserializando (**compat de sobre** distinta del ledger).

### 3.2 `SessionMemoryUsageDto` (DOMAIN_BLIND)

| Campo | Tipo | Semántica |
|-------|------|-----------|
| `useful_hit_rate` | `f64` | `inject_count / query_attempts` si `query_attempts > 0`; si 0 → `0.0` |
| `memory_tokens_injected` | `u64` | Suma de tokens proxy de fragmentos **inyectados** (ver §4.2) |
| `memory_query_duration_ms` | `u64` | Suma de `duration_ms` de muestras en la ventana |
| `query_attempts` | `u64` | Muestras de consulta elegible en la ventana |
| `inject_count` | `u64` | Outcomes `inject` |
| `clean_abstention_count` | `u64` | Outcomes `abstain` **sin** `memory_query_error` |
| `error_abstention_count` | `u64` | Abstenciones por fallo I/O/puerto (`memory_query_error`) |
| `contract_version_health` | objeto | Salud de versiones (§3.3) |

Nombres snake_case; **sin** literales/tipos `software-engineering`.

### 3.3 Salud de versiones

```text
ContractVersionHealthDto {
  expected_contract: "sddia.cognitive.memory",
  expected_version: "1.1.0",          // CONTRACT_VERSION del puerto
  required_range: "^1.0.0",           // REQUIRED_CONTRACT_RANGE
  handshake_ok_count: u64,
  handshake_fail_count: u64,
  last_observed_version: Option<String>,  // omitir si ninguna muestra
  healthy: bool,  // true iff handshake_fail_count==0 && (ok_count==0 || last_observed compatible)
}
```

- `healthy == true` también cuando **no** hubo handshakes en la ventana (sesión sin fases memory-eligible) — no inventar alarma.
- Si hubo al menos un fail → `healthy = false`.

## 4. Canal lateral de muestras (**L-SOURCE** / **L-DA2**)

### 4.1 Layout FS (bajo `telemetryRoot`, relativo)

```text
.SddIA/telemetry/memory-queries/<YYYY-MM-DD>/<sample_id>.json
```

- `YYYY-MM-DD` = fecha UTC del instante de la muestra (`observed_at_utc`).
- `sample_id`: UUID o `{execution_id}-{phase_slug}-{n}` acotado; basename ≤ 128 B (`ecryptfs`).
- Paths en payload: **solo** relativos / tokens (`repository_path: "."`); **0** abs host.
- **No** es el ledger `executions/`; `LedgerFsTelemetrySource` **no** lee este árbol.

### 4.2 `MemoryQuerySampleDto` (emitido por productor AUT-307)

| Campo | Regla |
|-------|-------|
| `observed_at_utc` | ISO UTC del cierre de la query |
| `execution_id` | Si conocido en payload; opcional |
| `process_name` / `phase_name` / `agent` | Contexto; strings opacos |
| `outcome` | `inject` \| `abstain` |
| `memory_query_error` | `bool` (default false) |
| `fragments_injected` | `u32` (0 si abstain) |
| `memory_tokens_injected` | `u64` — suma `token_cost`-equivalente sobre fragmentos inyectados (proxy `(len_bytes/4).ceil()` del excerpt/payload ya formateado; **misma** familia que contrato § token_cost) |
| `duration_ms` | `u64` — wall clock de `query_bounded_atoms` / cápsula |
| `contract_id` / `contract_version` / `handshake_compatible` | Si se invocó handshake; omitir si no |

Punto de escritura: tras resolver outcome en `enrich_agent_phase_bounded_memory` **y** espejo en el camino prótesis si consulta allí (una sola semántica canónica en Rust preferente; Python no inventa métricas distintas).

**Tekton skip:** no escribe muestra (no hubo query) — coherente con AUT-307 AC-4.

### 4.3 Agregación en session-close

En `materialize_telemetry_session_rollup`:

1. Construir `report` como hoy (ledger 1.1.0 → window).
2. Cargar muestras con `observed_at_utc ∈ [since_utc, closed_at_utc]`.
3. Agregar → `SessionMemoryUsageDto`.
4. Si `query_attempts == 0`: aún así emitir `memory_usage` con ceros + `contract_version_health.healthy = true` (bloque **presente** y determinista; AC-1 exige emisión de los campos).
5. Asignar `envelope.memory_usage = Some(...)`.
6. `write_session` (idempotencia lógica existente; incluir `memory_usage` en igualdad).

## 5. Invariantes ledger / DOMAIN_BLIND (**AC-2** / **AC-3** / **AC-4**)

| Invariante | Verificación |
|------------|--------------|
| `ProcessExecutionTelemetryDto::SCHEMA_VERSION == "1.1.0"` | Test existente + assert no-regresión |
| `deny_unknown_fields` sigue rechazando claves extra en DTO ejecución | Fixture con `useful_hit_rate` en JSON de ejecución → `Err` |
| Ledger histórico 1.1.0 roundtrip / `load_executions` sin skip por este PBI | Fixture JSON 1.1.0 sin campos memoria → carga OK |
| Tipos del bloque **solo** en `sddia-telemetry-rollup` (+ samples en execute-process) | Guarda estática: `sddia-io` sin `SessionMemoryUsage` / `useful_hit_rate` / tipos SE nuevos |

## 6. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | Cierre de sesión emite `useful_hit_rate`, `memory_tokens_injected`, `memory_query_duration_ms`, abstención limpia y salud de versiones | Test envelope/session-close con muestras → JSON `memory_usage` completo |
| **AC-2** | `ProcessExecutionTelemetryDto` conserva `deny_unknown_fields` + 1.1.0 | `--lib` sddia-io + assert schema |
| **AC-3** | Ledger histórico 1.1.0 deserializa en `LedgerFsTelemetrySource` | Fixture + `load_executions` |
| **AC-4** | Bloque no introduce tipos dominio SE en `sddia-io` | Guarda estática / review paths |
| **AC-5** | `binary_count == crate_count`, stale/missing 0, `success: true`; sin número mágico | `verify-compiled-capsules --json` post-seal |

### 6.1 Invariantes de cierre documental

- **KA-TOR-01:** igualdad binarios/crates; stale/missing 0; success true.
- **`execution.md`:** no citar literales prohibidos/descartados de `clarify.md` (`apto_coherence`).
- **`validacion.md`:** mapa plano `AC-n: APTO`.
- **Aislamiento:** 0 secretos; 0 ficheros nuevos `docs/todos/`; 0 rutas absolutas host en samples/envelope.

## 7. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/daily_rollup_fs.rs` | `memory_usage` en `SessionRollupEnvelopeDto`; tests aut248/249 actualizados |
| `SddIA/engine/sddia-telemetry-rollup/src/types/` (p.ej. `memory_usage.rs` + `mod.rs`) | **Nuevo** — `SessionMemoryUsageDto`, `ContractVersionHealthDto`, agregador puro |
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/` (loader muestras) | Lectura FS `memory-queries/` por ventana |
| `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs` | Rellenar `memory_usage` en `materialize_telemetry_session_rollup` |
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | Emitir `MemoryQuerySampleDto` + medir duración + tokens; handshake opcional |
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | **Solo consumo/regresión** — 0 campos nuevos |
| `docs/features/pbi-mem2-05-session-close-telemetry/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación |

**Fuera de touchpoints:** bump ledger 1.1.0; reopen query/presupuesto/fases MEM2-04; slugs QA AUT-306; selector/schemas/poda MEM-02…04; canales cron/Telegram/Kalma2; `docs/todos/`.

## 8. Fuera de alcance

- Ensanchar o versionar `ProcessExecutionTelemetryDto` más allá de 1.1.0.
- Reabrir diseño de consulta acotada / Tekton-skip / presupuesto MEM2-04.
- Tipos dominio software-engineering en `sddia-io`.
- Nuevos canales de cierre.
- Selector genómico, schemas Sustrato B, poda; slugs AUT-306.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## 9. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM2-05, O1–O5, AC-1…5) |
| Semilla | **PBI-MEM2-05** / refine `d707e3a2-c697-4d38-ab84-7c884e7b885d` |
| Tracker | **AUT-308** → `.SddIA/state/tracker-outbound/AUT-308.jsonl` |
| Prerequisito | `docs/features/bounded-agent-memory-query/` (**AUT-307**) |
| Session-close | `docs/features/aut-170-telemetry-session-close-cli/` |
| Contrato memoria | `sddia.cognitive.memory` **1.1.0** (`CONTRACT_VERSION`) |
