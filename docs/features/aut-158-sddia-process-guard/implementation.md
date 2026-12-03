---
feature_name: aut-158-sddia-process-guard
created: "2026-12-02"
process: feature
purpose: Materialización AUT-158 — sddia-process-guard + contratos Process_* + cableado MAN-30
branch_name: feat/aut-158-sddia-process-guard
persist_ref: docs/features/aut-158-sddia-process-guard
tracker_ref: AUT-158
document_id: PBI-CORE-HEARTBEAT-WATCHDOG
execution_id: "dbb9dd9d-ce26-4cd7-aa48-774c534ced2f"
agent: tekton
phase: ejecucion
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-158-sddia-process-guard (`AUT-158`)

## Resumen

Crate `sddia-process-guard` con puertos DI y motor `pulse` / `check_fracture`. DTOs `ProcessHeartbeatDto` / `ProcessFracturedDto` en `sddia-io`. `execute-process` instancia adapters (reloj, FS bajo `.SddIA/workspaces/`, probe vacío, sink de sesión) y engancha hooks mínimos en `run_generic`.

## Configuración

| Variable | Default |
|----------|---------|
| `SDDIA_SILENCE_THRESHOLD_SECS` | 300 |
| `SDDIA_HARD_CAP_SECS` | 14400 |
| Intervalo telemetría forzada | 30 s (constante `GuardConfig`) |

## Artefactos

| Pieza | Ruta |
|-------|------|
| Guard crate | `SddIA/engine/sddia-process-guard/` |
| Contratos Rust | `SddIA/sddia-io/src/process_guard_contracts.rs`, `process_emit.rs` |
| Schemas | `SddIA/contracts/sddia.process.*.schema.json` |
| Eventos | `SddIA/events/telemetry/process-heartbeat.md`, `SddIA/events/domain/process-fractured.md` |
| Wiring | `SddIA/engine/execute-process/src/engine/execution_guard/` |
| Workspace member | `SddIA/Cargo.toml` `default-members` |

## MAN-30

- Lógica de silencio/hard cap solo en `sddia-process-guard`.
- `execute-process/src/` limitado a adapters + llamadas `pulse` / `check_fracture`.
- `heartbeat.json` solo vía `FsHeartbeatStore` bajo workspace validado.

## Migración timeout pared

`agent_runtime` conserva timeout legacy; defensa primaria ante colgados pasa al guard (hard cap + stall). Reducción gradual documentada; Kalma2/gateway SSE fuera de alcance.

## Resume (AUT-154)

Fractura emite `resumable: true` y `checkpoint_ref` al workspace; no borra `phase_reports.json`.