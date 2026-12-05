---
feature_name: aut-178-pre-push-docs-only-reseal-deadlock
created: "2026-12-05"
process: bug-fix
phase: execution
branch_name: fix/aut-178-pre-push-docs-only-reseal-deadlock
persist_ref: docs/fixes/aut-178-pre-push-docs-only-reseal-deadlock
document_id: PBI-CORE-PRE-PUSH-DOCS-ONLY-RESEAL-DEADLOCK
tracker_ref: AUT-178
execution_id: "98ab5508-1911-4c9f-b4fa-11279f0b797b"
agent: tekton
---

# Implementation — AUT-178

## Resumen

Desbloqueo de `pre-push` sobre PR `OPEN`: (1) gate Imprenta post-Veredicto exime `docs-only`; (2) reseal atómico con soft-skip Presented + rollback; (3) short-circuit de reseal cuando `verify-diff-digest` ya es ok.

## Cambios por superficie

### H1 — `residual_runner.rs` (AC-1)

- Nuevo `ppr_imprenta_skip_reason`: `documental_triage_blocked` ∥ `qa_profile_docs_only`.
- Tras fase «Veredicto y bloqueo», si hay reason → `validacion_imprenta.skipped` sin llamar `materialize_validacion_after_veredicto`.
- Perfil `full` sin `verdict.json` sigue bloqueando (AUT-141).

### H2 — `diff_seal.rs` + `reseal_diff_validacion.rs` (AC-2b)

- `ResealOutcome::SkippedPresentedAbsent`.
- `presented_id_for_reseal` / `reset_hard_to_sha`.
- Preflight Presented **antes** de `apply`+`commit`.
- CLI: captura `head_before`; si emit falla tras `Committed` → `reset --hard` + exit 2.

### H3 — `pre_push_gate.sh` (AC-2a)

- Tras atestación + `persist_ref`: si `verify-diff-digest --json --head $local_sha` ok → skip reseal (HEAD intacto).

### H4 — Vacunas

| ID | Sitio |
|----|--------|
| T1 | `residual_runner::aut178_docs_only_skips_imprenta_without_verdict_json` |
| T2 | `aut178_full_profile_does_not_skip_imprenta_gate` + `missing_verdict_json_blocks_with_friction` |
| T3 | `aut178_reseal_skips_when_presented_absent_without_commit` + `aut178_reset_hard_restores_sha` |
| T4 | `aut178_reseal_with_presented_commits_when_digest_drifts` + short-circuit hook (T5) |
| T5 | `SddIA/scripts/qa/test-aut-178-prepush-docs-only-reseal.sh` |

## Flags CLI

- `verify-diff-digest [--json] [--head SHA] [--target-branch NAME]` (sin `--persist-ref`; SSOT vía sello en validacion del tip).
- `reseal-diff-validacion` outcome JSON: `skipped_presented_absent`.

## Fuera de alcance (sin tocar)

- Genomas PPR / relajar `docs-only`+`active`.
- `docs/todos/` (Cumulo).
- Reescritura íntegra de `_agent_handoff.md`.
