---
feature_name: aut-248-daily-rollup-sha256-idempotence
created: "2026-12-14"
process: bug-fix
phase: execution
branch_name: fix/aut-248-daily-rollup-sha256-idempotence
persist_ref: docs/fixes/aut-248-daily-rollup-sha256-idempotence
tracker_ref: AUT-248
agent: tekton
status: forge-complete
execution_id: "f850acce-d858-4094-93cd-f1c70161b2dc"
phases_closed:
  - id: H1
    status: done
  - id: H2
    status: done
  - id: H3
    status: done
---

# Execution — AUT-248

## Invocaciones

1. `SDDIA_ALLOW_STALE_RUNTIME=0 SDDIA_AGENT_RELAY_IDE=1 ./sddia-run.sh --process bug-fix --inputs-file /tmp/aut248_bugfix.json` — `execution_id` `f850acce-d858-4094-93cd-f1c70161b2dc`, rama `fix/aut-248-daily-rollup-sha256-idempotence`.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa run-cargo-test -- -p sddia-telemetry-rollup --lib aut248` | **ok** — 4 passed, 0 failed |
| `cargo test -p sddia-telemetry-rollup --lib` | **ok** — 33 passed, 0 failed |
| `cargo test -p execute-process --lib` (paralelo, sin `--test-threads=1`) | **ok** — 1224 passed, 0 failed, 1 ignored |
| `cargo build --release -p sddia-telemetry-rollup -p execute-process -p sddia-qa` (`RUSTFLAGS=-D warnings`) | **ok** |
| `execute-process --seal-capsules` (`execute-process`, `sddia-qa`) | **ok** — `count_ok: 2` |
| `sddia-qa verify-compiled-capsules --json` | **ok** — 41/41, `stale_count: 0`, `missing_count: 0` |

## AUT-245

Sin emisión de fricción `UNCLASSIFIED` en `map_friction_code` durante la sesión de pruebas locales.