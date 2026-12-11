---
feature_name: aut-191-diff-seal-rename-invariance
created: "2026-12-11"
process: bug-fix
branch_name: fix/aut-191-diff-seal-rename-invariance
persist_ref: docs/fixes/aut-191-diff-seal-rename-invariance
document_id: PBI-CORE-DIFF-SEAL-RENAME-INVARIANCE
tracker_ref: AUT-191
execution_id: "9b40acc0-657f-409e-806b-45c8cd4437a5"
effort_est: S
priority: high
---

# Spec — AUT-191 diff_seal renames

## Misión

Fijar política explícita de `diff.renames` en `recompute_digest_excluding_validacion` para que `diff_digest` sea invariante ante configuración local de Git.

## Criterios de aceptación

- **AC-1:** El `git diff` del digest usa `-c diff.renames=false` (ignora config heredada).
- **AC-2:** Mismo digest en cadena `compute_diff_seal` / verify / reseal / accept-pr (un solo punto de cálculo).
- **AC-3:** Vacuna `aut191_*` bajo `--lib`; KA-TOR-01 limpio tras recompilar `execute-process`.

## SSOT

Requisitos completos: Linear **AUT-191** (`project_slug: core`).