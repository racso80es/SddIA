---
feature_name: aut-164-telemetry-rollup-w2-aggregator
created: "2026-12-04"
purpose: Estabilización de requisitos — agregador determinista ProcessExecutionTelemetry (AUT-164 / Ola 2)
process: feature
branch_name: feat/aut-164-telemetry-rollup-w2-aggregator
persist_ref: docs/features/aut-164-telemetry-rollup-w2-aggregator
document_id: PBI-CORE-TELEMETRY-ROLLUP-W2-AGGREGATOR
tracker_ref: AUT-164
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
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-164-telemetry-rollup-w2-aggregator

Semilla `PBI-CORE-TELEMETRY-ROLLUP-W2-AGGREGATOR` (AUT-164), refinada 2026-12-04. Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

Ola 1 (AUT-163) deja el peaje tipado `ProcessExecutionTelemetry` en schema (`SddIA/contracts/sddia.process.execution-telemetry.schema.json`) y ledger `.SddIA/telemetry/executions/` (`paths.telemetryRoot` en `cumulo.paths.json`). Falta un agregador **determinista / 0 LLM** que responda: (1) coste/tiempo/fricción de un ítem vía `--tracker-ref`; (2) distribución de tiempos y fricciones en ventana `--since/--until`. Sin ese rollup, los umbrales de silencio/hard cap (AUT-158) y `loop_detected` (AUT-159) no se calibran con datos reales, y MAN-47 no tiene fuente estable para el bloque D (sin `est_cost_usd` estimado). El rollup **no** sustituye la salud por entidad de `radamanto-batch` / `process_telemetry_file`.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-CRATE** | ¿Dónde vive la lógica? | Crate librería `sddia-telemetry-rollup` bajo `SddIA/engine/sddia-telemetry-rollup/` (cubierto por `members = ["engine/*"]`). Alta explícita en `default-members` de `SddIA/Cargo.toml` (precedente `engine/sddia-process-guard`). Núcleo **sin** `std::fs`, `std::process`, `SystemTime` ni `Instant` directos. |
| **L-PORTS** | ¿Qué puertos DI? | Inyectados por constructor: `TelemetrySourcePort` (lectura `ProcessExecutionTelemetry`); `RollupOutputPort` (emisión resultado); `ClockPort` / `FakeClock` **reutilizados** de `sddia-process-guard` (`ports/clock.rs`, `testing/fake_clock.rs`) — no duplicar puerto ni acoplar a `execute-process`; `KaizenSignalSinkPort` (contrato + `FakeKaizenSignalSink`; consumo real Ola 3). Adaptador base de fuente: ledger `.SddIA/telemetry/executions/` vía `cumulo.paths.json` (`telemetryRoot`); adaptador opcional vía `EventManagerPort`. |
| **L-ITEM** | ¿Consulta por ítem? | `sddia-qa telemetry-rollup --tracker-ref <ID> --json`. Agrega corridas con `tracker_ref == ID`. Salida: `runs_total`; `rework_ratio` (L-REWORK); fases con `status ∈ {blocked}` (conteo/listado); `friction_codes[]` con conteo; `llm_usage` separando `provider_reported` de `unavailable` (L-LLM). |
| **L-REWORK** | ¿Fórmula fija de `rework_ratio`? | `rework_ratio = rework_duration_ms / total_duration_ms` donde `total_duration_ms = Σ duration_ms` de todas las corridas del ítem; `rework_duration_ms = Σ duration_ms` de corridas con `status ∈ {failed, blocked}` **más** Σ `duration_ms` de re-ejecuciones del mismo `process_name` tras la primera corrida de ese `process_name` en el conjunto filtrado (ordenadas por `started_at_utc` asc, desempate `execution_id` asc). Si `total_duration_ms == 0` → `rework_ratio = 0.0` (no división por cero; no inventar coste). Tipo: número JSON estable (f64 serializado sin notación científica ad-hoc; claves ordenadas). |
| **L-WINDOW** | ¿Consulta por ventana? | `sddia-qa telemetry-rollup --since <ISO8601> --until <ISO8601> --json`. Incluye corridas con `finished_at_utc ∈ [since, until]` (cerrado en ambos extremos; parseo UTC estricto). Emite `p50`/`p90` de `duration_ms` por `process_name` y por `phase_name`; Pareto de `friction_codes` por `frecuencia × duration_ms_impactada` (L-PCTL / L-PARETO). Contrato de ventana documentado y consumible por MAN-47 bloque D **sin** `est_cost_usd` estimado. |
| **L-PCTL** | ¿Cómo se calculan p50/p90? | Sobre la muestra ordenada ascendente de `duration_ms` (i64): índice nearest-rank `idx(p) = floor((n - 1) * p)` con `p ∈ {0.5, 0.9}`; valor = `sorted[idx]`. Cubrir n=1, n par, n impar en tests. Muestra vacía → omitir serie o emitir objeto vacío de percentiles (no error; coherente con ledger vacío → agregados vacíos). |
| **L-PARETO** | ¿Orden del Pareto de fricciones? | Por cada código (`FrictionCode` / `code`): `frequency` = nº de apariciones en `friction_codes[]` de corridas en ventana; `duration_ms_impacted` = Σ `duration_ms` de corridas que contienen ese código; `score = frequency * duration_ms_impacted`. Orden descendente por `score`; empate → `code` asc lex. |
| **L-LLM** | ¿Cómo se agrega `llm_usage` (Filtro A)? | Separar filas `source: provider_reported` de `source: unavailable`. **Prohibido** estimar tokens/coste de las `unavailable`. Totales (`tokens_prompt_total`, `tokens_completion_total`, `cost_usd` si aplica) solo sobre `provider_reported` con valores no-null. Informar `coverage = provider_reported_count / runs_total` (f64; `runs_total==0` → `coverage = 0.0`). |
| **L-CLI** | ¿Vía de exposición? | **Única** en esta ola: subcomando `telemetry-rollup` de `sddia-qa` (precedente `merge-thermo-timings` / `merge_thermo_timings.rs`). Composition root en el binario `sddia-qa`. Flags: `--tracker-ref` **xor** (`--since` + `--until`); `--json` obligatorio para salida máquina. **No** alta de cápsula JSON I/O v2 aparte; **no** entrada nueva en `SddIA/tools/index.md`. MAN-59/`sddia-io` disponible pero no se añade cápsula dedicada. |
| **L-OUT** | ¿Formato y determinismo? | JSON con claves ordenadas (serde/`BTreeMap` o serialización canónica equivalente). Dos ejecuciones sobre el mismo ledger → salida **byte a byte** idéntica. Ledger vacío / sin matches → agregados vacíos + `exitCode: 0` (no error). Adaptadores I/O fuera del núcleo (composition root). |
| **L-TEST** | ¿Suite? | 100 % en memoria con `FakeTelemetrySource`, `FakeRollupOutput`, `FakeClock`, `FakeKaizenSignalSink`; <1 ms/test. Cubre L-PCTL (pares/impares/un elemento), L-REWORK (repetidas/bloqueadas), L-PARETO ordenado, L-LLM sin estimar `unavailable`. |
| **L-SCOPE** | ¿Qué queda fuera? | Eventos de dominio / suscriptores / `docs/audits/` (Ola 3); síntesis causal, LanceDB y watermark `evolution-audit` (MAN-47); cambiar umbrales de AUT-158/AUT-159; lógica nueva bajo `SddIA/engine/execute-process/src/` (MAN-30); cápsula dedicada `capsule-json-io` para este rollup. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-CRATE | `sddia-telemetry-rollup` en `SddIA/engine/` y listado en `default-members`; núcleo sin FS/process/SystemTime/Instant. |
| AC-PORTS | Puertos L-PORTS inyectados; `ClockPort`/`FakeClock` reutilizados de `sddia-process-guard`; fakes de test presentes. |
| AC-ITEM | `sddia-qa telemetry-rollup --tracker-ref <ID> --json` → JSON estable + exit 0 sobre ledger fixture; campos L-ITEM/L-REWORK/L-LLM. |
| AC-WINDOW | `sddia-qa telemetry-rollup --since … --until … --json` → p50/p90 + Pareto; contrato consumible por MAN-47 bloque D sin `est_cost_usd` estimado. |
| AC-EMPTY | Ledger vacío o sin matches → agregados vacíos, `exitCode: 0`. |
| AC-DET | Dos ejecuciones mismo ledger → salida byte a byte idéntica; claves ordenadas. |
| AC-TEST | Suite in-memory <1 ms/test cubre percentiles, rework, Pareto, separación LLM. |
| AC-INDEX | Sin alta de cápsula nueva en `SddIA/tools/index.md`; `verify-compiled-capsules` sin regresión (`stale_count: 0` si aplica). |
| AC-ALIGN | 0 LLM; DI por puertos; cero lógica nueva en `execute-process/src/` (Filtro A / DA-2 / MAN-30). |

