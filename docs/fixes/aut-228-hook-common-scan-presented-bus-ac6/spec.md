---
feature_name: aut-228-hook-common-scan-presented-bus-ac6
created: "2026-12-12"
process: bug-fix
phase: design
branch_name: fix/aut-228-hook-common-scan-presented-bus-ac6
persist_ref: docs/fixes/aut-228-hook-common-scan-presented-bus-ac6
document_id: PBI-FIX-HOOK-COMMON-SCAN-PRESENTED-BUS-AC6
tracker_ref: AUT-228
execution_id: "1f766ca1-1802-4ae9-a3e5-7f81bff9645e"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-228 `scan_presented_for_branch` y bus filesystem

## Misión

Restaurar en `hook_common.sh` la consulta a `$REPO/.events/pending` cuando `SDDIA_EVENT_STORE=filesystem`, antes de `_gh_pr_state_for_branch`, para que AC-6 de `test-merge-thermo-02-net-prune.sh` detecte `PullRequest_Presented` sin red ni `gh`.

## Criterios de cierre (issue)

| ID | Criterio |
|----|----------|
| AC-1 | `scan_presented_for_branch` inspecciona `.events/pending` en modo filesystem y devuelve éxito sin `gh` si hay `PullRequest_Presented` para la rama |
| AC-2 | `test-merge-thermo-02-net-prune.sh` y `test-merge-thermo-06-regression.sh` en verde |
| AC-3 | `verify-compiled-capsules --json` KA-TOR-01 en verde |

## Touchpoints

- `SddIA/scripts/qa/git-hooks/hook_common.sh`
- `SddIA/scripts/qa/test-merge-thermo-02-net-prune.sh` (oráculo, sin cambio esperado salvo verde)
- `SddIA/scripts/qa/test-merge-thermo-06-regression.sh` (oráculo)