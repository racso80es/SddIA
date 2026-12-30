---
index_version: "1.0.0"
entity_family: "tools"
maintained_by_agent: "cumulo"
paths_ref: "SddIA/core/cumulo.paths.json"
directories_key: "tools"
indexed_at: "2026-12-02"
synchronization_note: "Cada fila debe coincidir con la cabecera YAML del archivo fuente indicado; columna Capabilities obligatoria."
---

# Índice de tools (Core SddIA)

Contrato normativo de la familia: `tools-contract.md` (no constituye una tool catalogada en esta tabla).

## Catálogo de definiciones (`{name}.md`)

| Archivo fuente | uuid | name | version | contract | context | Capabilities |
|----------------|------|------|---------|------------|---------|--------------|
| `repo-retention-purger.md` | `e9f12a4f-f6b1-4ad3-af03-634c8cc9707c` | repo-retention-purger | 1.0.0 | tools-contract v1.5.0 | filesystem-ops | `repo_retention_purger` |
| `llm-router.md` | `3836c0da-ef32-419b-9a73-89afed4a93ac` | llm-router | 1.0.0 | tools-contract v1.2.0 | system-operations | `llm_router` |
| `ephemeral-cache-purger.md` | `8929eeea-5e5b-402a-aafa-4a9b429acaec` | ephemeral-cache-purger | 1.0.0 | tools-contract v1.5.0 | filesystem-ops | `ephemeral_cache_purger` |
| `lancedb-memory-adapter.md` | `7a4e91c2-3b5d-4f8a-9c1e-6d2f8b0a4c71` | lancedb-memory-adapter | 1.0.0 | tools-contract v1.5.0 | ecosystem-evolution | `lancedb_memory_adapter`, `capsule-json-io`, `memory:evolution-store`, `memory:pref-vector`, `memory:thought-graph` |
| `gemini-http-infer.md` | `7a8da3ad-4916-4ee3-8407-aa1ecdc7ecba` | gemini-http-infer | 1.1.0 | tools-contract v1.2.0 | system-operations | `gemini_http_infer`, `llm:infer` |
| `telegram-gateway.md` | `a23dda8f-b5d5-4091-a21c-f408159d3a3e` | telegram-gateway | 1.0.0 | tools-contract v1.3.0 | ecosystem-evolution | `telegram_gateway` |
| `event-bus-audit.md` | `31fce110-1622-489c-a816-112849e22adb` | event-bus-audit | 1.2.0 | tools-contract v1.2.0 | quality-assurance | `event_bus_audit` |
| `eda-lab-smoke-may20.md` | `96679492-4f06-4bbc-ae46-00100fb73c94` | eda-lab-smoke-may20 | 1.0.0 | tools-contract v1.2.0 | ecosystem-evolution | `eda_lab_smoke_may20` |
| `iota-immutable-publisher.md` | `7c8be7da-d080-4ad0-b0b0-df43be376e46` | iota-immutable-publisher | 1.0.0 | tools-contract v1.2.0 | system-operations | `iota-publish`, `immutable-anchor`, `capsule-json-io` |
| `markdown-table-editor.md` | `b2c4e6f8-1a3d-4e5b-9c7d-8e1f2a3b4c5d` | markdown-table-editor | 1.0.0 | tools-contract v1.2.0 | ecosystem-evolution | `markdown-table-parse`, `markdown-table-row-upsert`, `markdown-table-row-delete`, `markdown-table-persist`, `capsule-json-io` |
| `io-choke.md` | `a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5e` | io-choke | 1.1.0 | tools-contract v1.3.0 | chaos-engineering | `io-choke`, `chaos-io-stress`, `capsule-json-io` |
| `schema-corruptor.md` | `b2c3d4e5-f6a7-4b8c-9d0e-1f2a3b4c5d6f` | schema-corruptor | 1.1.0 | tools-contract v1.3.0 | chaos-engineering | `schema-corruptor`, `chaos-telemetry-stress`, `capsule-json-io` |
| `sandbox-breacher.md` | `c3d4e5f6-a7b8-4c9d-8e1f-2a3b4c5d6e7f` | sandbox-breacher | 1.1.0 | tools-contract v1.3.0 | chaos-engineering | `sandbox-breacher`, `chaos-sandbox-stress`, `capsule-json-io` |
| `send-telegram-notification.md` | `e4f5a6b7-c8d9-4e0f-a1b2-c3d4e5f6a7b8` | send-telegram-notification | 1.0.0 | tools-contract v1.2.0 | ecosystem-evolution | `send-telegram-notification`, `telegram-send-message`, `capsule-json-io` |
| `github-raw-fetcher.md` | `66daf19f-217a-4874-b417-99e5be2571f3` | github-raw-fetcher | 1.0.0 | tools-contract | system-operations | `github-raw-fetcher`, `asset-fetch`, `capsule-json-io` |
| `sddia-workspace-server.md` | `e8f9a0b1-c2d3-4e4f-a5b6-c7d8e9f0a1b2` | sddia-workspace-server | 1.0.0 | tools-contract v1.6.0 | filesystem-ops | `workspace-mcp-stdio`, `project-resources`, `capsule-adapters` |
| `linear-tracker-adapter.md` | `8f3c2a1b-9d4e-4f5a-b6c7-1234567890ab` | linear-tracker-adapter | 1.1.1 | tools-contract v1.6.0 | tracker-operations | `linear_tracker_adapter`, `capsule-json-io` |
| `sddia-artifacts.md` | `a1b2c3d4-e5f6-4789-a012-3456789abcde` | sddia-artifacts | 1.0.0 | tools-contract v1.6.0 | ecosystem-evolution | `imprenta-materialize`, `capsule-json-io` |
| `sw-cycle-persist.md` | `c4a8f2e1-9b3d-4e7a-8c1f-2d5e6a7b8c9d` | sw-cycle-persist | 1.0.0 | tools-contract v1.6.0 | filesystem-ops | `sw-cycle-persist`, `capsule-json-io` |
| `sddia-audit-kit.md` | `4d096238-fd42-430e-bd98-9d787ca67ed6` | sddia-audit-kit | 1.0.0 | tools-contract v1.6.0 | quality-assurance | `sddia-audit-kit`, `capsule-json-io` |

## Archivos en carpeta no catalogados como tool

Solo `tools-contract.md` (contrato de familia).

## Integridad (última pasada)

- **Sincronización:** una definición `{name}.md` con identidad atómica; reflejada en fila del catálogo.
- **Metadatos:** valores de la tabla (incl. **Capabilities**) copiados desde el YAML al momento de indexación.
