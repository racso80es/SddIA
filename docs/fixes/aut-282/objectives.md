---
feature_name: aut-282
created: "2026-12-17"
process: bug-fix
branch_name: fix/aut-282
persist_ref: docs/fixes/aut-282
execution_id: "75465313-5893-4c62-8cbf-fcd878cda1b2"
---

# Objetivos — aut-282

## Misión

Fuga DA-2 de rutas absolutas de host en <persist_ref>/_agent_handoff.md emitidas desde SddIA/scripts/tools/kalma2-agent-runtime-cursor.py (format_evidence_block, append_runtime_evidence y append_handoff: message/transcript).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
