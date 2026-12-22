---
feature_name: aut-334
created: "2026-12-22"
process: bug-fix
phase: design
branch_name: fix/aut-334
persist_ref: docs/fixes/aut-334
pbi_ref: AUT-334
tracker_ref: AUT-334
execution_id: "296e2919-446f-40db-87a3-de4274f4a991"
priority: high
effort_est: M
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-302
  - AUT-304
  - AUT-306
impacts_doc: true
---

# Spec — AUT-334: maintain selectivo, import idempotente por id y compactación multi-tabla

Entrada: `objectives.md` (misión inyectada) + semilla de runtime. PersistKind::Fix → `docs/fixes/aut-334`.
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cruza Canal 1 (`memory-maintain`), el satélite `lancedb-memory-adapter` y tres crates de infraestructura Lance.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión, rama `fix/aut-334`, `execution_id`. |
| Cuerpo Linear AUT-334 | Canal `.SddIA/state/tracker-outbound/AUT-334.jsonl` sólo registra operaciones refine/lifecycle; el texto del issue no está materializado vía MCP. ACs anclados a misión + árbol. |
| `memory_maintain.rs` | OK — `normalize_actions` sin `actions` devuelve `[compact_versions, import_legacy]`; `build_action_envelope` no copia `table`; test `ac2a_normalize_actions_default` congela el fallback. |
| `lancedb-memory-adapter` `evolution_compact_versions` | OK — firma `(_req: &Value)`; ignora request; abre sólo `LanceDbEvolutionAdapter`; respuesta `table: "evolution"`. `run` no despacha compact de `memory_atoms` ni `thought_graph_collection`. |
| `import_legacy_evolution_json` | OK — lee cada `*.json` y llama `adapter.store_event` siempre; `imported_count` cuenta ficheros procesados, no ids nuevos. |
| `LanceDbEvolutionAdapter::upsert` / `store_event` | OK — `merge_insert` por `id` evita duplicar filas; cada escritura sigue creando versión Lance. |
| Test `import_legacy_json_is_idempotent` | OK — afirma `row_count == 1` tras dos pasadas; no afirma skip de escritura ni estabilidad de `_versions`. |
| `evolution.ingest_telemetry` | OK — patrón vigente de skip: `get_event_by_id` → `skipped: already_indexed`. |
| `LanceDbAtomsAdapter` / `LanceDbThoughtRepo` | OK — tablas `memory_atoms` y `thought_graph_collection`; **0** API `compact_versions`. |
| Pin Lance | OK — `lancedb = "=0.37.1"` en los tres crates infra; compact de evolution ya usa `OptimizeAction::Compact` + `Prune`. |
| Store vivo `.SddIA/vector_store/lancedb/` | OK — dirs `evolution.lance`, `memory_atoms.lance`, `thought_graph_collection.lance`. `evolution.lance/_versions/latest_version_hint.json` → `{"version":2843}`. JSON legado retenido bajo `.SddIA/vector_store/evolution/` (`stim-*.json`). Cifra de misión 904 vers. / 48.43 MB = síntoma histórico; el hint vivo documenta que la inflación continúa. |
| Specs AUT-304 / AUT-306 | OK — MEM2-06 fijó compact/import sólo `evolution`; MEM2-02 fijó default ambas actions y ops `evolution.*`. Este fix corrige el contrato de maintain, no reabre esos PBI enteros. |
| `sddia-qa/Cargo.toml` | OK — sin `lancedb` / `arrow` / `tokio`. |
| MCP `git_status` | `?? docs/fixes/aut-334/` |
| `cargo` / `rg` / `sddia-qa` en Diseño | Cerbero MCP: `run_check` no resuelve `sddia-qa` en PATH; `cargo` no se invoca. Oráculos de compilación quedan a Tekton en host autorizado. |

## Problema

El mantenimiento Canal 1 y el satélite dejan el store Lance creciendo en versiones:

1. **Fallback a `import_legacy`.** `sddia-qa memory-maintain --json` sin `actions` ejecuta compact **y** reimporta todo el JSON legado. El default debería compactar.
2. **`table` no se propaga.** El request de maintain y el envelope `evolution.compact_versions` omiten `table`. El satélite ignora `_req` y sólo compacta `evolution`.
3. **No hay compact selectivo.** Falta `compact_versions()` por tabla (`evolution` \| `memory_atoms` \| `thought_graph_collection` \| `all`) con despacho en `lancedb-memory-adapter`. Atoms y thought no exponen la API.
4. **Import no es idempotente por `id`.** Cada JSON con `id` ya presente vuelve a `store_event`/`merge_insert` y genera una versión nueva. El test actual sólo mira `row_count`.

