---
feature_name: telemetry-execution-ro-ledger-query
created: "2026-12-30"
process: feature
branch_name: feat/aut-360-telemetry-execution-ro-ledger-query
persist_ref: docs/features/telemetry-execution-ro-ledger-query
tracker_ref: AUT-360
execution_id: d11f508d-3866-4085-b328-c6beceef0f72
agent: tekton
---

# Implementación — AUT-360

| Ruta | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/telemetry_execution.rs` | Nuevo módulo RO: resolución ledger, proyección JSON, tests `aut360_*` |
| `SddIA/tools/sddia-qa/src/main.rs` | Dispatcher `telemetry-execution` + usage |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod telemetry_execution` |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | Slug F5 + `F_TELEMETRY_EXECUTION` + aserción flags |

Resolución: coincidencia por campo `execution_id` en JSON (incluye ficheros sufijo `{id}-{process}.json`). Ambigüedad fail-closed.