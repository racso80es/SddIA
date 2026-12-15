---
feature_name: aut-251-resume-relay-awaiting-agents
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-251-resume-relay-awaiting-agents
persist_ref: docs/fixes/aut-251-resume-relay-awaiting-agents
tracker_ref: AUT-251
execution_id: "6079427d-7ed5-4493-a839-1c04fbca5e1a"
phases:
  - id: H1
    status: done
  - id: H2
    status: done
  - id: H3
    status: done
---

# Plan — AUT-251

## H1 — Ledger

`final_active_status_from_reports` devuelve `awaiting_agents` si alguna fase tiene `status` `simulated`, `awaiting_agents` o `awaiting` y no tiene `fail_soft: true`.

## H2 — Sobre

`run_generic` escribe `data.execution_status` y `data.awaiting_agents` sin alterar el veredicto de `aggregate_execution_terminal`.

## H3 — Tests

Tests de unidad `aut251_simulated_verification_without_prior_reason_is_awaiting_agents` y `aut251_run_generic_projects_awaiting_agents_under_relay`. Suite `--lib` de `execute-process`.
