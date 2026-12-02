---
feature_name: aut-158-sddia-process-guard
created: "2026-12-02"
process: feature
branch_name: feat/aut-158-sddia-process-guard
persist_ref: docs/features/aut-158-sddia-process-guard
document_id: PBI-CORE-HEARTBEAT-WATCHDOG
tracker_ref: AUT-158
related:
  - AUT-154
  - MAN-30
execution_id: "dbb9dd9d-ce26-4cd7-aa48-774c534ced2f"
refinement: refined
project_slug: core
---

# Objetivos — aut-158-sddia-process-guard

## Objetivo

Dotar a SddIA de un mecanismo de latido, watchdog de silencio y evento `Process_Fractured` **100 % en el Core** (`SddIA/engine/execute-process` y `SddIA/contracts/`), agnóstico de dominio, que sustituya timeouts de pared que matan trabajos largos legítimos y detecte con prontitud procesos realmente colgados, con visibilidad en vivo de fase/actividad.

## Alcance

1. **Contrato de latido** — `heartbeat.json` (escritura atómica bajo `.SddIA/workspaces/<proceso>/<exec_id>/`) + telemetría `Process_Heartbeat` en `eda://telemetry/` (cambio de fase, IO de subprocesos o cada 30 s). Campos: `execution_id`, `process_name`, `phase`, `substep`, `status`, `last_activity_at`, `active_children_pids`, `io_bytes_delta`.
2. **Watchdog de silencio** — umbral configurable (default 300 s); probe de árbol de PIDs (vivo + CPU/IO) antes de `process_stalled`. Hard cap de emergencia `SDDIA_HARD_CAP_SECS` (default 14400).
3. **`Process_Fractured`** en `eda://domain/` con `fracture_kind` ∈ {`process_stalled`, `loop_detected`, `hard_cap_exceeded`}, `resumable: true`, `checkpoint_ref` y últimos bytes de salida.
4. **Compatibilidad `resume` (AUT-154)** — el corte por fractura preserva checkpoint y no destruye el workspace.
5. **DI / MAN-30** — DTOs en `SddIA/contracts/`; lógica en crate `sddia-process-guard`; puerto `ExecutionGuardPort` inyectado en `execute-process`; puertos `ClockPort`, `ProcessTreeProbePort`, `HeartbeatStorePort`, `GuardEventSinkPort` (sin `SystemTime`/`Instant`/`std::fs`/`std::process`/cliente EDA/`redb` en la lógica de decisión).

## Fuera de alcance

- Timeouts de pared fijos como política operativa principal.
- Acoplamiento a dominio de producto, Git o runtimes fuera del Core.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-RENEW | Renovación de latido en tareas largas (> umbral con actividad) cubierta por tests en `execute-process`. |
| AC-STALL | Subproceso colgado dispara `process_stalled` por umbral de silencio. |
| AC-EVENTS | `Process_Heartbeat` → `eda://telemetry/`; `Process_Fractured` → `eda://domain/` con payload mínimo. |
| AC-RESUME | Fractura preserva checkpoint/`resume` (AUT-154); workspace intacto. |
| AC-DI | Lógica en `sddia-process-guard` + puertos DI; sin implementación embebida en `execute-process/src/` (MAN-30). |

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- MAN-30: cero lógica pesada en `SddIA/engine/execute-process/src/`.
- AUT-154: corte por fractura compatible con `resume`.

## Dependencias

- [AUT-154](https://linear.app/oscar-perez/issue/AUT-154/fix-execute-process-y-kalma2-agent-runtime-cursor-asimetria-de-timeout) — `resume` / `checkpoint_ref`.
- [MAN-30](https://linear.app/oscar-perez/issue/MAN-30/refactorizacion-execute-process) — crate `sddia-process-guard` + contratos + `ExecutionGuardPort`.
- Rutas: `SddIA/contracts`, `SddIA/engine/execute-process`, `.SddIA/workspaces`.
