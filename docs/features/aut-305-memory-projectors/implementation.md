---
feature_name: aut-305-memory-projectors
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/aut-305-memory-projectors
persist_ref: docs/features/aut-305-memory-projectors
pbi_ref: AUT-305
document_id: PBI-MEM2-03
execution_id: "dee3b5b7-5dab-4f65-afb4-5c33df003cff"
agent: tekton
phase: ide-implementation
status: ready-for-resume
---

# Implementación — aut-305-memory-projectors

## Entregables

| Área | Artefacto |
|------|-----------|
| Dominio SE | `SddIA/library/codexes/codex-software-engineering/crates/sw-memory-projector` — `project_software_engineering_atoms`, literales `DOMAIN_SE` / `NS_SE` |
| Nativo | `SddIA/engine/execute-process/src/engine/memory_atom_project.rs` — episodic, co-activación, `relative_lancedb_store_key`, VMI relativa |
| Hook | `residual_runner.rs` / `executor.rs` — `memory_atom_projection` fail-soft post-terminal |
| Workspace | `SddIA/Cargo.toml` miembro `sw-memory-projector`; `execute-process/Cargo.toml` dep (sin LanceDB) |

## Puente productivo

`CapsuleCognitiveMemoryPort` delega en `lancedb-memory-adapter` vía `invoke_tool_capsule_json`:

- Operación: `atoms.upsert`
- Envelope: `{"request":{"operation":"atoms.upsert","repository_path":".","atom":<MemoryAtom>}}`
- Tool id: `resolve_memory_tool_id(repo, memory:evolution-store)` (mismo satélite que evolución)

## Contraste VMI (AC-5)

| Flujo | Campo store | Forma |
|-------|-------------|--------|
| `memory_evolution_ingest_core::publish_vector_memory_indexed` | `store_path` | absoluto (`lancedb_uri`) — fuera de alcance |
| `memory_atom_project::publish_vector_memory_indexed_relative` | `store_key` | relativa de cúmulo |

## Aislamiento

`0` cambios en `sddia-core`, `sddia-io`, `lancedb-memory-adapter`, `sddia-telemetry-rollup` (solo consumo de traits/types existentes).