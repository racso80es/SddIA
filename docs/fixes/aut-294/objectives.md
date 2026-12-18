---
feature_name: aut-294
created: "2026-12-18"
process: bug-fix
branch_name: fix/aut-294
persist_ref: docs/fixes/aut-294
pbi_ref: AUT-294
execution_id: "c85c67be-76c7-4130-8491-a84d52e387f9"
---

# Objetivos — aut-294

## Misión

Fuga de aislamiento multi-proyecto y split-brain en refine-item por omisión de project_id en tracker_lifecycle_port.rs:173-204 (lectura/mutación antes de tracker_stamp.rs:1103), omisión de project.id en issue_reduced y brechas en linear-tracker-adapter/src/main.rs:178-207,1023-1105,1120-1151 según el SSOT de AUT-294.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
