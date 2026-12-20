---
feature_name: evolution-lance-compaction-legacy-migration
created: "2026-12-20"
updated: "2026-12-20"
process: feature
base: main
scope: "Ops satélite evolution.compact_versions + evolution.import_legacy; compactación Lance idempotente; reutilizar import_legacy_evolution_json; JSON origen intacto; evolution_schema cerrado"
branch_name: feat/evolution-lance-compaction-legacy-migration
persist_ref: docs/features/evolution-lance-compaction-legacy-migration
pbi_ref: AUT-304
document_id: PBI-MEM2-06
execution_id: "f6756acd-42d8-4514-b15d-9e875c3f8b21"
refinement_execution_id: "f1eef8ab-606c-42cc-90d9-c7acf1b74fec"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: evolution-lance-m4-compact-import-legacy-relative
tracker_channel: ".SddIA/state/tracker-outbound/AUT-304.jsonl"
---

# Especificación técnica — evolution-lance-compaction-legacy-migration

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM2-06** / canal **AUT-304** (refine `f1eef8ab-…`, verdict `refined`). Baseline DoR: `003a55c3`.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `import_legacy_evolution_json` (`lib.rs` L353–L421) | Lee dir, omite `.tmp`, exige `id`, upsert vía `store_event`; retorna `usize` | **Reutilizar** como única migración (**L-IMPORT**); no inventar `migrate_json_to_lancedb` |
| Test `import_legacy_json_is_idempotent` (L528–L546) | 2ª pasada conserva `row_count == 1` | Oráculo de idempotencia del import |
| `evolution_schema()` (L60–L76) | Columnas cerradas: `id`/`polarity`/`payload`/`operational_metadata`/`embedding`/`embedding_model`/`embedding_dim`/`embedding_norm` | **Sin columnas nuevas** (**L-SCHEMA** / AC-4) |
| `LanceDbEvolutionAdapter` | `open` / `store_event` / `get_event_by_id` / `row_count` / KNN; **0** API de compactación | Añadir `compact_versions` sobre tabla `evolution` (**L-COMPACT**) |
| `lancedb-memory-adapter` `match op` (L401–L415) | Ops evolution/preferences/thought/atoms; **sin** compact/import legado | Añadir `evolution.compact_versions` + `evolution.import_legacy` (**L-SAT**) |
| `resolve_lancedb_path` | `cumulo.paths.json` → `lancedbStore` / fallback `vectorStore`+`lancedb` | Paths relativos de cúmulo (**L-PATH**) |
| Pin `lancedb = "=0.37.1"` | `lancedb_evolution_repo/Cargo.toml` | Compactar con API pública del pin (optimize/compact/prune) |
| `count_uncompacted_versions` (`memory_store_status.rs` L67–L76) | Solo cuenta ficheros bajo `_versions` (RO) | **No** sustituye la op RW (**L-QA-RO**); AC **no** usa ese número (**L-THRESHOLD**) |
| `paths.vectorStore` / `paths.lancedbStore` | Relativos en `cumulo.paths.json` | Convención JSON legado bajo vectorStore (**L-PATH**) |
| Baseline DoR | `003a55c3` | Ancla refine-item |

## 1. Contexto y decisión

Exponer en el **adaptador satélite** la frontera ejecutable de mantenimiento M4 sobre `evolution.lance`: compactar versiones de forma idempotente e importar JSON legado reutilizando el símbolo existente, sin borrar el origen ni ensanchar el schema.

| Vector | Laudo |
|--------|-------|
| Satélite | **L-SAT** — ops en `lancedb-memory-adapter` |
| Compactación | **L-COMPACT** — idempotente (2ª llamada Ok, sin error destructivo) |
| Migración | **L-IMPORT** — solo `import_legacy_evolution_json` |
| JSON origen | **L-JSON-KEEP** — permanece en disco |
| Schema | **L-SCHEMA** — `evolution_schema` cerrado |
| Umbral | **L-THRESHOLD** — AC sin conteo vivo de `_versions` |
| Paths | **L-PATH** — relativas de cúmulo; 0 absolutas host |
| Cápsulas | **L-CAPSULE** — invariante sin número mágico |
| Alcance | **L-SCOPE** — solo `evolution`; átomos fuera |
| Delegación | **L-DELEGATE** — `memory-maintain` (MEM2-02) fuera |
| QA RO | **L-QA-RO** — status no implementa compact |
| Tracker | **L-TRACKER** — AUT-304; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

