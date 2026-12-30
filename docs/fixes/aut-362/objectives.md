---
feature_name: aut-362
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-362
persist_ref: docs/fixes/aut-362
pbi_ref: AUT-362
execution_id: "a4f4394e-138a-4d8a-ab4b-5f5e34f26740"
---

# Objetivos — aut-362

## Misión

BUG-RT-2 (P7 agent_runtime.rs): (1) AntigravityAgentRuntimeAdapter hereda indebidamente SDDIA_AGENT_RUNTIME_CMD de otro proveedor cuando falta providers.antigravity.command; (2) build_agent_command/execute_cli_subcommand omiten propagar resolved_model al CLI (SDDIA_AGENT_RUNTIME_MODEL y payload JSON); (3) telemetria llm_provider desalineada respecto a usage.provider del subproceso real.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
