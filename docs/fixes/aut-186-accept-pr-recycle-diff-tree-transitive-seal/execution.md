---
feature_name: aut-186-accept-pr-recycle-diff-tree-transitive-seal
created: "2026-12-07"
process: bug-fix
phase: Ejecución
agents: tekton
branch_name: fix/aut-186-accept-pr-recycle-diff-tree-transitive-seal
persist_ref: docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal
tracker_ref: AUT-186
execution_id: "3682a069-14cd-4da4-a0d1-60692fadea1c"
verdict: ok
phases_closed:
  - L1
  - L2
  - L3
---

# Execution — AUT-186

## Veredicto

ok. L1–L3 materializados en `execute-process` (`runtime_recycle`, `capsule_seal`, `capsule_digest`).

## Oráculo tests

Comando: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut186` → `ok: true`, 5 passed, 0 failed.

| ID | Filtro | Resultado |
|----|--------|-----------|
| T1 | `aut186_changed_paths_in_merge_lists_first_parent_paths` | ok |
| T2 | `aut186_diff_tree_merge_flags_include_m_and_first_parent` | ok |
| T3 | `aut186_inverse_path_deps_expand_sddia_qa_when_execute_process_changes` | ok |
| T4 | `aut186_explicit_names_skip_inverse_path_expansion` | ok |
| T5 | `aut186_no_regression_paths_map_and_escape_hatch` | ok |

## Commits

- L1+L2+L3: parche Rust + docs `persist_ref` (git-manager).