---
feature_name: mem3-p2-semantic-adapter-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
base: main
scope: "Adaptador gemini-embedding-001@384 L2; inyección Arc<dyn EmbeddingPort> en 4 repos LanceDB + satélite; guardia fail-closed ModelMismatch/DimensionMismatch; reindex idempotente; 0 B sddia-io; P7; KA-TOR-01 satélite"
branch_name: feat/mem3-p2-semantic-adapter-reindex
persist_ref: docs/features/mem3-p2-semantic-adapter-reindex
pbi_ref: AUT-348
document_id: PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX
execution_id: "78bcbec2-3fdb-4677-bcc2-51c9733cf0b3"
refinement_execution_id: "8759eb30-555c-4ae1-bf3f-e60aac9ed7ca"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: mem3-p2-semantic-adapter-failclosed-reindex
depends_on:
  - AUT-347
baseline_sha: e1887e18
tracker_channel: "linear:AUT-348"
---

# Especificación técnica — mem3-p2-semantic-adapter-reindex

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX** / canal **AUT-348** (refine `8759eb30-…`, verdict `refined`, `open_questions: []`).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `SddIA/core/memory/src/embedding/{port,descriptor,error,contract_suite}.rs` | `EmbeddingPort: Send + Sync`; descriptor `{provider,model,dim,norm}`; `EmbeddingError` con `ModelMismatch` / `DimensionMismatch` / `EmptyInput` / `ProviderUnavailable` / `InvalidResponse`; suite exige determinismo, `dim`, L2 y `EmptyInput` | Contrato AUT-347 intacto (**L-DEP** / **L-GUARD**). El adaptador Gemini **debe** pasar la suite (determinismo → mock estable por texto) |
| `inference_binding.rs` | `LocalHashingEmbedder` implementa `EmbeddingPort` + `EmbeddingGenerator`; modelo `sddia-local-hashing-v1`, `dim=384`, `norm=l2` | Hashing permanece inyectable en tests `--lib`; **0** instanciación productiva (**L-FAILCLOSED** / **L-TESTPORT**) |
| `sddia-core/src/ports/embedding/embedding_factory.rs` | `EmbeddingDiFactory::new()` vacía; `register_local_hashing`; precedencia MAN-36; fail-closed | Satélite usa la fábrica; registra `gemini-embedding-001` y hashing **solo** si el id seleccionado es `local-hashing` |
| `SddIA/tools/lancedb-memory-adapter/{Cargo.toml,src/main.rs}` | Crate bin-only; `LocalHashingEmbedder` en `evolution.store`, `evolution.ingest_telemetry`, `thought.search`; `resolve_compact_table` sin `preferences`; **0** `reindex` | Cutover + `reindex` + oráculo `--lib` vía `[lib]` (**L-ORACLE**) |
| `lancedb_atoms_repo/src/lib.rs` | `atom_embed_input` serializa JSON y alimenta embedding **y** columna `payload`; `embed_text` llama hashing; `open` crea tabla; `compact_versions` existe | Split persistencia JSON vs texto semántico (**L-PAYLOAD** / **L-EXTRACT**) |
| `lancedb_{evolution,thought}_repo` | Hashing interno si falta vector; sello `EMBEDDING_MODEL`/`DIM`/`NORM`; `compact_versions` vía `Table::optimize` | Inyección del puerto; sello = `descriptor()` (**L-STAMP**) |
| `lancedb_preferences_repo` | `TABLE_PREFERENCES = user_preferences`; hashing en `resolve_embedding` y `query_text`; **0** `compact_versions` | Homólogo compact (**L-COMPACT**); alias `preferences` (**L-TABLE**) |
| Esquemas Lance | `embedding` = `FixedSizeList(Float32, 384)`; columnas `embedding_model` Utf8, `embedding_dim` UInt16, `embedding_norm` Utf8 | Guardia por **columnas de fila** + ancho de vector; schema 384 se conserva (**L-GUARD**) |
| `gemini-http-infer` | Binario `ureq` 2 + `outbound_lab` + `GEMINI_API_KEY`; **no** es crate lib de embeddings | Espejo HTTP; crate nuevo lib-only |
| `sddia-io/src/outbound_lab.rs` | `lab_mock_gemini_url` / `lab_mock_outbound_enabled`; reexport en `lib.rs` | Tests sin red; **0 B** diff (**L-IO** / **L-MOCK**) |
| `sddia-aduana/src/core/env.rs` | `load_hierarchical_env_merged`: OS gana; bóveda instancia sobre global | Helper satélite *read-only* espejo; **0** dep `sddia-aduana` (**L-KEY**) |
| `SddIA/Cargo.toml` | `tools/*` en `members`; `lancedb-memory-adapter` fuera de `default-members`; `gemini-http-infer` sí está | Nuevo crate member por glob; **fuera** de `default-members` (**L-CRATE**) |
| `verify_compiled_capsules.rs` | Descubre crates con `src/main.rs` bajo `SddIA/{engine,skills,tools,daemons,interfaces}` | Crate lib-only **no** incrementa `crate_count`; radio = satélite (1 binario) (**L-CAPSULE**) |
| `capability-bindings.md` | Filas `memory:*` → `tool:lancedb-memory-adapter`; **0** fila `embedding:*` | No añadir binding default hashing |
| `execute-process` P7 | 26 deps; 30 handlers (test AC-4 AUT-347) | **0** handlers / ramas / deps nuevas (**L-P7**) |
| Git porcelain MCP | `?? docs/audits/AUT-348.md`; `?? docs/features/mem3-p2-semantic-adapter-reindex/` | Persistencia documental de esta fase |
| AUT-347 | `validacion.md` global APTO; puerto vivo | Dependencia cerrada |