**Forma de despacho (fijada Dedalo):** dos ops explícitas (no op compuesta), para oráculos independientes y para que **PBI-MEM2-02** delegue sin acoplar compact+import.

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  HOST["host / tool stdin"] --> SAT["lancedb-memory-adapter\nevolution.compact_versions\nevolution.import_legacy"]
  SAT --> PATH["resolve_lancedb_path\n+ resolve_legacy_json_rel"]
  PATH --> REPO["LanceDbEvolutionAdapter\nTABLE evolution"]
  REPO --> COMPACT["compact_versions\nLance optimize/compact pin 0.37.1"]
  REPO --> IMPORT["import_legacy_evolution_json\n(existente)"]
  JSON["JSON legado relativo\nvectorStore/evolution"] -.->|lectura; no borrado| IMPORT
  SCHEMA["evolution_schema cerrado"] -.->|prohibido ensanchar| REPO
  QA["memory-store-status\ncount_uncompacted_versions"] -.->|solo RO; no AC| COMPACT
```

Reglas de capas:

1. **Infra (`lancedb_evolution_repo`):** nueva API `compact_versions` sobre `TABLE_EVOLUTION`; **reutilizar** `import_legacy_evolution_json` sin duplicar lógica; **0** cambios de columnas en `evolution_schema()`.
2. **Satélite (`lancedb-memory-adapter`):** despacho JSON de las dos ops; reutiliza `resolve_lancedb_path`; resuelve dir JSON legado relativo (**L-PATH**).
3. **QA (`sddia-qa` memory-store-status):** permanece RO; **no** se convierte en motor de compactación (**L-QA-RO**).
4. **Prohibido:** `migrate_json_to_lancedb` paralelo; borrar/mover JSON; rutas absolutas en contratos; átomos/`memory_atoms`; `memory-maintain`; ensanchar schema; umbral AC = conteo `_versions`; número mágico de binarios.

## 3. API infra — compactación (**L-COMPACT** / AC-1)

### 3.1 Firma

```text
pub struct EvolutionCompactReport {
  table: "evolution",                 // const TABLE_EVOLUTION
  compacted: bool,                    // true si la pasada completó Ok
  // Campos observacionales opcionales (NO oráculos de AC):
  // p.ej. fragments_removed / versions_pruned — si el pin los expone.
}

