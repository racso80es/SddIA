---
feature_name: memory-batch-embed-lazy-port
created: "2026-12-29"
updated: "2026-12-29"
process: feature
base: main
scope: "Override GeminiHttpEmbedder::embed_batch vía :batchEmbedContents (tope 100); reindex por lote ×4 con merge_insert multi-fila; compact/status sin proveedor ni clave; 0 B sddia-io y SddIA/core/memory; P7; KA-TOR-01 satélite"
branch_name: feat/memory-batch-embed-lazy-port
persist_ref: docs/features/memory-batch-embed-lazy-port
pbi_ref: AUT-353
refinement_execution_id: "b167f380-96b0-4de8-9e5b-ff133a887c9f"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: memory-batch-embed-lazy-port-batch-reindex-lazy-port
depends_on: []
baseline_sha: e996e678
tracker_channel: "linear:AUT-353"
execution_id: "c153db7e-c690-4550-b393-126a6a4b5732"
---
# Especificación técnica — memory-batch-embed-lazy-port

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla refinada **AUT-353** (refine `b167f380-…`, verdict `refined`, `open_questions: []`). Canal tracker: `.SddIA/state/tracker-outbound/AUT-353.jsonl`.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `SddIA/core/memory/src/embedding/port.rs` | `embed_batch` default: lote vacío → `Ok([])`; si no, `embed_text` en bucle | **0 B** en el puerto (**L-IO**). Gemini debe sobrescribir |
| `EmbeddingError` | `ModelMismatch` / `DimensionMismatch` / `EmptyInput` / `ProviderUnavailable` / `InvalidResponse`. **No** existe variante de cardinalidad | Cardinalidad batch → `InvalidResponse` (**L-BATCH**) |
| `SddIA/tools/gemini-http-embed/src/lib.rs` | `impl EmbeddingPort` solo `embed_text` + `descriptor`. `gemini_embed_one` usa `:embedContent`. Si `lab_mock_gemini_url()` o `lab_mock_outbound_enabled()` → atajo `deterministic_mock_embedding` **sin HTTP**. `post_json` ya reintenta 429 (`MAX_429_RETRIES = 5`). `parse_embedding_values` acepta `/embedding/values` o `/embeddings/0/values`, exige dim 384 y L2 | Override `embed_batch`; tests AC-1 **deben** hacer HTTP real al mock local (**L-LAB**) |
| `GeminiEmbedConfig` | `api_key`, `base_url`, `timeout_secs`, `use_ollama`, `ollama_url`. **0** campo de chunk | Añadir `batch_chunk_size` (D5) |
| `lancedb_evolution_repo` `reindex_embeddings` | Heterogénea → `embed_text(&event.payload)` → `upsert_unchecked` → `merge_insert(&["id"])` **por fila** | Lote + `embed_batch` + un `merge_insert` multi-fila (**L-REINDEX**) |
| `lancedb_atoms_repo` `reindex_embeddings` | `atom_embed_text` + `embed_text` + `merge_atom_unchecked` (`merge_insert(&["id"])`) por fila | Igual |
| `lancedb_thought_repo` `reindex_embeddings` | `embed_text(&thought.content)` + `upsert_unchecked` (`merge_insert(&["node_id"])`) por fila | Igual |
| `lancedb_preferences_repo` `reindex_embeddings` | `canonical_embedding_text` + `embed_text` + `upsert_unchecked` (`merge_insert(&["revision_id"])`) por fila | Igual |
| `compact_versions` ×4 | `open_table` + `optimize(Compact/Prune)`. **0** uso de `embedder` | Compact no necesita puerto (**L-LAZY**) |
| Adaptadores | `embedder: Arc<dyn EmbeddingPort>` obligatorio. `open()` hashing solo `#[cfg(test)]` | `open_maintenance` sin puerto (**L-FAILCLOSED**) |
| `lancedb-memory-adapter` `run` | `store.embedding_status` early-return. Luego `resolve_embedding_port(&repo)?` **ansioso**. `evolution.compact_versions` abre con `open_with_embedder` | Diferir puerto; compact vía `open_maintenance` (**L-LAZY** / **L-AC3**) |
| Tests satélite | `fixture_repo` fija `SDDIA_EMBEDDING_PROVIDER=local-hashing`. Compact/status actuales asumen proveedor | Tests AC-3 **sin** esas vars |
| `sddia-io/src/outbound_lab.rs` | `lab_mock_gemini_url` / `lab_mock_outbound_enabled` | Consumo; **0 B** (**L-IO** / **L-LAB**) |
| `lancedb-memory-adapter.md` | Documenta que solo `store.embedding_status` evita el embedder; compact sigue fail-closed | Actualizar la misma cápsula |
| Git porcelain MCP | `?? docs/audits/AUT-353.md`; `?? docs/features/memory-batch-embed-lazy-port/` | Persistencia documental de esta fase |
| AUT-348 / AUT-349 | Cutover, guardia, `reindex` idempotente, status lazy | No reabrir (**L-SCOPE**) |

