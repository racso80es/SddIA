---
feature_name: aut-159-loop-detected-guard
created: "2026-12-03"
process: feature
branch_name: feat/aut-159-loop-detected-guard
persist_ref: docs/features/aut-159-loop-detected-guard
document_id: PBI-CORE-LOOP-GUARD
tracker_ref: AUT-159
depends_on:
  - AUT-158
related:
  - AUT-154
  - MAN-30
execution_id: "624a5adc-5c9e-453a-8a8c-63e0d659fdf4"
refinement: refined
refinement_execution_id: "1337b453-b017-409c-a174-950b7a9d402a"
project_slug: core
---

# Objetivos — aut-159-loop-detected-guard

## Objetivo

Detectar bucles y no-progreso en cualquier proceso SddIA durante `execute-process`, incluso cuando el agente emite latidos, mediante una huella de progreso **agnóstica de dominio** (sin depender de Git en el Core) y cortar con `loop_detected` cuando no hay avance real, preservando `checkpoint_ref` / `resume` (AUT-154).

## Alcance

1. **Huella de progreso por iteración** — calcular y registrar por paso la tupla `LoopFingerprint` = `(phase, action_id, exit_code, error_fingerprint, workspace_state_digest)`, donde `workspace_state_digest` es un hash determinista del estado del workspace (digest opcional inyectable por codex, ej. `git_tree_sha` vía `GitTreeDigestAdapter`).
2. **Regla de corte determinista** — misma tupla repetida **N** veces consecutivas (configurable, default **3**) sin cambio en `workspace_state_digest` ni en `error_fingerprint`, o presupuesto de iteraciones agotado sin transición de fase → corte inmediato `loop_detected`.
3. **Fractura y reanudabilidad** — emitir `Process_Fractured` en `eda://domain/` con `fracture_kind: "loop_detected"`, secuencia de huellas repetidas y `checkpoint_ref` compatible con `resume` (AUT-154).
4. **DI / MAN-30** — DTO `LoopFingerprint` en `SddIA/contracts/`; lógica en `sddia-process-guard` (AUT-158); puerto de entrada `ExecutionGuardPort` (`record_step()` / `check_fracture()`); puertos de salida `StateDigestPort` + `GuardEventSinkPort`; inyección explícita en composition root de `execute-process`; cero singletons; cero `std::fs`/`std::process` en la lógica de decisión.

## Fuera de alcance

- Lógica de dominio de producto acoplada a Git.
- Máquina de estados de bucles embebida en `SddIA/engine/execute-process/src/`.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-LOOP | Tests unitarios e integración en `execute-process` cubriendo detección de bucle en **N=3** repeticiones idénticas sin progreso. |
| AC-NOFIRE | No-disparo cuando `workspace_state_digest` cambia entre intentos. |
| AC-EVENTS | Emisión de `Process_Fractured` (`fracture_kind: "loop_detected"`). |
| AC-DI | Lógica de huella/corte en `sddia-process-guard` vía `ExecutionGuardPort`, `LoopFingerprint`, `StateDigestPort` y `GuardEventSinkPort`; sin implementación embebida en `SddIA/engine/execute-process/src/` (MAN-30). |

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- MAN-30: cero lógica pesada / máquina de bucles en `SddIA/engine/execute-process/src/`.
- AUT-154: corte por fractura compatible con `resume`.
- AUT-158: reutiliza `sddia-process-guard`, `ExecutionGuardPort` y `GuardEventSinkPort`.

## Dependencias

- [AUT-158](https://linear.app/oscar-perez/issue/AUT-158) — `PBI-CORE-HEARTBEAT-WATCHDOG`: crate `sddia-process-guard` + `ExecutionGuardPort`.
- [AUT-154](https://linear.app/oscar-perez/issue/AUT-154) — `resume` / `checkpoint_ref`.
- [MAN-30](https://linear.app/oscar-perez/issue/MAN-30) — adelgazamiento de `execute-process`.
- Rutas: `SddIA/contracts`, `SddIA/engine/execute-process/src`.