## 1. Contexto y decisión

AUT-347 dejó el puerto object-safe y la fábrica DI. El satélite y los cuatro `lancedb_*_repo` siguen instanciando `LocalHashingEmbedder` y estampando `sddia-local-hashing-v1`. No hay crate semántico, ni extracción textual de `atom.payload`, ni guardia por `embedding_model`, ni operación `reindex`.

Este corte recablea el almacén LanceDB al puerto inyectado, entrega el adaptador `gemini-embedding-001` @ 384 L2 y la operación `reindex`.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** |
| Crate HTTP aislado | **L-CRATE** |
| Gemini 384 L2 | **L-GEMINI** |
| Mock `outbound_lab` | **L-MOCK** |
| Clave B1 | **L-KEY** |
| Ollama opt-in | **L-OLLAMA** |
| Inyección `Arc<dyn EmbeddingPort>` | **L-INJECT** |
| Sello descriptor real | **L-STAMP** |
| Extracción payload | **L-EXTRACT** / **L-PAYLOAD** |
| Guardia | **L-GUARD** |
| Reindex | **L-REINDEX** / **L-TABLE** / **L-COMPACT** |
| Tests `--lib` | **L-TESTPORT** / **L-ORACLE** |
| IO / P7 / cápsulas | **L-IO** / **L-P7** / **L-CAPSULE** |
| Tracker / Git | **L-TRACKER** / **L-GIT** |

**Decisiones Dedalo que Mayeuta dejó abiertas (D5):**

