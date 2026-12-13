---
feature_name: aut-242-friction-dedupe-filename-hash
created: "2026-12-13"
process: bug-fix
phase: execution
branch_name: fix/aut-242-friction-dedupe-filename-hash
persist_ref: docs/fixes/aut-242-friction-dedupe-filename-hash
tracker_ref: AUT-242
document_id: PBI-CORE-FRICTION-DEDUPE-FILENAME-HASH
execution_id: "c2a614f1-0494-45ca-bfba-75084cb4fa82"
agent: tekton
status: forge-complete
phases_closed:
  - id: H1
    status: done
  - id: H2
    status: done
  - id: H3
    status: done
  - id: H4
    status: done
---

# Execution — AUT-242

## Invocaciones

1. `SDDIA_ALLOW_STALE_RUNTIME=0 SDDIA_AGENT_RELAY_IDE=1 ./sddia-run.sh --process bug-fix --foreground --inputs-file /tmp/aut242_bugfix.json` — `execution_id` `c2a614f1-0494-45ca-bfba-75084cb4fa82`, rama `fix/aut-242-friction-dedupe-filename-hash`. Fricción: primer `workspace-init` abortó por worktree sucio (impl en `main`); relevo vía `git stash` + segundo intento.
2. Relevo IDE Tekton H1–H4 + oráculos locales.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `cargo test -p sddia-telemetry-rollup --lib` | **ok** — 28 passed, 0 failed |
| `cargo test -p sddia-qa --lib` | **ok** — 6 passed, 0 failed |
| `cargo build --release` (9 crates stale) | **ok** |
| `execute-process --seal-capsules` (9 nombres) | **ok** |
| `sddia-qa verify-compiled-capsules --json` | **ok** — 41/41, `stale_count: 0`, `missing_count: 0` |