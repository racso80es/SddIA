---
feature_name: aut-352
created: "2026-12-29"
process: bug-fix
branch_name: fix/aut-352
persist_ref: docs/fixes/aut-352
tracker_ref: AUT-352
execution_id: "43b68764-5bdc-41b0-9df3-3fd3ce78e126"
agent: tekton
---

# Implementación — AUT-352

## T1 — CLI `--help` y resume con `--inputs-file`

- `main.rs`: intercepta `--help`/`-h` antes de lifecycle y `parse_args`; imprime `cli_usage_text` en stderr; exit 0.
- `cli_async.rs`: `cli_usage_text` / `argv_requests_help`; `load_overlay_inputs` fail-closed (`--inputs-file requiere valor`, mutual exclusion con `--inputs`, `read_inputs_file`); `run_resume` hidrata `execution_id` desde overlay si falta el flag (flag gana).
- `sddia-run.sh`: sin cambios (reenvío argv al orquestador).

## T2 — `PROVIDER_TIMEOUT` → `interrupted` reanudable

- `agent_runtime.rs` `execute_cli_subcommand`: stdin timeout y `WaitChildOutcome::Timeout` → `status: interrupted` + `error_code: PROVIDER_TIMEOUT`.
- Normalize JSON del runtime: admite `interrupted`; remapea `failed` clasificado como timeout a `interrupted`; clasifica `error_code` también en fases `interrupted`.
- `finish_agent_entry`: PPR Triaje/Cosecha con timeout mantiene `fail_soft: true` aunque el status sea `interrupted`.

## Vacunas `--lib` (`aut352_`, 10 tests)

Help, hydrate resume, inputs-file requiere valor, flag gana, ledger resumable, timeout wait/JSON, quota sigue failed, PPR fail-soft.

## Touchpoints

| Fichero | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/main.rs` | Early `--help`/`-h` |
| `SddIA/engine/execute-process/src/engine/cli_async.rs` | Usage, overlay fail-closed, hydrate id, tests |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | Timeout→interrupted, JSON normalize, fail-soft PPR, tests |