1. **Nombre y layout del crate:** paquete `gemini-http-embed` en `SddIA/tools/gemini-http-embed/` (`[lib]` únicamente; **sin** `src/main.rs`; **sin** `{name}.md` de tool). Entra a `members` por el glob `tools/*`. Permanece **fuera** de `default-members`. KA-TOR no lo descubre (exige `main.rs`).
2. **Inyección:** cada repo LanceDB guarda `embedder: Arc<dyn EmbeddingPort>`. Constructor productivo único: `open_with_embedder(path, embedder)`. `open(path)` queda `#[cfg(test)]` e inyecta `Arc::new(LocalHashingEmbedder)` para no exigir red. El satélite productivo **siempre** llama `open_with_embedder`.
3. **Verificación de dimensión:** (a) schema `FixedSizeList` ≠ 384 sigue siendo `SchemaIncompatible` al abrir (tablas existentes 384 no se rompen); (b) en consulta vectorial y en escritura sobre tabla no vacía: si `embedding_model` ≠ `descriptor().model` → `EmbeddingError::ModelMismatch`; si `embedding_dim` ≠ `descriptor().dim` **o** `len(vector)` ≠ `descriptor().dim` → `EmbeddingError::DimensionMismatch`. No se crea `EmbeddingModelMismatch`.
4. **Alias de tabla:** modo `reindex.table = preferences` opera sobre `TABLE_PREFERENCES` (`user_preferences`). Ids físicos admitidos también: `user_preferences` como alias de entrada.
5. **Compactación preferences:** se **añade** `LanceDbPreferenceAdapter::compact_versions` homólogo (`OptimizeAction::Compact` + `Prune`, pin `lancedb = 0.37.1`). Tras `reindex` sin `dry_run` y sin pérdida, se invoca compact en cada tabla procesada que exista.
6. **Oráculo `--lib` del satélite:** el crate pasa a **lib + bin**. Lógica y tests viven en `src/lib.rs` (módulos). `src/main.rs` es envoltorio fino (`read_stdin_json` + `run` + `emit_v2`). `cargo test --lib` ejecuta los tests del satélite. KA-TOR sigue descubriendo el binario por `src/main.rs`.

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  SAT["lancedb-memory-adapter\nlib+bin"] --> FACT["EmbeddingDiFactory\nsddia-core"]
  SAT --> KEY["resolve GEMINI_API_KEY\nOS ≻ jerarquía repo"]
  FACT -->|id gemini-embedding-001| GEM["gemini-http-embed\nEmbeddingPort"]
  FACT -->|id local-hashing explícito| HASH["LocalHashingEmbedder\nsolo selección o test"]
  FACT -->|ausente / clave falta / builder falla| ERR["ProviderUnavailable"]
  GEM --> PORT["Arc dyn EmbeddingPort"]
  HASH --> PORT
  PORT --> R1["lancedb_atoms_repo"]
  PORT --> R2["lancedb_evolution_repo"]
  PORT --> R3["lancedb_thought_repo"]
  PORT --> R4["lancedb_preferences_repo"]
  R1 --> G["guardia ModelMismatch / DimensionMismatch"]
  SAT --> RX["op reindex dry_run / all / skipped"]
  RX --> R1
  RX --> R2
  RX --> R3
  RX --> R4
  GEM --> MOCK["outbound_lab mock URL"]
```

Reglas de capas:

1. **Kernel** (`sddia-core-memory`, `sddia-core`) permanece ciego: `0` HTTP/`ureq`/Gemini.
2. **`gemini-http-embed`** es la única pieza HTTP del alcance.
3. **Repos** reciben el puerto; no resuelven proveedor ni leen bóveda.
4. **Satélite** es el host: resuelve clave, registra builders, inyecta `Arc`, expone `reindex`.
5. **Prohibido:** fallback silencioso a hashing; HTTP en kernel; diff `sddia-io`; handlers P7; `docs/todos/`; binario nuevo.

## 3. Layout canónico

```
SddIA/tools/gemini-http-embed/
  Cargo.toml                 # lib-only; deps: sddia-core-memory, sddia-io, serde, serde_json, ureq 2 json
  src/lib.rs                 # GeminiHttpEmbedder + Ollama opt-in + L2 + retry 429
  src/key.rs                 # api_key inyectable | std::env::var("GEMINI_API_KEY")

SddIA/tools/lancedb-memory-adapter/
  Cargo.toml                 # [lib] + [[bin]]; deps + gemini-http-embed + sddia-core
  src/lib.rs                 # ops, resolve_port, reindex, tests
  src/main.rs                # envoltorio fino
  src/env_key.rs             # helper B1 read-only

SddIA/infrastructure/adapters/lancedb_atoms_repo/src/lib.rs
  extract_atom_payload_text + open_with_embedder + guardia + sello descriptor
SddIA/infrastructure/adapters/lancedb_evolution_repo/src/lib.rs
SddIA/infrastructure/adapters/lancedb_thought_repo/src/lib.rs
SddIA/infrastructure/adapters/lancedb_preferences_repo/src/lib.rs
  + compact_versions

