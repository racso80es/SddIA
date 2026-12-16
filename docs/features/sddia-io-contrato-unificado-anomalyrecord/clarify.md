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

# Clarificación — AUT-261

## Fricción

El contrato de telemetría en `SddIA/sddia-io/src/execution_telemetry_contracts.rs` no representa en un mismo registro determinista la severidad (`Friction` / `Fracture`), el origen de frontera (`Engine`, `Gate`, `BoundaryBackend`, `Agent`) ni el ciclo hasta `pending_triage`. La clave de clúster vigente embebe la ventana temporal. `FrictionCodeDto` no tipifica las tres familias de brecha de frontera, y esas fricciones quedan en prosa libre.

## Propuesta cerrada

1. DTO independiente `AnomalyRecord`. Sin campos nuevos en `FrictionCodeEntryDto` ni en `PhaseTelemetryDto` (`deny_unknown_fields` del ledger histórico).
2. Función pura `anomaly_fingerprint` sin ventana temporal: severidad + código canónico de `map_friction_code` (o `raw` normalizado si `Unclassified`) + contexto estable, sin marcas de tiempo ni rutas absolutas de host.
3. Variantes aditivas `ContrabandoSustrato`, `EsperaSincronaOSondeo`, `PegamentoCognitivo` con serialización `SCREAMING_SNAKE_CASE`, enlazadas por literal exacto en `map_friction_code`.
4. Recompilación release de cápsulas dependientes `stale` y paridad `KA-TOR-01`.
5. Tests `--lib` en memoria en `sddia-io`.

## Preguntas abiertas

Ninguna. Veredicto de refino: `refined`.
