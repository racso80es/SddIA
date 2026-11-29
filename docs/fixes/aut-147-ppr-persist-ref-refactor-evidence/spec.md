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

# Spec — AUT-147

## Problema

En `main` `35fe0941` se confirman los defectos del SSOT:

1. `infer_persist_ref_from_branch` solo candidata `docs/features/<slug>` para `refactor/<slug>`. `paths` del Cúmulo no tenía `refactorPath`.
2. `handoff_accept_pr` copiaba `persist_ref` solo desde inputs. Sin resolución, `accept-pr` dejaba que `validate_for_accept_pr_merge` barriera todo `validacion.md` con `global: APTO`.
3. `pre_handoff_worktree_restore` no entraba en el sobre si `accept-pr` devolvía bloqueo.
4. `kalma2-agent-runtime-cursor.py` invocaba `./sddia-run.sh --tool git-manager` y Cerbero respondía `CapsuleKindMismatch`.
5. `filter_snapshot_commit_files` no excluía `.SddIA/**` en altas ni modificaciones. Los cinco sellos `forge-pbi` de `543dea1b` siguen versionados.

## Solución

1. Clave `paths.refactorPath` (`docs/refactors`). `refactor/<slug>` prueba esa carpeta antes de `featurePath`.
2. Handoff resuelve `persist_ref` (inputs, state, inferencia). Si no hay resolución: `friction_id: persist_ref_unresolved` y no se invoca `accept-pr`.
3. Sin `persist_ref`, el barrido de sello se limita a persist_refs tocados por `merge-base..HEAD`.
4. Con `persist_ref` resuelto, el restore queda en el sobre aunque el hijo bloquee.
5. La prótesis llama al ELF `skill:git-manager` resuelto por `compiled_capsules`. El genoma `git-manager.md` se actualiza vía `entity-manager`.
6. El snapshot omite `.SddIA/**` salvo borrado explícito (`D`). `docs/audits/<tracker_ref>.md` no se excluye.

## Criterios

Los seis criterios de aceptación de AUT-147 y el anexo de blindaje `.SddIA` (2026-11-28 y 2026-11-29).
