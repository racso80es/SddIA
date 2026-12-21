---

feature_name: aut-313
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-313
persist_ref: docs/fixes/aut-313
pbi_ref: AUT-313
execution_id: "7890f57e-c3aa-46b6-bae4-61506b4e44ce"
---
# Objetivos — aut-313

## Misión

check_open_acs::non_blocking_findings en sw-cycle-persist/src/ops/check_open_acs.rs:36 compara id == &c.id por igualdad exacta frente a entradas en prosa de PPR en non_blocking_findings, causando deadlock PPR-DCC; emparejar prefijo/token del check ID de forma estricta (sin falsos positivos por subcadena p. ej. AC-1 vs AC-10)

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
