---
feature_name: aut-295-agent-runtime-root-cwd
created: "2026-12-18"
process: bug-fix
branch_name: fix/aut-295-agent-runtime-root-cwd
persist_ref: docs/fixes/aut-295-agent-runtime-root-cwd
pbi_ref: AUT-295
execution_id: "ec4e64f0-111e-4fe0-a8b4-25e9fa0f0298"
---

# Objetivos — aut-295-agent-runtime-root-cwd

## Misión

AUT-295 (hijo residual AUT-278; desbloquea AUT-291): en SddIA/engine/execute-process/src/engine/agent_runtime.rs, workspace_init serializa project_root como "." vía path_for_json (diff_seal.rs:277-282, preservar por DA-2), pero agent_runtime_cwd (L1316-L1324) manda agentes headless de core a ~/.cache/sddia-agent-mcp/<execution_id> y L2242-L2248 pasa --root "." relativo. Fix mínimo (Opción A, solo

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
