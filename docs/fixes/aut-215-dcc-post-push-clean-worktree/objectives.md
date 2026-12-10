---
feature_name: aut-215-dcc-post-push-clean-worktree
created: "2026-12-10"
process: bug-fix
branch_name: fix/aut-215-dcc-post-push-clean-worktree
persist_ref: docs/fixes/aut-215-dcc-post-push-clean-worktree
execution_id: "6cbbf89e-1182-43ef-a492-9377cb8450bb"
---

# Objetivos — aut-215-dcc-post-push-clean-worktree

## Misión

```yaml document_id: PBI-CORE-DCC-POST-PUSH-CLEAN-WORKTREE type: fix process: bug-fix project_slug: core tracker_column: todo priority: medium effort_est: S value_class: HIGIENE refinement: refined depends_on: [] related: - AUT-188 - AUT-203 - AUT-204 refined: 2026-12-10 refined_by: mayeuta refinement_execution_id: dfe4a7ce-cbf9-4e90-9bb6-50e226181cbf tracker_ref: AUT-215 ```

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
