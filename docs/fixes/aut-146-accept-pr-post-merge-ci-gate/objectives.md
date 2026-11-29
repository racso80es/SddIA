---
feature_name: aut-146-accept-pr-post-merge-ci-gate
created: "2026-11-29"
process: bug-fix
branch_name: fix/aut-146-accept-pr-post-merge-ci-gate
persist_ref: /home/racso/Proyectos/SddIA/docs/fixes/aut-146-accept-pr-post-merge-ci-gate
pbi_ref: AUT-146
execution_id: "ad56a8ea-d7f4-46b6-a6aa-0ec6c3f0a605"
---

# Objetivos — aut-146-accept-pr-post-merge-ci-gate

## Misión

AUT-146: accept-pr Fusión Soberana dispara post-merge (accept-pr anidado); ReviewCiGreen con ci_green=true fijo sin checks remotos. AC1-7: SKIP_HOOKS en merge, idempotencia merged, gate CI remoto fail-closed, tests, entity-manager contratos.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
