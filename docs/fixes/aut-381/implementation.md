---
feature_name: aut-381
process: bug-fix
phase: execution
agent: tekton
cycle_kind: revalidation_via2
persist_ref: docs/fixes/aut-381
pbi_ref: AUT-381
branch_name: fix/aut-381
execution_id: "a9661b94-22d4-492c-96bb-f9b4b50b5640"
head: "135a03be"
commits_via2:
  - e0506c9c
  - 135a03be
---
# Implementación — AUT-381

## Alcance de esta ejecución (`revalidation_via2`)

Contrato **D7**: el fix de producto y la enmienda Vía 2 ya están en HEAD `135a03be`. Tekton **no** reescribe `execute-process/src` ni `SWCP` en esta pasada; solo revalida oráculos y persiste evidencia.

Canal PBI: fichero local `AUT-381` ausente; criterios desde `objectives.md`, `spec.md` y `.SddIA/state/tracker-outbound/AUT-381.jsonl`.

## L1–L2 — Catch-22 génesis (`execute-process`)

### `SddIA/engine/execute-process/src/engine/workspace_init.rs`

- **AC-1:** `bug_summary` breve en `bug-fix` con ancla hidratable no cortocircuita FS/Linear cuando `extract_criteria` falla; summary con ACs sigue ganando.
- **AC-2:** `workspace_init_abort` + `rollback_stranded_work_branch` + limpieza audit untracked de la corrida en fallo de `wire_objectives_relative` (y camino locked de génesis V2).
- Tests: `aut381_bugfix_brief_summary_hydrates_linear_criteria`, `aut381_bugfix_summary_with_acs_skips_fetch`, `aut381_wire_objectives_failure_rolls_back_ephemeral_branch`.

### `SddIA/engine/execute-process/src/engine/executor.rs`

- Snapshot audit previo a init; `maybe_cleanup_audit_after_peaje_if_init_failed` tras thermodynamic run.

### `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs`

- `tracker_audit_path` para rutas de limpieza.

## L3 — Vía 2 sello diff (`sw-cycle-persist`, commits `e0506c9c` / rehash `135a03be`)

### `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/verify_diff_seal.rs`

- **BUG #1 (AC-V2-1):** si `validated_head_sha != head`, coherencia vía `git.is_ancestor(vh, head)`; `vh` no ancestro → `AncestorViolation` (fail-closed aunque el digest coincida).

### `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/epoch_gates.rs`

- **BUG #2 (AC-V2-2):** `anchor = validated_head_sha.unwrap_or(head)`; `resolve_tree_sha(anchor)` (paridad conceptual con `EP/diff_seal.rs` sin mutar EP en Vía 2).

- Tests: `aut381_vh_ancestor_of_head_with_matching_digest_is_coherent`, `aut381_vh_not_ancestor_is_fail_closed_even_if_digest_matches`, `aut381_tree_sha_uses_validated_head_anchor_not_tip`, `aut381_tree_sha_mismatch_on_anchor_is_tree_mismatch`.

## Fuera de alcance (respetado)

- **0 LOC** en `execute-process/src` para la enmienda Vía 2; **0** edición de `diff_seal.rs`, `agent_writers.rs`, `ppr_review_verdict.rs`, `epoch_intercept.rs`.
- **DEUDA V2 #3** (`close_objectives_criteria_from_validacion` en `materialize_agent_slot_epoch_aware`): diferida fuera de PR `#699`.
- **0** writes bajo `docs/todos/**`; sin cierre manual de `objectives.*`.
