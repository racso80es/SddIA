---
feature_name: aut-166-tekton-headless-shell-resume
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-166-tekton-headless-shell-resume
persist_ref: /home/racso/Proyectos/SddIA/docs/fixes/aut-166-tekton-headless-shell-resume
execution_id: "9bab89de-fa30-47d4-89c7-9958907d9ce1"
---

# Objetivos — aut-166-tekton-headless-shell-resume

## Misión

```yaml document_id: PBI-CORE-TEKTON-HEADLESS-SHELL-RESUME title: '[FIX] Resume de entrega salta Ejecución por forge_already_present aunque Tekton headless no pudo ejecutar oráculos (Shell Rejected)' format: markdown version: 1.0.0 created: 2026-12-03 related: - SddIA/engine/execute-process/src/engine/executor.rs - SddIA/engine/execute-process/src/engine/lifecycle_phase_action.rs - SddIA/tools/sdd

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
