---
feature_name: aut-283
created: "2026-12-17"
process: bug-fix
branch_name: fix/aut-283
persist_ref: docs/fixes/aut-283
execution_id: "b4f6e0dd-3eac-4fee-a587-0502c2d6955a"
---

# Objetivos — aut-283

## Misión

execute-process: hidratar pbi_ref y cuerpo refinado en workspace_init cuando feature recibe item_ref/tracker_ref sin refined_requirements (workspace_init.rs L620-L633, L770-L783)

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