Cadena causal observada:

```text
memory-maintain sin actions
  → [compact_versions, import_legacy]
  → envelope compact sin table; satélite compacta sólo evolution
  → import reescribe cada stim-*.json vía merge_insert
  → una versión Lance por fichero; compact queda anulado
  → evolution.lance acumula versiones (hint vivo: 2843; misión: 904 / 48.43 MB)
```

Impacto: `evolution.lance` inflado; `memory_atoms` / `thought_graph_collection` sin vía de compactación Canal 1; un maintain «por defecto» reimporta legado en cada corrida.

## Reproducción (locked)

1. `fs_read` `SddIA/tools/sddia-qa/src/memory_maintain.rs` → default `[compact_versions, import_legacy]`; envelope compact sin `table`.
2. `fs_read` `SddIA/tools/lancedb-memory-adapter/src/main.rs` → `evolution_compact_versions(..., _req)` y match sólo `evolution.compact_versions`.
3. `fs_read` `SddIA/infrastructure/adapters/lancedb_evolution_repo/src/lib.rs` → `import_legacy_evolution_json` llama `store_event` sin `get_event_by_id`.
4. `fs_read` crates atoms/thought → ausencia de `fn compact_versions`.
5. `fs_read` `.SddIA/vector_store/lancedb/evolution.lance/_versions/latest_version_hint.json` → versión viva ≫ 1.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Default maintain | AUT-306: `actions` omitido = ambas ops |
| Envelope | `build_action_envelope` sólo `operation` + `repository_path` (+ `legacy_json_rel` en import) |
| Satélite compact | `_req` ignorado; adaptador evolution único |
| Import | Idempotencia de filas por merge; no skip por `id` |
| Versiones | Cada `merge_insert` es un commit Lance |
| Compact atoms/thought | API inexistente |

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | `actions` omitido → `["compact_versions"]`. `import_legacy` sólo si el request lo pide. |
| **D2** | Campo request `table` ∈ `{evolution, memory_atoms, thought_graph_collection, all}`. Omitido en maintain → `all`. Inválido → fail-closed sin invoke. Maintain **siempre** copia `table` al envelope compact. |
| **D3** | Satélite: `evolution.compact_versions` **lee** `table`. Omitido en la op satélite → `evolution` (compat AUT-304). `all` compacta las tres tablas en orden `evolution`, `memory_atoms`, `thought_graph_collection`. Tabla desconocida → error. |
| **D4** | Conservar el nombre de op `evolution.compact_versions` (QA y callers AUT-304/306). El despacho por `table` vive en el satélite; no inventar ops `atoms.compact_versions` / `thought.compact_versions` en este fix. |
| **D5** | Añadir `compact_versions` en `LanceDbAtomsAdapter` y `LanceDbThoughtRepo` con la misma superficie pública pin `0.37.1` que evolution (`OptimizeAction::Compact` + `Prune` `older_than` 0 días, `delete_unverified: true`). Idempotente. No borrar `_versions` a mano por FS. |
| **D6** | `import_legacy_evolution_json`: si `get_event_by_id(id)` es `Some`, **no** llamar `store_event`. `imported_count` = inserciones nuevas. Añadir `skipped_count` en el result satélite. JSON origen retenido. `store_event` / ingest no cambian de semántica. |
| **D7** | Si el request pide ambas actions, orden canónico: `import_legacy` y después `compact_versions`, para que el prune cierre las versiones del import explícito. |
| **D8** | QA sigue sin deps Lance. Resolución DI `resolve_memory_tool_id(CAP_EVOLUTION_STORE)` intacta. Schema Canal 1 `sddia.qa.memory-maintain.output/1.0.0` se conserva; el `result` de cada action puede ampliar campos (`table`, `tables`, `skipped_count`). |
| **D9** | ACs de compact/import usan TempDir y vacunas `--lib`. Prohibido umbral AC = conteo vivo `2843` o `904` / `48.43 MB` (L-THRESHOLD AUT-304). Tras el fix, un maintain default **no** debe reescribir el JSON legado; la compactación del store vivo es higiene posterior, no oráculo de aceptación. |
| **D10** | `user_preferences` fuera del conjunto `table`. Schemas Lance cerrados (0 columnas nuevas). `memory-store-status` permanece RO. Cero `docs/todos/`. |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real** de los puntos 1–5 de Reproducción. No mutar producto hasta capturar ese rojo.

