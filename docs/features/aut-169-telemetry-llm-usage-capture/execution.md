---
feature_name: aut-169-telemetry-llm-usage-capture
created: "2026-12-05"
process: feature
purpose: Evidencia de forja Tekton — oráculos MCP AUT-169
branch_name: feat/aut-169-telemetry-llm-usage-capture
persist_ref: docs/features/aut-169-telemetry-llm-usage-capture
tracker_ref: AUT-169
document_id: PBI-CORE-TELEMETRY-LLM-USAGE-CAPTURE
execution_id: "d7e91ee2-ef0b-4d65-a8c8-1c11b120c2dc"
agent: tekton
phase: Ejecución
status: forged
verdict: ok
norm_ref: features-documentation-pattern
---

# Execution — aut-169-telemetry-llm-usage-capture (`AUT-169`)

## Forja

| Tarea | Estado |
|-------|--------|
| T0 oracle-red.log | done (`docs/features/aut-169-telemetry-llm-usage-capture/oracle-red.log`) |
| T1 LlmUsage v1.1.0 + parity | done |
| T2 wrapper stream-json + parse | done |
| T3 peaje suma + rollup cached | done |
| T4 tests + docs | done (Python unittest vía MCP: Shell Rejected) |

## Oráculos MCP (gobernados)

### Baseline git — `git_status` → git-manager

```
 M SddIA/contracts/sddia.process.execution-telemetry.schema.json
 M SddIA/engine/execute-process/src/engine/execution_telemetry_peaje.rs
 M SddIA/engine/execute-process/src/engine/telemetry_reactive.rs
 M SddIA/engine/sddia-telemetry-rollup/src/engine/friction_cluster.rs
 M SddIA/engine/sddia-telemetry-rollup/src/engine/llm_coverage.rs
 M SddIA/engine/sddia-telemetry-rollup/src/engine/pareto.rs
 M SddIA/engine/sddia-telemetry-rollup/src/engine/rework.rs
 M SddIA/engine/sddia-telemetry-rollup/src/lib.rs
 M SddIA/engine/sddia-telemetry-rollup/src/types/report.rs
 M SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
 M SddIA/sddia-io/src/execution_telemetry_contracts.rs
 M SddIA/tools/sddia-qa/src/verify_contracts_parity.rs
?? SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py
?? docs/audits/AUT-169.md
?? docs/features/aut-169-telemetry-llm-usage-capture/
```

### `sddia-qa run-cargo-test` — sddia-io (`llm_usage`)

- executable: `SddIA/target/release/sddia-qa`
- result: **ok** — 6 passed (Filtro A, aliases cached/model/provider)

### `sddia-qa run-cargo-test` — execute-process (`provider_usage`)

- result: **ok** — 3 passed (single-phase, multi-phase sum, unavailable)

### `sddia-qa run-cargo-test` — sddia-telemetry-rollup `--lib`

- result: **ok** — 20 passed (`does_not_estimate_unavailable`, `mixed_cached_only_from_literals`, acceptance)

### `sddia-qa verify-contracts-parity --json`

- result: **ok** — `{"ok":true,"checked_schemas":14,"errors":[]}`

### `sddia-qa telemetry-rollup --tracker-ref AUT-169 --json`

- result: **ok** (exit 0) — ledger real: `provider_reported_count:0`, `unavailable_count:1`, totales `null` (Filtro A).
- Nota: binario **release** preexistente; campo `tokens_cached_total` cubierto por unitarios recompilados, no por este smoke estanco.

### Wrapper Python unittest vía MCP `run_check`

- executable: `python3` → **Shell Rejected** (`CERBERO_DENY: executable not in whitelist`)
- Marcador: `NO EJECUTADO` (oráculo MCP). Suite presente en `test_kalma2_runtime_llm_usage.py`.

## Git

Commit/push **no** ejecutados por Tekton vía git crudo; queda a cápsula `skill:git-manager` / handler PPR.

## Veredicto

**ok** — genoma materializado; oráculos Rust+parity+rollup CLI verdes; Python wrapper unittest sin vía MCP (marcado Shell Rejected, sin inventar éxito de ese oráculo).
