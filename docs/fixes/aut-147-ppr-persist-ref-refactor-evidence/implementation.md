---
feature_name: aut-147-ppr-persist-ref-refactor-evidence
created: "2026-11-29"
process: bug-fix
branch_name: fix/aut-147-ppr-persist-ref-refactor-evidence
persist_ref: docs/fixes/aut-147-ppr-persist-ref-refactor-evidence
pbi_ref: AUT-147
tracker_ref: AUT-147
execution_id: "0dc13d72-9da3-4570-a92d-77d14ae7c03b"
---

# Implementación — AUT-147

## Bloques

| Bloque | Cambio |
| --- | --- |
| AC1 | `resolve_documentation_refactors_path` + `paths.refactorPath`. `infer_persist_ref_from_branch` prueba `docs/refactors/<slug>` antes de `docs/features/<slug>`. |
| AC2 | `handoff_accept_pr` propaga el `persist_ref` resuelto. Sin resolución: `friction_id` `persist_ref_unresolved`, sin hijo `accept-pr`. |
| AC3 | `validate_for_accept_pr_merge` sin `persist_ref` solo verifica persist_refs tocados en `merge-base..HEAD`. |
| AC4 | `pre_handoff_worktree_restore` va en el JSON de la fase tanto si el hijo consume como si bloquea. |
| AC5 | `_git_manager_elf` lee `compiled_capsules` y ejecuta el binario. Prompt sin `--tool git-manager`. `entity-manager` update de `git-manager.md`. |
| Anexo | `filter_snapshot_commit_files` descarta `.SddIA/**` salvo XY de solo `D`. Borrado de los cinco sellos `543dea1b` en el commit de higiene. |

## Compatibilidad AUT-130

`capsule_gate_pre_pr_suite` no se altera. La suite `run-dcc-pre-pr-validation-suite.sh` sigue siendo el gate previo a la publicación. El filtro de snapshot no abre una vía para saltarse esa fase.
