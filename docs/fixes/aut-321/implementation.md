---
feature_name: aut-321
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-321
persist_ref: docs/fixes/aut-321
tracker_ref: AUT-321
execution_id: "4e62a061-29c9-4fe9-878e-9434b51108a1"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-321

## Cambios

### D1 — Allowlist resume
- `cli_async::run_resume`: match reanudable `awaiting_agents` | `interrupted` | `blocked`.

### D2 — Test
- `aut321_resume_blocked_gate_allows` en `cli_async::tests`.

## Touchpoints

| Archivo | Acción |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/cli_async.rs` | D1 + D2 |
| `docs/fixes/aut-321/*` | documentación de ciclo |