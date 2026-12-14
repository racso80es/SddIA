---

feature_name: aut-234-kaizen-cursor-runtime-popen-stream
created: "2026-12-14"
updated: "2026-12-14"
process: feature
purpose: Forja Tekton — Popen anti-deadlock, pared/margen timeout, agent_stream.ndjson (AUT-234)
branch_name: feat/aut-234-kaizen-cursor-runtime-popen-stream
persist_ref: docs/features/aut-234-kaizen-cursor-runtime-popen-stream
tracker_ref: AUT-234
document_id: PBI-KAIZEN-CURSOR-RUNTIME-POPEN-STREAM
agents: tekton
phase: Ejecución
status: forged
norm_ref: features-documentation-pattern
execution_id: "aut234-lib-integration"
---
# Implementation — aut-234-kaizen-cursor-runtime-popen-stream

## Touchpoints

| Path | Mutación |
|------|----------|
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | `drain_popen_with_wall` (stdout+stderr concurrente + deadline + kill); rewire `stream_infer_tokens`; `resolve_agent_stream_path` + `append_agent_stream_lines`; cableado en `run_agent_phase` (también captura parcial failed/timeout). |
| `SddIA/scripts/tools/test_kalma2_runtime_timeout.py` | PY-D1 / PY-W1 / PY-N1 / PY-M1 (`Aut234PopenStreamTests`). |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | Test RS-M1 `parent_timeout_margin_vs_python_default_rs_m1` (660≥600+60; floor 2400); sin bajar defaults. |
| `docs/features/aut-234-kaizen-cursor-runtime-popen-stream/oracle-red.log` | Ola 0 rojo documentado. |

## Contratos

- Path NDJSON: `{workspace_path}/agent_stream.ndjson` → else `{persist_dir}/agent_stream.ndjson` → else skip fail-soft.
- Timeout infer: pared desde spawn; outcome `timeout` → `[infer timeout]` terminal (no soft).
- Margen: Rust `DEFAULT_TIMEOUT_SECS=660` vs Py default `600`; `MIN_EXECUTION_TIMEOUT_SECS=2400` alineado.
- AUT-169 peaje/`data.usage` y `_agent_handoff.md`: no tocados.

## Fuera de alcance (respetado)

`cursor_sdk` redesign; semillas `docs/todos/`; bypass Cerbero; peaje usage AUT-169.
