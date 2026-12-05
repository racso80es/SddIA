---
feature_name: aut-169-telemetry-llm-usage-capture
created: "2026-12-05"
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
refinement: refined
refinement_execution_id: "75587133-9bd5-4e59-abb9-e7162412cb97"
project_slug: core
wave: ola-4
---

# Objetivos — aut-169-telemetry-llm-usage-capture

## Objetivo

Capturar y propagar métricas reales de uso LLM (`input_tokens`, `output_tokens`, `cached_tokens`, `cost_usd`, `model`, `provider`) desde el runtime headless hacia los sobres `.SddIA/telemetry/executions/` y los agregados (`cards/` / `rollups/`), sustituyendo `source: unavailable` cuando el proveedor exponga el dato y preservando Filtro A (nunca `0` inventado) cuando no lo haga.

## Alcance

1. **Captura en wrapper** (`SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`) — habilitar/parsear salida estructurada del CLI headless; emitir `data.usage` solo con literales del proveedor.
2. **Propagación en `execute-process`** — traslado del bloque normalizado desde fases `agent-runtime` al ledger `executions/<YYYY-MM-DD>/<exec_id>.json` (`provider_reported` vs `unavailable`); suma de literales numéricos multi-fase (no last-wins ciego).
3. **Contrato LlmUsage v1.1.0** — extender schema/DTO con `cached_tokens`, `model`, `provider` (nullable); paridad `verify-contracts-parity`.
4. **Agregación** — verificar `sddia-telemetry-rollup` (`SddIA/engine/sddia-telemetry-rollup/` vía `sddia-qa telemetry-rollup`); extender totales de `cached_tokens` si entra en schema; no mezclar `unavailable` como `0`.
5. **Tests deterministas** — JSON con tokens, sin tokens, agregación mixta.

## Fuera de alcance

- Estimaciones heurísticas por caracteres.
- Paneles web o alertas Telegram/Kalma2.
- Rediseño reactivo AUT-165 / umbrales AUT-158–159.
- Inventar `cost_usd` con tarifas locales.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | CLI con métricas → ledger `llm_usage.source = "provider_reported"` con valores exactos. |
| AC-2 | Sin métricas → `unavailable` / `null` (nunca `0` inventado). |
| AC-3 | `sddia-qa telemetry-rollup --tracker-ref <ITEM> --json` agrega totales reales y conteos available vs unavailable. |
| AC-4 | Tests unitarios: con tokens, sin tokens, agregación mixta. |
| AC-SCHEMA | Schema/DTO v1.1.0 + `verify-contracts-parity` verde. |

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Filtro A / DA-2: cero valores inventados; ledger fail-soft; rutas vía `cumulo.paths.json`.
- MAN-30: peaje mínimo; agregación en `sddia-telemetry-rollup`, no lógica nueva de agregación en el motor.

## Dependencias

- [AUT-165](https://linear.app/oscar-perez/issue/AUT-165) — cards/rollups reactivos.
- [AUT-164](https://linear.app/oscar-perez/issue/AUT-164) — `sddia-telemetry-rollup` + cobertura LLM.
- [AUT-163](https://linear.app/oscar-perez/issue/AUT-163) — contrato + ledger + peaje `/data/usage`.
- [AUT-166](https://linear.app/oscar-perez/issue/AUT-166) — related.
- Rutas: `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`, `SddIA/engine/execute-process/src/`, `SddIA/engine/sddia-telemetry-rollup/`, `SddIA/sddia-io/src/execution_telemetry_contracts.rs`, `SddIA/contracts/sddia.process.execution-telemetry.schema.json`, `.SddIA/telemetry/{executions,cards,rollups}`.