SddIA/Cargo.toml             # default-members intacto (sin gemini-http-embed)
SddIA/tools/lancedb-memory-adapter.md   # documentar op reindex (misma cápsula)
```

`SddIA/Cargo.toml` `members` ya incluye `tools/*`: **no** hace falta fila extra. **Prohibido** añadir `tools/gemini-http-embed` a `default-members`.

## 4. Crate `gemini-http-embed` (**L-CRATE** / **L-GEMINI** / **L-MOCK** / **L-KEY**)

### 4.1 Tipo

```rust
pub struct GeminiHttpEmbedder { /* api_key, base_url, model, dim=384 */ }

impl GeminiHttpEmbedder {
    pub fn from_env() -> Result<Self, EmbeddingError>;
    pub fn with_api_key(api_key: impl Into<String>) -> Result<Self, EmbeddingError>;
    pub fn with_config(cfg: GeminiEmbedConfig) -> Result<Self, EmbeddingError>;
}
```

`GeminiEmbedConfig`:

| Campo | Semántica |
|-------|-----------|
| `api_key: Option<String>` | Si `Some` no vacío, gana. Si `None`, `std::env::var("GEMINI_API_KEY")`. Ausente/vacío → `ProviderUnavailable { provider: "gemini-embedding-001", reason: "GEMINI_API_KEY ausente" }` |
| `base_url` | Default `https://generativelanguage.googleapis.com`. Si `lab_mock_gemini_url()` es `Some`, **esa** URL gana (tests). Mock habilitado sin URL → `ProviderUnavailable` (el satélite de test inyecta mock propio o hashing) |
| `timeout` | Default 30 s |

`Debug` del tipo **redacta** la clave (`api_key: "***"`). `Display` de errores **nunca** incluye la clave ni cabeceras `x-goog-api-key`.

### 4.2 Descriptor

| Campo | Valor |
|-------|-------|
| `provider` | `gemini` |
| `model` | `gemini-embedding-001` |
| `dim` | `384` |
| `norm` | `l2` |

### 4.3 HTTP

- `embed_text`: `POST {base}/v1beta/models/gemini-embedding-001:embedContent` con cuerpo `content.parts[].text` y `outputDimensionality: 384`. Header `x-goog-api-key` cuando hay clave. Mock lab puede omitir clave si la URL mock está activa.
- `embed_batch`: `:batchEmbedContents` con un request por texto; cardinalidad de salida = entrada; lote vacío → `Ok(vec![])`; cualquier ítem vacío → `EmptyInput` fail-fast.
- Respuesta: `embedding.values` (o equivalente batch). Longitud ≠ 384 → `DimensionMismatch` o `InvalidResponse` si el proveedor devolvió basura no vectorial.
- Cliente aplica **L2**: si `||v||_2 == 0` o no finito → `InvalidResponse`; si no, divide por la norma. Tolerancia de suite `1e-5`.
- Trim; vacío/espacios → `EmptyInput` **antes** de red.
- HTTP 429: hasta 5 intentos, backoff `25ms * attempt`, respetar `Retry-After` si es entero de segundos acotado a 30. Agotado → `ProviderUnavailable { reason: "http-status-429" }`.
- 401/403/5xx/transporte → `ProviderUnavailable`. JSON inválido → `InvalidResponse`.

### 4.4 Determinismo de suite

`embedding_contract_suite` exige que dos `embed_text` del mismo texto coincidan y que `embed_batch[0] == embed_text`. El mock de test **debe** ser función pura del texto (p. ej. vector derivado del hash del texto, luego L2). El adaptador productivo asume determinismo del mock/proveedor.

### 4.5 Ollama / OpenAI-compatible (**L-OLLAMA**)

- Apagado por defecto: `0` llamadas.
- Opt-in: `SDDIA_EMBEDDING_OLLAMA=1` **y** URL en `SDDIA_EMBEDDING_OLLAMA_URL` (default documental `http://127.0.0.1:11434`).
- Si opt-in y falla conexión/respuesta → `ProviderUnavailable { provider: "ollama", ... }`.
- Tests `--lib` de este camino: mock local en `127.0.0.1:0`, nunca red externa.
- El id de fábrica `ollama` solo se registra si el opt-in está activo.

### 4.6 Dependencias permitidas

