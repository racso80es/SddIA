---
feature_name: aut-226-ecosystem-health-gitignore-dcc
created: "2026-12-12"
process: bug-fix
phase: design
branch_name: fix/aut-226-ecosystem-health-gitignore-dcc
persist_ref: docs/fixes/aut-226-ecosystem-health-gitignore-dcc
document_id: PBI-FIX-ECOSYSTEM-HEALTH-GITIGNORE-DCC
tracker_ref: AUT-226
execution_id: "d9ff5ecd-2808-4990-aaff-19bf11c83896"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-226 ecosystem-health.json fuera del índice Git

## Misión

Desversionar `.SddIA/observability/ecosystem-health.json` (artefacto de instancia escrito por `fuse_ecosystem_health`) y declararlo en `.gitignore` para que mutaciones runtime no ensucien `git status` ni bloqueen `delivery-close-cycle` con `DIRTY_WORKTREE_UNCLOSED`.

## Criterios de cierre (issue)

| ID | Criterio |
|----|----------|
| AC-1 | Entrada en `.gitignore` y `git rm --cached`; fichero permanece en disco |
| AC-2 | `git ls-files` vacío para la ruta; `git check-ignore` exit 0 |
| AC-3 | Tests `sddia-ecosystem-health` y `execute-process` relevantes en verde |
| AC-4 | `verify-compiled-capsules --json` en verde (KA-TOR-01) |

## Touchpoints (locked)

- `.gitignore`
- `.SddIA/observability/ecosystem-health.json` (solo índice Git; runtime intacto)

## Fuera de alcance

`map-snapshot.json` (sigue versionado); cambios en `fuse_ecosystem_health`; `docs/todos/`.