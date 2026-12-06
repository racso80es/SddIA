---
uuid: "a9b8c7d6-e5f4-4321-a987-6543210fedcb"
name: "kaizen-alert-required"
version: "1.2.0"
contract: "events-contract v1.1.0"
event_family: "domain"
event_type: "Kaizen_Alert_Required"
context: "quality-assurance"
capabilities:
  - "kaizen_alert_required"
  - "doc_parity_debt"
hash_signature: "sha256:pending-anchor-on-merge"
---

# Event: Kaizen_Alert_Required

Clase ECST para alerta Kaizen de calidad (DIA, infraestructura de bus o validación faltante post-fix). Dispara materialización asíncrona vía **Cúmulo** — único suscriptor legítimo en v1. `alert_kind` discrimina plantilla y semántica de huella.

## Payload ECST

### REQUIRED
- `review_id`
- `alert_justification`

### OPTIONAL
- `implicated_files`
- `persist_ref`
- `pr_branch`
- `alert_kind`
- `impacts_doc`
- `validation_layer`
- `target_module`
- `source_tracker_ref`
- `evidence_refs`

### FORBIDDEN
- `audit_file`
- `sensor_tmp_path`
- `nested_agent_orders`

## REQUIRED por `alert_kind` (validación emisora + handler)

| Campo | `doc_parity` / default | `event-bus-audit` | `missing_validation_post_fix` |
|-------|------------------------|-------------------|--------------------------------|
| `review_id` | REQUIRED | REQUIRED | REQUIRED |
| `alert_justification` | REQUIRED | REQUIRED | REQUIRED |
| `implicated_files` | REQUIRED (no vacío) | REQUIRED (no vacío) | OPTIONAL (derivar de `evidence_refs` si ausente) |
| `alert_kind` | OPTIONAL (default `doc_parity`) | REQUIRED `event-bus-audit` | **REQUIRED** `missing_validation_post_fix` |
| `validation_layer` | — | — | **REQUIRED** |
| `target_module` | — | — | **REQUIRED** |
| `source_tracker_ref` | — | — | **REQUIRED** |
| `evidence_refs` | OPTIONAL | OPTIONAL | OPTIONAL (recomendado) |

Si `alert_kind == "missing_validation_post_fix"` y falta `validation_layer` \| `target_module` \| `source_tracker_ref` → rechazo / no materializar (fallo emisor, no silencio).

Dedupe estable post-fix: `hash8 = SHA256(alert_kind\|validation_layer\|canonical_target_module)[:8]` (sin `review_id` ni `source_tracker_ref`). Otros kinds conservan huella vigente.

## Emisores autorizados

- Proceso **`pull-request-review`** (cápsula post-sensor DIA `audit-doc-parity` cuando `alert_required: true`)
- Proceso **`event-bus-audit`** / `tool:event-bus-audit` (`alert_kind: event-bus-audit`, `needs_kaizen` accionable)
- Emisores post-fix / auditoría (`alert_kind: missing_validation_post_fix`)
- Acción **`emit-kaizen-alert-required-event`** (opcional; laboratorio)

## Suscripciones (fan-out v1)

| Orden | Agente | Acción | Rol |
|-------|--------|--------|-----|
| 1 | **Cúmulo** | `materialize-kaizen-alert-doc` | Materializa issue Kaizen / TODO `PENDING_AUDIT_DOC_{hash8}.md` |

Ver `SddIA/core/event-domain-subscriptions.json` → clave `Kaizen_Alert_Required`.
