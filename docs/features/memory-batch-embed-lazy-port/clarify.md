---
feature_name: memory-batch-embed-lazy-port
created: "2026-12-29"
updated: "2026-12-29"
process: feature
purpose: Estabilización Mayeuta — PBI AUT-353 batchEmbedContents, merge_insert por lote y EmbeddingPort lazy en lancedb-memory-adapter
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/memory-batch-embed-lazy-port
persist_ref: docs/features/memory-batch-embed-lazy-port
pbi_ref: AUT-353
execution_id: "c153db7e-c690-4550-b393-126a6a4b5732"
refinement_execution_id: "b167f380-96b0-4de8-9e5b-ff133a887c9f"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: memory-batch-embed-lazy-port-batch-reindex-lazy-port
open_decisions: 0
depends_on: []
baseline_sha: e996e678
---

# Clarificación — memory-batch-embed-lazy-port

Transcript Mayeuta (2026-12-29). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: tracker **AUT-353** (`refine-item` `b167f380-96b0-4de8-9e5b-ff133a887c9f`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-353.jsonl`.
Baseline DoR: `e996e678` (workspace-init recreó `feat/memory-batch-embed-lazy-port` desde `main`; anclaje Filtro A en árbol vivo).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `memory-batch-embed-lazy-port` |
| Rama | `feat/memory-batch-embed-lazy-port` |
| `persist_ref` | `docs/features/memory-batch-embed-lazy-port` |
| Tracker | **AUT-353** (Linear) |
| `execution_id` | `c153db7e-c690-4550-b393-126a6a4b5732` |
| Refine previo | `b167f380-96b0-4de8-9e5b-ff133a887c9f` — DoR feature cerrado |
| Dependencias | Ninguna bloqueante (`depends_on: []`) |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `EmbeddingPort::embed_batch` ya existe con default secuencial (`embed_text` en bucle; lote vacío → `Ok([])`) | `SddIA/core/memory/src/embedding/port.rs` |
| `GeminiHttpEmbedder` implementa `embed_text` vía `:embedContent` (`gemini_embed_one`) y **no** sobrescribe `embed_batch` | `SddIA/tools/gemini-http-embed/src/lib.rs` — `impl EmbeddingPort` solo `embed_text` + `descriptor` |
| `post_json` ya gestiona `HTTP 429` (`MAX_429_RETRIES = 5`); L2 cliente y `EMBEDDING_DIM` 384 ya aplican a un vector | mismo crate: `post_json`, `l2_normalize`, `parse_embedding_values` |
| AUT-348 APTO dejó como hallazgo no bloqueante: «gemini-http-embed no implementa `:batchEmbedContents`; `embed_batch` usa el default del puerto» | `docs/features/mem3-p2-semantic-adapter-reindex/validacion.md` |
| `reindex_embeddings` en los 4 repos recorre filas: `embed_text` + `merge_insert` / upsert por fila | `lancedb_evolution_repo` L393–437 / `merge_insert` L481; `lancedb_atoms_repo` L579–606 / L630; `lancedb_thought_repo` L374–416 / L446; `lancedb_preferences_repo` L562–605 / L650 |
| `store.embedding_status` ya retorna en `run` **antes** de `resolve_embedding_port` | `SddIA/tools/lancedb-memory-adapter/src/lib.rs` — early return si `op == "store.embedding_status"` |
| `evolution.compact_versions` sigue detrás de `resolve_embedding_port(&repo)?` ansioso; el adapter se abre con `open_with_embedder` | mismo `run`; `compact_*_table` exige `Arc<dyn EmbeddingPort>` |
| `compact_versions` de los 4 repos compacta/poda la tabla y **no** embebe | `open_table` + `optimize(Compact/Prune)` |
| `open()` con `LocalHashingEmbedder` está `#[cfg(test)]`; productivo = `open_with_embedder` | cabeceras de los 4 `lancedb_*_repo` |
| Tests del satélite siembran `SDDIA_EMBEDDING_PROVIDER=local-hashing` en `fixture_repo`; compact/status actuales asumen proveedor | `lancedb-memory-adapter` módulo `tests` |
| `gemini-http-embed` es lib-only y depende de `sddia-io` (consumo, no mutación) | `SddIA/tools/gemini-http-embed/Cargo.toml` |
| Satélite `lancedb-memory-adapter` es el binario que enlaza gemini + 4 repos | `SddIA/tools/lancedb-memory-adapter/Cargo.toml` |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-353.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/b167f380-96b0-4de8-9e5b-ff133a887c9f/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Dejar `embed_batch` en el default secuencial «porque el puerto ya existe» | *Cuello de botella vivo* | **L-BATCH** — `GeminiHttpEmbedder` sobrescribe `embed_batch` y llama `:batchEmbedContents` en chunks ≤ 100. |
| L-02 | Seguir reindexando fila a fila (`embed_text` + un commit por fila) | *Contrato DoR roto* | **L-REINDEX** — los 4 repos acumulan lote, invocan `embed_batch` y persisten con un `merge_insert` multi-fila. |
| L-03 | Abrir compact con `LocalHashingEmbedder` «solo para pasar sin proveedor» | *Degradación implícita / AUT-348* | **L-FAILCLOSED** — hashing no es fallback. Compact y status AC-3 no exigen proveedor ni clave. |
| L-04 | Diferir el puerto solo en `run` y seguir exigiendo embedder para abrir tablas en compact | *AC-3 hueco* | **L-LAZY** — `EmbeddingPort` se resuelve solo en operaciones que realmente requieren embeddings. Compact AC-3 no abre vía un puerto obligatorio. |
| L-05 | Ampliar AC-3 a todas las sondas RO del satélite | *Alcance inflado* | **L-AC3** — criterio 3 nombra `evolution.compact_versions` y `store.embedding_status`. Otras operaciones siguen exigiendo puerto si hoy lo necesitan. |
| L-06 | Mutar `sddia-io` o `SddIA/core/memory` «para el batch» | *Contaminación de núcleo* | **L-IO** — `0 B` en ambos. El default de `embed_batch` ya está en el puerto. |
| L-07 | Añadir handlers / ramas `match process_name` | *P7 Cero Engorde* | **L-P7** — `0` handlers nuevos. |
| L-08 | Tests `--lib` contra red Gemini real o solo mock in-process | *Oráculo frágil / DoR* | **L-LAB** — tests `--lib` de `:batchEmbedContents` contra mock HTTP local (`outbound_lab` / `SDDIA_LAB_MOCK_GEMINI_URL`) sin red externa. |
| L-09 | Romper `dry_run`, idempotencia o reanudación al pasar a lotes | *Semántica AUT-348* | **L-SEM** — `dry_run` no muta ni exige HTTP de embed; segunda pasada `reindexed_count == 0`; corte a mitad de lote se reanuda de forma segura. |
| L-10 | Fijar conteo mágico de binarios | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. Radio declarado: 1 binario `lancedb-memory-adapter`. |
| L-11 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-353`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-12 | Reabrir MEM3-P1/P2/P3, consulta bounded o slugs QA | *Acreción* | **L-SCOPE** — este corte es batch HTTP + reindex por lote + lazy port del satélite. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Eliminar el cuello fila-a-fila de `reindex` y la resolución ansiosa de `EmbeddingPort` en `lancedb-memory-adapter`, habilitando `:batchEmbedContents`, `merge_insert` por lote en los 4 repos y resolución *lazy* del proveedor para mantenimiento físico / sonda RO sin vectores. |
| **L-BATCH** | `GeminiHttpEmbedder::embed_batch` usa `:batchEmbedContents`; entradas mayores que el chunk configurado se parten (tope `100`); cada vector se normaliza L2 en cliente; se valida cardinalidad y `EMBEDDING_DIM` `384`; `HTTP 429` conserva reintentos/backoff. |
| **L-REINDEX** | `reindex_embeddings` en `lancedb_evolution_repo`, `lancedb_atoms_repo`, `lancedb_thought_repo` y `lancedb_preferences_repo` usa `embed_batch` + un `merge_insert` por lote. |
| **L-SEM** | Se preservan `dry_run` (sin mutar store), idempotencia (`reindexed_count == 0` en segunda pasada) y reanudación segura tras fallo parcial de lote. Filas homogéneas se omiten como hoy. |
| **L-LAZY** | `pub fn run` difiere `resolve_embedding_port` hasta operaciones que requieren embeddings. `evolution.compact_versions` y `store.embedding_status` concluyen con éxito sin `SDDIA_EMBEDDING_PROVIDER` ni `GEMINI_API_KEY`. |
| **L-AC3** | «Sondas equivalentes» del criterio 3 = exactamente esas dos operaciones. |
| **L-FAILCLOSED** | Sin fallback silencioso a `LocalHashingEmbedder` para saltarse el proveedor en compact/status. |
| **L-LAB** | Tests `--lib` de batch contra mock HTTP local `outbound_lab` sin red externa. |
| **L-IO** | `0 B` en `SddIA/sddia-io` y `0 B` en `SddIA/core/memory`. |
| **L-P7** | `0` handlers nuevos. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Radio declarado: binario `lancedb-memory-adapter`. Si el reseal detecta otras cápsulas stale, el Done sigue siendo el invariante KA-TOR-01. |
| **L-OLLAMA** | El camino Ollama no forma parte de los AC de este PBI; no se ensancha el alcance a un batch Ollama. |
| **L-SCOPE** | Fuera: reabrir puerto/DI AUT-347; rehacer cutover semántico/guardia AUT-348; QA `memory-store-status` / `memory-maintain` / consulta bounded AUT-349; nuevos handlers. |
| **L-TRACKER** | Canal **AUT-353**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `GeminiHttpEmbedder::embed_batch` envía peticiones HTTP al endpoint `:batchEmbedContents` dividiendo entradas mayores que el tamaño de chunk configurado (tope `100`), normaliza L2 cada vector en cliente, gestiona `HTTP 429` y cuenta con tests `--lib` contra mock HTTP local (`outbound_lab`) sin acceso a red externa. |
| **AC-2** | `reindex_embeddings` en `lancedb_evolution_repo`, `lancedb_atoms_repo`, `lancedb_thought_repo` y `lancedb_preferences_repo` ejecuta `embed_batch` + `merge_insert` por lote, manteniendo idempotencia (`reindexed_count == 0` en segunda pasada), fidelidad de `dry_run` y reanudación tras fallo parcial de lote. |
| **AC-3** | `lancedb-memory-adapter` ejecuta `evolution.compact_versions` y `store.embedding_status` con éxito sin `SDDIA_EMBEDDING_PROVIDER` ni `GEMINI_API_KEY` configurados, resolviendo `EmbeddingPort` solo en operaciones que realmente requieren embeddings. |
| **AC-4** | `git diff --stat` confirma `0 B` en `SddIA/sddia-io` y `0 B` en `SddIA/core/memory`; `RUSTFLAGS="-Dwarnings" cargo test --lib` en verde en los crates afectados. |
| **AC-5** | `verify-compiled-capsules --json` (`KA-TOR-01`) pasa por invariante (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests `--lib` de `gemini-http-embed` contra mock HTTP local (chunk/tope 100, L2, 429, cardinalidad/dim); tests de `reindex_embeddings` ×4 (lote, `dry_run`, idempotencia, reanudación); tests de `run` para compact/status **sin** proveedor ni clave; `git diff --stat` de núcleo/I/O; KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje (default secuencial de `embed_batch`; Gemini sin override; reindex fila-a-fila ×4; status ya lazy; compact aún ansioso y acoplado a `open_with_embedder`). Tamaño de chunk por defecto (≤ 100), forma del mock HTTP de `:batchEmbedContents`, API de apertura de adapters para compact sin puerto, y orquestación de lote/commit los fija Dedalo respetando **L-BATCH** / **L-REINDEX** / **L-SEM** / **L-LAZY** / **L-FAILCLOSED** / **L-LAB** / **L-IO** / **L-P7**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-353), este `clarify.md`, `objectives.md`, `process/feature.md`, `SddIA/core/memory/src/embedding/port.rs`, `SddIA/tools/gemini-http-embed/src/lib.rs`, `SddIA/tools/lancedb-memory-adapter/src/lib.rs`, los 4 `lancedb_*_repo`, custodias AUT-347 / AUT-348 / AUT-349.

Restricciones no relajables: override `embed_batch` con `:batchEmbedContents` y tope 100; reindex por lote ×4 con `dry_run`/idempotencia/reanudación; compact y status sin proveedor ni clave y sin hashing de escape; `0 B` núcleo e I/O; P7; invariante cápsulas sin número mágico; sin KM ni `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
