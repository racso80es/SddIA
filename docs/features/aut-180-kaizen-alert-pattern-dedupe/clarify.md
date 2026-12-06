---
feature_name: aut-180-kaizen-alert-pattern-dedupe
created: "2026-12-06"
purpose: Estabilización de requisitos — dedupe estable, reincidencia y WIP de alertas Kaizen missing_validation_post_fix (AUT-180)
process: feature
branch_name: feat/aut-180-kaizen-alert-pattern-dedupe
persist_ref: docs/features/aut-180-kaizen-alert-pattern-dedupe
document_id: PBI-CORE-KAIZEN-ALERT-PATTERN-DEDUPE
tracker_ref: AUT-180
related:
  - AUT-165
  - AUT-178
execution_id: "688a8b8e-7410-4a73-9347-512771c674d7"
refinement_execution_id: "52bdb82c-cf96-498a-b48f-675ef81e6e4c"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-180-kaizen-alert-pattern-dedupe

Semilla `PBI-CORE-KAIZEN-ALERT-PATTERN-DEDUPE` (AUT-180), refinada 2026-12-06. Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

`materialize-kaizen-alert-doc` calcula `hash8` incluyendo `review_id` (`kaizen_alert_doc_hash`, L33-41; mandato Cúmulo L27). Al ligar la huella a una ejecución concreta, la misma validación faltante repetida entre PRs/fixes **no** se reconoce como patrón y genera duplicados en Linear.

Además: (1) `target_module` como texto libre (directorio vs fichero) fragmenta la clave; (2) la rama tracker usa `list_issues` sin filtro de estado ni paginación completa (L194-242; `list_issues_first` tope 20 en adaptador L705-713); (3) no hay `create_comment` ni contador/WIP; (4) el ECST `Kaizen_Alert_Required` aún no exige `validation_layer`, `target_module` ni `source_tracker_ref` para `missing_validation_post_fix`.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-KIND** | ¿Qué `alert_kind` gobierna este PBI? | Alcance de contrato y dedupe estable: **`missing_validation_post_fix`**. Otros kinds (`doc_parity`, `event-bus-audit`) conservan su contrato/huella vigente salvo migración explícita posterior. |
| **L-CANON** | ¿Cómo se normaliza `target_module`? | Antes de hashear: normalizar la ruta contra el árbol del repo a una **raíz canónica de módulo/directorio** (p. ej. `…/refine_item/run.rs` y `…/refine_item/` → misma `canonical_target_module`). Determinista; sin LLM. |
| **L-HASH** | ¿De qué se deriva `hash8`? | Para `missing_validation_post_fix`: `hash8 = SHA256(alert_kind \| validation_layer \| canonical_target_module)[:8]`. **Prohibido** incluir `review_id` o `source_tracker_ref` en la huella de dedupe. |
| **L-LEGACY** | ¿Qué pasa con alertas heredadas? | Retrocompat: al buscar issue abierto, reconocer títulos/cuerpos con huella antigua (`kaizen_alert_doc_hash` con `review_id`) **y** la huella estable nueva. La huella sin `review_id` ya existe en `kaizen_alert_content_fingerprint` (L43-51) / `find_open_kaizen_audit_doc` (L87-128) para file-tracker; la rama Linear (L194-242) debe adoptar la misma semántica de contenido. |
| **L-REINC** | ¿Qué ocurre si ya hay issue abierto con esa `hash8`? | **No** crear duplicado. Registrar reincidencia: `create_comment` / `run_create_comment` (L1091-1117) citando el nuevo `source_tracker_ref` (+ `review_id` si viene) e **incrementar** `occurrence_count` en el cuerpo estructurado (`update_issue_description`). |
| **L-CREATE** | ¿Qué se crea si no existe abierto? | PBI `kaizen` en **Backlog** con cuerpo estructurado mínimo: `canonical_target_module`, `validation_layer`, `evidence_refs`, `source_tracker_ref`, `occurrence_count: 1`, `hash8`. |
| **L-WIP** | ¿Cómo se evita Backlog zombi? | Tope WIP **configurable** de issues Kaizen **automáticos abiertos** en Backlog (default **10**). Al alcanzar el tope: seguir registrando reincidencias sobre issues existentes; **diferir/omitir** altas nuevas con traza determinista de saturación (`wip_saturated: true` + conteo); **sin** fallo bloqueante del suscriptor. |
| **L-LIST** | ¿Cómo se enumeran issues para dedupe? | `list_issues` debe cubrir **todos** los abiertos relevantes (paginación completa; sin tope silencioso de 20) y filtrar por estado abierto / Backlog + etiqueta/clase `kaizen` según binding del proyecto. Prohibido dedupe solo sobre la primera página. |
| **L-ECST** | ¿Qué exige el evento? | Para `alert_kind: missing_validation_post_fix`, el ECST `Kaizen_Alert_Required` pasa a **REQUIRED**: `validation_layer`, `target_module`, `source_tracker_ref` (además de `alert_justification`; `review_id` / `evidence_refs` / `implicated_files` según contrato vigente de emisores post-fix). Actualizar `SddIA/events/domain/kaizen-alert-required.md` + mandato Cúmulo en `cumulo.instructions.json`. |
| **L-ACTOR** | ¿Quién materializa? | Único suscriptor legítimo: **Cúmulo** → `materialize-kaizen-alert-doc` (`event-domain-subscriptions.json`). Tekton/Argos **no** escriben bajo `docs/todos/`. Semillas Kaizen solo vía Cúmulo o evento `Kaizen_Alert_Required`. |
| **L-SCOPE** | ¿Qué queda fuera? | Rediseño de `Kaizen_Friction_Cluster_Detected` / alarma AUT-165; autoscaling del WIP por telemetría; archive/cierre automático de zombis históricos (solo contrapresión de altas nuevas); cambio de fan-out del evento. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-HASH | Misma `(alert_kind, validation_layer, canonical_target_module)` con distinto `review_id` / `source_tracker_ref` → **mismo** `hash8`; **0** issues Linear duplicados. |
| AC-CANON | Ruta fichero y directorio del mismo módulo → misma `canonical_target_module` y mismo `hash8` (tests de normalización). |
| AC-REINC | Segunda alerta con issue abierto → 0 altas nuevas; comentario de reincidencia + `occurrence_count` incrementado (**100 %** de reincidencias registradas). |
| AC-WIP | Con Backlog en tope WIP: 0 altas nuevas; reincidencias operativas; traza `wip_saturated` determinista; suscriptor `success` (no bloqueante). |
| AC-LEGACY | Alerta heredada (huella con `review_id`) abierta sigue dedupeable / no se duplica al migrar a huella estable. |
| AC-LIST | Dedupe no depende de `list_issues_first` tope 20; cobertura de abiertos completa o paginada hasta agotar. |
| AC-ECST | Contrato evento + instrucciones Cúmulo alineados; `KA-TOR-01` limpia; **0** violaciones DA-2. |
| AC-TESTS | Suite: normalización, primera alta, reincidencia sin duplicado, tope WIP, alertas heredadas — verde. |

