---
uuid: "9552f556-e429-4f2c-b08a-4b5997dbbb61"
name: "emit-session-closed-event"
version: "1.0.0"
contract: "actions-contract v1.2.0"
context: "ecosystem-evolution"
capabilities:
  - "emit_session_closed_event"
hash_signature: "sha256:5f8afc02101fb8bd58993acffac16a76dc55b0ebf070d8e13b98e6a65309ba63"
---

# Acción: emit-session-closed-event

## 1. Propósito

Emisor gobernado de `Session_Closed` (AUT-165) para rollup de jornada sin cron.

## 2. Orquestación

Validar `session_id`, `closed_at_utc`, `since_utc` (RFC3339; `since_utc <= closed_at_utc`). Publicar ECST `Session_Closed` vía `EventManagerPort`. Fail-soft DA-5 ante error de transporte.

## 3. Límites

Prohibido timers/cron; prohibido escribir rollups directamente (suscriptor dedicado).
