---
feature_name: aut-151-dedup-pr-presented
created: "2026-12-01"
process: bug-fix
branch_name: fix/aut-151-dedup-pr-presented
persist_ref: docs/fixes/aut-151-dedup-pr-presented
tracker_ref: AUT-151
execution_id: "71907f82-e4c9-4519-bf1d-ab804af69851"
phases:
  - id: T1
    title: Filtro merge en validate_pr_against_github
    status: done
  - id: T2
    title: Dedup bus en process_pr
    status: done
  - id: T3
    title: Skip terminal router skipped-merged-retroactive
    status: done
  - id: T4
    title: No-op PPR merge_already_done
    status: done
  - id: T5
    title: Tests regresión emisor + consumidor
    status: done
---

# Plan — AUT-151

| Id | Tarea | Hecho |
| --- | --- | --- |
| [x] T1 | `validate_pr_against_github`: rechazar remoto no-open / merged / merged_at. | AC1 |
| [x] T2 | `process_pr`: skip si Presented/Merged en bus (mismo `pr_url`) o señal merge; sin publish; log skip. | AC1, AC2 |
| [x] T3 | `route_domain_core`: ante merge detectado, `skipped-merged-retroactive` + exit 0 **sin** `dispatch_process`. | AC3 |
| [x] T4 | `pull_request_review`: `prep_branch` / fase temprana no-op si `merge_already_done`. | AC4 |
| [x] T5 | Unit tests: PR merged → 0 emit; merge_already_done → 0 dispatch / 0 dirty files. | AC5, AC6 |

## Orden

```text
T1 → T2 → T3 → T4 → T5
```

Emisor primero (previene el estímulo); consumidor después (defensa en profundidad); tests al cierre del delta.

## Notas de implementación

- Status terminal: prefijo `skipped` ya es OK en `process_dispatch_terminal`.
- Bus query: reutilizar host/`EventManagerPort` del runtime (mismo patrón que `materialize_to_bus`), no inventar FS del fractal.
- Git solo vía `skill:git-manager` en fases posteriores; este blueprint no muta código aún.
- No tocar `_agent_handoff.md` entero (runtime).
