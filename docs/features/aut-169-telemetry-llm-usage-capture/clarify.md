---
feature_name: aut-169-telemetry-llm-usage-capture
created: "2026-12-05"
purpose: Estabilización de requisitos — captura real llm_usage desde runtime headless (AUT-169 / Ola 4)
process: feature
branch_name: feat/aut-169-telemetry-llm-usage-capture
persist_ref: docs/features/aut-169-telemetry-llm-usage-capture
document_id: PBI-CORE-TELEMETRY-LLM-USAGE-CAPTURE
tracker_ref: AUT-169
depends_on:
  - AUT-165
related:
  - AUT-163
  - AUT-164
  - AUT-165
  - AUT-166
execution_id: "d7e91ee2-ef0b-4d65-a8c8-1c11b120c2dc"
refinement_execution_id: "75587133-9bd5-4e59-abb9-e7162412cb97"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-169-telemetry-llm-usage-capture

Semilla `PBI-CORE-TELEMETRY-LLM-USAGE-CAPTURE` (AUT-169), refinada 2026-12-05. Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

Las olas 1–3 tipan, agregan y explotan `ProcessExecutionTelemetry`, pero en producción el peaje queda en `llm_usage.source: unavailable` y los cards muestran `provider_reported_count: 0` / `coverage: 0.0` (p. ej. `.SddIA/telemetry/cards/AUT-165.json`). El peaje ya mira `phase_reports[].runtime_response` en `/data/usage` o `/result/data/usage` (`execution_telemetry_peaje.rs`), y el rollup ya separa `provider_reported` de `unavailable` sin estimar (`llm_coverage.rs`). Falta el eslabón de **captura real** en el wrapper headless `kalma2-agent-runtime-cursor.py`: el sobre `emit(success, data, …)` no incluye `data.usage`, y no se habilita/parsea la salida estructurada del CLI con tokens/coste cuando el proveedor los expone.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-CAPTURE** | ¿Dónde se captura el uso LLM real? | En `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` (modo AGENT_PHASE / CLI headless). Habilitar salida estructurada del CLI (JSON / eventos de cierre del proveedor) y parsear **solo literales** presentes. Si hay métricas → incluir en el sobre emitido `data.usage` (objeto) con campos canónicos; si no → **omitir** `usage` (no emitir `0`). El peaje existente lee `/data/usage` vía `runtime_response`. |
| **L-FIELDS** | ¿Qué campos formales viven en `LlmUsage`? | Contrato tipado (extiende AUT-163): `source`, `input_tokens`, `output_tokens`, `total_tokens`, `cached_tokens`, `cost_usd`, `model`, `provider`. Todos los numéricos/atributos son `Option` / nullable. `source ∈ {provider_reported, unavailable}`. Schema + DTO (`sddia.process.execution-telemetry` / `LlmUsageDto`) suben a **v1.1.0** con `verify-contracts-parity` en verde; `additionalProperties`/`deny_unknown_fields` se mantienen. |
| **L-FILTER-A** | ¿Cuándo es `provider_reported` vs `unavailable`? | `provider_reported` **solo** si al menos un literal numérico (`input_tokens`\|`output_tokens`\|`total_tokens`\|`cached_tokens`\|`cost_usd`) o atributo (`model`\|`provider`) viene del proveedor/CLI. Ausencia total → `source: unavailable` y campos `null`/omitidos (**nunca** `0` inventado ni estimación por caracteres). Alias de entrada ya tolerados en `build_llm_usage_from_provider` (`prompt_tokens`, `completion_tokens`, `tokens_in`/`out`, `cost`) siguen válidos; se añaden alias literales para `cached_tokens` si el CLI los nombra distinto. |
| **L-PROPAGATE** | ¿Cómo llega al ledger de ejecución? | `execute-process` fase `agent-runtime` conserva `runtime_response` en `phase_reports`. Al cerrar, `provider_usage_from_state` + `build_llm_usage_from_provider` + ledger `.SddIA/telemetry/executions/<YYYY-MM-DD>/<exec_id>.json` (AUT-163). **Agregación intra-ejecución:** sumar literales numéricos no-null de todas las fases con `usage`; no sobrescribir “last-wins” sin sumar. `model`/`provider`: si hay un único valor distinto no-null, conservarlo; si hay varios distintos, conservar el del último reporte con usage (atribución; no inventar fusión). Fallo de parseo → omitir usage de esa fase (fail-soft; no inventar). |
| **L-ROLLUP** | ¿Qué hace el agregador? | `sddia-telemetry-rollup` (crate canónico `SddIA/engine/sddia-telemetry-rollup/`, CLI `sddia-qa telemetry-rollup`) **ya** cumple Filtro A en agregación (`provider_reported_count`, `unavailable_count`, `coverage`, totales solo sobre literales). Esta feature **verifica** y, si se añade `cached_tokens`, extiende el rollup con `tokens_cached_total: Option<u64>` (misma regla: solo suma `provider_reported` no-null; nunca trata `unavailable` como `0`). `model`/`provider` no se agregan numéricamente. Cards/rollups reaccionan sin cron (AUT-165). |
| **L-PATH** | ¿Ruta canónica del rollup? | Crate y lógica: `SddIA/engine/sddia-telemetry-rollup/`. Exposición CLI: `sddia-qa telemetry-rollup --tracker-ref <ITEM> --json`. La mención legacy `SddIA/tools/sddia-telemetry-rollup` en evidencias locked se interpreta como la superficie de consumo vía `sddia-qa` bajo `SddIA/tools/`, no como crate duplicado. |
| **L-TEST** | ¿Qué tests deterministas? | (1) Wrapper/parser: fixture stdout JSON **con** tokens → `data.usage` literales; fixture **sin** tokens → sin `usage` / no ceros. (2) Peaje: `runtime_response` con usage → ledger `source: provider_reported`; sin usage → `unavailable` + nulls. (3) Rollup mixto: 1 reported + 1 unavailable → conteos/coverage/totales sin contaminar con `0` falso; si aplica, `cached_tokens` solo suma literales. |
| **L-SCOPE** | ¿Qué queda fuera? | Estimaciones heurísticas por conteo de caracteres; paneles web; alertas Telegram/Kalma2; reescritura del bus reactivo AUT-165; cambiar umbrales AUT-158/159; inventar `cost_usd` desde tarifas locales. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-1 | Con métricas del CLI headless, `.SddIA/telemetry/executions/<fecha>/<exec_id>.json` tiene `llm_usage.source = "provider_reported"` y valores literales exactos (tokens/coste/atributos presentes). |
| AC-2 | Sin métricas del proveedor → `source: "unavailable"` y campos `null`/omitidos; nunca `0` sintético. |
| AC-3 | `sddia-qa telemetry-rollup --tracker-ref <ITEM> --json` agrega totales reales y expone `provider_reported_count` vs `unavailable_count` (+ `coverage`); no mezcla `unavailable` como `0`. |
| AC-4 | Suite unitaria determinista: JSON con tokens, JSON sin tokens, agregación mixta (y `cached_tokens` si entra en schema). |
| AC-SCHEMA | `LlmUsageDto` / schema v1.1.0 con `cached_tokens`, `model`, `provider`; `verify-contracts-parity` verde. |
| AC-ALIGN | Filtro A / DA-2; peaje sigue fail-soft; cero estimación; crate rollup sin lógica nueva en `execute-process` más allá de propagación/suma de literales ya cableada. |