### L1 — Import idempotente por id (AC-4)

En `import_legacy_evolution_json`:

1. Parsear `id` como hoy.
2. `get_event_by_id(&id)` → si `Some`, incrementar skip y `continue`.
3. Si ausente, `store_event` e incrementar `imported_count`.

Cambiar el retorno a un struct o tupla `(imported, skipped)` **o** mantener `usize` = nuevas inserciones y exponer skip en el satélite. Dedalo fija: la función pública pasa a devolver conteos de import/skip (p. ej. `LegacyImportReport { imported_count, skipped_count }`) para que el satélite no re-escanee. Callers de test se actualizan.

Vacuna: dos imports del mismo dir → segunda pasada `imported_count == 0`, `skipped_count == n`, `row_count` estable, y el número de ficheros bajo `_versions` **no aumenta** en la segunda pasada.

### L2 — Compact en atoms y thought (AC-3)

Añadir en cada crate:

```text
pub struct {Atoms|Thought}CompactReport {
  table: &'static str,  // memory_atoms | thought_graph_collection
  compacted: bool,
  fragments_removed: Option<usize>,
  old_versions_removed: Option<u64>,
}

impl ... {
  pub fn compact_versions(&self) -> Result<...CompactReport, MemoryStoreError>;
}
```

Paridad con `LanceDbEvolutionAdapter::compact_versions`. Vacunas: compact ×2 → `Ok`; filas/ids intactos.

### L3 — Despacho satélite (AC-2, AC-3)

- `evolution_compact_versions(repo, req)` lee `table` (D3).
- `all` → tres compactaciones; result:

```json
{
  "operation": "evolution.compact_versions",
  "table": "all",
  "compacted": true,
  "tables": [
    {"table": "evolution", "compacted": true},
    {"table": "memory_atoms", "compacted": true},
    {"table": "thought_graph_collection", "compacted": true}
  ]
}
```

- Tabla concreta → un adaptador; `table` en result = nombre canónico.
- `with_lancedb_retry` se aplica a cada compact.
- Import: result incluye `imported_count` (nuevas) y `skipped_count`.

Vacunas satélite: compact `memory_atoms` no exige tabla `evolution`; `table: "nope"` → error; `table: "all"` → tres entradas.

### L4 — Maintain Canal 1 (AC-1, AC-2, AC-5)

En `memory_maintain.rs`:

- Default actions = sólo compact.
- Parse/`validate_table`; default `all`.
- Envelope compact incluye `table`.
- Orden D7 si ambas actions.
- Actualizar vacunas: `ac2a_normalize_actions_default` espera `[compact_versions]`; `build_envelopes_ops` afirma `table`.
- Nuevo test: request `{"table":"memory_atoms"}` produce envelope con esa tabla.

`Cargo.toml` QA sin deps store (regresión AUT-306 AC-3).

### L5 — Genoma y rebuild (AC-5)

Actualizar:

- `SddIA/tools/lancedb-memory-adapter.md` — op compact acepta `table`; import reporta skip.
- `SddIA/infrastructure/adapters/lancedb-evolution-repo.md` — import skip por id.
- `lancedb-atoms-repo.md` / `lancedb-thought-repo.md` — API `compact_versions`.

Si el contrato de tool exige `hash_signature`, resellar vía `entity-manager` (`lifecycle_operation: update`). Tekton no acepta hash `idempotent` como mutación aplicada.

Comandos (host autorizado):

```text
cd SddIA && cargo test -p sddia-infrastructure-lancedb-evolution --lib aut334_
cargo test -p sddia-infrastructure-lancedb-atoms --lib aut334_
cargo test -p sddia-infrastructure-lancedb-thought --lib aut334_
cargo test -p lancedb-memory-adapter --lib aut334_
cargo test -p sddia-qa --lib aut334_
cargo test -p sddia-qa --lib memory_maintain
cargo build -p lancedb-memory-adapter -p sddia-qa
cargo build --release -p lancedb-memory-adapter -p sddia-qa
```

