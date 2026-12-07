---
feature_name: aut-170-telemetry-session-close-cli
created: "2026-12-07"
process: feature
branch_name: feat/aut-170-telemetry-session-close-cli
persist_ref: docs/features/aut-170-telemetry-session-close-cli
tracker_ref: AUT-170
document_id: PBI-CORE-TELEMETRY-SESSION-CLOSE-CLI
project_slug: core
execution_id: "3bc380f6-314d-4c1a-902e-df67bbcbbc9e"
agent: mayeuta
phase: estabilizacion
---

# Clarificación — AUT-170

## Laudos

| ID | Laudo |
|----|-------|
| L-SCOPE | Sin cron, Telegram ni Kalma2 en este PBI; solo CLI canónica sobre piezas AUT-165. |
| L-DA2 | Escrituras runtime limitadas a `.SddIA/telemetry/`. |
| L-ENTRY | Punto único: `sddia-qa telemetry-session-close --date YYYY-MM-DD --json` y lectura `telemetry-rollup --date` / `--tracker-ref`. |

## AC resumidos

- **AC-1:** una invocación emite `Session_Closed` y materializa `rollups/<date>.json`.
- **AC-2:** segunda invocación misma fecha → rollup idéntico; dedupe `friction_dedupe_fs` sin alertas duplicadas.
- **AC-3:** `telemetry-rollup --tracker-ref <ITEM> --json` con totales desde cards/executions.
- **AC-4:** cero ficheros fuera de `.SddIA/telemetry/` en runtime de telemetría.