## D3 — Fuera de alcance

- Estimación heurística de tokens/coste (prohibido Filtro A).
- Paneles web o alertas Telegram / Kalma2.
- Rediseño de eventos/suscriptores de AUT-165.
- Calibración automática de umbrales AUT-158 / AUT-159.
- Tarifas locales inventadas para rellenar `cost_usd`.

## D4 — Dependencias

- **AUT-165** — explotación reactiva cards/rollups (dependencia directa; ledger + rollup ya consumibles).
- **AUT-164** — agregador `sddia-telemetry-rollup` + L-LLM de cobertura.
- **AUT-163** — contrato `ProcessExecutionTelemetry` + ledger + peaje `/data/usage`.
- **AUT-166** — related (ola posterior / consumo); no bloquea estabilización ni captura.
- Wrapper: `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`.
- Propagación: `SddIA/engine/execute-process/src/engine/{agent_runtime,execution_telemetry_peaje,telemetry_execution_ledger}.rs`.
- DTOs: `SddIA/sddia-io/src/execution_telemetry_contracts.rs` + schema `SddIA/contracts/sddia.process.execution-telemetry.schema.json`.

## D5 — Evidencia verificada (Estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Cards con coverage 0.0 | `.SddIA/telemetry/cards/AUT-165.json` → `provider_reported_count: 0`, `unavailable_count: 48`, totales `null`. |
| Ledger real `unavailable` | `.SddIA/telemetry/executions/2026-12-05/0e7d876c-….json` → `llm_usage: { "source": "unavailable" }` sin tokens. |
| Peaje ya apunta a `/data/usage` | `SddIA/engine/execute-process/src/engine/execution_telemetry_peaje.rs` (`provider_usage_from_state`). |
| Builder Filtro A (sin ceros) | `SddIA/sddia-io/src/execution_telemetry_contracts.rs` (`build_llm_usage_from_provider`). |
| Schema v1.0.0 sin cached/model/provider | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` (`LlmUsageDto`: source + input/output/total/cost). |
| Rollup ya separa unavailable | `SddIA/engine/sddia-telemetry-rollup/src/engine/llm_coverage.rs` (+ test `does_not_estimate_unavailable`). |
| Wrapper sin `usage` / sin parse estructurado de tokens | `kalma2-agent-runtime-cursor.py`: `emit({success,data,error})`; sin claves `llm_usage`/`input_tokens`/`provider_reported`; sin `--output-format`/`stream-json`. |
| Crate rollup canónico | `SddIA/engine/sddia-telemetry-rollup/` (no existe `SddIA/tools/sddia-telemetry-rollup/` como crate). |
