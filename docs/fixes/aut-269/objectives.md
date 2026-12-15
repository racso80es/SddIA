---
feature_name: aut-269
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-269
persist_ref: docs/fixes/aut-269
execution_id: "5b35b53e-6bcb-497f-bae3-0c5805a9aed3"
---

# Objetivos — aut-269

## Misión

normalizar rutas absolutas de host a rutas relativas al repo (DA-2) en workspace_path, project_root y llm_process_peaje.path dentro de refine_item/run.rs, workspace_init.rs y executor.rs

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
