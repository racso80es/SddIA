---
feature_name: aut-286
created: "2026-12-19"
process: bug-fix
branch_name: fix/aut-286
persist_ref: docs/fixes/aut-286
pbi_ref: AUT-286
execution_id: "6333bdb3-81e9-4212-a6a1-81fa0a3be811"
---

# Objetivos — aut-286

## Misión

En modo Solo-Linear, workspace_init.rs (referencia ~líneas 560-579) no hidrata el cuerpo refinado del ítem vía tracker_lifecycle_port.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
