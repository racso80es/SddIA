---
feature_name: aut-222-pr-resealed-proof-lookup
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-222-pr-resealed-proof-lookup
persist_ref: docs/fixes/aut-222-pr-resealed-proof-lookup
tracker_ref: AUT-222
execution_id: "8423ed3f-3a34-46a5-9e66-4893162fbfcf"
agent: tekton
verdict: ok
phases_closed:
  - H1
  - H2
---

# Execution — AUT-222

## Invocaciones

1. `SDDIA_ALLOW_STALE_RUNTIME=0 SDDIA_AGENT_RELAY_IDE=1 ./sddia-run.sh --process bug-fix --foreground --inputs-file /tmp/aut222_bugfix_inputs.json` — `execution_id` `8423ed3f-3a34-46a5-9e66-4893162fbfcf`, workspace-init; fases agente en relay (diseño simulado, ejecución IDE).

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `cargo test -p execute-process --lib emit_resealed_links_presented_event_id` | **ok** |
| `cargo build --release -p execute-process` (`RUSTFLAGS=-D warnings`) | **ok** |
| `execute-process --seal-capsules` (`write_genome: false`, `write_witness: true`, `names`: execute-process, sddia-qa) | **ok** |
| KA-TOR-01 `verify-compiled-capsules --json` | **ok** — 41/41, `stale_count: 0` |