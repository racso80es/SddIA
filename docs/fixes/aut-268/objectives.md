---
feature_name: aut-268
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-268
persist_ref: docs/fixes/aut-268
pbi_ref: AUT-268
execution_id: "3f95e4ec-ae04-4926-9544-1cf2c0cda049"
---

# Objetivos — aut-268

## Misión

Preservar estados terminales blocked/failed en execute-process (phase_terminal.rs L64-92 y final_active_status_from_reports en executor.rs:465-489) en lugar de colapsarlos a completed/resumable:false (reproducido en AUT-313, AUT-310 y AUT-319)

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
