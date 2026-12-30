---
feature_name: aut-358
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-358
persist_ref: docs/fixes/aut-358
pbi_ref: AUT-358
execution_id: "fa04abf6-ca22-4d3e-93b7-5591f337f2be"
---

# Objetivos — aut-358

## Misión

upsert_atom en memory_atom_project.rs:149-155 enmascara fallos reales de atoms.upsert devolviendo CognitiveMemoryError::InjectedFault en lugar de CognitiveMemoryError::Storage con contexto sanitizado DA-2 a partir de Err(e), cap.exit_code y tool_invoke_error_message(&cap.body)

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
