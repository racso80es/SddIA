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
---

# Plan — AUT-186

## Fases

| id | intent | status |
|----|--------|--------|
| L1 | `diff-tree -m --first-parent` en `changed_paths_in_merge` + vacunas T1–T2 | done |
| L2 | Expansión dependientes path inversos en sellado sin `names` + `collect_path_dep_dirs` | done |
| L3 | Vacunas T3–T5 y oráculo `sddia-qa run-cargo-test -- -p execute-process --lib aut186` | done |