KA-TOR-01: recompilar satélite y `sddia-qa`. `verify-compiled-capsules --json` si hay rebuild de ELF residentes.

Humo post-fix (no umbral de versiones vivas):

```text
# request default: sólo compact, table all
sddia-qa memory-maintain --json
# segunda pasada de import explícito: skipped_count == número de JSON; imported_count == 0
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `memory-maintain` sin `actions` ejecuta sólo `compact_versions`. `import_legacy` exige petición explícita. | Vacuna `aut334_maintain_default_actions_compact_only` (`cargo test -p sddia-qa --lib aut334_`). Ola 0: default ambas actions. |
| **AC-2** | Maintain propaga `table` al envelope; satélite despacha `evolution` \| `memory_atoms` \| `thought_graph_collection` \| `all`; omitido en satélite = `evolution`; tabla inválida fail-closed. | Vacunas `aut334_maintain_propagates_table`, `aut334_satellite_dispatches_table_*`. Ola 0: envelope sin `table` y `_req` ignorado. |
| **AC-3** | `compact_versions` existe e es idempotente en atoms y thought; `all` compacta las tres. Filas lógicas intactas. | `cargo test -p sddia-infrastructure-lancedb-atoms --lib aut334_` y thought; vacuna satélite `all`. Ola 0: API ausente. |
| **AC-4** | Import salta ids ya indexados; segunda pasada no reescribe ni aumenta `_versions` del TempDir; JSON origen retenido; `imported_count` = nuevas. | Vacuna `aut334_import_skips_existing_ids_without_new_versions`. Ola 0: `store_event` incondicional. Regresión `row_count` estable. |
| **AC-5** | QA sin `lancedb`/`arrow`/`tokio`; schemas Lance cerrados; 0 `docs/todos/`; cápsulas `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`; JSON Canal 1 sin abs host. | Test Cargo QA; snapshot schema evolution; porcelain git-manager; `verify-compiled-capsules --json`; DA-2 en emit maintain. |

## Fuera de alcance

- Compactar `user_preferences`.
- Borrar o mover JSON legado.
- Ensanchar `evolution_schema` / `memory_atoms_schema` / thought schema.
- Reimplementar compact/import dentro de `sddia-qa`.
- Mutar `memory-store-status` o convertirlo en writer.
- Selector MEM-02, schemas MEM-03, poda MEM-04.
- Umbral AC sobre conteo vivo de versiones o bytes del piloto.
- Compactación obligatoria del store de laboratorio como gate de merge (higiene operativa posterior).
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/infrastructure/adapters/lancedb_evolution_repo/src/lib.rs` | Skip por id; report import; vacuna `aut334_` |
| `SddIA/infrastructure/adapters/lancedb_atoms_repo/src/lib.rs` | `compact_versions` + vacuna |
| `SddIA/infrastructure/adapters/lancedb_thought_repo/src/lib.rs` | `compact_versions` + vacuna |
| `SddIA/tools/lancedb-memory-adapter/src/main.rs` | Despacho `table`; import skip/counts; vacunas |
| `SddIA/tools/sddia-qa/src/memory_maintain.rs` | Default compact; `table`; orden D7; vacunas |
| Genomas adapter (tabla L5) | Documentar contrato |
| `docs/fixes/aut-334/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** pin Lance `0.37.1`; op names `evolution.compact_versions` / `evolution.import_legacy`; DI QA; `repository_path: "."`; schemas de columnas; JSON origen.

## Impacto en Documentación

- `impacts_doc: true` — genoma del satélite y de los tres repos: contrato de `table`, skip de import y `compact_versions` en atoms/thought.
- README de producto: ninguno.

## Remisiones

| Ítem | Destino |
|------|---------|
| Compact/import evolution | **AUT-304** / `docs/features/evolution-lance-compaction-legacy-migration/` |
| Canal 1 maintain | **AUT-306** / `docs/features/qa-memory-query-maintain/` |
| Status RO | **AUT-302** / `docs/features/memory-store-status/` |
| Paths store | `cumulo.paths.json` `paths.lancedbStore` / `vectorStore` |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-334** no materializado vía adaptador Linear/MCP. Diseño anclado en `objectives.md` + evidencia de árbol + store vivo (`latest_version_hint` 2843).
