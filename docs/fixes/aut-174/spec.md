---
feature_name: aut-174
created: "2026-12-14"
process: bug-fix
phase: design
branch_name: fix/aut-174
persist_ref: docs/fixes/aut-174
tracker_ref: AUT-174
document_id: PBI-CORE-RESUME-WORKSPACE-STASH-SAFETY
execution_id: "ac7b3088-12e8-4580-acc6-d8f003a39090"
refinement_execution_id: 7f400100-d736-4bd4-897e-7585539ad088
baseline_sha: 99f43521
norm_ref: features-documentation-pattern
---

# Spec — AUT-174 workspace-init resume / stash safety

## Misión

Endurecer `workspace_init` para que no destruya trabajo Git del operador:

1. **AC-1:** `stash@{*}` preexistente conserva OID tras `workspace-init` (nuevo o `resume: true`); sin operaciones `git stash` destructivas.
2. **AC-2:** Con `resume: true` y rama `fix/...` con commits locales, no ejecutar `delete_new_feature_before_recreate` con `force: true`; `local_branch_exists` fail-closed si falta `branches` y reconoce prefijos `*` y `+`.
3. **AC-3:** Tests `aut174_*` en `TempDir`; `cargo test -p execute-process --lib` verde; KA-TOR-01 sin stale.

Fuera de alcance: contrato `skill-io-git-manager-frozen.md`, interfaz `git-manager`, `AUT-172` worktrees paralelos.

## Cambios técnicos

| Área | Acción |
|------|--------|
| `local_branch_exists` | Err si `branches` ausente; parser `*` / `+` worktree |
| `may_force_delete_ephemeral_work_branch` | Bloquea delete/recreate en `resume`, rama preexistente o commits no ancestros de `base` |
| `rollback_stranded_work_branch` | No delete en `resume`; conserva rollback dirty en ramas efímeras |
| Tests | `aut174_*` integración aislada |

## Criterios de aceptación

| ID | Oráculo |
|----|---------|
| AC-1 | `aut174_workspace_init_preserves_existing_stash_oid` |
| AC-2 | `aut174_resume_skips_delete_recreate_when_branch_has_local_commits`, `aut174_worktree_plus_prefix_makes_branch_existed_true`, `aut174_local_branch_name_parses_star_and_plus_markers` |
| AC-3 | `cargo test -p execute-process --lib` + `verify-compiled-capsules` 41/41 stale 0 |
| AC-4 | Diff sin `.SddIA/` bajo `origin/main...HEAD` |