## 1. Contexto y decisión

AUT-348 dejó el adaptador semántico, la guardia fail-closed y `reindex` idempotente. El default de `embed_batch` sigue siendo secuencial; Gemini no llama `:batchEmbedContents`; los cuatro repos reindexan fila a fila; `evolution.compact_versions` sigue detrás de `resolve_embedding_port` y de `open_with_embedder`.

Este corte habilita batch HTTP real, escritura por lote y compact/status sin proveedor ni clave.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** |
| Batch HTTP | **L-BATCH** / **L-LAB** |
| Reindex por lote | **L-REINDEX** / **L-SEM** |
| Lazy port | **L-LAZY** / **L-AC3** / **L-FAILCLOSED** |
| Ollama fuera de AC | **L-OLLAMA** |
| IO / P7 / cápsulas | **L-IO** / **L-P7** / **L-CAPSULE** |
| Tracker / Git / alcance | **L-TRACKER** / **L-GIT** / **L-SCOPE** |

**Decisiones Dedalo que Mayeuta dejó abiertas (D5):**

1. **Chunk por defecto:** `DEFAULT_BATCH_CHUNK = 100`. `GeminiEmbedConfig.batch_chunk_size: usize` default `100`. Resolución efectiva: si el valor es `0`, usar `100`; si es `> 100`, recortar a `100`. Env opcional `SDDIA_EMBEDDING_BATCH_CHUNK` (entero); ausente o inválido → default. El tope `100` es duro (**L-BATCH**).
2. **Mock HTTP de `:batchEmbedContents`:** servidor `std::net::TcpListener` en `127.0.0.1:0` (hilo de test; **0** crate HTTP nuevo). Request: `POST` cuyo path contiene `:batchEmbedContents`. Cuerpo: `requests[]` con un ítem por texto (`model: models/gemini-embedding-001`, `content.parts[].text`, `outputDimensionality: 384`). Respuesta feliz: `{ "embeddings": [ { "values": [f32; 384] }, … ] }` con cardinalidad igual al chunk. El mock puede devolver vectores **sin** normalizar (oráculo L2), `429` seguido de `200`, cardinalidad distinta o dim ≠ 384. Tests AC-1 fijan `SDDIA_LAB_MOCK_GEMINI_URL` a esa URL y **prohíben** el atajo in-process: `embed_batch` debe emitir HTTP real. El atajo `deterministic_mock_embedding` permanece solo para la suite existente cuando **no** hay URL mock (compat AUT-348). `embed_text` productivo no se reabre salvo parseo compartido.
3. **Apertura compact sin puerto:** cada uno de los 4 adapters gana `pub fn open_maintenance(path) -> Result<Self, …>`. El campo pasa a `embedder: Option<Arc<dyn EmbeddingPort>>`. `open_with_embedder` sigue inyectando `Some(embedder)`. `open_maintenance` conecta, `ensure_table` (schema 384) y deja `embedder: None`. `compact_versions` usa solo `self.db`. Cualquier método que embeba o aplique guardia: si `embedder` es `None` → error fail-closed (`ProviderUnavailable` / storage), **nunca** `LocalHashingEmbedder`. `open()` hashing permanece `#[cfg(test)]`.
4. **Orquestación de lote/commit:** constante de repo `REINDEX_BATCH_SIZE = 100`. Algoritmo: escanear, separar homogéneas, partir heterogéneas en chunks de 100. Por chunk: extraer textos → `embed_batch` → si `len(vectors) != len(chunk)` abortar el lote **sin** persistir ese chunk → un único `merge_insert` multi-fila (mismo key que hoy) estampando descriptor activo. `dry_run`: **0** `embed_batch`, **0** `merge_insert`. Fallo a mitad: chunks ya persistidos quedan homogéneos; reanudación omite homogéneas (**L-SEM**). Tests de reanudación pueden invocar un helper `reindex_embeddings_batched(dry_run, batch_size)` visible en `cfg(test)` con `batch_size` 2; la API pública productiva usa 100.

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  SAT["lancedb-memory-adapter\nrun"] --> ST["store.embedding_status\nsin puerto"]
  SAT --> CP["evolution.compact_versions\nopen_maintenance"]
  SAT --> REST["resto de ops\nresolve_embedding_port lazy"]
  REST --> PORT["Arc dyn EmbeddingPort"]
  PORT --> GEM["GeminiHttpEmbedder\nembed_batch :batchEmbedContents"]
  GEM --> MOCK["outbound_lab mock HTTP local"]
  REST --> RX["reindex_embeddings ×4"]
  RX --> B["chunks ≤ 100"]
  B --> PORT
  B --> MI["merge_insert multi-fila"]
  CP --> R1["4 lancedb_*_repo"]
  RX --> R1
