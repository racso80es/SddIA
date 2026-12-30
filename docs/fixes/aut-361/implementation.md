---
feature_name: aut-361
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-361
persist_ref: docs/fixes/aut-361
tracker_ref: AUT-361
pbi_ref: AUT-361
execution_id: "0602923e-c337-4077-9139-0bbe644cb99f"
agent: tekton
phase: Ejecución
status: forge-blocked-oracles
norm_ref: features-documentation-pattern
related:
  - AUT-346
  - AUT-166
  - AUT-169
items:
  - SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
  - SddIA/scripts/tools/test_kalma2_runtime_aut361.py
  - SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py
  - docs/fixes/aut-361/oracle-red.log
  - docs/fixes/aut-361/oracle-green.log
  - docs/fixes/aut-361/implementation.md
  - docs/fixes/aut-361/execution.md
---

# Implementación — AUT-361

PBI: canal único `.SddIA/state/tracker-outbound/AUT-361.jsonl`; fichero local `AUT-361` ausente. Contrato: `spec.md` + `plan.md` + semilla BUG-RT-1. `sw_cycle_persist` → `docs/fixes/aut-361` (`legacy_alias: false`).

## T0 — Ola 0 oráculos en rojo

Evidencia en `docs/fixes/aut-361/oracle-red.log`. `fs_read` confirmó `-f` sólo dentro de `if use_mcp`, spawn CLI sin `--model`, `resolve_phase_model` ignorando `doc.resolved_model`, y phase_reports Dedalo `reasoning` de AUT-358 / AUT-359 / AUT-361 con `resolved_model: composer-2.5`. Vacuna `test_kalma2_runtime_aut361.py` añadida antes de mutar `run_cli` / `run_agent_phase`. Unittest rojo: `NO EJECUTADO` / `Shell Rejected` (`python3` y `shell-executor` denegados por Cerbero en MCP `run_check`).

## T1 — D1–D3 `-f` headless sin MCP

- `_ensure_headless_force_flag`: si argv0 es `cursor-agent`/`agent` y faltan `-f`/`--force`, inserta `-f` antes de `--print`. Idempotente. Custom CLI: no-op.
- `run_cli` aplica ese helper siempre. `_ensure_mcp_cli_flags` sigue aportando `--approve-mcps` y puede reinsertar `-f` (idempotente). `--workspace` y `--approve-mcps` siguen sólo con `use_mcp`.
- `_ensure_noninteractive_agent_flags` sigue añadiendo `--trust` en `resolve_cli`. CHAT_STREAM wake (`run_cli` sin MCP) recibe `-f` vía D2. `resolve_infer_cli` intacto.

## T2 — D4–D8 `--model` de despacho

- `resolve_dispatch_model(doc)`: `doc["resolved_model"]` string no vacío; si no, `resolve_phase_model(doc)`.
- `run_cli(..., model=None)`: si hay id, argv0 es `cursor-agent`/`agent` y `--model` no está ya, inserta `--model` y el id. No pisa un `--model` previo. Custom CLI: no inserta.
- `run_agent_phase` usa el id de despacho en CLI y SDK. Sobre éxito/fallo: `data.resolved_model` = ese id.
- L-SEAL: `seal_verified_llm_attrs` no lee el id de despacho. `usage.model` sólo si el terminal lo verifica.
- D8: `test_run_cli_and_resolve_cli_argv_have_no_model_flag` conserva `resolve_cli` / `_ensure_structured_output_flags` sin `--model`; `run_cli` acepta `model` y el mock de spawn exige `--model` + id.

## T3 — Vacunas

Fichero nuevo `SddIA/scripts/tools/test_kalma2_runtime_aut361.py` con prefijo `aut361_`:

| Vacuna | Oráculo previsto |
|--------|------------------|
| `aut361_run_cli_use_mcp_false_adds_force` | `use_mcp=False` → `-f`; sin `--approve-mcps` |
| `aut361_run_cli_use_mcp_true_keeps_approve_and_force` | `use_mcp=True` → `-f` y `--approve-mcps` |
| `aut361_run_cli_passes_model_flag` | `model=claude-opus-5-5` → `--model` + id |
| `aut361_dispatch_prefers_payload_resolved_model` | payload gana al fallback |
| `aut361_envelope_does_not_overwrite_payload_model` | sobre = payload; `usage` sin `model` |
| `aut361_custom_cli_skips_force_and_model` | custom CLI sin flags inventados |

Oráculos gobernados de esta sesión:

- MCP `git_status`: runtime + tests + persist AUT-361
- `sddia-qa run-cargo-test --lib aut346`: 4 passed
- `verify-compiled-capsules --json`: `success: true`, `stale_count: 0`, `binary_count: 42`
- unittest Python (`aut361`, llm_usage, timeout): `NO EJECUTADO` / `Shell Rejected`

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | D1–D6 |
| `SddIA/scripts/tools/test_kalma2_runtime_aut361.py` | vacunas `aut361_*` |
| `SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py` | D8 |
| `docs/fixes/aut-361/` | oracle-red/green, implementation, execution |
| `agent_runtime.rs` / peaje / genoma / `docs/todos/` | no tocados |

## KA-TOR-01

`verify-compiled-capsules --json`: `success: true`; `stale_count: 0`. Sin rebuild de crates (D10).
