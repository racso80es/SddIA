---
uuid: "8e4f3b02-5d9e-4c7a-0a23-b9c4d5e6f7a8"
name: "process-fractured"
version: "1.0.0"
contract: "events-contract v1.1.0"
event_family: "domain"
event_type: "Process_Fractured"
context: "process-execution"
capabilities:
  - "process_fractured"
hash_signature: "sha256:pending-anchor-on-merge"
---

# Event: Process_Fractured

Corte por silencio / hard cap de una ejecución de proceso. **Distinto** de `System_Fracture_Detected` (Kintsugi). Bus `eda://domain/`.

## Payload ECST

Schema tipado: `SddIA/contracts/sddia.process.fractured.schema.json` (`ProcessFracturedDto`).

### REQUIRED
- `fracture_kind`
- `execution_id`
- `process_name`
- `phase`
- `last_heartbeat_at`
- `resumable`
- `checkpoint_ref`
- `tail_output`

### OPTIONAL
- *(ninguno)*

### FORBIDDEN
- *(ninguno)*

## Invariantes

- `resumable` debe ser `true` en emisiones de este feature (AUT-158 / resume AUT-154).
- `checkpoint_ref` apunta al workspace write-ahead; prohibido destruir `phase_reports.json`.

## Emisores autorizados

- `execute-process` (vía `GuardEventSinkPort`)

## Consumidores

- Runners de `resume` con misma `execution_id`
- Observabilidad de dominio (suscripción opt-in)