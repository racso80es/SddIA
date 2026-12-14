---
feature_name: aut-248-daily-rollup-sha256-idempotence
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-248-daily-rollup-sha256-idempotence
persist_ref: docs/fixes/aut-248-daily-rollup-sha256-idempotence
tracker_ref: AUT-248
execution_id: "f850acce-d858-4094-93cd-f1c70161b2dc"
priority: medium
effort_est: S
value_class: HIGIENE
---

# Spec — AUT-248: idempotencia sha256 en rollup diario

## Misión

Evitar reescritura del fichero `.SddIA/telemetry/rollups/<YYYY-MM-DD>.json` cuando el estado lógico del `SessionRollupEnvelopeDto` entrante coincide con el ya persistido (excluyendo `report.generated_at_utc`), preservando `sha256` byte a byte y `generated_at_utc` del primer cierre.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `daily_rollup_fs.rs` | Comparación lógica previa a `atomic_write`; skip si equivalente |
| `types/report.rs` | `Deserialize` en DTOs de ventana para releer JSON en disco |
| `telemetry_reactive.rs` | Sin cambio (idempotencia en capa FS) |
| Tests | `aut248_*` en `sddia-telemetry-rollup --lib` |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Sin delta lógico: no sobrescribir; mismo `sha256` y `generated_at_utc` |
| AC-2 | Con delta lógico o fichero ausente/corrupto: `atomic_write` con nuevo `generated_at_utc` |
| AC-3 | Oráculos `sddia-qa run-cargo-test` + `execute-process --lib`; KA-TOR-01 limpio tras sellado |