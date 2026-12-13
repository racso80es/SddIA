---
feature_name: aut-241-sw-cycle-persist-na-not-open
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-241-sw-cycle-persist-na-not-open
persist_ref: docs/fixes/aut-241-sw-cycle-persist-na-not-open
tracker_ref: AUT-241
execution_id: "2e712f81-5c99-4a17-b164-38f3dde8b908"
---

# Implementation — AUT-241

## L1 — `sw-cycle-persist`

- `CheckResult::NotApplicable` en enum.
- `parse`: normaliza `N/A`, `NA`, `NOT_APPLICABLE` (y variantes) → `NotApplicable`.
- `is_closed()`: `Apto | Pass | NotApplicable`.

## L2 — `check_open_acs`

- Trata `NotApplicable` como cerrado (junto a `Apto` / `Pass`).

## L3 — `store_adapter::get_validation_verdict`

- Sin `global` explícito: APTO si existe al menos un `Apto`/`Pass`, todos los checks son `Apto|Pass|NotApplicable`, y no hay `NoApto`/`Fail`.
- Solo `NotApplicable` → `Inconcluso`.
- Presencia de `Open`/`Other` → `Inconcluso` (fail-closed).

## L4 — Tests

- `validacion_manifest`: NA cerrado; `open_check_ids` sin `DOC_PLAN` cuando `N/A`.
- `store_adapter`: mix APTO+NA; all-NA; NA+NO_APTO.
- `parental_close_gate::aut241_fix_s_doc_plan_na_not_reported_open`: éxito con `DOC_PLAN: N/A`.