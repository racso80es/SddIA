---
feature_name: aut-297
created: "2026-12-19"
process: bug-fix
branch_name: fix/aut-297
persist_ref: docs/fixes/aut-297
pbi_ref: AUT-297
execution_id: "25f81647-be6d-4295-b9fe-09001e087ade"
---

# Objetivos — aut-297

## Misión

F3 pr-ci-status devuelve remote_pr_unresolvable en pr_ci_status.rs:129-138 afectando a accept_pr_remote_ci.rs:17-63,79-86 (bloquea cierre autónomo de PR vía F3 y mantiene bypass temporal gh pr view DA-6). Sanear sin tocar sddia-io ni sddia-core y preservando gate-no-env-bypass en ok:true 0/357.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
