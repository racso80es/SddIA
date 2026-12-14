---
feature_name: aut-174
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-174
persist_ref: docs/fixes/aut-174
tracker_ref: AUT-174
execution_id: "ac7b3088-12e8-4580-acc6-d8f003a39090"
agent: tekton
status: forge-complete
---

# Implementation — AUT-174

## Superficie

- `SddIA/engine/execute-process/src/engine/workspace_init.rs`
  - `local_branch_name_from_list_line`, `git_ref_commit_oid`, `commit_oid_is_ancestor_of`
  - `may_force_delete_ephemeral_work_branch`
  - `local_branch_exists` fail-closed
  - Gate `delete_new_feature_before_recreate` y `rollback_stranded_work_branch` con `resume_requested`
  - Tests `aut174_*` (TempDir)

Sin cambios en `git-manager` ni normas congeladas.