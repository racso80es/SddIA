---
feature_name: sddia-io-contrato-unificado-anomalyrecord
created: "2026-12-16"
process: feature
branch_name: feat/sddia-io-contrato-unificado-anomalyrecord
persist_ref: docs/features/sddia-io-contrato-unificado-anomalyrecord
tracker_ref: AUT-261
document_id: AUT-261
execution_id: "ef16ca51-a2c0-4a3e-9bef-3bc79d097b1f"
agent: mayeuta
phase: stabilization
status: clarified
norm_ref: features-documentation-pattern
---

# Objetivos — sddia-io-contrato-unificado-anomalyrecord

## Misión

Unificar en `sddia-io` el registro determinista de anomalías de frontera (`AnomalyRecord`) y una huella `anomaly_fingerprint` estable entre ventanas, sin romper el ledger histórico.

## Alcance

- `SddIA/sddia-io/src/execution_telemetry_contracts.rs` y reexport en `SddIA/sddia-io/src/lib.rs`.
- Tests unitarios en el mismo crate, en memoria.
- Cápsulas release que queden `stale` por dependencia de `sddia-io`.

## Fuera de alcance

- No se altera `build_dedupe_key` ni se añaden campos al ledger `PhaseTelemetryDto` / `FrictionCodeEntryDto`.
- No se materializan PBI locales bajo `docs/todos/`.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- `DOMAIN_BLIND` y ausencia de rutas absolutas de host en la huella.
