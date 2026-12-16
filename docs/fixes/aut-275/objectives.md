---
feature_name: aut-275
created: "2026-12-16"
process: bug-fix
branch_name: fix/aut-275
persist_ref: docs/fixes/aut-275
execution_id: "a67cc4e4-2645-422b-a393-6e7c75708e87"
---

# Objetivos — aut-275

## Misión

Eliminar emisión y persistencia de rutas absolutas de host (DA-2) en workspace_path y attestation_path dentro de residual_runner.rs y workspace.rs

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
