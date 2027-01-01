---
feature_name: aut-379
created: "2027-01-01"
process: bug-fix
branch_name: fix/aut-379
persist_ref: docs/fixes/aut-379
pbi_ref: AUT-379
execution_id: "2a98a4f8-9cbf-493a-8b73-6522eefddb4e"
---

# Objetivos — aut-379

## Misión

[FIX] sddia-aduana: desglose determinista de llm_usage por (phase, provider, model) sin sobrescritura y soporte result.usage de antigravity

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| CC-1 | Ejecuciones multifase con proveedores/modelos distintos persisten el desglose determinista por `(phase, provider, model)` en el campo aditivo opcional de `LlmUs | open |
| CC-2 | `llm_usage.provider` y `llm_usage.model` conservan el par exacto en ejecuciones homogéneas y se omiten (`None`) cuando concurren múltiples pares `(provider, mod | open |
| CC-3 | `SddIA/engine/sddia-telemetry-rollup/src/engine/llm_coverage.rs` (`L100`) agrega `by_provider_model` desde el nuevo desglose, con fallback retrocompatible al pa | open |
| CC-4 | El extractor normaliza `data.usage`, `result.data.usage` y `result.usage` (formato `antigravity-cli-executor`) con `provider` y métricas exactas, en `SddIA/engi | open |
| CC-5 | Tests `--lib` deterministas en verde (`< 1 ms`) cubriendo agregación multifase heterogénea, omisión del par plano ante heterogeneidad, conservación ante homogen | open |
| CC-6 | Fuera de alcance: `usage` en `refine-item` (`AUT-377`). Ancla `baseline_sha` `624c57b7`. Talla `M` con diseño en 2 tiempos (`stop_after: ["design"]`, Dédalo `Al | open |
