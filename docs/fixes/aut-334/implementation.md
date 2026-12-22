---
feature_name: aut-334
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-334
persist_ref: docs/fixes/aut-334
tracker_ref: AUT-334
pbi_ref: AUT-334
execution_id: "296e2919-446f-40db-87a3-de4274f4a991"
agent: tekton
---

# Implementation — AUT-334

## Cambios

| Área | Detalle |
|------|---------|
| Import evolution | `import_legacy_evolution_json` consulta `get_event_by_id`; si el `id` ya está indexado, no llama `store_event`. Devuelve `LegacyImportReport { imported_count, skipped_count }`. JSON origen retenido. |
| Compact atoms/thought | `LanceDbAtomsAdapter::compact_versions` y `LanceDbThoughtRepo::compact_versions` con `OptimizeAction::Compact` + `Prune` pin `lancedb = 0.37.1`, misma superficie que evolution. |
| Satélite | `evolution.compact_versions` lee `table` (`evolution` \| `memory_atoms` \| `thought_graph_collection` \| `all`). Omitido → `evolution`. `all` compacta las tres. Tabla desconocida → error. Import expone `imported_count` y `skipped_count`. Nombre de op conservado. |
| Maintain Canal 1 | `actions` omitido → sólo `compact_versions`. `table` omitido → `all`; inválido fail-closed sin invoke. Envelope compact copia `table`. Si ambas actions, orden `import_legacy` luego `compact_versions`. |
| Vacunas | `aut334_*` en evolution, atoms, thought, satélite y `sddia-qa`. Helper preexistente `thought_store_and_search_roundtrip` recibió `#[test]` para compilar el binario de test bajo `-D warnings`. |
| Genoma | Contrato documentado en `lancedb-memory-adapter.md` y los tres `lancedb-*-repo.md`. Testigos release resellados vía `execute-process --seal-capsules` (`lancedb-memory-adapter`, `sddia-qa`). |

## Fuera de alcance (respetado)

`user_preferences`; schemas Lance cerrados; JSON legado retenido; QA sin `lancedb`/`arrow`/`tokio`; `memory-store-status` RO; cero `docs/todos/`; `_agent_handoff.md` no reescrito; store vivo no compactado como gate.

## Oráculos

Ver `oracle-red.log` (Ola 0) y `oracle-green.log` (vacunas, rebuild release, KA-TOR-01, suite DCC).
