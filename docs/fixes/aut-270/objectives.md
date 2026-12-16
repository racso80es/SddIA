---
feature_name: aut-270
created: "2026-12-16"
process: bug-fix
branch_name: fix/aut-270
persist_ref: docs/fixes/aut-270
execution_id: "1495d4cb-c987-4c7a-a3f5-e9f30d6693d7"
---

# Objetivos — aut-270

## Misión

Sanear rollup_path absoluto (DA-2) en telemetry_rollup.rs L130 y telemetry_session_close.rs L148/161

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
