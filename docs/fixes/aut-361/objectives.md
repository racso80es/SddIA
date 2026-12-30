---
feature_name: aut-361
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-361
persist_ref: docs/fixes/aut-361
pbi_ref: AUT-361
execution_id: "0602923e-c337-4077-9139-0bbe644cb99f"
---

# Objetivos — aut-361

## Misión

BUG-RT-1: kalma2-agent-runtime-cursor.py omite -f con use_mcp false (Shell Rejected en git-manager) y no pasa --model en run_cli con fallback silencioso a composer-2.5

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
