---
feature_name: evolution-lance-compaction-legacy-migration
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/evolution-lance-compaction-legacy-migration
persist_ref: docs/features/evolution-lance-compaction-legacy-migration
pbi_ref: AUT-304
document_id: PBI-MEM2-06
execution_id: "f6756acd-42d8-4514-b15d-9e875c3f8b21"
agent: tekton
phase: ide-implementation
status: implemented
---

# Implementación — evolution-lance-compaction-legacy-migration (AUT-304)

## Touchpoints

| Área | Cambio |
|------|--------|
| `SddIA/infrastructure/adapters/lancedb_evolution_repo/src/lib.rs` | `EvolutionCompactReport`, `compact_versions` (Lance `OptimizeAction::Compact` + `Prune`); tests idempotencia y schema canónico |
| `SddIA/infrastructure/adapters/lancedb-evolution-repo.md` | Documentación API M4 |
| `SddIA/tools/lancedb-memory-adapter/src/main.rs` | Ops `evolution.compact_versions`, `evolution.import_legacy`, `resolve_legacy_json_rel`, rechazo paths absolutas |
| `SddIA/tools/lancedb-memory-adapter.md` | Ops evolution M4 en genoma |

## Exclusiones verificadas

- Cero cambios en `SddIA/sddia-core/` y `SddIA/sddia-io/`.
- `import_legacy_evolution_json` reutilizado sin borrar JSON origen.
- `evolution_schema` sin columnas nuevas.
- Sin umbral AC ligado a conteo vivo de `_versions`.

## Build y sellado

Pendiente de cierre en `execution.md`: release selectivo `-p lancedb-memory-adapter`, `seal-capsules`, KA-TOR-01, suite DCC.