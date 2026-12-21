---
feature_name: aut-312
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-312
persist_ref: docs/fixes/aut-312
pbi_ref: AUT-312
execution_id: "2345d4d3-93d8-4eb5-b0d9-4f547f36d00f"
---

# Objetivos — aut-312

## Misión

En --resume-execution, relanzar fases skipped con reason process_interrupted y evitar marcarlas como completed o rechazar con ILLEGAL_STATE_TRANSITION

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