`sddia-core-memory`, `sddia-io`, `serde`, `serde_json`, `ureq` (`version = "2"`, `features = ["json"]`).  
**Fuera:** `execute-process`, `sddia-qa`, `sddia-aduana`, `tokio` en este crate (ureq es bloqueante).

## 5. Resolución de clave en el satélite (**L-KEY** / AC-2)

Helper `resolve_gemini_api_key(repo: &Path) -> Option<String>` en `lancedb-memory-adapter`:

1. Si `std::env::var("GEMINI_API_KEY")` está presente y no vacía (tras trim) → esa valor. **OS gana.**
2. Si no: lectura *read-only* de la jerarquía de bóveda del repo (convención `sddia-aduana/src/core/env.rs`: instancia sobre global). **No** muta `std::env`. **No** depende de `sddia-aduana` ni `execute-process`.
3. Si gobernado por `sddia-run.sh`, la variable ya llega cargada; el paso 1 basta.

El satélite construye `GeminiHttpEmbedder::with_api_key` cuando el id seleccionado es `gemini-embedding-001`. Logs/stdout JSON del envelope **no** incluyen la clave. Test: fixture con secreto sintético; assert que stdout/stderr capturado no contiene el secreto; OS distinto de bóveda → gana OS.

## 6. Inyección en repos (**L-INJECT** / **L-STAMP** / **L-TESTPORT**)

### 6.1 Constructores

```rust
impl LanceDbAtomsAdapter {
    pub fn open_with_embedder(
        path: impl AsRef<Path>,
        embedder: Arc<dyn EmbeddingPort>,
    ) -> Result<Self, CognitiveMemoryError>;

    #[cfg(test)]
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CognitiveMemoryError> {
        Self::open_with_embedder(path, Arc::new(LocalHashingEmbedder))
    }
}
```

Espejo en evolution / thought / preferences (`MemoryStoreError` donde aplique).

Productivo: **prohibido** `LocalHashingEmbedder` fuera de `#[cfg(test)]` o de la rama de fábrica cuando el id seleccionado es exactamente `local-hashing`.

### 6.2 Embedding productivo

| Repo | Texto a embeber | Persistencia |
|------|-----------------|--------------|
| atoms | `atom_embed_text(atom)` = `extract_atom_payload_text` + fallback | columna `payload` = JSON `serde_json::to_string(&atom.payload)` (**L-PAYLOAD**) |
| evolution | `event.payload` si el vector falta; si el caller ya trae vector, validar dim contra descriptor | payload intacto |
| thought | `thought.content` si falta vector | content intacto |
| preferences | `canonical_embedding_text` si falta vector; `query_text` usa el puerto | campos de preferencia intactos |

Sello de fila nueva o reindexada: `embedding_model = descriptor.model`, `embedding_dim = descriptor.dim as u16`, `embedding_norm = descriptor.norm`.

Errores del puerto en caminos `CognitiveMemoryPort` → `CognitiveMemoryError::Storage(e.to_string())` (el `Display` de `ModelMismatch` / `DimensionMismatch` es el de `EmbeddingError`). Caminos `MemoryStoreError`: `DimensionMismatch` se mapea a la variante homónima; `ModelMismatch` → `MemoryStoreError::EmbeddingFailed { reason: e.to_string() }` **conservando** el Display `model mismatch: expected …`. Los oráculos de guardia afirman la variante `EmbeddingError` en la función `assert_rows_compatible_with_port`.

### 6.3 `extract_atom_payload_text` (**L-EXTRACT**)

Función pública pura en `lancedb_atoms_repo`:

```rust
pub fn extract_atom_payload_text(payload: &serde_json::Value) -> String;
```

Reglas (semilla):

- `Object`: claves en orden alfabético ascendente; omitir pares cuyo valor extraído sea vacío; emitir `"{clave}: {valor}"` unidos por `\n`.
- `Array`: extraer recursivamente elementos no vacíos unidos por `\n`.
- `String`: `trim`; omitir si vacío.
- `Number`: `n.to_string()`.
- `Bool` / `Null`: omitir.
- Resultado final: `trim` + colapsar saltos/espacios redundantes.

