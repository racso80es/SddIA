---
feature_name: aut-186-accept-pr-recycle-diff-tree-transitive-seal
created: "2026-12-07"
process: bug-fix
phase: execution
branch_name: fix/aut-186-accept-pr-recycle-diff-tree-transitive-seal
persist_ref: docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal
document_id: PBI-CORE-ACCEPT-PR-RECYCLE-DIFF-TREE-TRANSITIVE-SEAL
tracker_ref: AUT-186
execution_id: "3682a069-14cd-4da4-a0d1-60692fadea1c"
agent: tekton
---

# Implementation — AUT-186

## Resumen

F4 `runtime_recycle` vuelve a ver rutas tras merge `--no-ff` (`diff-tree -m --first-parent`). El sellado sin `names` expande dependientes path inversos (p. ej. `sddia-qa` ← `execute-process`).

## Cambios por superficie

### L1 — `runtime_recycle.rs` (AC-1)

- Constante `DIFF_TREE_MERGE_ARGS_PREFIX`: `diff-tree --no-commit-id --name-only -r -m --first-parent`.
- `changed_paths_in_merge` usa esos flags + `<merge_commit>`.
- Vacunas T1–T2 (repo git temp + merge `--no-ff`).

### L2 — `capsule_seal.rs` + `capsule_digest.rs` (AC-2)

- `collect_path_dep_dirs` pública (SSOT del cierre path forward).
- `expand_seal_targets_with_inverse_path_deps`: si el cierre path de un órgano del inventario intersecta paths del diff → incluir órgano.
- Cableado en `resolve_seal_targets` **solo** cuando `names`/`only` está ausente o vacío (D4).
- Vacunas T3–T5.

### L3 — Vacunas

| ID | Sitio | Caso |
|----|-------|------|
| T1 | `runtime_recycle::aut186_changed_paths_in_merge_lists_first_parent_paths` | merge `--no-ff` → paths no vacíos |
| T2 | `runtime_recycle::aut186_diff_tree_merge_flags_include_m_and_first_parent` | ciego sin flags; canónico lista fichero |
| T3 | `capsule_seal::aut186_inverse_path_deps_expand_sddia_qa_when_execute_process_changes` | execute-process → +sddia-qa |
| T4 | `capsule_seal::aut186_explicit_names_skip_inverse_path_expansion` | names explícitos sin expansión |
| T5 | `capsule_seal::aut186_no_regression_paths_map_and_escape_hatch` | no-regresión AC4 |

## Fuera de alcance (sin tocar)

- Genoma / blueprint / `plan.md`.
- F2 merge strategy; `LIVE_ORGANS` / `merge_touches_live_organs`.
- `docs/todos/` (Cumulo).
- Reescritura íntegra de `_agent_handoff.md`.