impl LanceDbEvolutionAdapter {
  pub fn compact_versions(&self) -> Result<EvolutionCompactReport, MemoryStoreError>;
}
```

### 3.2 Semántica

1. Abrir tabla `TABLE_EVOLUTION` (`"evolution"`) en la conexión existente.
2. Invocar la superficie pública de **mantenimiento de versiones/ficheros** del crate `lancedb = "=0.37.1"` (p. ej. `Table::optimize` con acción de compactación + prune de versiones antiguas, o el equivalente estable del pin). **No** reimplementar borrado manual de `_versions` por FS.
3. Mapear errores Lance → `MemoryStoreError` (mismo `map_lance`).
4. **Idempotencia:** segunda llamada consecutiva debe devolver `Ok(_)`; no panic; no exigir que el conteo de `_versions` baje a un umbral fijo (**L-THRESHOLD**).
5. No mutar filas lógicas (`row_count` estable salvo efectos colaterales documentados del propio optimize; oráculo de datos = ids/payload intactos en tests).

### 3.3 Fuera

- No compactar `user_preferences` / `thought` / `memory_atoms` en este corte.
- No usar `preferences.purge` como sustituto.

## 4. Migración legado (**L-IMPORT** / **L-JSON-KEEP** / AC-2 / AC-3)

### 4.1 Símbolo obligatorio

Única vía: `pub fn import_legacy_evolution_json(src_dir: &Path, adapter: &LanceDbEvolutionAdapter) -> Result<usize, MemoryStoreError>`.

Comportamiento vigente (no alterar salvo bugs bloqueantes ajenos a M4):

- Lee entradas `*.json` del directorio; omite `*.tmp`.
- Exige campo `id`; mapea polarity/payload/metadata/embedding.
- Persiste con `adapter.store_event` (merge por `id`).
- Dir ausente → `Ok(0)`.
- **No borra ni renombra** ficheros fuente (**L-JSON-KEEP**).

### 4.2 Resolución de ruta relativa (**L-PATH**)

| Pieza | Regla |
|-------|-------|
| Root | `repository_path` = raíz del cúmulo (igual que resto de ops) |
| Default `legacy_json_rel` | `{paths.vectorStore}/evolution` con `vectorStore` leído de `cumulo.paths.json` (trim, sin `./` inicial); si falta clave → `.SddIA/vector_store/evolution` |
| Override | Campo opcional `legacy_json_rel` en el request (posix relativo al repo) |
| Rechazo | Si `legacy_json_rel` es absoluta (`Path::is_absolute` o prefijo `/` / drive Windows) → error de validación; **no** llamar al import |
| Resolución | `repo.join(rel.trim_start_matches("./"))` → pasar a `import_legacy_evolution_json` |
| Resultado | JSON de respuesta con `legacy_json_rel` **relativo** y `imported_count`; **0** paths absolutos de host |

Convención de contenido: un JSON por evento (paridad con test `import_legacy_json_is_idempotent`).

## 5. Schema cerrado (**L-SCHEMA** / AC-4)

Columnas canónicas (snapshot):

`id`, `polarity`, `payload`, `operational_metadata`, `embedding`, `embedding_model`, `embedding_dim`, `embedding_norm`.

Invariantes de forja:

- **0** campos nuevos en `evolution_schema()`.
- Tests existentes de mismatch de dim/schema siguen verdes.
- Diff gate: cambios productivos en schema = **bloqueantes**.

## 6. Satélite ops (**L-SAT** / **L-PATH**)

Namespace evolution ampliado en `lancedb-memory-adapter` `fn run`:

| Op | Request (mínimo) | Comportamiento |
|----|------------------|----------------|
| `evolution.compact_versions` | `operation`, `repository_path` | `resolve_lancedb_path` → `LanceDbEvolutionAdapter::open` → `compact_versions` |
| `evolution.import_legacy` | `operation`, `repository_path`, opc. `legacy_json_rel` | Resolver dir relativo §4.2 → `import_legacy_evolution_json` |

Respuestas (forma mínima):

```json
{
  "table": "evolution",
  "operation": "evolution.compact_versions",
  "compacted": true
}
```

```json
{
  "table": "evolution",
  "operation": "evolution.import_legacy",
  "legacy_json_rel": ".SddIA/vector_store/evolution",
  "imported_count": 1,
  "source_retained": true
}
```

Común: reutilizar `with_lancedb_retry` donde ya aplica a escrituras Lance; errores → `emit_v2` fallido como el resto de ops.

Ops existentes (`evolution.get_by_id` / `store` / `ingest_telemetry`, preferences, thought, atoms) **intactas**.

## 7. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | Compacta versiones de `evolution.lance`; 2ª llamada idempotente | Test `--lib` repo: compact×2 → `Ok`; test satélite op | 
| **AC-2** | Migración reutiliza `import_legacy_evolution_json` + path relativo de cúmulo | Test satélite llama el símbolo; assert path relativo; rechazo absolutas |
| **AC-3** | JSON de origen permanece | Tras import, ficheros fuente existen con mismo contenido |
| **AC-4** | No se ensancha `evolution_schema` | Snapshot de campos / diff gate schema |
| **AC-5** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin número mágico de binarios | `verify-compiled-capsules --json` post-seal |

### 7.1 Invariantes de cierre

- **Cápsulas (`KA-TOR-01`):** invariante igualdad; prohibido fijar conteo numérico de binarios (**L-CAPSULE**).
- **`execution.md`:** no citar literales prohibidos/descartados de `clarify.md` (`apto_coherence`).
- **`validacion.md`:** `checks` como mapa plano `AC-n: APTO` (`AC-1`…`AC-5`).
- **DA-2:** 0 rutas absolutas host en artefactos sellados; 0 secretos; 0 ficheros nuevos bajo `docs/todos/` ni `.SddIA/` en índice git.
- **ecryptfs:** nombres de fichero/fixtures en tests con `file_name.len() <= 128` B.

## 8. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/infrastructure/adapters/lancedb_evolution_repo/src/lib.rs` | `compact_versions` + report; tests compact×2 + schema snapshot; **sin** cambiar columnas de `evolution_schema` |
| `SddIA/infrastructure/adapters/lancedb_evolution_repo/Cargo.toml` | Pin `lancedb = "=0.37.1"` intacto (salvo necesidad documentada del API público) |
| `SddIA/infrastructure/adapters/lancedb-evolution-repo.md` | Documentar API compact + import cableado satélite |
| `SddIA/tools/lancedb-memory-adapter/src/main.rs` | Ops `evolution.compact_versions` / `evolution.import_legacy` + resolución path |
| `SddIA/tools/lancedb-memory-adapter.md` | Genoma/provides si aplica; resello |
| `docs/features/evolution-lance-compaction-legacy-migration/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación |

**Fuera de touchpoints:** `lancedb_atoms_repo` / átomos; `memory-maintain` / MEM2-02; selector MEM-02; schemas MEM-03; poda MEM-04; cambiar semántica de `count_uncompacted_versions`; `docs/todos/`; borrar JSON legado; rutas absolutas host.

## 9. Fuera de alcance

- Átomos / `MemoryAtom` / tabla `memory_atoms` (MEM2-01).
- `memory-maintain` y orquestación (MEM2-02) — solo deja ops invocables.
- Selector proveedor / schemas `memory.*` / poda / `memory-store-status` como writer (MEM-02…05).
- Inventar `migrate_json_to_lancedb` o borrar JSON post-migración.
- Ensanchar `evolution_schema`.
- Compactar tablas distintas de `evolution`.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM2-06, O1–O5, AC-1…5) |
| Semilla | **PBI-MEM2-06** / refine `f1eef8ab-606c-42cc-90d9-c7acf1b74fec` |
| Tracker | **AUT-304** → `.SddIA/state/tracker-outbound/AUT-304.jsonl` |
| Hermano aislamiento | `docs/features/cognitive-memory-atom-contracts/` (**L-M4** allá) |
| Sucesor | **PBI-MEM2-02** (`memory-maintain` delegará aquí) |