`atom_embed_text(atom)`: si el extracto queda vacío → `format!("atom_id: {}", logical_atom_id(atom))`. `embed_text("")` del puerto sigue siendo `EmptyInput` (el fallback evita llegar ahí con payload `{}`).

Hoy `atom_to_batch` reutiliza `atom_embed_input` para la columna `payload`. Tras el corte, `payload` persiste el JSON y **solo** el embedding consume el texto extraído. `contract_suite` con `payload: json!({})` sigue verde gracias al fallback.

## 7. Guardia fail-closed (**L-GUARD** / AC-3)

```rust
pub fn assert_rows_compatible_with_port(
    rows: &[(String, u16, usize)], // (embedding_model, embedding_dim, vector_len)
    port: &dyn EmbeddingPort,
) -> Result<(), EmbeddingError>;
```

- Tabla vacía → `Ok`.
- Primera fila con `model != port.descriptor().model` → `ModelMismatch { expected: descriptor.model, actual: row.model }`.
- Primera fila con `dim != descriptor.dim` o `vector_len != descriptor.dim` → `DimensionMismatch`.
- Consulta **vectorial** (knn / hybrid / `query_text` / `search_similar_*`) ejecuta la guardia **antes** de `nearest_to`.
- Escritura sobre tabla **no vacía**: misma guardia, para no mezclar espacios. Tabla vacía: la escritura estampa el descriptor activo.
- `reindex` **omite** la guardia de consulta: su trabajo es reescribir filas heterogéneas.
- Apertura: conserva `embedding_dim_of` contra schema 384 (`SchemaIncompatible` si el `FixedSizeList` no es 384).

Consultas **no** vectoriales (`get_by_id`, filtros sin embedding) no exigen la guardia de modelo.

## 8. Satélite: resolución del puerto y `reindex`

### 8.1 Resolución productiva

1. Empaquetar `EmbeddingProviderLayers`:
   - `so` = `SDDIA_EMBEDDING_PROVIDER`
   - `instance` / `global` = `embedding.provider` leído con el mismo helper jerárquico *read-only* (claves de bóveda; OS gana si ya está en el entorno)
   - `binding` = `None` (no hay fila SSOT; **prohibido** default hashing)
2. `EmbeddingDiFactory`:
   - registrar `gemini-embedding-001` → `GeminiHttpEmbedder` (clave resuelta §5)
   - registrar `local-hashing` **solo** si el id ya seleccionado es `local-hashing`
   - registrar `ollama` solo con opt-in §4.5
3. `factory.resolve(&layers)` → `Arc<dyn EmbeddingPort>`. Fallo → envelope satélite `success: false`.
4. Tests `--lib` del satélite: `SDDIA_EMBEDDING_PROVIDER=local-hashing` **o** inyección directa; **0** red y **0** clave real (**L-TESTPORT**).

Las ops actuales (`evolution.*`, `preferences.*`, `thought.*`, `atoms.*`) abren repos con ese `Arc`.

### 8.2 Operación `reindex` (**L-REINDEX** / **L-TABLE** / AC-4)

Request:

| Campo | Regla |
|-------|-------|
| `operation` | `reindex` |
| `repository_path` | obligatorio |
| `table` | `evolution` \| `memory_atoms` \| `thought_graph_collection` \| `preferences` \| `user_preferences` \| `all` |
| `dry_run` | bool; default `false` |

Mapeo:

| `table` request | Física |
|-----------------|--------|
| `evolution` | `evolution` |
| `memory_atoms` | `memory_atoms` |
| `thought_graph_collection` | `thought_graph_collection` |
| `preferences` / `user_preferences` | `user_preferences` |
| `all` | las cuatro; ausente → entrada `skipped: true`, `reindexed_count: 0`, **sin** error |

Tabla explícita ausente (no `all`) → error de operación.

Algoritmo por tabla presente:

