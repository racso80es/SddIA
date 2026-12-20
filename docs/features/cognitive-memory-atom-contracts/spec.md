---
feature_name: cognitive-memory-atom-contracts
created: "2026-12-20"
updated: "2026-12-20"
process: feature
base: main
scope: "Extensión aditiva MemoryAtom/QueryBudget 1.1.0 + tabla memory_atoms + satélite atoms.* + mock lineage; evolution.lance intacto"
branch_name: feat/cognitive-memory-atom-contracts
persist_ref: docs/features/cognitive-memory-atom-contracts
pbi_ref: AUT-303
document_id: PBI-MEM2-01
execution_id: "047370a6-c2b1-4cbf-ab86-157ac81fda45"
refinement_execution_id: "4e130896-d1fd-4ab8-84ce-4fe9426c2a9f"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.1.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: cognitive-memory-atom-contracts-hybrid-upsert-superseded
tracker_channel: ".SddIA/state/tracker-outbound/AUT-303.jsonl"
---

# Especificación técnica — cognitive-memory-atom-contracts

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM2-01** / canal **AUT-303** (refine `4e130896-…`, verdict `refined`). Dependencia en árbol: **AUT-298** / **PBI-MEM-01** (puerto Shared Kernel).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `ports/cognitive_memory/mod.rs` | Declara `mod <x>;` privados + `pub use <x>::*;` wildcard | Refactorizar a estructura **`pub mod` explícita sin `pub use *`** (re-exports nominales solo si hacen falta; 0 globs) |
| `ports/cognitive_memory/contract.rs` | `MemoryAtom` = 5 campos; `QueryBudget` sin `top_k`/`max_tokens`/filtros M2; `UpsertAtomResult { id }`; `CONTRACT_VERSION = "1.0.0"`, range `^1.0.0` | Extensión **aditiva `DOMAIN_BLIND`** (`0` campos específicos de software) → `1.1.0` (**L-SEMVER** / **L-ATOM** / **L-BUDGET**) |
| `memory_mock.rs` | Sustituye por `id`; filtra namespace/tier; **sin** lineage | Alinear upsert/query a campos nuevos sin I/O (**L-MOCK**) |
| `MemoryDiFactory::with_test_role_defaults` | Solo mock | Sin binding satélite en factory test (MEM-02 fuera) |
| `lancedb-memory-adapter` `match op` | 8 ops evolution/preferences/thought; **0** cognitivas | Añadir `atoms.*` (**L-SAT**) |
| `resolve_lancedb_path` | `cumulo.paths.json` → `lancedbStore` relativo | Payloads con rutas relativas (**L-PATH**) |
| `lancedb_evolution_repo` | `TABLE_EVOLUTION = "evolution"`; schema cerrado; knn solo `limit`; merge por `id` | **No** mutar; átomos en tabla nueva (**L-TABLE**) |
| `lancedb_preferences_repo` | Tabla `user_preferences`; `supersedes` + status; KNN + filtro | Patrón lineage/status; átomos usan filtro **pre**-KNN |
| `infrastructure/adapters/index.md` | Solo evolution/preferences/thought LanceDB | Nuevo crate `lancedb_atoms_repo` |
| Baseline DoR | `003a55c3` | Ancla refine-item |

## 1. Contexto y decisión

Materializar en el **adaptador satélite** la frontera ejecutable de `CognitiveMemoryPort` para **búsqueda híbrida** con presupuesto duro y **upsert idempotente con lineage** `superseded_by`, sin contaminar `evolution.lance`.

