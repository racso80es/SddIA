---
feature_name: aut-194-ppr-presented-dedupe-no-poison-on-fail
created: "2026-12-07"
process: bug-fix
phase: execution
branch_name: fix/aut-194-ppr-presented-dedupe-no-poison-on-fail
persist_ref: docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail
document_id: PBI-CORE-PPR-PRESENTED-DEDUPE-NO-POISON-ON-FAIL
tracker_ref: AUT-194
execution_id: "b756e8dc-0eab-401c-ad08-be0cf4641512"
agent: tekton
---

# Implementation — AUT-194

## Resumen

`release_ppr_dedupe` deja de sellar `{hex}.json` (`ppr-presented-dedupe-complete`) tras fallo/bloqueo; `try_acquire_ppr_dedupe` auto-sana lápidas envenenadas en `Local_QA_Requested` cuando no hay `qa-attestation/1.0` aprobada y vigente que cubra perfil/tree.

## Cambios por superficie

### H1 — Release condicional (AC-1)

- Firma: `release_ppr_dedupe(..., status, exit_code)`.
- Persiste `complete` **solo** si `process_dispatch_terminal(status) && exit_code == 0`; siempre `remove_file({hex}.lock)`.
- Call site en `dispatch_subscriber_with_ports`: pasa `(status, exit_code)` reales post-`dispatch_process`.
- `adu_ca3` / `adu_ca4` sellan con `"success"`, `0`.

### H2 — Acquire + atestación (AC-2)

- Prioridad: `{hex}.lock` en vuelo → `skipped-ppr-dedupe` (sin sanar).
- Si `{hex}.json` y `is_local_qa_event` y `!ppr_dedupe_attestation_covers(...)` → `remove_file(proof)` y `create_new(lock)`.
- Helper `ppr_dedupe_attestation_covers`: `tree_sha_for_commit` + `validate_attestation_file` (sin forzar `delta_class=active`) + cobertura de perfil (`docs-only` ⊆ `full`; `full` exige `full`).
- Lectura únicamente de `qa_attestation` / `qa_profile` (sin mutar escritura).

### H3 — Vacunas T1–T8 (AC-3/4)

| ID | Test |
|----|------|
| T1 | `ppr_dedupe_t1_failed_release_leaves_no_tombstone` |
| T2 | `ppr_dedupe_t2_success_release_seals_tombstone` |
| T3 | `ppr_dedupe_t3_local_qa_without_attestation_sanitizes` |
| T4 | `ppr_dedupe_t4_expired_attestation_sanitizes` |
| T5 | `ppr_dedupe_t5_docs_only_to_full_upgrade_sanitizes` |
| T6 | `ppr_dedupe_t6_local_qa_with_valid_attestation_skips` |
| T7 | `ppr_dedupe_t7_inflight_lock_skips_without_sanitize` |
| T8 | `adu_ca3_dedupe_same_key_skips_second` / `adu_ca4_different_commit_not_suppressed` |

## Paths relativos al piloto (PersistKind::Fix)

- `docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail/implementation.md`
- `docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail/execution.md`
- `SddIA/engine/execute-process/src/engine/route_domain_core.rs`

## Fuera de alcance (sin tocar)

- `SddIA/skills/git-manager` / `pre_push_gate.sh` / escritura en `qa_attestation.rs`.
- `docs/todos/` / reescritura íntegra de `_agent_handoff.md`.
