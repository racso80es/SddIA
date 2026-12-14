---
feature_name: aut-245-friction-unclassified-buckets
created: "2026-12-14"
process: feature
branch_name: feat/aut-245-friction-unclassified-buckets
persist_ref: docs/features/aut-245-friction-unclassified-buckets
document_id: PBI-CORE-FRICTION-TAXONOMY-UNCLASSIFIED-BUCKETS
tracker_ref: AUT-245
execution_id: "f068adef-194b-4c6d-8c31-69b030f6b43a"
agent: dedalo
---

# Spec — AUT-245

## Cambios

- `FrictionCodeDto::ParentalCloseGateBlocked` + entradas en `sddia.process.execution-telemetry.schema.json`.
- `map_friction_code`: tres familias del Pareto `UNCLASSIFIED` del rollup `2026-12-13`.
- Oráculo `aut245_three_unclassified_rollup_buckets` en `sddia-io` (`--lib`).

## Fuera de alcance

- Mutar `parental_close_gate.rs` (mensajes ya canónicos).
- Reescribir telemetría histórica persistida.