| Vector | Laudo |
|--------|-------|
| Satélite | **L-SAT** — ops + crate LanceDB átomos; no reimplementar puerto en otro dominio |
| Átomo | **L-ATOM** — campos aditivos `domain`/`collection`/`status`/`superseded_by`/`atom_id` |
| Presupuesto | **L-BUDGET** — `top_k` + `max_tokens` + filtros duros |
| Híbrida | **L-HYBRID** — filtro duro **antes** del KNN; `trust_tier` obligatorio en path satélite |
| Upsert | **L-UPSERT** — idempotente por `atom_id`; conserva anterior vía `superseded_by` |
| Tabla | **L-TABLE** — `memory_atoms` ≠ `evolution` |
| Mock | **L-MOCK** — mismos campos; cero I/O |
| Paths | **L-PATH** — relativas de cúmulo |
| SemVer | **L-SEMVER** — minor `1.1.0`; range `^1.0.0` intacto |
| Cápsulas | **L-CAPSULE** — invariante sin número mágico de binarios |
| Alcance | **L-SCOPE** / **L-M4** — fuera M4 y MEM-02…05 |
| Tracker | **L-TRACKER** — AUT-303; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  HOST["host / tool stdin"] --> SAT["lancedb-memory-adapter\natoms.*"]
  SAT --> PATH["resolve_lancedb_path\ncumulo relativo"]
  PATH --> REPO["LanceDbAtomsAdapter\nTABLE memory_atoms"]
  REPO --> PORT["CognitiveMemoryPort 1.1.0"]
  CORE["sddia-core contract 1.1.0"] --> PORT
  CORE --> MOCK["InMemoryMemoryMock\nsin I/O"]
  EVO["evolution.lance / evolution_schema"] -.->|prohibido| REPO
```

Reglas de capas e invariantes arquitectónicos blindados:

1. **Kernel (`SddIA/sddia-core/src/ports/cognitive_memory/`):** DTOs/trait/mock/suite estrictamente **`DOMAIN_BLIND`** (`domain`, `collection`, `status`, `superseded_by`, `top_k`, `max_tokens` — **`0` campos específicos de software**); estructura `pub mod` **sin `pub use *`** (`0` wildcard re-exports en `mod.rs`); **`0` dependencias `lancedb`, `arrow` ni `tokio` en `SddIA/sddia-core/Cargo.toml`**.
2. **Frontera de crates:** **PROHIBIDO tocar `SddIA/sddia-io/`** (`0` diffs en `sddia-io`).
3. **Infra (`lancedb_atoms_repo`):** tabla nueva dedicada a `MemoryAtom` (`TABLE_MEMORY_ATOMS = "memory_atoms"`) con **M2** (`query_atoms` híbrida pre-KNN con filtros duros y presupuesto `top_k`/`max_tokens`) y **M3** (`upsert` idempotente por `atom_id` escribiendo `superseded_by` y conservando el átomo anterior); schema propio.
4. **Satélite (`lancedb-memory-adapter`):** despacho JSON `atoms.*` → adapter; reutiliza `resolve_lancedb_path` con rutas relativas de cúmulo.
5. **Mock y tests `--lib`:** `InMemoryMemoryMock` sin I/O soportando todos los campos nuevos; todos los tests `--lib` y fixtures temporales deben garantizar `file_name.len() <= 128` B (`ecryptfs`).
6. **Prohibido:** mutar `evolution_schema` / `evolution.lance`, meter filas en tabla `evolution`, tocar `sddia-io`, rutas absolutas de host, M4, MEM-02…05.

## 3. SemVer y contrato kernel (**L-SEMVER**)

| Constante | Valor objetivo |
|-----------|----------------|
| `CONTRACT_ID` | `sddia.cognitive.memory` (sin cambio) |
| `CONTRACT_VERSION` | `1.1.0` (minor aditivo) |
| `REQUIRED_CONTRACT_RANGE` | `^1.0.0` (**sin cambio**) |

Regla: todo campo nuevo es `Option` + `#[serde(default)]` (y `skip_serializing_if` donde aplique) para que payloads 1.0.0 sigan deserializando.

`TrustTier` literales MEM-01 **intactos**.

## 4. DTOs aditivos (**L-ATOM** / **L-BUDGET**)

### 4.1 `MemoryAtom` (campos 1.0.0 + aditivos)

| Campo | Tipo | Regla |
|-------|------|-------|
| `id` | `String` | PK de **revisión** (única por fila); no vacío |
| `namespace` | `String` | No vacío; opaco |
| `trust_tier` | `TrustTier` | Enum cerrado MEM-01 |
| `payload` | `serde_json::Value` | Opaco |
| `updated_at_unix_s` | `i64` | Marca temporal lógica |
| `atom_id` | `Option<String>` | Identidad lógica estable; si `None` → efectivo = `id` (compat 1.0.0) |
| `domain` | `Option<String>` | Opaco; filtro duro |
| `collection` | `Option<String>` | Opaco; filtro duro |
| `status` | `Option<String>` | Literales canónicos: `active` \| `superseded`; defecto efectivo **`active`** si ausente |
| `superseded_by` | `Option<String>` | Id de la revisión sucesora; solo en filas conservadas |

