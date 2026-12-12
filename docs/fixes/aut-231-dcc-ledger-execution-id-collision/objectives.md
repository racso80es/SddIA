---
feature_name: aut-231-dcc-ledger-execution-id-collision
created: "2026-12-12"
process: bug-fix
branch_name: fix/aut-231-dcc-ledger-execution-id-collision
persist_ref: docs/fixes/aut-231-dcc-ledger-execution-id-collision
execution_id: "27db5be4-30cb-4cc3-be96-0bb50216cc87"
---

# Objetivos — aut-231-dcc-ledger-execution-id-collision

## Misión

[FIX] delivery-close-cycle/ledger: evitar colisión de {execution_id}.json con proceso padre vía execution_id fresco y salvaguarda por proceso

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
