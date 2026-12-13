---
feature_name: aut-229-agent-relay-unattended-fail-fast
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-229-agent-relay-unattended-fail-fast
persist_ref: docs/fixes/aut-229-agent-relay-unattended-fail-fast
pbi_ref: AUT-229
execution_id: "a9b02752-8ec1-414f-a184-535051e32a73"
---

# Objetivos — aut-229-agent-relay-unattended-fail-fast

## Misión

AUT-229: Cuando SDDIA_AGENT_RELAY_IDE=1, executor debe invocar invoke_agent_phase (handler agent-runtime, note relevo IDE, llm_provider real desde llm-runtime.local.json). is_configured_for no debe cortocircuitar relay. fail_fast sin command debe fallar cerrado ERR_PROVIDER_UNATTENDED_UNSUPPORTED sin degradar a simulated vía enrich_simulated_agent_entry.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
