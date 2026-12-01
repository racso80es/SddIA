---
feature_name: aut-150-accept-pr-fail-closed
created: "2026-12-01"
process: bug-fix
version_plan: "1.0.0"
branch_name: fix/aut-150-accept-pr-fail-closed
persist_ref: docs/fixes/aut-150-accept-pr-fail-closed
tracker_ref: AUT-150
document_id: PBI-4a02aa58
uuid: 973d5bda-386d-4efa-9bcf-f4ccc0cedb89
execution_id: "ee194fe4-a77a-45ec-adbd-409c482ca75d"
phases:
  - diseño
  - short-circuit-runner
  - guarda-fusion
  - contrato-tests
  - verificacion-cierre
---

# Plan — AUT-150 accept-pr fail-closed

Checklist Tekton. **No** es blueprint de proceso nuevo (sin forja genómica de `process`); corrige el orquestador residual + guarda F2.

## Fase 0 — Diseño (Dedalo)

- [x] `objectives.md` consumido
- [x] `spec.md` emitido (L1–L4, CA1–CA7)
- [x] `plan.md` emitido (este archivo)

## Fase 1 — Cortocircuito `run_generic` (Tekton)

| # | Tarea | Detalle |
|---|-------|--------|
| 1.1 | Detectar hard-fail | Tras cada `execute_phase` en `accept-pr`: `failed`/`blocked` sin `fail_soft` |
| 1.2 | Tail skipped | Materializar F restante con `status: skipped`, `reason: prior_phase_failed`, `prior_phase` |
| 1.3 | No invoke | `break` sin llamar handlers F2–F4 |
| 1.4 | Helper puro (preferido) | Extraer predicado + materialización de cola para test unitario |

**Gate:** test que falle en rojo sin el `break` (repro patrón `66bdbbfb`).

## Fase 2 — Guarda Fusión Soberana (Tekton)

| # | Tarea | Detalle |
|---|-------|--------|
| 2.1 | Gate state | Sin `qa_attestation_execution_id` → `Err` estable pre-merge |
| 2.2 | Lab path | F1 lab-skip escribe id → F2 permitido |
| 2.3 | Test guarda | Unitario en `accept_pr` |

## Fase 3 — Contrato + regresión (Tekton)

| # | Tarea | Detalle |
|---|-------|--------|
| 3.1 | `accept-pr.md` | Documentar fail-closed AUT-150; `entity-manager` refresh |
| 3.2 | Test runner | Flujo completo: F1 `qa_attestation_required` → F2–F4 skipped, 0 merge |
| 3.3 | Path feliz | No romper atestación válida / fail-soft post-merge |
| 3.4 | Docs ciclo | `implementation.md` + `execution.md` |

## Fase 4 — Verificación (Argos + delivery)

| # | Tarea | Entregable |
|---|-------|------------|
| 4.1 | `validacion.md` | Checks CA1–CA7 + stdout `cargo test` |
| 4.2 | Tracker | AUT-150 → Done tras APTO |
| 4.3 | Delivery | `delivery-close-cycle` / PR `fix/aut-150-accept-pr-fail-closed` |

## Orden

```
Fase 0 ──► Fase 1 ──► Fase 2 ──► Fase 3 ──► Fase 4
```

Fases 1 y 2 pueden ir en el mismo commit si el diff es acotado; el test de runner (3.2) es bloqueante antes de cerrar.

## Restricciones

- Git solo `skill:git-manager`.
- Tekton/Argos no escriben `docs/todos/`.
- No inventar éxito de tests sin evidencia física.
- No `--no-verify` / force push.
