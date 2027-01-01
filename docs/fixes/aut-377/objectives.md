---
feature_name: aut-377
created: "2027-01-01"
process: bug-fix
branch_name: fix/aut-377
persist_ref: docs/fixes/aut-377
pbi_ref: AUT-377
execution_id: "7c350657-84ce-4c33-809f-31d17e0c85b9"
---

# Objetivos — aut-377

## Misión

AUT-377: Propagar runtime_response (data.usage/result.usage) en refine_item/run.rs hacia build_peaje_execution_telemetry para evitar llm_usage.source=unavailable en refine-item y añadir tests unitarios --lib.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| AC-1 | execution_report.phases de refine-item incluyen runtime_response de Mayeuta; ledger y peaje registran llm_usage.source=provider_reported con tokens reales cuand | open |
| AC-2 | Tests --lib aut377_ cubren data.usage, result.usage, fallback unavailable sin usage y longitud de nombre de fichero de telemetria <= 128 bytes. | open |
