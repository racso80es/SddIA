---
uuid: "be0a1b82-321b-4c10-9bcd-19e5b798f8c4"
name: "kaizen-friction-cluster-detected"
version: "1.0.0"
contract: "events-contract v1.1.0"
event_family: "domain"
event_type: "Kaizen_Friction_Cluster_Detected"
context: "ecosystem-evolution"
capabilities:
  - "kaizen_friction_cluster_detected"
hash_signature: "sha256:000077c6c3ea15a3e48d93a713b779788e315f30f02d5845cb14d3f9e9de71e8"
---

# Event: Kaizen_Friction_Cluster_Detected

Alarma reactiva de clúster de fricción repetida (AUT-165); sin Linear.

## Payload ECST

### REQUIRED
- `friction_code`
- `occurrences`
- `window_hours`
- `execution_ids`
- `tracker_refs`
- `threshold`

### OPTIONAL
- `raw_code`
- `window_started_at_utc`
- `window_ended_at_utc`
- `dedupe_key`

### FORBIDDEN
- `hash_signature`
- `issue_id`

## Emisores autorizados

- `evaluate-telemetry-friction-cluster`

## Suscripciones

Ver `SddIA/core/event-domain-subscriptions.json` → clave `Kaizen_Friction_Cluster_Detected`.
