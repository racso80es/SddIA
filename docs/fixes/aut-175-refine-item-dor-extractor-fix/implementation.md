---
feature_name: aut-175-refine-item-dor-extractor-fix
created: "2026-12-05"
process: bug-fix
phase: execution
branch_name: fix/aut-175-refine-item-dor-extractor-fix
persist_ref: docs/fixes/aut-175-refine-item-dor-extractor-fix
pbi_ref: AUT-175
tracker_ref: AUT-175
document_id: PBI-CORE-REFINE-ITEM-DOR-EXTRACTOR-FIX
execution_id: "1eedb021-eea7-41c8-9dc8-2dee0e3a8d02"
agent: tekton
---

# Implementation — AUT-175 refine-item DoR / extractor / inmutabilidad tracker

## Resumen

Materialización del fix en la superficie locked de `execute-process` según `spec.md` (D1–D4).

## Cambios por archivo

### `SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs`

- **D1:** `canonicalize_item_type` (`bug`/`fix` → `fix`); `resolve_item_type` normaliza `type: bug`; `required_sections` / `materialize_refined_body` / `dor_ok` usan el canónico.
- **D3:** regex de paths `r"(?:\.SddIA|SddIA)(?:/[\w.\-]+)+"` (`.SddIA` primero) para conservar el punto inicial.
- Tests: `aut175_type_bug_canonicalizes_to_fix`, `aut175_dor_profile_bug_matches_item_type_fix`, `aut175_extract_preserves_dot_sddia_prefix`.

### `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`

- **D1:** comparación DoR canónica `canonicalize_item_type(dto.dor_profile) == canonicalize_item_type(item_type)`.
- **D2:** rama `!wants_refined` sin `update_issue_description` / `update_issue_state` / `create_comment` de resellado; política `clarification_tracker_write_ops() -> &[]`.
- Tests: `aut175_clarification_zero_tracker_write_ops`, `aut175_dor_profile_bug_equals_canonical_fix`.

### `SddIA/engine/execute-process/src/engine/item_lifecycle_frontmatter.rs`

- **D4:** helper `yaml_quoted_date`; `yaml_patch_refinement_refined` y patches de fechas homologadas usan comillas explícitas.
- Test: `aut175_refined_date_emitted_as_quoted_string`.

### `SddIA/engine/execute-process/src/engine/handlers/refine_item/prepare.rs`

- Sin cambio de código: hereda D1 vía `dor::resolve_item_type` (`item_type_from_fm` / `ensure_canonical_markdown`).

## Fuera de alcance (respetado)

- Prompts Mayeuta ajenos al contrato.
- `linear-tracker-adapter` fuera de `refine-item`.
- Sin TODOs bajo `docs/todos/`.
