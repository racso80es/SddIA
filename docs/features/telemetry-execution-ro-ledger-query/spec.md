---

feature_name: telemetry-execution-ro-ledger-query
created: "2026-12-30"
process: feature
branch_name: feat/aut-360-telemetry-execution-ro-ledger-query
persist_ref: docs/features/telemetry-execution-ro-ledger-query
tracker_ref: AUT-360
document_id: PBI-CORE-TELEMETRY-EXECUTION-RO-LEDGER-QUERY
execution_id: "d11f508d-3866-4085-b328-c6beceef0f72"
---
# Spec — AUT-360

## Subcomando `telemetry-execution`

- Flags: `--json` (requerido), `--execution-id` (requerido), `--date YYYY-MM-DD` (opcional).
- Lectura RO bajo `.SddIA/telemetry/executions/` vía `telemetryRoot` en `cumulo.paths.json`.
- Con `--date`: solo ese día; sin `--date`: escaneo determinista de directorios diarios (orden lexicográfico) y de ficheros `.json` cuyo `execution_id` coincide.
- Fail-closed: entrada inválida, fecha inválida, 0 coincidencias, o más de 1 coincidencia → JSON `success: false` y exit ≠ 0.
- Salida exito: metadatos de ledger + `llm_usage` (campos opcionales omitidos como en histórico); sanitización DA-2 (`sanitize_value`, `json_has_absolute_host_paths`).

## F5

Registrar slug en `qa_command_slugs()` y `QA_CLI_FLAG_TABLE` en `capabilities_manifest.rs`.

## P7

`0 B` fuera de `SddIA/tools/sddia-qa/` whitelist; blast radius KA-TOR-01 = binario `sddia-qa`.