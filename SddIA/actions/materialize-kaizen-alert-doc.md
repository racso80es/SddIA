---
uuid: "d7e6f5a4-b3c2-4109-8765-43210abcdef0"
name: "materialize-kaizen-alert-doc"
version: "1.3.0"
contract: "actions-contract v1.2.0"
context: "quality-assurance"
capabilities:
  - "kaizen-alert-doc-materialization"
  - "delegate-filesystem-manager"
  - "cumulo-debt-ledger"
inputs:
  - "review_id": "string; UUID v4 o correlation_id de la aduana"
  - "alert_justification": "string; código máquina + texto breve"
  - "implicated_files": "string[]; rutas repo implicadas (REQUIRED salvo missing_validation_post_fix)"
  - "alert_kind": "string; default doc_parity; missing_validation_post_fix activa dedupe estable"
  - "validation_layer": "string; REQUIRED si alert_kind=missing_validation_post_fix"
  - "target_module": "string; REQUIRED si alert_kind=missing_validation_post_fix"
  - "source_tracker_ref": "string; REQUIRED si alert_kind=missing_validation_post_fix"
  - "evidence_refs": "string[]; opcional"
  - "persist_ref": "string; feature bajo revisión (opcional)"
  - "pr_branch": "string; rama del PR (opcional)"
  - "impacts_doc": "boolean | null; valor DIA resuelto (opcional)"
outputs:
  - "success": "boolean"
  - "target_path": "string; issue_ref (tracker) o ruta relativa del TODO en docs/todos/pending/"
  - "issue_ref": "string; identificador Linear cuando aplica (opcional en modo file)"
  - "message": "string; resultado (nuevo | idempotente | reincidencia | wip_saturated)"
  - "outcome": "created | recurrence | idempotent | wip_saturated"
  - "hash8": "string"
  - "occurrence_count": "number; cuando aplica"
minteo_maximo: null
porcentaje_de_exito: null
---

# Acción: materialize-kaizen-alert-doc

## 1. Propósito

Acción canónica del Agente **Cúmulo** ante `Kaizen_Alert_Required`. Materializa la cicatriz Kaizen con política **dual** (paridad `materialize_kaizen_alert_doc.rs`):

| Modo | Destino |
|------|---------|
| Proyecto con `tracker` en manifiesto | Issue `Kaizen {hash8}` (label kaizen) vía operaciones de lifecycle |
| Sin tracker | `PENDING_AUDIT_DOC_{hash8}.md` en `docs/todos/pending/` |

Plantilla **polimórfica** según `alert_kind`: `doc_parity` → checklist DIA; `event-bus-audit` → checklist de bus; `missing_validation_post_fix` → cuerpo estructurado + dedupe estable (AUT-180).

## 2. Orquestación

### Paso 1 — Validación

Campos base: `review_id`, `alert_justification`. Para kinds legacy: `implicated_files` no vacío. Para `missing_validation_post_fix`: `validation_layer`, `target_module`, `source_tracker_ref`.

### Paso 2 — Idempotencia / reincidencia

- Legacy: `hash8 = SHA256(review_id + sorted(implicated_files))[:8]`.
- Post-fix: `canonical_target_module` + `hash8 = SHA256(alert_kind|validation_layer|canonical_target_module)[:8]`. Match estable o legado; si match → `create_comment` + `occurrence_count++` (`outcome: recurrence`).
- WIP: tope default 10 (`.SddIA/kaizen-alert-wip.json`); saturación → `outcome: wip_saturated` sin fallo bloqueante.
- Listado: `list_issues` paginado completo (`after` / `page_info`).

### Paso 3 — Persistencia

**Con tracker:** crear o reutilizar issue `Kaizen {hash8}`; `target_path`/`issue_ref` = identificador del issue.

**Sin tracker:** Markdown bajo `docs/todos/pending/` con tabla y checklist según `alert_kind`.

### Paso 4 — Cierre (stdout)

Envelope con `success`, `target_path`, `message`, `outcome`, `hash8`.

## 3. Límites

* No altera `delivery_state` de la aduana emisora.
* No referencia artefactos efímeros del sensor (`.tmp/audit-doc-parity-*`).
* Tekton/Argos no escriben `docs/todos/`.
