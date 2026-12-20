---
feature_name: qa-memory-query-maintain
created: "2026-12-20"
updated: "2026-12-20"
process: feature
purpose: Registro de implementación — Canal 1 memory-query + memory-maintain vía DI (AUT-306 / PBI-MEM2-02)
branch_name: feat/qa-memory-query-maintain
persist_ref: docs/features/qa-memory-query-maintain
tracker_ref: AUT-306
document_id: PBI-MEM2-02
execution_id: "8f09d2be-8fe6-407f-9019-f7619ad54a4f"
agent: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
---

# Implementación — qa-memory-query-maintain (`AUT-306`)

## Resumen

Primitivas Canal 1 `sddia-qa memory-query --json` y `sddia-qa memory-maintain --json`: frontera delgada con resolución `resolve_memory_tool_id(CAP_EVOLUTION_STORE)` + `invoke_tool_capsule_json` hacia ops satélite (`atoms.query`; `evolution.compact_versions` / `evolution.import_legacy`). Sin deps `lancedb`/`arrow`/`tokio` en QA; `memory-store-status` intacto.

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/memory_query.rs` | `run`, `build_atoms_query_envelope`; validate budget+trust_tier; resolve+invoke `atoms.query`; emit DA-2; vacunas AC-1/3/4/5 |
| `SddIA/tools/sddia-qa/src/memory_maintain.rs` | `run`, `normalize_actions`; invoke compact/import (no stop-on-error); rechazo `legacy_json_rel` absoluto; emit DA-2; vacunas AC-2/3/4/5 |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod memory_query;` + `pub mod memory_maintain;` |
| `SddIA/tools/sddia-qa/src/main.rs` | `usage()` + `match` ambos slugs |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | slugs; `qa_io_contracts_ssot`; `F_MEMORY_IO` (`--json` + `--request-file`); filas `QA_CLI_FLAG_TABLE` |
| `SddIA/tools/sddia-qa/Cargo.toml` | **Sin** cambio de deps store (AC-3) |

## Contratos JSON

| Slug | `output_schema.$id` |
|------|---------------------|
| `memory-query` | `sddia.qa.memory-query.output/1.0.0` |
| `memory-maintain` | `sddia.qa.memory-maintain.output/1.0.0` |

Envelope query: `operation=atoms.query`, `repository_path="."`. Maintain: una invoke por action; `success` global iff todas OK.

## Vacunas `--lib`

- `memory_query`: envelope, `--json` obligatorio, trust_tier, Cargo sin store, SSOT slug, DA-2, request-file absoluto, sin import lancedb
- `memory_maintain`: default/dedupe actions, action desconocida, legacy absoluto, envelopes ops, Cargo/SSOT/DA-2
- `aut272_cli_flags_parity_with_slugs` (paridad F5)

## Fuera de alcance (respetado)

Reimplementar MEM2-01/06 en QA; deps store; mutar `memory-store-status`; selector genómico MEM-02; schemas/poda MEM-03/04; writes `docs/todos/`.
