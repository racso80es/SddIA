---
uuid: "4c8249c1-9620-495d-8dc1-98245aaa6d08"
name: "materialize-telemetry-session-rollup"
version: "1.0.0"
contract: "actions-contract v1.2.0"
context: "ecosystem-evolution"
capabilities:
  - "materialize_telemetry_session_ro"
hash_signature: "sha256:6e39ea263352a0dde9835e7936fbc1da6047e1a502d988d32eb899ba3e372795"
---

# Acción: materialize-telemetry-session-rollup

## 1. Propósito

Suscriptor `Session_Closed`: rollup compacto de jornada en `rollups/<YYYY-MM-DD>.json`.

## 2. Orquestación

Leer `since_utc` y `closed_at_utc`; `RollupQuery::ByWindow`; escribir envelope estable con `session_id` + `WindowRollupReportDto`.

## 3. Límites

Sin cron; validar orden temporal; fail-soft transporte.
