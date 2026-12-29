---
feature_name: cursor-model-telemetry-seal
created: "2026-12-29"
updated: "2026-12-29"
process: feature
purpose: Materialización Tekton — sello L-SEAL de provider/model verificados y desglose aditivo by_provider_model (AUT-346)
branch_name: feat/cursor-model-telemetry-seal
persist_ref: docs/features/cursor-model-telemetry-seal
pbi_ref: AUT-346
tracker_ref: AUT-346
document_id: PBI-CORE-UBUF-4-CURSOR-MODEL-TELEMETRY-SEAL
execution_id: "7df7c609-4c64-475b-a2ee-b42f9aa6ff9a"
refinement_execution_id: "a3532db5-0c94-427e-80f7-b83c3b7ca468"
agent: tekton
agents: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
baseline_sha: 857d7cf2
depends_on: []
related:
  - AUT-169
  - AUT-353
---

# Implementation — cursor-model-telemetry-seal (`AUT-346`)

## Resumen

Se sella `provider`/`model` verificados en `data.usage` del wrapper y, por el peaje vivo, en `llm_usage` del ledger. El rollup gana cubos aditivos `(provider, model)`. CLI sigue sin `--model`. `SddIA/sddia-io` permanece en ABI 1.1.0 (`0 B`). El id local `resolved_model` no entra al sello.

PBI leído: canal `.SddIA/state/tracker-outbound/AUT-346.jsonl` y semilla `.SddIA/workspaces/refine-item/a3532db5-0c94-427e-80f7-b83c3b7ca468/item.refined.md`. El fichero literal `AUT-346` no existía en el piloto.

## Cambios por superficie

### Wrapper (`SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`)

- `_nonempty_str`, `invoked_adapter_provider(backend, cli_bin)`, `seal_verified_llm_attrs`.
- Precedencia L-SEAL por campo: literal en `usage`; si falta `model`, terminal CLI; si falta `provider`, terminal CLI y luego adaptador (`cursor` solo si argv0 ∈ {`cursor-agent`,`agent`} o backend `sdk`). Custom CLI / mock omiten.
- Cableado en éxito de `run_agent_phase`: `normalize_provider_usage` → `seal_verified_llm_attrs`. MOCK no inventa `usage`.
- `run_cli` / `resolve_cli` / `_ensure_structured_output_flags` siguen sin `--model` (L-RESOLVE-SURFACE). SDK no sella el requested.
- Tests: `SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py` (casos §1.4).

### Peaje (`SddIA/engine/sddia-aduana/src/engine/execution_telemetry_peaje.rs`)

- `provider_usage_from_state` y `build_peaje_execution_telemetry` elevados a `pub`.
- Sigue leyendo solo `/data/usage` y `/result/data/usage`. No lee `resolved_model`, `backend` ni `llm_provider` de fase.
- Tests S1–S4 `aut346_*` en aduana.
- Espejo reexport: `SddIA/engine/execute-process/src/engine/execution_telemetry_peaje.rs` (mismos 4 casos `--lib`).
- Ledger persist sin cambio de schema. `build_llm_usage_from_provider` intacto en `sddia-io`.

### Rollup (`sddia-telemetry-rollup`)

- `LlmProviderModelBucketDto` + `LlmUsageRollupDto.by_provider_model`.
- `#[serde(default, skip_serializing_if = "Vec::is_empty")]`: históricos sin clave → `[]`; cubos vacíos no se re-serializan (identidad byte AUT-249 de rollups diarios).
- `aggregate_llm`: cubos solo ProviderReported con ambos literales trim no vacíos; unsealed no crea cubo; orden `BTreeMap`; `empty()` inicializa `vec![]`.
- Reexport de `LlmProviderModelBucketDto` en `lib.rs`.
- Proyección `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` intacta (serializa el DTO). Tests `--lib` en `sddia-qa/src/lib.rs`: serializa cubos no vacíos; JSON histórico sin clave deserializa a `[]`.

### Radio P7 (AC-4)

`git_status` MCP no lista `SddIA/sddia-io`, handlers, Cargo.toml de execute-process/sddia-qa, `sddia-core`, `sddia-core-memory` ni `lancedb-memory-adapter`.

## Fuera de alcance (respetado)

Inyección `--model` CLI; sello del id local; bump ABI; F4/F5/reindex/AUT-323; semillas `docs/todos/`; commits git crudos.