Helper: `fn logical_atom_id(atom: &MemoryAtom) -> &str` = `atom.atom_id.as_deref().unwrap_or(atom.id.as_str())`.

Helper: `fn effective_status(atom: &MemoryAtom) -> &str` = `atom.status.as_deref().unwrap_or("active")`.

### 4.2 `QueryBudget` (campos 1.0.0 + aditivos)

| Campo | Tipo | Regla |
|-------|------|-------|
| `max_results` | `u32` | Obligatorio; `0` → `InvalidRequest` |
| `max_scan` | `Option<u32>` | Como 1.0.0; `Some(0)` inválido |
| `namespace` | `Option<String>` | Filtro exacto |
| `trust_tier` | `Option<TrustTier>` | En **mock** opcional (compat); en **satélite/híbrida** **obligatorio** → si `None` ⇒ `InvalidRequest` (**L-HYBRID**) |
| `top_k` | `Option<u32>` | Tope KNN post-filtro; si `None` → usar `max_results`; `Some(0)` inválido |
| `max_tokens` | `Option<u32>` | Presupuesto duro de tokens proxy sobre resultados; `Some(0)` inválido |
| `domain` | `Option<String>` | Filtro duro exacto |
| `collection` | `Option<String>` | Filtro duro exacto |
| `status` | `Option<String>` | Filtro duro; si `None` en query → solo `active` (defecto M2) |

### 4.3 `QueryAtomsRequest` aditivo

| Campo | Tipo | Regla |
|-------|------|-------|
| `budget` | `QueryBudget` | Obligatorio |
| `query_text` | `Option<String>` | Texto a embeber si no hay embedding |
| `query_embedding` | `Option<Vec<f32>>` | Vector consulta; dim = `EMBEDDING_DIM` del stack memoria |

Semántica:

- Si `query_embedding` o `query_text` presentes → camino **híbrido** (filtro duro → KNN → presupuestos).
- Si ambos ausentes → camino **filtro-only** (scan filtrado + `max_results` / `max_scan` / `max_tokens`); sin KNN.

### 4.4 `UpsertAtomResult` aditivo

| Campo | Tipo | Regla |
|-------|------|-------|
| `id` | `String` | Id de la revisión **activa** resultante |
| `atom_id` | `Option<String>` | Identidad lógica (siempre rellenar en 1.1.0 writers) |
| `previous_id` | `Option<String>` | Id de la revisión anterior conservada (si hubo supersesión) |

### 4.5 Tokens proxy (`max_tokens`)

Definición canónica Dedalo (única, no negociable en forja):

```text
token_cost(atom) = ceil(serde_json::to_string(payload).len() as f64 / 4.0) as u32
                   (mínimo 1 si payload serializa no vacío; 1 si "null"/vacío)
```

Al acumular resultados en orden de ranking/determinista: incluir átomo si `spent + cost <= max_tokens` (cuando `max_tokens` está seteado); si el primero no cabe, devolver lista vacía (no error).

## 5. Semántica upsert (**L-UPSERT**)

Clave lógica: `logical_atom_id`.

Algoritmo (mock + Lance):

1. Validar shape (`id`/`namespace` no vacíos; status si presente ∈ {`active`,`superseded`} o rechazar).
2. Buscar revisión **activa** con mismo `logical_atom_id`.
3. **Idempotencia:** si existe activa y es semánticamente idéntica a la entrada en (`namespace`, `trust_tier`, `domain`, `collection`, `payload`) → no crear fila; devolver `UpsertAtomResult { id: existing.id, atom_id, previous_id: None }`.
4. **Supersesión:** si existe activa distinta:
   - Generar nuevo `id` de revisión si el request reutiliza el mismo `id` que la activa (evitar colisión PK); conservar `atom_id` lógico.
   - Insertar nueva fila `status=active`, `superseded_by=None`.
   - Actualizar fila anterior: `status=superseded`, `superseded_by=<nuevo id>` (**conservar** fila; no delete).
   - Devolver `previous_id = Some(old.id)`.
5. Si no hay activa → insertar como primera revisión; si `atom_id` ausente, persistir `atom_id = id`.

**Prohibido:** `merge_insert` ciego por `id` que pise la fila anterior (patrón evolution).