```

Reglas de capas:

1. **Kernel / I/O:** `0 B` en `SddIA/core/memory` y `SddIA/sddia-io`.
2. **`gemini-http-embed`:** única pieza HTTP del alcance; override de `embed_batch`.
3. **Repos:** batch `embed_batch` + `merge_insert` por lote; `open_maintenance` para compact.
4. **Satélite:** status ya lazy; compact sin resolver puerto ni abrir con embedder; resto de ops sigue fail-closed.
5. **Prohibido:** fallback hashing; mutar default del puerto; diff I/O o kernel; handlers P7; `docs/todos/`; batch Ollama como AC.

## 3. `GeminiHttpEmbedder::embed_batch` (**L-BATCH** / **L-LAB** / AC-1)

### 3.1 Contrato

```rust
fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbeddingError>;
```

| Entrada | Comportamiento |
|---------|----------------|
| `texts` vacío | `Ok(vec![])` **sin** HTTP |
| algún ítem `trim` vacío | `EmptyInput` fail-fast **antes** de red |
| Gemini (`use_ollama == false`) | partir en chunks de tamaño efectivo §1.1; un POST `:batchEmbedContents` por chunk |
| Ollama | secuencial `ollama_embed_one` (fuera de AC; **L-OLLAMA**) |

URL Gemini:

```
POST {base}/v1beta/models/gemini-embedding-001:batchEmbedContents
```

Si `lab_mock_gemini_url()` es `Some`, `{base}` es esa URL (igual que `with_config` ya hace para `embed_text`).

### 3.2 Parseo, L2, dim, cardinalidad

- Extraer `embeddings` array. Ausente o no array → `InvalidResponse`.
- `embeddings.len() != chunk.len()` → `InvalidResponse { reason: "batch cardinality mismatch" }`.
- Cada ítem: `values` longitud `EMBEDDING_DIM` (`384`); si no → `DimensionMismatch`.
- L2 cliente por vector: norma 0 o no finita → `InvalidResponse`; si no, dividir. Reutilizar `l2_normalize`.
- Concatenar chunks en el orden de entrada.

### 3.3 429 y transporte

Reutilizar `post_json` (5 reintentos, backoff, `Retry-After` ≤ 30 s). Agotado → `ProviderUnavailable { reason: "http-status-429" }`. 401/403/5xx/transporte → `ProviderUnavailable`. JSON inválido → `InvalidResponse`.

### 3.4 Camino lab

| Condición | `embed_batch` |
|-----------|----------------|
| `SDDIA_LAB_MOCK_GEMINI_URL` presente | HTTP real al mock; **prohibido** devolver `deterministic_mock_embedding` sin POST |
| Solo `SDDIA_LAB_MOCK_OUTBOUND` (sin URL) | puede sintetizar vectores deterministas por texto (suite AUT-348); no sustituye los tests AC-1 |
| Productivo | HTTP a Google; exige clave |

Tests `--lib` **sin** red externa. `Debug` sigue redactando la clave.

## 4. Reindex por lote ×4 (**L-REINDEX** / **L-SEM** / AC-2)

Texto de re-embed (intactos respecto a AUT-348):

| Repo | Texto | Clave `merge_insert` |
|------|-------|----------------------|
| evolution | `event.payload` | `id` |
| atoms | `atom_embed_text` | `id` |
| thought | `thought.content` | `node_id` |
| preferences | `canonical_embedding_text` | `revision_id` |

Algoritmo común:

1. Recorrer filas; homogénea (`model` y `dim` = descriptor) → `skipped_homogeneous += 1`.
2. Heterogénea → acumular. `dry_run` → solo contar `reindexed_count`.
3. `dry_run == false`: chunks de `REINDEX_BATCH_SIZE` (100). Por chunk: `embed_batch` → validar cardinalidad → construir `RecordBatch` de N filas preservando campos ajenos al sello/vector → **un** `merge_insert`.
4. Segunda pasada: `reindexed_count == 0`.
5. Corte a mitad de lote: error del puerto o de Lance aborta; filas ya estampadas no se reprocesan.

`reindex` del satélite sigue exigiendo puerto (no entra en AC-3). Tras mutación real, compact post-reindex se conserva como hoy.

Spy de test: `EmbeddingPort` que cuenta `embed_batch` / `embed_text`. Reindex de N>1 heterogéneas: `embed_batch` ≥ 1 y `embed_text == 0` en ese camino.

## 5. Lazy port y compact sin clave (**L-LAZY** / **L-AC3** / **L-FAILCLOSED** / AC-3)

### 5.1 `run`

```text
si op == store.embedding_status → status RO (ya vivo)
si op == evolution.compact_versions → compact sin resolve_embedding_port
resto → resolve_embedding_port fail-closed + match actual
```

`evolution.compact_versions` (tabla concreta o `all`) abre cada repo con `open_maintenance`. **0** `open_with_embedder`. **0** `LocalHashingEmbedder`.

### 5.2 Criterio AC-3

Con `SDDIA_EMBEDDING_PROVIDER` y `GEMINI_API_KEY` **ausentes** (y sin `local-hashing` en fixture):

- `store.embedding_status` → éxito.
- `evolution.compact_versions` → éxito.

`reindex`, `evolution.store`, `atoms.query`, etc. **siguen** fallando si el proveedor no está resuelto (**L-AC3**).

Tests satélite AC-3: fixture de cúmulo **sin** sembrar proveedor; `remove_var` de ambas claves; no inyectar hashing.

### 5.3 Documentación de cápsula

Actualizar `SddIA/tools/lancedb-memory-adapter.md`: `evolution.compact_versions` y `store.embedding_status` concluyen sin proveedor. Misma cápsula; **0** tool nueva. Si el `.md` está indexado, la mutación de genoma va por `action:execute-process` → `entity-manager` (**KZ-PRM-04**); Dedalo no edita el genoma en esta fase.

## 6. Criterios de aceptación y oráculos mecánicos

Ningún AC se verifica **solo** con grep manual al cierre. Cada oráculo es test o subcomando `sddia-qa`.

| ID | Criterio | Oráculo mecánico ejecutable |
|----|----------|-----------------------------|
| **AC-1** | `embed_batch` POST `:batchEmbedContents`; chunks ≤ 100; L2; 429; mock HTTP local | Tests `--lib` `gemini-http-embed`: `ac1_embed_batch_posts_batch_embed_contents`, `ac1_embed_batch_chunks_over_100` (101 textos → 2 POST de 100+1), `ac1_embed_batch_respects_configured_chunk`, `ac1_embed_batch_l2_normalizes_each_vector`, `ac1_embed_batch_retries_http_429`, `ac1_embed_batch_rejects_cardinality_or_dim`. Servidor local + `SDDIA_LAB_MOCK_GEMINI_URL`. Assert de path HTTP |
| **AC-2** | `reindex_embeddings` ×4: `embed_batch` + `merge_insert` por lote; `dry_run`; idempotencia; reanudación | Tests `--lib` por repo: spy de puerto; `dry_run` no llama embed ni muta; segunda pasada `reindexed_count == 0`; helper `batch_size=2` + fallo en 2.º lote deja el primero homogéneo y el resto reanudable |
| **AC-3** | compact y status éxito sin `SDDIA_EMBEDDING_PROVIDER` ni `GEMINI_API_KEY`; puerto solo si la op embebe | Tests `--lib` satélite `ac3_compact_and_status_succeed_without_provider_or_key`; `ac3_reindex_still_requires_provider` |
| **AC-4** | `0 B` `SddIA/sddia-io` y `SddIA/core/memory`; `--lib` verde crates afectados | `skill:git-manager` diff de ambos paths vs `origin/main` vacío; comando §6.1 con `RUSTFLAGS="-Dwarnings"` |
| **AC-5** | KA-TOR-01 invariante | `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. **Sin** número mágico |

