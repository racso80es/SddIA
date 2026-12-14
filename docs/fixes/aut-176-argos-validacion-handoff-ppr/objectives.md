---
feature_name: aut-176-argos-validacion-handoff-ppr
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-176-argos-validacion-handoff-ppr
persist_ref: docs/fixes/aut-176-argos-validacion-handoff-ppr
pbi_ref: AUT-176
execution_id: "3dabf86a-2a0f-480d-93bc-d947c0c11330"
---

# Objetivos — aut-176-argos-validacion-handoff-ppr

## Misión

Cerrar tres brechas vivas de contrato en Argos/DCC/PPR sobre main @ 68d37258: (1) _agent_handoff.md residual pre-DCC en Snapshot final (reproducido en PR #567 / 7bc63955) + eco de prompt en kalma2-agent-runtime-cursor.py L1206; (2) contrato fail-closed global: APTO | NO_APTO en validacion.md (doc_closure/apto_coherence sin skipped global=?) + prompt Argos L588; (3) fallback state.workspace.persist

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
