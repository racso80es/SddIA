---
feature_name: aut-236-execute-process-lib-fixtures
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-236-execute-process-lib-fixtures
persist_ref: docs/fixes/aut-236-execute-process-lib-fixtures
execution_id: "d877daf9-3cbd-404f-9f4e-0c365e0e1361"
---

# Objetivos — aut-236-execute-process-lib-fixtures

## Misión

Dos tests en execute-process --lib fallan: done_gate::tests::ac17_git_still_requires_pbi_archived y pull_request_review::tests::promote_verdict_after_veredicto_enables_pre_handoff_attestation. Fixtures/desalineación con el comportamiento actual del crate; reparar solo esas vacunas/fixtures sin ampliar alcance.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
