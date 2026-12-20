---
feature_name: bounded-agent-memory-query
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/bounded-agent-memory-query
persist_ref: docs/features/bounded-agent-memory-query
pbi_ref: AUT-307
document_id: PBI-MEM2-04
execution_id: "39930f74-d618-4cef-a4ba-a8ea6499901b"
agent: tekton
phase: ide-implementation
status: ready-for-resume
---

# Implementación — bounded-agent-memory-query

## Cambios de motor (`execute-process`)

- Nuevo `engine/bounded_agent_memory.rs`: presupuesto fijo `max_results=4`, `top_k=4`, `max_tokens=800`, `status=active`; elegibilidad `stabilization`/`design`/`verification`; exclusión fase `execution` (Tekton) con `memory_query_skipped`.
- `query_bounded_atoms` + normalización de provenance (`trust_tier`, `source_fingerprint`, `source_uri` relativo) y outcome `Inject`/`Abstain`.
- Puente productivo `atoms.query` vía `invoke_tool_capsule_json` (filtro-only, `query_text` opcional desde semilla de inputs).
- `agent_runtime::invoke_agent_phase` enriquece payload `AGENT_PHASE` con `bounded_cognitive_memory` antes del CLI runtime.

## Prótesis Cursor

- `kalma2-agent-runtime-cursor.py`: `render_bounded_cognitive_memory_section` + inserción en `build_prompt` solo ante outcome `inject`; omisión total en Tekton/Abstain.

## Pruebas y verificación local

- `cargo test -p execute-process --lib bounded_agent_memory`: 7 tests (AC-1…AC-4).
- Smoke Python aislado: Inject / Abstain / skip Tekton en formateador de prompt.
- Release selectivo: `-p execute-process`, `-p sddia-qa`; seal `--seal-capsules` con `write_witness: true`.
- KA-TOR-01: `binary_count=41`, `crate_count=41`, `stale_count=0`, `missing_count=0`, `success=true`.
- DCC: `run-dcc-pre-pr-validation-suite.sh` exit 0 → `oracle-green.log`.