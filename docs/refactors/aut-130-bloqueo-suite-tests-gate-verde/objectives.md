---
feature_name: aut-130-bloqueo-suite-tests-gate-verde
created: "2026-11-29"
process: refactorization
branch_name: refactor/aut-130-bloqueo-suite-tests-gate-verde
persist_ref: docs/refactors/aut-130-bloqueo-suite-tests-gate-verde
pbi_ref: AUT-130
execution_id: "a40e6147-f3df-4b27-81f5-b0200f497462"
---

# Objetivos — aut-130-bloqueo-suite-tests-gate-verde

## Misión

Gate local estricto: ejecutar la suite canónica de validación antes de push/gh pr create en delivery-close-cycle (F-DCC-PR-BEFORE-SUITE-GREEN).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
