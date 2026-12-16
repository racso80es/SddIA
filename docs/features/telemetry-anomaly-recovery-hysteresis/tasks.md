---
feature_name: telemetry-anomaly-recovery-hysteresis
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Checklist de forja — histéresis AUT-264
branch_name: feat/telemetry-anomaly-recovery-hysteresis
persist_ref: docs/features/telemetry-anomaly-recovery-hysteresis
tracker_ref: AUT-264
document_id: AUT-264
execution_id: "5749a256-8b49-4ed5-a837-2d8273018721"
anchor_sha: "48602be3"
agent: tekton
phase: execution
status: executed
norm_ref: features-documentation-pattern
phases_closed:
  - contract_hysteresis_fields
  - pure_sweep_engine
  - store_list_atomic
  - lib_tests_release_seal
---

# Tareas — telemetry-anomaly-recovery-hysteresis (`AUT-264`)

## T1 — contract_hysteresis_fields
- [x] `recovered_at_utc: Option<String>` con `skip_serializing_if`.
- [x] `clean_windows_count: u64` con `serde(default)`.
- [x] JSON legado sin las claves nuevas deserializa.

## T2 — pure_sweep_engine
- [x] Incremento de ventanas limpias en `Observed` y `PendingTriage`.
- [x] Transición a `Recovered` al alcanzar `N`.
- [x] `0` de umbral equivale a `1`.
- [x] Reaparición reinicia contador y limpia `recovered_at_utc`.
- [x] `Recovered` repetido no reescribe el sello.
- [x] `Promoted`, `Linked` y `Dismissed` no cambian.

## T3 — store_list_atomic
- [x] `list_anomalies` y `persist_anomaly_update`.
- [x] `apply_clean_window` escribe solo si la decisión cambia el registro.
- [x] Persistencia `.json.tmp` + `rename`. Nombre `<= 128` B.

## T4 — lib_tests_release_seal
- [x] `cargo test --lib` de `sddia-io` y `sddia-telemetry-rollup`.
- [x] Release selectivo de cápsulas stale. Sin `cargo build --release --workspace`.
- [x] Sellado de testigos y paridad KA-TOR-01.
