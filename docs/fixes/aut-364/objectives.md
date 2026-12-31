---

feature_name: aut-364
created: "2026-12-31"
process: bug-fix
branch_name: fix/aut-364
persist_ref: docs/fixes/aut-364
pbi_ref: AUT-364
execution_id: "4cc80df1-7f3f-49a8-ad30-4cb0db11e265"
---
# Objetivos — aut-364

## Misión

Telemetría de ejecución: tokens provider_reported en ledger sin par llm_usage.provider/model; by_provider_model vacío en rollup (llm_coverage exige ambos no vacíos). AUT-346 L-SEAL: peaje provider_usage_from_state solo mergea /data/usage; prohibido copiar resolved_model/llm_provider desde fase. Causa verificada: usage de fase sin sello; fix en cadena wrapper seal_verified_llm_attrs → usage → peaje

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
