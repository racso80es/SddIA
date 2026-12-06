---
feature_name: aut-180-kaizen-alert-pattern-dedupe
created: "2026-12-06"
process: feature
branch_name: feat/aut-180-kaizen-alert-pattern-dedupe
persist_ref: docs/features/aut-180-kaizen-alert-pattern-dedupe
tracker_ref: AUT-180
document_id: PBI-CORE-KAIZEN-ALERT-PATTERN-DEDUPE
execution_id: "688a8b8e-7410-4a73-9347-512771c674d7"
agent: tekton
phase: ejecucion
status: forged
---

# Implementación — aut-180-kaizen-alert-pattern-dedupe (`AUT-180`)

## Touchpoints

| Artefacto | Cambio |
|-----------|--------|
| `SddIA/events/domain/kaizen-alert-required.md` | Clase **1.2.0**: REQUIRED condicional post-fix (`validation_layer`, `target_module`, `source_tracker_ref`); `implicated_files` OPTIONAL a nivel schema + tabla por kind |
| `SddIA/events/domain/index.md` | Versión catálogo `Kaizen_Alert_Required` → 1.2.0 |
| `SddIA/agents/cumulo.instructions.json` | Mandato discriminado por `alert_kind` (hash estable + reincidencia/WIP) |
| `SddIA/actions/materialize-kaizen-alert-doc.md` | Acción **1.3.0**: inputs/outputs post-fix + outcomes |
| `SddIA/engine/execute-process/src/engine/materialize_kaizen_alert_doc.rs` | Canon + `kaizen_alert_pattern_hash`, paginación `list_all_kaizen_issues`, reincidencia (`create_comment` + `occurrence_count`), WIP (`wip_saturated`), match legado |
| `docs/features/aut-180-kaizen-alert-pattern-dedupe/oracle-red.log` | Ola 0 rojo documentado |

## Decisiones Tekton

1. **ECST schema mecánico** (`ecst_validation`): campos post-fix en OPTIONAL + REQUIRED por kind documentado/enforced en handler (el parser de Clase no soporta condicionales).
2. **`implicated_files`**: OPTIONAL en Clase 1.2.0; kinds legacy siguen exigiendo array no vacío en handler; post-fix puede derivar de `evidence_refs`.
3. **Adaptador Linear**: sin cambio de clamp 20 — cobertura vía bucle `after` en caller (`LIST_PAGE_CAP=50`); truncado sin match → no alta (`list_truncated` / `wip_saturated`).
4. **WIP default 10** vía `.SddIA/kaizen-alert-wip.json` opcional (`max_open_automatic_kaizen`); saturación nunca tumba el suscriptor.
5. **Fan-out** `Kaizen_Alert_Required` → Cúmulo único: sin cambio.

## Firmas clave

```text
canonical_target_module(repo, target_module) → String
kaizen_alert_pattern_hash(alert_kind, validation_layer, canonical_target_module) → hash8
hash8_legacy = kaizen_alert_doc_hash(review_id, implicated_files)  // match dual
outcomes: created | recurrence | idempotent | wip_saturated
```

## Tests añadidos

- `ac_hash_pattern_independent_of_review_and_source`
- `ac_canon_file_and_dir_converge` (fixture `refine_item`)
- `ac_list_paginates_until_exhausted`
- `ac_legacy_match_via_hash_in_title`
- `bump_occurrence_rewrites_cell`
- `ac_postfix_file_create_and_idempotent_different_review`
- `ac_postfix_rejects_missing_required_fields`

## Fuera de alcance (respetado)

- `Kaizen_Friction_Cluster_Detected` / AUT-165
- Archive masivo de zombis
- Migrar huellas `doc_parity` / `event-bus-audit` a fórmula post-fix
- Lab Linear e2e spy `create_comment`/`create_issue` multi-página: cubierto por helpers unitarios + rama tracker en código; no corrido e2e en sesión MCP
