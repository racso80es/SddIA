---
uuid: "e3201d6f-0f0b-43f6-890a-097339251d0c"
name: "session-closed"
version: "1.0.0"
contract: "events-contract v1.1.0"
event_family: "domain"
event_type: "Session_Closed"
context: "ecosystem-evolution"
capabilities:
  - "session_closed"
hash_signature: "sha256:b9d7480335bae6bbfc7af65016472f02ec3c0e6fa5c56a27973ccde538e518ae"
---

# Event: Session_Closed

Cierre de sesión de trabajo; dispara rollup de jornada AUT-165.

## Payload ECST

### REQUIRED
- `session_id`
- `closed_at_utc`
- `since_utc`

### OPTIONAL
- `emitter_channel`
- `correlation_id`

### FORBIDDEN
- `hash_signature`

## Emisores autorizados

- `emit-session-closed-event`

## Suscripciones

Ver `SddIA/core/event-domain-subscriptions.json` → clave `Session_Closed`.