1. Abrir repo con el puerto activo (`open_with_embedder`).
2. Recorrer filas. Heterogénea = `embedding_model` ≠ descriptor.model **o** `embedding_dim` ≠ descriptor.dim.
3. `dry_run: true`: contar heterogéneas en `reindexed_count`; **0** `merge_insert`; **0** compact; fingerprint de versión Lance / recuento de filas invariante.
4. `dry_run: false`: re-embeber solo heterogéneas; preservar `id`, `atom_id`, `status`, `superseded_by`, `payload`, `updated_at_unix_s` (y análogos: `node_id`, `preference_id`, `revision_id`, polarity, content, …). Estampar descriptor activo. 429: reintento §4.3; si aborta a mitad, una nueva ejecución reanuda (filas ya homogéneas se omiten).
5. Idempotencia: segunda pasada `reindexed_count == 0`.
6. Tras mutación real: `compact_versions` de esa tabla.

Resultado mínimo:

```json
{
  "operation": "reindex",
  "table": "memory_atoms",
  "dry_run": false,
  "reindexed_count": 0,
  "skipped_homogeneous": 0,
  "compacted": true
}
```

Modo `all`: array `tables[]` con el mismo esquema por tabla, incluyendo `skipped`.

Texto de re-embed por tabla: atoms → `atom_embed_text` desde `payload` JSON parseado; evolution → `payload`; thought → `content`; preferences → `canonical_embedding_text`.

### 8.3 `compact_versions` preferences (**L-COMPACT**)

Añadir en `LanceDbPreferenceAdapter` el mismo par Compact+Prune que atoms/evolution/thought. `evolution.compact_versions` **puede** aceptar `table: preferences` y incluirla en `all` (coherencia operativa). `reindex` compacta preferences aunque el compact legado no se amplíe; Dedalo **exige** ambas cosas: homólogo en el repo **y** `reindex` lo invoca. Ampliar `resolve_compact_table` es el camino preferido para que `all` de compact no deje fuera `user_preferences`.

## 9. Criterios de aceptación y oráculos mecánicos

Ningún AC se verifica **solo** con grep manual al cierre. Cada oráculo es test o subcomando `sddia-qa`.

| ID | Criterio | Oráculo mecánico ejecutable |
|----|----------|-----------------------------|
| **AC-1** | Adaptador pasa `embedding_contract_suite` contra mock `outbound_lab` sin red externa; vectores L2 dim 384; `descriptor().model == "gemini-embedding-001"` | Test `--lib` `gemini-http-embed`: servidor mock local + `SDDIA_LAB_MOCK_GEMINI_URL`; `embedding_contract_suite(&embedder)`; asserts descriptor |
| **AC-2** | Clave inyectable o `GEMINI_API_KEY`; satélite OS ≻ jerarquía; 0 fugas; 0 B `sddia-io`; 0 deps `execute-process`/`sddia-aduana` | Tests `--lib` crate + satélite (precedencia, redacción, secreto ausente en salida); tests que parsean Cargo.toml del alcance; evidencia `skill:git-manager` diff `SddIA/sddia-io/` vs `origin/main` vacío |
| **AC-3** | 0 `LocalHashingEmbedder` hardcodeado en rutas productivas; mismatch → `ModelMismatch` / `DimensionMismatch` | Test `--lib` por repo: tabla hashing + puerto mock modelo distinto → `ModelMismatch`; fila `embedding_dim` distinto → `DimensionMismatch`; test satélite/`include_str` de fuentes productivas (excl. `cfg(test)`) sin `LocalHashingEmbedder` |
| **AC-4** | `reindex` en 4 tablas + `all`/`skipped`; preserva campos; idempotente; `dry_run` no muta | Tests `--lib` satélite con hashing inyectado: fixture heterogéneo; dry_run; segunda pasada `reindexed_count == 0`; `all` omite ausentes |
| **AC-5** | Comando `--lib` exacto de la semilla verde; diff `sddia-io` 0 B; `verify-compiled-capsules` invariante | Ese comando con `RUSTFLAGS="-Dwarnings"`; diff git-manager; `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. **Sin** número mágico |

Oráculos auxiliares (no sustituyen AC): test `extract_atom_payload_text` (orden, ausencia de ruido JSON, fallback `atom_id`, `EmptyInput`); test compact preferences idempotente; Ollama apagado = 0 llamadas.

### 9.1 Ola 0 — oráculo primero (`KZ-PRM-01`)

Antes de cualquier cambio productivo de Ola 1, Tekton captura `docs/features/mem3-p2-semantic-adapter-reindex/oracle-red.log` ejecutando el comando AC-5 y los tests nombrados. En baseline el crate `gemini-http-embed` no existe y el satélite no tiene target lib: la captura **debe** quedar en rojo. Sin `oracle-red.log` **no** se autoriza Ola 1.

Baseline hermético (porcelain, raíz sin `.events`/`orchestration`/`telemetry`/`_lab`, `systemctl --user`, tests con entorno limpio) se registra en `execution.md` al inicio de forja.

### 9.2 Invariantes de cierre

- **KA-TOR-01** / **L-CAPSULE**: radio satélite (1 binario cuyo digest incluye path-deps Lance + `gemini-http-embed`).
- `execution.md` sin literales prohibidos de cierre documental.
- `validacion.md` mapa plano `AC-n: APTO`.
- 0 ficheros nuevos en `docs/todos/`.
- Git solo `skill:git-manager`.

## 10. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/tools/gemini-http-embed/**` | Crate lib HTTP + suite mock + clave + Ollama opt-in |
| `SddIA/tools/lancedb-memory-adapter/**` | lib+bin; DI; helper clave; `reindex`; tests |
| `SddIA/tools/lancedb-memory-adapter.md` | Documentar `reindex` / compact preferences |
| `SddIA/infrastructure/adapters/lancedb_*_repo/**` | Inyección, sello, guardia, extract, compact preferences |
| `SddIA/Cargo.lock` | Alta del crate (ureq ya presente) |
| `docs/features/mem3-p2-semantic-adapter-reindex/{spec,plan,implementation,execution,validacion,oracle-red.log,oracle-green.log}` | Blueprint + forja + oráculos |

