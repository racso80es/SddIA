---
feature_name: aut-169-telemetry-llm-usage-capture
created: "2026-12-05"
process: feature
purpose: Materialización Tekton — captura llm_usage real + peaje suma + LlmUsage v1.1.0 + rollup cached
branch_name: feat/aut-169-telemetry-llm-usage-capture
persist_ref: docs/features/aut-169-telemetry-llm-usage-capture
tracker_ref: AUT-169
document_id: PBI-CORE-TELEMETRY-LLM-USAGE-CAPTURE
execution_id: "d7e91ee2-ef0b-4d65-a8c8-1c11b120c2dc"
agent: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-169-telemetry-llm-usage-capture (`AUT-169`)

## Resumen

Se habilita captura literal de uso LLM desde el CLI headless (`stream-json`), se propaga sumando fases en el peaje hacia el ledger, y se extiende el contrato/agregados con `cached_tokens` / `model` / `provider` sin inventar ceros (Filtro A).

## Cambios por superficie

### Wrapper (`SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`)

- `_ensure_structured_output_flags`: añade `--output-format stream-json` a `cursor-agent`/`agent` sin duplicar.
- `parse_cli_structured_stdout` / `normalize_provider_usage`: NDJSON/JSON → literales snake_case; omite ausentes; **no** mapea `cacheWriteTokens` a agregables.
- `run_agent_phase`: si hay literales, emite `data.usage`; mock sigue sin inventar usage.
- Tests: `SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py`.

### Contrato `LlmUsage` v1.1.0

- DTO + schema + `SCHEMA_VERSION` → `1.1.0` (`cached_tokens`, `model`, `provider`).
- `build_llm_usage_from_provider`: alias camelCase/cache; `provider_reported` si hay numérico **o** atributo; vacío → `unavailable` + `None`.
- Gate: `verify-contracts-parity` match `@1.1.0`.

### Peaje (`execution_telemetry_peaje.rs`)

- `provider_usage_from_state` **suma** literales multi-fase (ya no last-wins).
- `model`/`provider`: único estable; si divergen → último con usage.
- `thermodynamic_cost` last-wins solo como fallback si no hay usage de fases / coste.
- Cero agregación cards/rollups en `execute-process` (MAN-30).

### Rollup (`sddia-telemetry-rollup`)

- `LlmUsageRollupDto.tokens_cached_total`.
- `aggregate_llm` suma `cached_tokens` solo en `ProviderReported` con `Some`; `Unavailable` no contamina con `0`.

## Fuera de alcance (respetado)

Heurísticas por caracteres; paneles web; alertas Telegram/Kalma2; semillas `docs/todos/`.
