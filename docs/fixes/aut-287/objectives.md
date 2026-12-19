---
feature_name: aut-287
created: "2026-12-19"
process: bug-fix
branch_name: fix/aut-287
persist_ref: docs/fixes/aut-287
pbi_ref: AUT-287
execution_id: "804d3cbd-5c9a-4025-af34-9c3e5b6186d7"
---

# Objetivos — aut-287

## Misión

Endurecer gate_env_dotenv_shell_hazard en sddia-qa para detectar valores con espacios o tabs sin comillas en ficheros .dev/.env sin ejecutar source

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
