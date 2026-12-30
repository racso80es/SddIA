---
feature_name: telemetry-execution-ro-ledger-query
created: "2026-12-30"
process: feature
branch_name: feat/aut-360-telemetry-execution-ro-ledger-query
persist_ref: docs/features/telemetry-execution-ro-ledger-query
pbi_ref: AUT-360
execution_id: "d11f508d-3866-4085-b328-c6beceef0f72"
---

# Objetivos — telemetry-execution-ro-ledger-query

## Misión

Subcomando RO telemetry-execution en sddia-qa: --json, --execution-id, --date opcional; resolución ledger .SddIA/telemetry/executions/; salida JSON sanitizada DA-2 con llm_usage; registro F5; tests --lib; P7 cero engorde.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
