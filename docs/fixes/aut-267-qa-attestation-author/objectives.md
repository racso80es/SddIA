---
feature_name: aut-267-qa-attestation-author
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-267-qa-attestation-author
persist_ref: docs/fixes/aut-267-qa-attestation-author
execution_id: "4f0c84a0-f7fe-4bbe-bd6b-6121e03f9d70"
---

# Objetivos — aut-267-qa-attestation-author

## Misión

AUT-267: qa-attestation/1.0 emite author null. Causa raíz a contrastar en SddIA/engine/execute-process/src/engine/qa_attestation.rs (emisión de author junto a SCHEMA) y en SddIA/engine/execute-process/src/engine/pull_request_review.rs (resolve_accept_pr_author). Corregir la causa raíz de author null y añadir tests de contrato/no-regresión. Talla S. project_slug core. tracker_ref AUT-267.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
