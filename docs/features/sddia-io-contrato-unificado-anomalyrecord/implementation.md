---
feature_name: sddia-io-contrato-unificado-anomalyrecord
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Forja del contrato de anomalía unificado (AUT-261)
branch_name: feat/sddia-io-contrato-unificado-anomalyrecord
persist_ref: docs/features/sddia-io-contrato-unificado-anomalyrecord
tracker_ref: AUT-261
document_id: AUT-261
execution_id: "ef16ca51-a2c0-4a3e-9bef-3bc79d097b1f"
base_branch: main
anchor_sha: "a9f9e7d2"
agent: tekton
phase: execution
norm_ref: features-documentation-pattern
---

# Implementación — AUT-261

## Cambio

En `SddIA/sddia-io/src/execution_telemetry_contracts.rs`:

- `FrictionCodeDto` gana `ContrabandoSustrato`, `EsperaSincronaOSondeo` y `PegamentoCognitivo` (`SCREAMING_SNAKE_CASE`).
- `map_friction_code` reconoce solo esos tres literales exactos.
- `AnomalyRecord`, `FrictionSeverity`, `FrictionOrigin` y `AnomalyStatus` son tipos nuevos. El ledger histórico no recibe campos.
- `anomaly_fingerprint` compone severidad, identidad canónica y contexto estable.

`SddIA/sddia-io/src/lib.rs` reexporta el contrato nuevo.

## Pruebas

`cargo test --manifest-path SddIA/Cargo.toml -p sddia-io --lib` con `RUSTFLAGS=-D warnings`: 42 passed, 0 failed. Los tres filtros `aut261_*` cubren literales, ledger histórico y huella sin ventana. No hay literales de almacén real en `#[cfg(test)]`.
