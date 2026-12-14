---
feature_name: aut-249-daily-rollup-value-idempotence
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-249-daily-rollup-value-idempotence
persist_ref: docs/fixes/aut-249-daily-rollup-value-idempotence
tracker_ref: AUT-249
execution_id: "d5198c82-17ae-4a63-9c23-a6fae15c76e3"
priority: high
effort_est: S
value_class: HIGIENE
---

# Spec — AUT-249: idempotencia sha256 en rollup poblado (Value)

## Misión

En rollups diarios con payload real (friction, percentiles, by_tracker_ref, llm_usage), `write_session` no debe reescribir el fichero cuando el contenido lógico coincide salvo `report.generated_at_utc`, preservando `sha256` y `generated_at_utc` en cierres repetidos.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `daily_rollup_fs.rs` | Comparación canónica `serde_json::Value`; strip `generated_at_utc`; normalización de `null` opcional |
| Tests | `aut249_*` con fixture poblado |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Sin delta lógico: no sobrescribir; mismo `sha256` y `generated_at_utc` |
| AC-2 | Con delta lógico: `atomic_write` y nuevo `generated_at_utc` |
| AC-3 | `telemetry-session-close --date 2026-12-13 --json` ×2 (2 s) preserva hash y timestamp |
| AC-4 | KA-TOR-01 41/41 tras sellado selectivo |