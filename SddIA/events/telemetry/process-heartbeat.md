---
uuid: "7f3e2a91-4c8d-4b6e-9f12-a8b3c4d5e6f7"
name: "process-heartbeat"
version: "1.0.0"
contract: "events-contract v1.1.0"
event_family: "telemetry"
event_type: "Process_Heartbeat"
context: "process-execution"
capabilities:
  - "process_heartbeat"
hash_signature: "sha256:pending-anchor-on-merge"
---

# Event: Process_Heartbeat

Telemetría de latido de ejecución de proceso (`execute-process`). Viaja por bus `eda://telemetry/`; **no** por dominio.

## Payload ECST

Schema tipado: `SddIA/contracts/sddia.process.heartbeat.schema.json` (`ProcessHeartbeatDto`).

### REQUIRED
- `execution_id`
- `process_name`
- `phase`
- `status`
- `last_activity_at`
- `active_children_pids`
- `io_bytes_delta`

### OPTIONAL
- `substep`

### FORBIDDEN
- *(ninguno)*

## Emisores autorizados

- `execute-process` (vía `GuardEventSinkPort` / composition root)

## Consumidores

- `sddia-api-gateway` / Kalma2 (SSE, solo lectura — fuera de alcance AUT-158)
- Lectores de `.SddIA/workspaces/<proceso>/<execution_id>/heartbeat.json`