## D3 — Fuera de alcance

- Mutar suscriptores / semántica de `Kaizen_Friction_Cluster_Detected` (AUT-165 L-NO-LINEAR permanece).
- Cierre/archivo masivo de PBIs Kaizen zombis ya existentes.
- Cambiar el fan-out de `Kaizen_Alert_Required` (sigue Cúmulo único).
- Inventar umbrales WIP dinámicos desde rollups (AUT-165); solo config estática + default.

## D4 — Dependencias

- **AUT-165** — rollup/alarma de fricción **no** materializa Kaizen ni Linear; este PBI es el dueño del rediseño de `materialize-kaizen-alert-doc` / contrato post-fix.
- **AUT-178** — related (contexto post-fix / auditoría); no bloquea estabilización.
- Evidencia locked: `materialize_kaizen_alert_doc.rs`, `linear-tracker-adapter` (`list_issues` / `create_comment`), `kaizen-alert-required.md`, `cumulo.instructions.json`, `event-domain-subscriptions.json`.

## D5 — Evidencia verificada (Estabilización)

| Hecho | Evidencia |
|-------|-----------|
| `hash8` incluye `review_id` | `materialize_kaizen_alert_doc.rs` L33-41; `cumulo.instructions.json` mandato KAIZEN_ALERT_REQUIRED |
| Huella sin `review_id` (file path) | `kaizen_alert_content_fingerprint` L43-51; `find_open_kaizen_audit_doc` L87-128 |
| Rama Linear sin huella estable / sin comment | `materialize_kaizen_alert_doc.rs` L194-242 |
| `list_issues_first` tope 20 | `linear-tracker-adapter/src/main.rs` L705-713 |
| `create_comment` disponible | `run_create_comment` L1091-1117 |
| ECST sin campos post-fix | `SddIA/events/domain/kaizen-alert-required.md` REQUIRED actuales |
| Suscriptor único Cúmulo | `SddIA/core/event-domain-subscriptions.json` → `Kaizen_Alert_Required` |
