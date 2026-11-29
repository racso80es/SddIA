---
feature_name: aut-139-refine-item-resolve-item-type-dor
created: "2026-11-29"
process: bug-fix
branch_name: fix/aut-139-refine-item-resolve-item-type-dor
persist_ref: docs/fixes/aut-139-refine-item-resolve-item-type-dor
tracker_ref: AUT-139
---

# Implementación — AUT-139

| AC | Cambio |
| --- | --- |
| Tipo `fix` con label `Bug` | `dor::resolve_item_type` consulta mapa `tracker.labels` del manifiesto (`project_binding::tracker_dor_type_labels*`) con orden `hu, fix, …, pbi` |
| `process: bug-fix` sin `type` | `resolve_item_type` devuelve `fix` si `fm_process == bug-fix` |
| Subcabeceras `###` bajo `##` DoR | `section_body` cierra solo ante cabecera de nivel ≤ al de apertura; H3+ forman parte del cuerpo |
| Call sites | `prepare::item_type_from_fm`, `ensure_canonical_markdown`, `refine_item/run.rs` pasan el mapa de etiquetas |
| Tests | 4 tests `aut139_*` en `dor.rs` |