**Fuera de touchpoints:** `SddIA/sddia-io/**`, `SddIA/core/memory/**` (salvo recompilación), `SddIA/sddia-core/**`, `SddIA/engine/execute-process/**` (salvo recompilar `-p` si el digest lo exige; **0** diff de handlers), `capability-bindings.md`, `CognitiveMemoryPort` contrato, `docs/todos/`.

Kernel y fábrica AUT-347 se **consumen**, no se reabren.

## 11. Blast radius de cápsulas

`verify-compiled-capsules` cuenta crates con `src/main.rs`. `gemini-http-embed` lib-only **no** suma binario.

Recompilar con `-p` (sin `--workspace`), `CARGO_TARGET_DIR=SddIA/target`:

- Obligatorio: `lancedb-memory-adapter`.
- Cualquier otra cápsula cuyo digest de fuente (path-deps) cambie al mutar repos Lance o el satélite. Hoy `execute-process` y `sddia-qa` **no** path-dependen de los `lancedb_*_repo`; si el oráculo marca stale, rebuild `-p` de ese nombre. El Done es el invariante AC-5, no una lista congelada.

Resellar `release` y `profile: "debug"`. Radio declarado KA-TOR-01: satélite (1 binario) + invariante.

## 12. Fuera de alcance

- HTTP/ML/`ureq` en `sddia-core-memory` o `sddia-core`.
- Fallback implícito a `LocalHashingEmbedder`.
- Reabrir `CognitiveMemoryPort`, MEM-01…05, MEM2 o el contrato AUT-347.
- Encender Ollama por defecto o exigir red externa en `--lib`.
- Mutar `sddia-io`; handlers / `match process_name` / deps nuevas en `execute-process`.
- Semillas Kaizen en `docs/todos/`.
- Reescribir la columna persistida `payload`.

## 13. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM3-P2, O1–O5, AC-1…AC-5) |
| Semilla | **PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX** / refine `8759eb30-555c-4ae1-bf3f-e60aac9ed7ca` |
| Tracker | **AUT-348** (Linear, proyecto `core`) |
| Dependencia | **AUT-347** / `docs/features/embedding-port-contract/` APTO |
| Espejo HTTP | `SddIA/tools/gemini-http-infer` |
| Espejo DI | `sddia-core/src/ports/embedding/embedding_factory.rs` |
| Convención clave | `sddia-aduana/src/core/env.rs` (solo convención; 0 dep) |
| Patrón | `[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]` ssot-paths-resolution |
| Sucesor | Ola 3 (3/3) fuera de este PBI |
