---
feature_name: aut-321
created: "2026-12-22"
process: bug-fix
phase: design
branch_name: fix/aut-321
persist_ref: docs/fixes/aut-321
pbi_ref: AUT-321
tracker_ref: AUT-321
execution_id: "4e62a061-29c9-4fe9-878e-9434b51108a1"
priority: high
effort_est: S
related:
  - AUT-268
  - AUT-290
  - AUT-312
---

# Spec — AUT-321: resume desde ledger `blocked`

## Misión

`--resume-execution` con índice `active-executions` en `blocked` debe reentrar al proceso (misma semántica que `awaiting_agents` / `interrupted`), no `ILLEGAL_STATE_TRANSITION`.

## Diagnóstico

| Pieza | Hecho |
|-------|--------|
| AUT-268 | `final_active_status_from_reports` persiste `blocked` en el ledger cuando hay fases `blocked`. |
| `cli_async::run_resume` | Puerta L315 solo admite `awaiting_agents` \| `interrupted`. |
| Síntoma | Operador o IDE reanuda tras Shell Rejected / aduana pre-PR → `error_code: ILLEGAL_STATE_TRANSITION`, `estado no reanudable`. |

`run_cancel` sigue tratando `blocked` como terminal (no mezclar con resume).

## Diseño

### D1 — Ampliar allowlist resume (`cli_async.rs`)

Incluir `"blocked"` en el match reanudable junto a `awaiting_agents` e `interrupted`.

**Fuera de alcance:** `failed`, `completed`, `running`, `cancelled`.

### D2 — Test

`aut321_resume_blocked_gate_allows`: ledger `blocked` no devuelve `ILLEGAL_STATE_TRANSITION` por estado.

## Criterios de aceptación

| AC | Descripción |
|----|-------------|
| AC-1 | `run_resume` acepta `blocked`. |
| AC-2 | Terminales `completed` / `failed` / `running` siguen rechazados. |
| AC-3 | Vacuna unitaria AUT-321 en verde. |
| AC-4 | Solo crate `execute-process` (sin forja genómica). |