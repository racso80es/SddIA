---
feature_name: aut-237
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-237
persist_ref: docs/fixes/aut-237
execution_id: "f0179f11-dad3-4104-a71a-50fc6b543ded"
---

# Objetivos — aut-237

## Misión

validate_process_inputs exige bug_summary en reanudaciones bug-fix (resume:true) aunque el workspace ya tenga phase_reports; debe omitirse solo con workspace inicializado y mantenerse obligatorio en arranques nuevos (executor/resolver).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
