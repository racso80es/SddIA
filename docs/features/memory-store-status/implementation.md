---
feature_name: memory-store-status
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Registro de implementación — sddia-qa memory-store-status RO M5 (AUT-302 / PBI-MEM-05)
branch_name: feat/memory-store-status
persist_ref: docs/features/memory-store-status
tracker_ref: AUT-302
document_id: PBI-MEM-05
execution_id: "4dc13535-b4ee-429c-aebf-a6d2d05aa26d"
agent: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
---

# Implementación — memory-store-status (`AUT-302`)

## Resumen

Primitiva Canal 1 `sddia-qa memory-store-status --json`: reporte RO M5 del memory store vía metadatos FS + resolución DI del tool id (`probe: filesystem_metadata`), sin linkear `lancedb`/`arrow`/`tokio` en QA ni ensanchar `CognitiveMemoryPort`.

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/memory_store_status.rs` | `run`, `collect_report`, `resolve_lancedb_store_dir`; sondeo tablas `*.lance`; empty-safe; gate DA-2; vacunas TempDir AC-1…4 |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod memory_store_status;` |
| `SddIA/tools/sddia-qa/src/main.rs` | `usage()` + `match` `"memory-store-status"` |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | slug en `qa_command_slugs`; `qa_io_contracts_ssot` → `sddia.qa.memory-store-status.output/1.0.0`; `QA_CLI_FLAG_TABLE` `F_JSON` |
| `SddIA/tools/sddia-qa/Cargo.toml` | **Sin** deps store (AC-2) |

## Contrato JSON

`schema_version` `1.0.0`, `output_schema.$id` `sddia.qa.memory-store-status.output/1.0.0`, `success`, `active_provider`, `store.{present,store_rel,probe}`, `tables[]` (`name`, `table_rel`, `uncompacted_versions`, `logical_bytes`, `embedding_model`, `embedding_dim`, `ann_indices`), `aggregate.*`.

## Vacunas `--lib`

- `absent_store_is_success_with_empty_tables`
- `scans_lance_table_metadata`
- `cargo_toml_has_no_store_deps`
- `io_contract_ssot_nonempty`
- `serialized_report_has_no_absolute_host_paths`

## Fuera de alcance (respetado)

Mutar/compactar store; selector proveedor (MEM-02); schemas `memory.*` (MEM-03); poda (MEM-04); deps Lance en QA; M5 en trait kernel; `docs/todos/`; `capability-bindings.md` default.
