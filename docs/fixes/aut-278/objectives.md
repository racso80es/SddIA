---
feature_name: aut-278
created: "2026-12-17"
process: bug-fix
branch_name: fix/aut-278
persist_ref: docs/fixes/aut-278
execution_id: "8d0f1c8e-195e-4796-89ec-bd360aca576a"
---

# Objetivos — aut-278

## Misión

AUT-278 (4/6 PBIs ciclo 2026-12-J: AUT-272, AUT-273, AUT-275, AUT-277): En la fase de diseño MCP, SddIA/engine/execute-process/src/engine/agent_runtime.rs (mcp_workspace_cache_root L1093-L1103, agent_runtime_cwd L1120-L1131 en main @ 31117cb0) fija current_dir en $HOME/.cache/sddia-agent-mcp/{execution_id} cuando project_root está presente, sin proyectar automáticamente spec.md/plan.md hacia persi

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
