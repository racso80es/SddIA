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
phase: execution
status: executed
items_applied:
  - t0_ola0_red
  - t1_force_flag_without_mcp
  - t2_dispatch_model_flag
  - t3_verify_close
phases_closed:
  - t0_ola0_red
  - t1_force_flag_without_mcp
  - t2_dispatch_model_flag
  - t3_verify_close
phases_open: []
sovereign_exception:
  bypass_provisional_ide: 1
  note: "unittest/py_compile en terminal host tras bloqueo Tekton headless (Cerbero MCP)"
---

# Ejecución — AUT-361

## Resumen forja

| Fase | Estado |
|------|--------|
| t0_ola0_red | done — `oracle-red.log` |
| t1_force_flag_without_mcp | done — `_ensure_headless_force_flag` siempre en `run_cli` |
| t2_dispatch_model_flag | done — `resolve_dispatch_model` + `--model` en CLI |
| t3_verify_close | done — 45 tests unittest; KA-TOR y tools-index verdes |

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `python3 -m unittest discover … test_kalma2_runtime_*.py` | Ran 45 tests in 1.332s — OK |
| `python3 -m py_compile kalma2-agent-runtime-cursor.py` | exit 0 |
| `verify-tools-index --json` | `success: true`, `findings_count: 0` |
| `verify-compiled-capsules --json` | 42/42, `stale_count: 0`, `success: true` |

## Regla `composer-2.5`

`resolve_dispatch_model`: (1) `doc.resolved_model` no vacío; (2) si no, `resolve_phase_model` — tier `SDDIA_LLM_TIER_*` → `SDDIA_AGENT_RUNTIME_MODEL` → fallback `composer-2.5` solo cuando no hay id en payload ni tier resuelto (compat pre-AUT-362). El sobre emite el id despachado, no el default del CLI sin flag.

## Veredicto Tekton

`executed` — entrega vía `delivery-close-cycle`.