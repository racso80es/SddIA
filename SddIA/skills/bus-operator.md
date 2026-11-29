---
capabilities:
- eda-subscription-lookup
- event-bus-transit
- receipt-suffix-mutation
- delegate-markdown-table-editor
context: ecosystem-evolution
contract: skills-contract v1.1.0
hash_signature: sha256:b26293e4f77a89dc28836a3d4cb429bd45bdc552e2c739703b24a551c8586de0
inputs:
- operation: 'string; enum: resolve_subscribers | transit_payload | apply_receipt | sync_entity_index'
- operation_payload: object; forma estricta según operation
name: bus-operator
outputs:
- success: boolean
- exitCode: integer
- result: object; payload delegado de la tool invocada
- error: string; diagnóstico en fallo
provides:
- contract: bus.route
  id: bus:route
  version: 1.0.0
source_sha256: sha256:2806d0be3eb894e412384d00ce10e420634123d2c44073afb24835fadf8493c5
uuid: c8e1f4a2-6b3d-4f9e-a1c0-2d7e8f9a0b1c
version: 1.1.0
---

# Skill: bus-operator

## Propósito

Orquestación EDA en archivos planos; proveedor `bus:route` (PBI-043 H8).

## Operación

Delega en micro-tools (`read-event-subscriptions`, `manage-event-receipt`, `transit-event-payload`, `markdown-table-editor`).

## Jerarquía

```
[Acción de Dominio] → [Agente] → [bus-operator] → [Tools atómicas]
```

## Operaciones

| `operation` | Delegación |
|-------------|------------|
| `resolve_subscribers` | `read-event-subscriptions` |
| `transit_payload` | `transit-event-payload` |
| `apply_receipt` | `manage-event-receipt` |
| `sync_entity_index` | `markdown-table-editor` (vía payload normalizado) |

## Cápsula física

`SddIA/skills/bus-operator/bus-operator.wasm` — un JSON por stdin (`operation`, `operation_payload`).
