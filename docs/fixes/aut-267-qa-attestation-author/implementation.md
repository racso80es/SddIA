---
feature_name: aut-267-qa-attestation-author
created: "2026-12-15"
process: bug-fix
phase: execution
branch_name: fix/aut-267-qa-attestation-author
persist_ref: docs/fixes/aut-267-qa-attestation-author
document_id: PBI-FIX-QA-ATTESTATION-AUTHOR
tracker_ref: AUT-267
execution_id: "4f0c84a0-f7fe-4bbe-bd6b-6121e03f9d70"
agent: tekton
---

# Implementation — AUT-267

## Resumen

Causa raíz: `try_write_from_ppr` omitía `author` en el `json!` junto a `SCHEMA`; el consumidor veía `Null` al indexar. Fix: cablear SSOT `resolve_accept_pr_author(inputs, state)` en la emisión + vacunas de contrato T1–T4. Sin endurecer `validate_attestation_value` (D3, talla S).

## Cambios por superficie

### L1 — Emisión con `author` (AC-1, AC-2)

En `qa_attestation::try_write_from_ppr`, tras resolver `execution_id`:

- `let author = super::pull_request_review::resolve_accept_pr_author(inputs, state);`
- Campo `author` incluido en el documento emitido junto a `SCHEMA` / `issuer_process`.
- Cascada idéntica a accept-pr: inputs.author → state.author → emitter_agent → default `integration-operator` (nunca null/vacío).
- `pull_request_review.rs`: sin cambio funcional (SSOT ya existía).

### L2 — Vacunas de contrato (AC-2, AC-3)

| ID | Test | Expectativa |
|----|------|-------------|
| T1 | `try_write_from_ppr_emits_author_from_inputs` | `author == "racso"` |
| T2 | `try_write_from_ppr_emits_author_from_emitter_agent` | `author == "pull-request-review"` |
| T3 | `try_write_from_ppr_emits_author_default_integration_operator` | `author == "integration-operator"` |
| T4 | `try_write_from_ppr_happy_path_with_clear_phase_reports` | no-regresión + assert author default no vacío |

Sitio: `qa_attestation.rs` `#[cfg(test)]` (TempDir; 0 literales de store real).

## Paths relativos al piloto (PersistKind::Fix)

- `docs/fixes/aut-267-qa-attestation-author/implementation.md`
- `docs/fixes/aut-267-qa-attestation-author/execution.md`
- `SddIA/engine/execute-process/src/engine/qa_attestation.rs`

## Fuera de alcance (sin tocar)

- Fail-closed de `validate_attestation_value` / accept-pr por `author` ausente.
- Reescritura de atestaciones históricas.
- Genoma / default contractual accept-pr.
- `docs/todos/` / `_agent_handoff.md`.
