---

feature_name: aut-315
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-315
persist_ref: docs/fixes/aut-315
pbi_ref: AUT-315
execution_id: "161fd516-b9b9-4bba-aa5d-96fe985e1916"
---
# Objetivos — aut-315

## Misión

qa-attestation/1.0 en sddia-qa (runtime_proofs_status.rs) evalúa is_valid solo por TTL sin exigir coincidencia exacta de head_sha/tree_sha frente a --commit/--branch

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
