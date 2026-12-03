---
feature_name: aut-159-loop-detected-guard
created: "2026-12-03"
purpose: Estabilización de requisitos — huella de progreso agnóstica y corte loop_detected (AUT-159)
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
refinement_execution_id: "1337b453-b017-409c-a174-950b7a9d402a"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-159-loop-detected-guard

Semilla `PBI-CORE-LOOP-GUARD` (AUT-159), refinada 2026-12-02. Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

Los latidos (AUT-158) demuestran vida pero no progreso. Un agente puede emitir heartbeats mientras repite la misma fase/acción sin avance real. Falta una huella de progreso **agnóstica de dominio** (sin acoplar a Git en el Core) y un corte determinista `loop_detected` compatible con `resume` (AUT-154).

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-FINGERPRINT** | ¿Qué identifica no-progreso por iteración? | Tupla `LoopFingerprint` = `(phase, action_id, exit_code, error_fingerprint, workspace_state_digest)`. Se calcula y registra **por paso** vía `ExecutionGuardPort::record_step()`. |
| **L-DIGEST** | ¿Cómo se obtiene `workspace_state_digest`? | Hash determinista del estado del workspace del proceso vía `StateDigestPort`. Adaptador base del Core (hash de workspace). Digest **opcional** inyectable por codex de dominio (ej. `GitTreeDigestAdapter` → `git_tree_sha` en ingeniería de software). El Core **no** depende de Git. |
| **L-LOOP** | ¿Cuándo es bucle vs progreso? | Misma tupla repetida **N** veces consecutivas (configurable, default **3**) **sin** cambio en `workspace_state_digest` ni en `error_fingerprint` → `fracture_kind: "loop_detected"`. Alternativa: se agota el presupuesto de iteraciones **sin** transición de fase → corte inmediato. |
| **L-NOFIRE** | ¿Cuándo no dispara? | Si `workspace_state_digest` (o `error_fingerprint`) cambia entre intentos, la ventana de repeticiones se reinicia; no hay `loop_detected`. Latidos solos **no** cuentan como progreso. |
| **L-FRACTURE** | ¿Payload de fractura? | Emitir `Process_Fractured` en `eda://domain/` con `fracture_kind: "loop_detected"`, secuencia de huellas repetidas adjunta, `resumable: true` y `checkpoint_ref` preservado (AUT-154). Emisión vía `GuardEventSinkPort` (reutilizado de AUT-158); sin dependencia embebida al bus EDA ni a Git. |
| **L-RESUME** | ¿Compatibilidad con AUT-154? | El corte por `loop_detected` **preserva** el checkpoint de reanudación y **no destruye** el workspace. `checkpoint_ref` obligatorio y compatible con `resume`. |
| **L-DI** | ¿Dónde vive la lógica? | Alineación MAN-30 / adelgazamiento: **prohibido** máquina de estados de bucles en `SddIA/engine/execute-process/src/`. DTO `LoopFingerprint` en `SddIA/contracts/`. Cálculo de digest, ventana `N=3` y regla de corte en crate `sddia-process-guard` (creado en AUT-158), 100 % testeable aislado. |
| **L-PORTS** | ¿Puertos mínimos? | Entrada en `execute-process`: `ExecutionGuardPort` solo invoca `record_step()` / `check_fracture()` sobre el puerto inyectado. Salida en `sddia-process-guard`: `StateDigestPort` (digest por iteración) + reutilización de `GuardEventSinkPort` (constructor). Composition root: inyección explícita; cero singletons; cero `std::fs`/`std::process` en la lógica de decisión; ensamblaje de adaptadores solo en el composition root de `execute-process`. |
| **L-SCOPE** | ¿Qué queda fuera? | Lógica de dominio de producto acoplada a Git; máquina de estados de bucles embebida en `execute-process/src/`. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-LOOP | Tests unitarios e integración en `execute-process`: detección de bucle con **N=3** repeticiones idénticas sin progreso. |
| AC-NOFIRE | No-disparo cuando `workspace_state_digest` cambia entre intentos. |
| AC-EVENTS | Emisión de `Process_Fractured` (`fracture_kind: "loop_detected"`) con secuencia de huellas y `checkpoint_ref`. |
| AC-DI | Lógica de huella/corte vive en `sddia-process-guard` vía `ExecutionGuardPort`, `LoopFingerprint`, `StateDigestPort` y `GuardEventSinkPort`; sin implementación embebida en `SddIA/engine/execute-process/src/` (MAN-30). |

## D3 — Fuera de alcance

- Lógica de dominio de producto acoplada a Git (el adaptador `GitTreeDigestAdapter` es opcional de codex, no del Core).
- Máquina de estados de bucles embebida en `SddIA/engine/execute-process/src/`.
- Dependencia directa de cliente EDA / Git / `std::fs` / `std::process` dentro de la lógica de decisión de `sddia-process-guard`.

## D4 — Dependencias

- **AUT-158** — `PBI-CORE-HEARTBEAT-WATCHDOG`: crate `sddia-process-guard` y puerto `ExecutionGuardPort` previos.
- **AUT-154** — compatibilidad del corte por fractura con `resume` y preservación de `checkpoint_ref`.
- **MAN-30** — adelgazamiento de `execute-process`: lógica en `sddia-process-guard` + contratos en `SddIA/contracts/`.
- Rutas: `SddIA/contracts`, `SddIA/engine/execute-process/src`.
