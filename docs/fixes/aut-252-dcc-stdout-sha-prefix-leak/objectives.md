---
feature_name: aut-252-dcc-stdout-sha-prefix-leak
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-252-dcc-stdout-sha-prefix-leak
persist_ref: docs/fixes/aut-252-dcc-stdout-sha-prefix-leak
pbi_ref: AUT-252
execution_id: "6048956a-59fb-4034-b9d8-8f5e0e5aa493"
---

# Objetivos — aut-252-dcc-stdout-sha-prefix-leak

## Misión

```yaml document_id: PBI-CORE-DCC-STDOUT-SHA-PREFIX-LEAK type: fix process: bug-fix effort_est: S value_class: BLINDAJE priority: high depends_on: [] project_slug: core tracker_column: todo refinement: refined labels: - Pbi - Bug refined: 2026-12-15 refined_by: mayeuta refinement_execution_id: 2658df9e-cb9c-42d6-a8f7-cb6b78a796f2 tracker_ref: AUT-252 ```

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
