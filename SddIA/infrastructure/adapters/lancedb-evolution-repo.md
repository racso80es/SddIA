---
id: lancedb-evolution-repo
uuid: "ab9bef02-c2c1-426b-a2b2-ca1cc170f21c"
type: infrastructure-adapter
version: "1.2.0"
status: active
crate_name: sddia-infrastructure-lancedb-evolution
impl_dir: lancedb_evolution_repo
contract: "adapters-contract v1.0.0"
port: "EvolutionStore"
context: ecosystem-evolution
---

# Adaptador: lancedb-evolution-repo

Implementación host del puerto `EvolutionStore` (`SddIA/core/memory/`) sobre LanceDB nativo.

## Estado

**Active.** Tabla `evolution` en URI `{paths.vectorStore}/lancedb/`. Upsert idempotente por `id`. Lectura por id y KNN. Sin JSON como SSOT. Target `wasm32-wasip1` no soportado. Compilación exige `protoc`.

## Mantenimiento M4

| API | Rol |
|-----|-----|
| `LanceDbEvolutionAdapter::compact_versions` | Compact + prune de versiones vía `Table::optimize` (pin `lancedb = 0.37.1`); idempotente |
| `import_legacy_evolution_json` | Import explícito de JSON legado; si `get_event_by_id(id)` ya existe, no llama `store_event`. Devuelve `LegacyImportReport { imported_count, skipped_count }`. No borra origen |
| Satélite | Ops `evolution.compact_versions` / `evolution.import_legacy` en `lancedb-memory-adapter` |

`evolution_schema` permanece cerrado (sin columnas nuevas).

## Delivery

| Campo | Valor |
|-------|-------|
| Crate | `sddia-infrastructure-lancedb-evolution` |
| Directorio | `SddIA/infrastructure/adapters/lancedb_evolution_repo/` |
| Substrato | Host nativo (no WASI) |
| Importador legado | `import_legacy_evolution_json` (explícito, no automático; skip por `id`) |