### 6.1 Comando AC-4

```text
RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml \
  -p gemini-http-embed \
  -p lancedb-memory-adapter \
  -p sddia-infrastructure-lancedb-atoms \
  -p sddia-infrastructure-lancedb-evolution \
  -p sddia-infrastructure-lancedb-thought \
  -p sddia-infrastructure-lancedb-preferences \
  --lib
```

### 6.2 Ola 0 — oráculo primero (`KZ-PRM-01`)

El comando AC-4 en baseline **puede** estar verde (tests viejos). Eso **no** autoriza Ola 1. T0 añade **solo** los tests nuevos nombrados de §6; la captura `docs/features/memory-batch-embed-lazy-port/oracle-red.log` debe quedar en rojo (assert fallido o símbolo ausente: `embed_batch` sin `:batchEmbedContents`, reindex aún por `embed_text`, compact aún exige proveedor). Sin `oracle-red.log` **no** se autoriza código productivo.

Baseline hermético (porcelain, raíz sin `.events`/`orchestration`/`telemetry`/`_lab`, `systemctl --user`, tests con entorno limpio) se registra en `execution.md` al inicio de forja.

### 6.3 Invariantes de cierre

- **KA-TOR-01** / **L-CAPSULE**: radio declarado 1 binario `lancedb-memory-adapter`; Done = invariante.
- `execution.md` sin literales prohibidos de cierre documental.
- `validacion.md` mapa plano `AC-n: APTO`.
- 0 ficheros nuevos en `docs/todos/`.
- Git solo `skill:git-manager`.

