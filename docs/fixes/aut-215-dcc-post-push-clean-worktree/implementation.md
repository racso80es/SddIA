---
feature_name: aut-215-dcc-post-push-clean-worktree
created: "2026-12-10"
process: bug-fix
phase: execution
branch_name: fix/aut-215-dcc-post-push-clean-worktree
persist_ref: docs/fixes/aut-215-dcc-post-push-clean-worktree
document_id: PBI-CORE-DCC-POST-PUSH-CLEAN-WORKTREE
tracker_ref: AUT-215
related:
  - AUT-188
  - AUT-203
  - AUT-204
execution_id: "6cbbf89e-1182-43ef-a492-9377cb8450bb"
agent: tekton
---

# Implementation — AUT-215

## Resumen

Worktree limpio post-DCC: freeze FS de peaje/fricción tras umbral remoto + flush peaje pre-Snapshot + higiene determinista de `_agent_handoff.md` en «Higiene local».

## Cambios por superficie

### L1 — Freeze post-publicación (AC-1)

- `lifecycle_audit_fs_frozen(state)`: `delivery_push` | `pr_url` | `delivery_close.pr_url` | fase hija «Publicación remota» `executed`.
- `maybe_record_process_peaje(..., state)`: si frozen → `skipped` + `reason: post_remote_publication_audit_freeze` sin `append_interaction`.
- `maybe_record_friction_on_failure`: early-return si frozen.
- `thermodynamic::run` pasa `state` al peaje.

### L2 — Flush peaje pre-Snapshot (AC-1)

- `flush_lifecycle_peaje_pre_snapshot` al inicio de `capsule_delivery_snapshot_final_with_repo` (tras lab-skip, antes de porcelain/commit).
- Best-effort; huella `state.snapshot_llm_peaje_flush`. Padre post-DCC queda cubierto por L1.

### L3 — Higiene handoff (AC-2)

- `sanitize_persist_handoff(repo, persist_ref)`: tracked dirty → `git restore --source=HEAD --worktree`; untracked/`!!` → `remove_file`. Solo handoff (no pisa `validacion.md`).
- `capsule_delivery_local_hygiene(repo, …)` deja de ser stub: invoca sanitize; reporta `handoff_hygiene`.
- PPR `restore_persist_ref_worktree` reutiliza sanitize para la cola untracked (semántica PPR intacta).

### L4 — Vacunas (AC-3)

| ID | Test | Expectativa |
|----|------|-------------|
| T-FREEZE-1 | `t_freeze_1_peaje_skips_fs_after_delivery_push` | sin FS audits; JSON freeze |
| T-FREEZE-2 | `t_freeze_2_peaje_without_threshold_is_not_freeze` | predicado no-freeze |
| T-SNAP-1 | `t_snap_1_flush_lifecycle_peaje_records_state` | marker state pre-Snapshot |
| T-HYG-1 | `t_hyg_1_sanitize_restores_tracked_dirty_handoff` | restore HEAD; validacion intacta |
| T-HYG-2 | `t_hyg_2_sanitize_removes_untracked_handoff` | remove `??` |
| T-INT-1 | `t_int_1_post_dcc_porcelain_clean_audits_and_handoff` | porcelain limpio audits+handoff |

Oráculo:

```text
CARGO_TARGET_DIR=/tmp/aut215-cargo-target cargo test -p execute-process --lib -- \
  t_freeze_ t_hyg_ t_int_1 t_snap_1 lifecycle_audit_fs_frozen -- --test-threads=4
```

## Paths

- `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs`
- `SddIA/engine/execute-process/src/engine/thermodynamic.rs`
- `SddIA/engine/execute-process/src/engine/phase_capsules.rs`
- `SddIA/engine/execute-process/src/engine/pull_request_review.rs`
- `docs/fixes/aut-215-dcc-post-push-clean-worktree/{implementation,execution}.md`

## Fuera de alcance (sin tocar)

- Genoma `delivery-close-cycle.md` (DA-2; nota body diferida — fases/hash intactos).
- `kalma2-agent-runtime-cursor.py` (L3 sella post-facto).
- Gitignore audits/handoff; semillas `docs/todos/`.
