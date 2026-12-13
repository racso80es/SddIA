---

feature_name: aut-244
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-244
persist_ref: docs/fixes/aut-244
execution_id: "42a99145-74a6-452f-a2e6-7bb201acaafa"
---
# Objetivos — aut-244

## Misión

Cuando una ejecución de `delivery-close-cycle` falla en una fase posterior a `Materializar evolution` (por ejemplo en `Sello diff validacion` o `Gate pre-PR QA`) y se reintenta DCC sobre la misma rama, la fase `Materializar evolution` genera y commitea un segundo registro duplicado en `SddIA/evolution/<nuevo-uuid>.md` y una nueva fila en `SddIA/evolution/Evolution_log.md`, acumulando commits redun

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
