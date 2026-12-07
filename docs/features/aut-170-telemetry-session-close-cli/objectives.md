---
feature_name: aut-170-telemetry-session-close-cli
created: "2026-12-07"
process: feature
branch_name: feat/aut-170-telemetry-session-close-cli
persist_ref: docs/features/aut-170-telemetry-session-close-cli
document_id: PBI-CORE-TELEMETRY-SESSION-CLOSE-CLI
tracker_ref: AUT-170
project_slug: core
depends_on:
  - AUT-165
refinement: refined
effort_est: S
value_class: CAPACIDAD
execution_id: "3bc380f6-314d-4c1a-902e-df67bbcbbc9e"
---

# Objetivos — aut-170-telemetry-session-close-cli

## Objetivo

Exponer una interfaz canónica y ligera sobre `emit-session-closed-event` y `sddia-qa telemetry-rollup` para cierre de jornada (`Session_Closed`) y lectura compacta en prompts (`--tracker-ref` / `--date`) sin payloads ad-hoc.

## Alcance

1. **Cierre de sesión:** `sddia-qa telemetry-session-close --date YYYY-MM-DD --json` (o acción gobernada equivalente vía runtime).
2. **Lectura compacta:** `telemetry-rollup --tracker-ref <ITEM> --json` y `--date YYYY-MM-DD --json`.
3. **Idempotencia:** misma fecha → mismo rollup; `friction_dedupe_fs` sin alertas duplicadas.
4. **Fuera de alcance:** cron, Telegram, Kalma2.

## Criterios de aceptación

| AC | Criterio |
|----|----------|
| AC-1 | Una invocación canónica emite `Session_Closed` y materializa `rollups/<YYYY-MM-DD>.json`. |
| AC-2 | Dos invocaciones misma fecha → rollup estable; 0 alertas duplicadas. |
| AC-3 | `telemetry-rollup --tracker-ref <ITEM> --json` con `exitCode: 0` y totales reales. |
| AC-4 | `0` ficheros escritos fuera de `.SddIA/telemetry/` en runtime. |