`get_atom(id)`: busca por **revisión** `id` (activa o supersedida).  
`delete_atom(id)`: borra esa revisión; si se borra la activa, no auto-reactiva la anterior (documentado; fuera de M4 compactación).

## 6. Búsqueda híbrida (**L-HYBRID** / AC-1)

Orden obligatorio en satélite/adapter:

1. Validar budget; **exigir** `trust_tier.is_some()`.
2. Construir predicado duro SQL/`only_if`: `namespace` (si set), `domain`, `collection`, `status` (default `active`), `trust_tier` (obligatorio).
3. Aplicar filtro duro **antes** del KNN (`only_if` + luego `nearest_to`, **no** KNN global + retain a posteriori como preferences).
4. `limit` KNN = `top_k.unwrap_or(max_results)`.
5. Truncar a `max_results`; aplicar `max_tokens` (§4.5); respetar `max_scan` en camino filtro-only.

Embedder: `LocalHashingEmbedder` (paridad thought/preferences); dim fija del stack.

## 7. Tabla LanceDB (**L-TABLE** / AC-3)

| Pieza | Valor |
|-------|-------|
| Const | `TABLE_MEMORY_ATOMS = "memory_atoms"` |
| URI | Misma que evolution/preferences via `lancedbStore` relativo |
| Crate | `SddIA/infrastructure/adapters/lancedb_atoms_repo` → package `sddia-infrastructure-lancedb-atoms` |
| Ficha | `lancedb-atoms-repo.md` + fila `adapters/index.md` + miembro `SddIA/Cargo.toml` |

### 7.1 Schema `memory_atoms` (cerrado propio)

Columnas Utf8/numéricas + embedding FixedSizeList(EMBEDDING_DIM):

`id`, `atom_id`, `namespace`, `trust_tier`, `domain` (nullable), `collection` (nullable), `status`, `superseded_by` (nullable), `payload` (Utf8 JSON), `updated_at_unix_s` (Int64), `embedding`, `embedding_model`, `embedding_dim`, `embedding_norm`.

**Invariante AC-3:** `evolution_schema()` y tests de mismatch de evolution **sin diff**; cero escrituras a tabla `evolution` desde el camino átomos.

## 8. Satélite ops (**L-SAT** / **L-PATH**)

Namespace nuevo en `lancedb-memory-adapter`:

| Op | Request (mínimo) | Puerto |
|----|------------------|--------|
| `atoms.handshake_version` | `requested_range` | `handshake_version` |
| `atoms.upsert` | `atom` (+ `repository_path`) | `upsert_atom` |
| `atoms.get` | `id` | `get_atom` |
| `atoms.query` | `budget` + opc. `query_text`/`query_embedding` | `query_atoms` |
| `atoms.delete` | `id` | `delete_atom` |

Común a todas: `operation`, `repository_path` (root del cúmulo). Result JSON incluye `table: "memory_atoms"` y **nunca** paths absolutos de host en payloads de resultado (solo relativos de cúmulo / ids lógicos).

`Cargo.toml` del tool: dependencia al nuevo crate; **no** añadir LanceDB a `sddia-core`.

## 9. Mock y suite (**L-MOCK** / AC-4)

`InMemoryMemoryMock`:

- Almacén: mapa por revisión `id`; índice lógico `atom_id` → activa.
- Upsert/query según §§5–6 (filtro-only; híbrida simulada por orden determinista `(namespace, id)` cuando no hay embedding — mock no hace KNN real; suite satélite cubre KNN).
- Cero `std::fs` / red / tempfile en mock.
- **Límite `ecryptfs`:** todos los tests `--lib` (y nombres de archivo/fixtures en `lancedb_atoms_repo` / `lancedb-memory-adapter`) deben garantizar `file_name.len() <= 128` B.

Extender `run_cognitive_memory_contract_suite`:

1. Casos 1.0.0 existentes siguen verdes.
2. Upsert dos veces mismo `atom_id` con payload distinto → anterior `status=superseded` + `superseded_by`.
3. Idempotencia: segundo upsert idéntico no duplica.
4. Query con filtros `domain`/`collection`/`status` + `top_k`/`max_tokens`.
5. Handshake `^1.0.0` compatible con `CONTRACT_VERSION=1.1.0`.

