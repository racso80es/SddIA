---
feature_name: aut-178-pre-push-docs-only-reseal-deadlock
created: "2026-12-05"
process: bug-fix
branch_name: fix/aut-178-pre-push-docs-only-reseal-deadlock
persist_ref: /home/racso/Proyectos/SddIA/docs/fixes/aut-178-pre-push-docs-only-reseal-deadlock
execution_id: "98ab5508-1911-4c9f-b4fa-11279f0b797b"
---

# Objetivos — aut-178-pre-push-docs-only-reseal-deadlock

## Misión

[Bug · Motor/Hooks] Doble deadlock en pre-push (qa_profile docs-only sin verdict.json y reseal-diff-validacion no-atómico)

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
