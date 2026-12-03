---
feature_name: aut-158-sddia-process-guard
created: "2026-12-02"
purpose: Estabilización de requisitos — latido, watchdog de silencio y Process_Fractured en Core (AUT-158)
process: feature
branch_name: feat/aut-158-sddia-process-guard
persist_ref: docs/features/aut-158-sddia-process-guard
document_id: PBI-CORE-HEARTBEAT-WATCHDOG
tracker_ref: AUT-158
related:
  - AUT-154
  - MAN-30
execution_id: "dbb9dd9d-ce26-4cd7-aa48-774c534ced2f"
refinement_execution_id: "c13836db-76c8-4491-be74-3adcbe0472b3"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-158-sddia-process-guard

Semilla `PBI-CORE-HEARTBEAT-WATCHDOG` (AUT-158), refinada 2026-12-02. Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

Los timeouts de pared matan trabajos largos legítimos y no detectan con prontitud procesos colgados. Falta un latido vivo (fase/actividad) y un corte por fractura que preserve `resume` (AUT-154) sin destruir el workspace.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-HEARTBEAT** | ¿Dónde vive el latido y qué emite? | Escritura atómica de `heartbeat.json` en `.SddIA/workspaces/<proceso>/<exec_id>/`. Telemetría ligera `Process_Heartbeat` en `eda://telemetry/` (no bus de dominio). Disparo: cambio de fase, actividad stdout/stderr de subprocesos, o cada 30 s. Campos: `execution_id`, `process_name`, `phase`, `substep`, `status`, `last_activity_at`, `active_children_pids`, `io_bytes_delta`. Consumible por SSE (`sddia-api-gateway` / Kalma2) y CLI. |
| **L-STALL** | ¿Cuándo es silencio vs hang? | Umbral de silencio configurable (default **300 s** sin stdout/stderr ni cambio de fase). Antes de declarar bloqueo: comprobar si el árbol de PIDs hijos sigue vivo y consume CPU/IO. `fracture_kind: process_stalled` si silencio + árbol inerte. |
| **L-HARDCAP** | ¿Qué techo queda? | Solo hard cap de emergencia configurable: `SDDIA_HARD_CAP_SECS` (default **14400**). Prohibido timeout de pared fijo como política operativa principal. |
| **L-FRACTURE** | ¿Payload mínimo de `Process_Fractured`? | Evento en `eda://domain/`. Payload: `fracture_kind` ∈ {`process_stalled`, `loop_detected`, `hard_cap_exceeded`}, `execution_id`, `process_name`, `phase`, `last_heartbeat_at`, `resumable: true`, `checkpoint_ref`, últimos bytes de salida. |
| **L-RESUME** | ¿Compatibilidad con AUT-154? | El corte por fractura **preserva** el checkpoint de reanudación y **no destruye** el workspace. `resumable: true` + `checkpoint_ref` obligatorios en el payload. |
| **L-DI** | ¿Dónde vive la lógica? | Alineación MAN-30: **prohibido** lógica pesada en `SddIA/engine/execute-process/src/`. DTOs `ProcessHeartbeat` / `ProcessFractured` en `SddIA/contracts/`. Crate `sddia-process-guard` (silencio, árbol PIDs, escritura atómica, umbrales/hard cap) testeable sin levantar `execute-process`. Puerto entrada `ExecutionGuardPort` (`pulse()`, `check_fracture()`) inyectado en `execute-process`. |
| **L-PORTS** | ¿Puertos de salida del guard? | En `sddia-process-guard`: `ClockPort` (`now_utc`, `monotonic_secs`; sin `SystemTime`/`Instant` embebidos; `FakeClock` en tests), `ProcessTreeProbePort`, `HeartbeatStorePort`, `GuardEventSinkPort` (emisión a `eda://telemetry/` y `eda://domain/`; sin dependencia directa del cliente EDA ni de `redb`). Composition root: inyección explícita; cero singletons; cero `std::fs`/`std::process` en la lógica de decisión. `execute-process` instancia adaptadores y pasa `ExecutionGuardPort` al motor de fases. |
| **L-SCOPE** | ¿Acoplamiento a dominio/Git/runtime? | Agnóstico de dominio. Prohibido acoplar a Git, Rust de producto o runtimes fuera del Core. Fuera: timeouts de pared como política principal. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-RENEW | Tests unitarios/integración en `execute-process`: renovación de latido en tarea larga (> umbral de silencio con actividad). |
| AC-STALL | Subproceso colgado → `process_stalled` por umbral de silencio (no wall-clock largo). |
| AC-EVENTS | Emisión `Process_Heartbeat` → `eda://telemetry/` y `Process_Fractured` → `eda://domain/` con payload mínimo L-FRACTURE. |
| AC-RESUME | Corte por fractura preserva checkpoint/`resume` (AUT-154); workspace intacto. |
| AC-DI | Lógica pesada en `sddia-process-guard` vía `ExecutionGuardPort` + puertos DI; sin reloj/SO/disco/bus embebidos en `execute-process/src/` (MAN-30). |

## D3 — Fuera de alcance

- Timeouts de pared fijos como política operativa principal.
- Acoplamiento a dominio de producto, Git o runtimes fuera del Core.
- Dependencia directa de cliente EDA / `redb` dentro del núcleo de decisión de `sddia-process-guard`.

## D4 — Dependencias

- **AUT-154** — `resume` + preservación de `checkpoint_ref` / workspace.
- **MAN-30** — adelgazamiento de `execute-process`; crate + contratos + `ExecutionGuardPort`.
