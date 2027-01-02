---
feature_name: aut-383
process: bug-fix
phase: execution
agent: tekton
execution_id: "31979b96-f645-4443-bf33-7645b52b119f"
verdict: blocked
persist_ref: docs/fixes/aut-383
---

# Execution — AUT-383 (`31979b96-f645-4443-bf33-7645b52b119f`)

## Git (MCP `git_status`)

- Rama: `fix/aut-383` (porcelain del piloto).
- Modificados: `pull_request_review.rs`, `residual_runner.rs`.
- Nuevos: `tests/aut383_ppr_attestation_order.rs`, artefactos bajo `docs/fixes/aut-383/`.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa run-cargo-test … -p execute-process aut383_` | **ok** (6/6) |
| `--lib promote_verdict_after_veredicto_enables_pre_handoff_attestation` | ok |
| `--lib handoff_skips_without_verdict` | ok |
| `--lib maybe_emit_skips_when_promote_false` | ok |
| `--lib aut354_ac3_p7_line_budget` | ok |
| `verify-contracts-parity --json` | ok (`checked_schemas: 19`) |
| `verify-compiled-capsules --json` | **NO OK** — `stale_count: 2` (`execute-process`, `sddia-qa` `source_drift`); rebuild release no disponible en whitelist `run_check` (Cerbero deniega `cargo` / `shell-executor`) |

## Veredicto Tekton

**blocked** — lógica y tests AC-1..AC-5 (excepto recompilación release KA-TOR-01) materializados; falta `cargo build --release -p execute-process` (y `sddia-qa`) en el entorno gobernado para cerrar cápsulas.

## Ola 0

`oracle-red.log` no volcado (suite `aut383_*` introducida ya contra HEAD con expectativas post-fix); ver `oracle-green.log`.
