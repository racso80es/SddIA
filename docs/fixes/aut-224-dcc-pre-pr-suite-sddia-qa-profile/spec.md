---
feature_name: aut-224-dcc-pre-pr-suite-sddia-qa-profile
created: "2026-12-12"
process: bug-fix
phase: design
branch_name: fix/aut-224-dcc-pre-pr-suite-sddia-qa-profile
persist_ref: docs/fixes/aut-224-dcc-pre-pr-suite-sddia-qa-profile
document_id: PBI-FIX-DCC-PRE-PR-SUITE-SDDIA-QA-PROFILE
tracker_ref: AUT-224
execution_id: "9a341cec-d878-43f2-af6e-e0ec740fd276"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-224 DCC pre-PR suite y hooks `sddia-qa`

## Misión

Extender AUT-214 a la capa shell: `run-dcc-pre-pr-validation-suite.sh` y `resolve_sddia_qa` en `hook_common.sh` deben resolver `sddia-qa` con precedencia `release` → `debug` según `compiled_capsules` en `cumulo.paths.json`, sin hardcode `target/debug/sddia-qa` ni heurística `mtime` (F-DEP-07).

## Criterios de cierre (issue)

| ID | Criterio |
|----|----------|
| AC-1 | `run-dcc-pre-pr-validation-suite.sh` usa resolución SSOT; compilación solo `--release` si falta binario |
| AC-2 | `resolve_sddia_qa` elimina inversión por `mtime`; alinea `test-merge-thermo-02-net-prune.sh` |
| AC-3 | `delivery_close::` tests en verde; suite pre-PR no exige `debug/sddia-qa` |
| AC-4 | KA-TOR-01 invariante (`binary_count == crate_count`, `stale_count: 0`) |

## Touchpoints (locked)

- `SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh`
- `SddIA/scripts/qa/git-hooks/hook_common.sh`
- `SddIA/scripts/qa/test-merge-thermo-02-net-prune.sh`
- `SddIA/engine/execute-process/src/engine/delivery_close.rs` (test CA-12: preferir release)

## Fuera de alcance

Tests `--lib` preexistentes en `main` (AUT-222, AUT-223); mutación de genoma; `docs/todos/`.