## 7. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/tools/gemini-http-embed/src/lib.rs` | Override `embed_batch`; chunk; parse batch; tests mock HTTP |
| `SddIA/infrastructure/adapters/lancedb_*_repo/src/lib.rs` | Reindex por lote; `open_maintenance`; `Option<embedder>` |
| `SddIA/tools/lancedb-memory-adapter/src/lib.rs` | Lazy `run`; compact vía maintenance; tests AC-3 |
| `SddIA/tools/lancedb-memory-adapter.md` | Documentar compact/status sin proveedor (entity-manager si indexado) |
| `docs/features/memory-batch-embed-lazy-port/{spec,plan,implementation,execution,validacion,oracle-red.log,oracle-green.log}` | Blueprint + forja + oráculos |

**Fuera de touchpoints:** `SddIA/sddia-io/**`, `SddIA/core/memory/**`, default `EmbeddingPort::embed_batch`, handlers / `match process_name` de `execute-process`, batch Ollama como AC, `docs/todos/`, reabrir AUT-347/348/349.

## 8. Blast radius de cápsulas

`gemini-http-embed` es lib-only (**0** `main.rs`) → no incrementa `crate_count`.

Recompilar con `-p` (sin `--workspace`), `CARGO_TARGET_DIR=SddIA/target`:

- Obligatorio: `lancedb-memory-adapter` (path-dep de gemini + 4 repos).
- Cualquier otra cápsula stale. El Done es el invariante AC-5.

Resellar `release` y `profile: "debug"`. Radio declarado: 1 binario satélite.

Si se muta `lancedb-memory-adapter.md` indexado: `sddia-qa audit-eda-coverage --scan --json` con `orphan_count == 0` o backfill canónico.

## 9. Fuera de alcance

- Mutar `EmbeddingPort::embed_batch` default o el kernel.
- Fallback implícito a `LocalHashingEmbedder`.
- Ampliar AC-3 a todas las ops del satélite.
- Batch Ollama / red Gemini real en `--lib`.
- Handlers P7; semillas Kaizen en `docs/todos/`.
- Reabrir puerto/DI, cutover, guardia o QA/consulta bounded.

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM3-P3B, O1–O5, AC-1…AC-5) |
| Semilla | `.SddIA/workspaces/refine-item/b167f380-96b0-4de8-9e5b-ff133a887c9f/item.refined.md` |
| Tracker | **AUT-353** / `.SddIA/state/tracker-outbound/AUT-353.jsonl` |
| Predecesores | AUT-348 `docs/features/mem3-p2-semantic-adapter-reindex/`; AUT-349 `docs/features/mem3-p3-bounded-query-qa-reindex/` |
| Proceso | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| Patrón | `[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]` ssot-paths-resolution |
| Norma | `features-documentation-pattern` v1.3.0; `rust-warning-gate` |
