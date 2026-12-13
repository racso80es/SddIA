---
feature_name: aut-241-sw-cycle-persist-na-not-open
created: "2026-12-13"
process: bug-fix
phase: design
branch_name: fix/aut-241-sw-cycle-persist-na-not-open
persist_ref: docs/fixes/aut-241-sw-cycle-persist-na-not-open
document_id: PBI-FIX-SW-CYCLE-PERSIST-NA-NOT-OPEN
tracker_ref: AUT-241
execution_id: "2e712f81-5c99-4a17-b164-38f3dde8b908"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-241: `CheckResult::NotApplicable` y gates de cierre

## Misión

Desbloquear `parental_close_gate` / DCC en ciclos `bug-fix` talla `S` cuando checks legítimos están marcados `N/A` (p. ej. `DOC_PLAN`), sin relajar fail-closed ante `OPEN`, `NO_APTO` u `Other`.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `sw-cycle-persist` `validacion_manifest.rs` | Variante `NotApplicable`; parse `N/A`; `is_closed()` incluye NA |
| `sw-cycle-persist` `check_open_acs.rs` | Excluir `NotApplicable` de ACs abiertos |
| `execute-process` `store_adapter.rs` | `get_validation_verdict`: APTO con mix APTO+NA; inconcluso si solo NA |
| Tests | `validacion_manifest`, `store_adapter`, `parental_close_gate` (`aut241_*`) |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `CheckResult::parse("N/A")` → `NotApplicable`; no figura en `open_check_ids` / `check_open_acs` |
| AC-2 | `all_apto` fail-closed: solo NA → inconcluso; NA + NO_APTO → NO_APTO; NA + APTO → APTO |
| AC-3 | `cargo test -p sw-cycle-persist --lib` y `cargo test -p execute-process --lib parental_close_gate` 100 % verdes |
| AC-4 | Build selectivo `-p execute-process -p sddia-qa` (+ lib `sw-cycle-persist`), resellado KA-TOR-01 en rama |

Fuera de alcance: `scope_refine_sealed_at` / `scope_refine_proof.md`.