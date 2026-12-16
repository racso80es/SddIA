---
feature_name: aut-277
created: "2026-12-16"
process: bug-fix
branch_name: fix/aut-277
persist_ref: docs/fixes/aut-277
execution_id: "66413468-237b-48ba-8399-65018a7e1e15"
---

# Objetivos — aut-277

## Misión

El test unitario t_aut244_consecutive_evolution_write_single_commit falla al ejecutar cargo test --lib en cualquier rama de trabajo que ya contenga una ficha SddIA/evolution/<uuid>.md en origin/main...HEAD. El test crea el worktree efímero con git worktree add -q <path> HEAD (phase_capsules.rs L3486) y luego compara git diff --name-only origin/main...HEAD -- SddIA/evolution/ (L3538-L3542). Si la r

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
