---
feature_name: aut-170-telemetry-session-close-cli
created: "2026-12-07"
process: feature
purpose: CLI canónica Session_Closed + lectura compacta rollup/cards para prompts
branch_name: feat/aut-170-telemetry-session-close-cli
persist_ref: docs/features/aut-170-telemetry-session-close-cli
tracker_ref: AUT-170
document_id: PBI-CORE-TELEMETRY-SESSION-CLOSE-CLI
depends_on:
  - AUT-165
execution_id: "3bc380f6-314d-4c1a-902e-df67bbcbbc9e"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación — AUT-170

## 1. `telemetry-session-close`

| Flag | Obligatorio | Semántica |
|------|-------------|-----------|
| `--date YYYY-MM-DD` | sí | Día calendario UTC de la jornada |
| `--json` | sí | Salida JSON ordenada |

Ventana determinista:

- `session_id = session-{date}`
- `since_utc = {date}T00:00:00Z`
- `closed_at_utc = {date}T23:59:59Z`

Pipeline:

1. `invoke_action(emit-session-closed-event)` → publica ECST en bus.
2. `route_domain_event(event_uri)` → suscriptor `materialize-telemetry-session-rollup`.
3. `evaluate-telemetry-friction-cluster` con `finished_at_utc = closed_at_utc` (fail-soft si no hay datos).

Salida incluye `rollup_path` esperado bajo `telemetryRoot/rollups/`.

Equivalente documentado vía `./sddia-run.sh --action emit-session-closed-event` con payload manual; la UX canónica para prompts es el subcomando QA.

## 2. `telemetry-rollup` (extensión)

Modos mutuamente excluyentes (exactamente uno):

| Modo | Flags |
|------|-------|
| Ficha ítem | `--tracker-ref <ID> --json` |
| Rollup diario | `--date YYYY-MM-DD --json` |
| Ventana | `--since <ISO> --until <ISO> --json` |

Modo `--date`: lee `rollups/<date>.json` y devuelve sobre `envelope` (sin recalcular).

## 3. Idempotencia (AC-2)

Reutiliza `materialize-telemetry-session-rollup` + `DailyRollupFsOutput::write_session` (escritura atómica) y `FsFrictionClusterDedupe` en evaluación de clúster.

Oráculo existente: `ac_session_writes_daily_rollup` en `telemetry_reactive.rs`.

## 4. DA-2

Composition root en `sddia-qa`; handlers de escritura ya acotados a `.SddIA/telemetry/` (AUT-165).