## D3 — Fuera de alcance

- Eventos de dominio / suscriptores / materialización bajo `docs/audits/` (Ola 3).
- Síntesis causal, LanceDB y watermark del proceso `evolution-audit` (MAN-47; solo contrato de ventana como fuente).
- Mutar umbrales de silencio / hard cap (AUT-158) o `loop_detected` (AUT-159).
- Lógica nueva bajo `SddIA/engine/execute-process/src/`.
- Cápsula JSON I/O v2 dedicada / entrada en `tools/index.md` para este rollup.
- Sustituir salud por entidad de `radamanto-batch` / `process_telemetry_file`.

## D4 — Dependencias

- **AUT-163** — contrato `ProcessExecutionTelemetry` + ledger `.SddIA/telemetry/executions/` (schema presente; `telemetryRoot` en cumulo).
- **AUT-158** / **AUT-159** — umbrales a calibrar con datos del rollup; patrón `ClockPort`/`FakeClock` a reutilizar.
- **MAN-47** — consumidor del rollup de ventana (ETL `evolution-audit`; no implementado aquí).
- **MAN-30** — crate independiente fuera de `execute-process`.
- **MAN-59** / `SddIA/sddia-io` — disponible; esta ola no añade cápsula dedicada.

## D5 — Evidencia verificada (Estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Schema Ola 1 presente | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` (`x-sddia` / `LlmUsageSourceDto` `provider_reported`\|`unavailable`). |
| `telemetryRoot` | `SddIA/core/cumulo.paths.json` → `paths.telemetryRoot: ".SddIA/telemetry/"`; ledger `.SddIA/telemetry/executions/` existe. |
| `ClockPort` / `FakeClock` | `SddIA/engine/sddia-process-guard/src/ports/clock.rs`; `.../testing/fake_clock.rs`. |
| Sin crate rollup aún | `SddIA/engine/` solo `execute-process` + `sddia-process-guard`. |
| Precedente CLI QA | `SddIA/tools/sddia-qa/src/merge_thermo_timings.rs` + dispatch en `main.rs`; **no** existe aún `telemetry-rollup`. |
| `default-members` | Incluye `engine/sddia-process-guard` y `tools/sddia-qa`; pendiente alta `engine/sddia-telemetry-rollup`. |
| Fuera de tocar | `SddIA/engine/execute-process/src/` (MAN-30); umbrales AUT-158/159; `docs/audits/` (Ola 3). |
