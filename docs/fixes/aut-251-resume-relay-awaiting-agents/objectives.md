---
feature_name: aut-251-resume-relay-awaiting-agents
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-251-resume-relay-awaiting-agents
persist_ref: docs/fixes/aut-251-resume-relay-awaiting-agents
pbi_ref: AUT-251
execution_id: "6079427d-7ed5-4493-a839-1c04fbca5e1a"
---

# Objetivos — aut-251-resume-relay-awaiting-agents

## Misión

AUT-251: exponer execution_status awaiting_agents y awaiting_agents en OrchestratorEnvelope y active-executions.json cuando Verificacion queda simulated en resume + relevo IDE.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
