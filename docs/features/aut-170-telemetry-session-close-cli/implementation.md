---
feature_name: aut-170-telemetry-session-close-cli
created: "2026-12-07"
process: feature
branch_name: feat/aut-170-telemetry-session-close-cli
persist_ref: docs/features/aut-170-telemetry-session-close-cli
tracker_ref: AUT-170
execution_id: "3bc380f6-314d-4c1a-902e-df67bbcbbc9e"
agent: tekton
phase: ejecucion
---

# Implementación — AUT-170

## Cambios

| Área | Artefacto |
|------|-----------|
| CLI cierre | `SddIA/tools/sddia-qa/src/telemetry_session_close.rs` |
| CLI lectura | `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` (`--date`) |
| Rollup FS | `SddIA/engine/sddia-telemetry-rollup/src/adapters/daily_rollup_fs.rs` (`path_for_calendar_date`) |
| Wiring | `SddIA/tools/sddia-qa/src/main.rs` |

## Comportamiento

- `telemetry-session-close` deriva ventana UTC, invoca `emit-session-closed-event`, enruta dominio y evalúa fricción (fail-soft).
- `telemetry-rollup --date` lee el envelope persistido sin agregar engines adicionales.

## Dependencias

Reutiliza acciones y suscriptores AUT-165 sin nuevos eventos de dominio.