## 10. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | `query_atoms` con `top_k`, `max_tokens`, filtros duros `namespace`/`domain`/`collection`/`status` activo + `trust_tier` | Tests `--lib` adapter + suite; op satélite |
| **AC-2** | Upsert por `atom_id` idempotente; `superseded_by` conserva anterior | Tests mock + atoms repo |
| **AC-3** | `evolution_schema` intacto; átomos en `memory_atoms` | Diff gate evolution + assert table name |
| **AC-4** | Mock acepta campos nuevos sin I/O | `cargo test -p sddia-core --lib` |
| **AC-5** | Payloads con rutas relativas de cúmulo | Inspección adapter + tests fixture `cumulo.paths.json` |
| **AC-6** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin número mágico fijo de binarios | `verify-compiled-capsules --json` post-seal |

### 10.1 Invariantes de cierre documental y coherencia

- **Cápsulas (`KA-TOR-01`):** exigir estrictamente `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (prohibido fijar conteo numérico de binarios).
- **`execution.md` (coherencia `apto_coherence.rs:338-360`):** prohibido citar literales prohibidos ni literales descartados de `clarify.md` en `execution.md` para evitar disparos falsos positivos en `validate_doc_closure_coherence`.
- **`validacion.md`:** declarar `checks` como **mapa plano `AC-n: APTO`** (`AC-1: APTO` … `AC-6: APTO`).
- **Aislamiento y DA-2:** `0` rutas absolutas de host en artefactos sellados, `0` secretos, `0` ficheros nuevos bajo `docs/todos/` ni `.SddIA/` en índice git.

## 11. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/sddia-core/src/ports/cognitive_memory/mod.rs` | Estructura `pub mod` sin `pub use *` (`0` wildcards) |
| `SddIA/sddia-core/src/ports/cognitive_memory/contract.rs` | DTOs 1.1.0 `DOMAIN_BLIND` (`0` campos de software) + helpers |
| `…/memory_mock.rs` | Lineage + filtros + presupuestos (sin I/O) |
| `…/contract_suite.rs` | Casos M2/M3 |
| `…/port.rs` / `error.rs` / `memory_factory.rs` | Solo si firmas/result lo exigen (mínimo) |
| `SddIA/infrastructure/adapters/lancedb_atoms_repo/**` | Crate nuevo (tests `--lib` con `file_name.len() <= 128` B) |
| `SddIA/infrastructure/adapters/lancedb-atoms-repo.md` | Ficha |
| `SddIA/infrastructure/adapters/index.md` | Índice |
| `SddIA/Cargo.toml` | Miembro workspace |
| `SddIA/tools/lancedb-memory-adapter/src/main.rs` | Ops `atoms.*` (M2 + M3) |
| `SddIA/tools/lancedb-memory-adapter/Cargo.toml` | Dep crate átomos |
| `SddIA/tools/lancedb-memory-adapter.md` | Genoma/provides si aplica; resello |
| `docs/features/cognitive-memory-atom-contracts/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación (`AC-n: APTO` plano) |

**Fuera de touchpoints:** `SddIA/sddia-io/**` (frontera de crates: **PROHIBIDO tocar `sddia-io`**), `lancedb_evolution_repo` schema/productivo (`evolution_schema` / `evolution.lance`), dependencias `lancedb`/`arrow`/`tokio` en `SddIA/sddia-core/Cargo.toml`, M4 migración JSON, selector proveedor, schemas Sustrato B, poda, `memory-store-status`, `docs/todos/`, rutas absolutas host.

## 12. Fuera de alcance

- Compactación / migración JSON legado sobre `evolution.lance` (**M4** / **L-M4**).
- Selector de proveedor / hardcodes (**PBI-MEM-02** / AUT-300).
- Publicar schemas `memory.*` / fail-closed F5 (**PBI-MEM-03**).
- Poda de símbolos (**PBI-MEM-04**).
- Primitiva `memory-store-status` (**PBI-MEM-05**).
- Mutar `evolution_schema` / átomos en tabla `evolution`.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.

## 13. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM2-01, O1–O6, AC-1…6) |
| Semilla | **PBI-MEM2-01** / refine `4e130896-d1fd-4ab8-84ce-4fe9426c2a9f` |
| Tracker | **AUT-303** → `.SddIA/state/tracker-outbound/AUT-303.jsonl` |
| Puerto base | `docs/features/cognitive-memory-port/` (**AUT-298**) |
| Espejo infra | `lancedb_preferences_repo`, `lancedb_thought_repo` |
| Sucesores | M4; MEM-02…05 |
