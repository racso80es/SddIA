---
feature_name: aut-180-kaizen-alert-pattern-dedupe
created: "2026-12-06"
process: feature
branch_name: feat/aut-180-kaizen-alert-pattern-dedupe
persist_ref: docs/features/aut-180-kaizen-alert-pattern-dedupe
document_id: PBI-CORE-KAIZEN-ALERT-PATTERN-DEDUPE
tracker_ref: AUT-180
related:
  - AUT-165
  - AUT-178
execution_id: "688a8b8e-7410-4a73-9347-512771c674d7"
refinement: refined
refinement_execution_id: "52bdb82c-cf96-498a-b48f-675ef81e6e4c"
project_slug: core
priority: medium
effort_est: S
value_class: BLINDAJE
---

# Objetivos — aut-180-kaizen-alert-pattern-dedupe

## Objetivo

Evolucionar `materialize-kaizen-alert-doc` y el contrato ECST `Kaizen_Alert_Required` para `alert_kind: missing_validation_post_fix` con **deduplicación estable** (huella independiente de `review_id` / `source_tracker_ref`), **normalización canónica** de `target_module`, **reincidencia** vía comentario + contador, y **contrapresión WIP** que evite saturar el Backlog de Linear con PBIs zombis — sin fallo bloqueante del suscriptor.

## Alcance

1. **Normalización + `hash8` estable** — `canonical_target_module` contra el árbol del repo; `hash8` solo de `(alert_kind, validation_layer, canonical_target_module)` para `missing_validation_post_fix`.
2. **Materialización idempotente con reincidencia** — si hay issue abierto con esa `hash8`: `create_comment` + incremento de `occurrence_count`; si no: alta `kaizen` en Backlog con cuerpo estructurado (`canonical_target_module`, `validation_layer`, `evidence_refs`, `source_tracker_ref`, `occurrence_count`, `hash8`).
3. **Tope WIP** — límite configurable (default **10**) de Kaizen automáticos abiertos en Backlog; al saturar: reincidencias sí, altas nuevas diferidas/omitidas con traza `wip_saturated` determinista.
4. **Enumeración fiable** — `list_issues` con filtro de estado abierto y paginación completa (sin depender del tope 20 de `list_issues_first`).
5. **Contrato ECST + Cúmulo** — exigir `validation_layer`, `target_module`, `source_tracker_ref` para `missing_validation_post_fix`; alinear `kaizen-alert-required.md` y `cumulo.instructions.json`; retrocompat con alertas heredadas.

## Fuera de alcance

- Rediseño de `Kaizen_Friction_Cluster_Detected` / no-Linear de AUT-165.
- Archive masivo de zombis históricos.
- Cambiar fan-out de `Kaizen_Alert_Required` (Cúmulo único).
- WIP dinámico desde telemetría/rollups.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-HASH | 0 duplicados Linear ante igual `(alert_kind, validation_layer, canonical_target_module)` entre distintos `review_id` / `source_tracker_ref`. |
| AC-CANON | Fichero y directorio del mismo módulo → misma clave canónica / `hash8`. |
| AC-REINC | 100 % reincidencias sobre issue abierto = comentario + `occurrence_count++`; 0 alta nueva. |
| AC-WIP | 0 altas nuevas por encima del tope WIP; reincidencias operativas; traza saturación no bloqueante. |
| AC-LEGACY | Alertas heredadas (huella con `review_id`) no generan duplicado al adoptar huella estable. |
| AC-LIST | Dedupe con listado completo de abiertos (no primera página / tope 20). |
| AC-ECST | Contrato evento + mandato Cúmulo actualizados; `KA-TOR-01` limpia; 0 violaciones DA-2. |
| AC-TESTS | Tests normalización, primera alta, reincidencia, WIP y legado en verde. |

## Métrica de mejora

- **0** duplicados Linear ante patrón repetido.
- **100 %** reincidencias registradas (comentario + contador).
- **0** altas nuevas sobre tope WIP configurado.
- Paridad no-regresión: suite citada + `KA-TOR-01` + DA-2 = 0.

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Semillas Kaizen solo `agent:cumulo` / evento `Kaizen_Alert_Required` (Tekton/Argos no escriben `docs/todos/`).
- DA-2: sin inventar valores; trazas deterministas de saturación/reincidencia.

## Dependencias

- [AUT-165](https://linear.app/oscar-perez/issue/AUT-165) — dueño de alarma de fricción **sin** Linear; este PBI rediseña materialización post-fix.
- [AUT-178](https://linear.app/oscar-perez/issue/AUT-178) — related post-fix / auditoría.
- Rutas locked: `SddIA/engine/execute-process/src/engine/materialize_kaizen_alert_doc.rs`, `SddIA/tools/linear-tracker-adapter/src/main.rs`, `SddIA/events/domain/kaizen-alert-required.md`, `SddIA/agents/cumulo.instructions.json`, `SddIA/core/event-domain-subscriptions.json`, `SddIA/engine/execute-process/src/refine_item/`.
