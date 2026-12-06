---
feature_name: aut-182-ppr-no-attestation-on-triaje-fail
created: "2026-12-06"
process: bug-fix
phase: execution
branch_name: fix/aut-182-ppr-no-attestation-on-triaje-fail
persist_ref: docs/fixes/aut-182-ppr-no-attestation-on-triaje-fail
document_id: PBI-CORE-PPR-NO-ATTESTATION-ON-TRIAJE-FAIL
tracker_ref: AUT-182
execution_id: "2c2021bf-9cf0-47cd-8533-a54b3f04312c"
agent: tekton
---

# Implementation — AUT-182

## Resumen

Cierre del hueco AUT-136: tras «Veredicto y bloqueo», el residual **honra** el `bool` de `promote_ppr_verdict_after_veredicto` y el emisor `try_write_from_ppr` es fail-closed ante `phase_reports` con fases previas `failed`/`blocked` (p. ej. Triaje técnico `runtime_binary_parity: NO_APTO`), aunque `validacion.md` esté stale `APTO`.

## Cambios por superficie

### H1 — `residual_runner.rs` (AC-1)

- Antes de promote/emit: `state["phase_reports"] = phase_reports` (el emisor ve el Triaje fallido).
- `let promoted = promote_ppr_verdict_after_veredicto(...)`.
- `maybe_emit_qa_attestation_before_handoff` **solo si** `promoted`.
- Emisión terminal (`verdict.success`) intacta.

### H2 — `qa_attestation.rs` + `pull_request_review.rs` (AC-1/2)

- `ppr_prior_phases_clear` → `pub(crate)`.
- En `try_write_from_ppr`, **antes** de `ppr_verdict_aprobado` / `fs::write`: si `state.phase_reports` viola clear → `Err("prior_phase_failed")` (cero mutación de atestación; AC-2).
- `tech_triage`: ante paridad `NO_APTO`, reinserta `tech_checks` (+ `runtime_binary_parity`) en `state` antes del `Err`.

### H3 — Vacunas T1–T5 (AC-3)

| ID | Sitio |
|----|--------|
| T1 | `pull_request_review::promote_skips_when_tech_triage_failed` |
| T2 | `pull_request_review::maybe_emit_skips_when_promote_false_despite_stale_validacion` |
| T3 | `qa_attestation::try_write_from_ppr_blocks_when_tech_triage_failed` |
| T4 | `qa_attestation::try_write_preserves_prior_attestation_on_triaje_fail` |
| T5 | `qa_attestation::try_write_from_ppr_happy_path_with_clear_phase_reports` |

## Paths relativos al piloto (PersistKind::Fix)

- `docs/fixes/aut-182-ppr-no-attestation-on-triaje-fail/implementation.md`
- `docs/fixes/aut-182-ppr-no-attestation-on-triaje-fail/execution.md`
- `SddIA/engine/execute-process/src/engine/residual_runner.rs`
- `SddIA/engine/execute-process/src/engine/pull_request_review.rs`
- `SddIA/engine/execute-process/src/engine/qa_attestation.rs`

## Fuera de alcance (sin tocar)

- Short-circuit PPR completo post-Triaje.
- Semántica `SDDIA_ALLOW_STALE_RUNTIME` / assessor de paridad.
- Reescritura de atestaciones a `rechazado`.
- `docs/todos/` / genoma / `_agent_handoff.md` íntegro.
