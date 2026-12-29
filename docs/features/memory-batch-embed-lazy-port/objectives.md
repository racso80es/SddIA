---
feature_name: memory-batch-embed-lazy-port
created: "2026-12-29"
updated: "2026-12-29"
process: feature
branch_name: feat/memory-batch-embed-lazy-port
persist_ref: docs/features/memory-batch-embed-lazy-port
pbi_ref: AUT-353
execution_id: "c153db7e-c690-4550-b393-126a6a4b5732"
refinement_execution_id: "b167f380-96b0-4de8-9e5b-ff133a887c9f"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: memory-batch-embed-lazy-port-batch-reindex-lazy-port
phase: Estabilización de Requisitos
agents: mayeuta
depends_on: []
baseline_sha: e996e678
---

# Objetivos — memory-batch-embed-lazy-port

## Misión

Eliminar el cuello de botella fila-a-fila de `reindex` y la resolución ansiosa de `EmbeddingPort` en `lancedb-memory-adapter`, habilitando batching HTTP real mediante `:batchEmbedContents`, escritura por lote `merge_insert` en los 4 repositorios LanceDB y resolución *lazy* del proveedor de embeddings para operaciones de mantenimiento físico sin vectores.

**Por qué:** AUT-348 dejó el adaptador semántico, la guardia fail-closed y `reindex` idempotente, pero `GeminiHttpEmbedder` sigue sin sobrescribir `embed_batch` (usa el default secuencial del puerto y `:embedContent` por texto) y los 4 `lancedb_*_repo` reindexan con `embed_text` + un commit por fila. En el satélite, `store.embedding_status` ya evita el proveedor, mientras `evolution.compact_versions` sigue detrás de `resolve_embedding_port` y de `open_with_embedder`. Sin este corte, reindexar sigue costando 1 HTTP y 1 commit por fila, y el mantenimiento físico falla con `embedding provider unresolved` cuando `SDDIA_EMBEDDING_PROVIDER` no está definido.

## Punto objetivo

> **O-MEM3-P3B:** `reindex_embeddings` deja de emitir 1 petición HTTP y 1 commit por fila; `GeminiHttpEmbedder` embebe por `:batchEmbedContents` en chunks de tope 100; `evolution.compact_versions` y `store.embedding_status` concluyen sin proveedor ni clave; `sddia-io` y `SddIA/core/memory` permanecen intactos y las cápsulas cumplen el invariante KA-TOR-01.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Override `GeminiHttpEmbedder::embed_batch` con `:batchEmbedContents`, chunks ≤ 100, L2, 429, mock HTTP local | Mutar el default de `EmbeddingPort::embed_batch` o el kernel |
| `reindex_embeddings` ×4 con `embed_batch` + `merge_insert` por lote | Seguir con `embed_text` + commit por fila |
| Conservar `dry_run`, idempotencia y reanudación tras fallo parcial de lote | Relajar guardia de modelo/dim o reescribir campos persistidos ajenos al sello |
| Lazy `resolve_embedding_port` para ops que sí requieren embeddings | Fallback a `LocalHashingEmbedder` para compact/status |
| AC-3: `evolution.compact_versions` y `store.embedding_status` sin `SDDIA_EMBEDDING_PROVIDER` ni `GEMINI_API_KEY` | Ampliar AC-3 a todas las operaciones del satélite |
| `0 B` `sddia-io` y `SddIA/core/memory`; P7 `0` handlers nuevos | Handlers nuevos / ramas `match process_name` |
| KA-TOR-01 por invariante; radio declarado 1 binario satélite | Conteo mágico de binarios como Done |
| Provider Linear: `pbi_ref: AUT-353` | Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Batch HTTP `:batchEmbedContents` con L2, 429 y mock local | AC-1 |
| **O2** | Reindex por lote ×4 con semántica intacta | AC-2 |
| **O3** | Compact y status sin proveedor ni clave | AC-3 |
| **O4** | Núcleo/I/O intactos y tests `--lib` verdes | AC-4 |
| **O5** | Cápsulas saneadas (invariante, sin conteo mágico) | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `GeminiHttpEmbedder::embed_batch` envía peticiones HTTP al endpoint `:batchEmbedContents` dividiendo entradas mayores que el tamaño de chunk configurado (tope `100`), normaliza L2 cada vector en cliente, gestiona `HTTP 429` y cuenta con tests `--lib` contra mock HTTP local (`outbound_lab`) sin acceso a red externa. |
| **AC-2** | `reindex_embeddings` en `lancedb_evolution_repo`, `lancedb_atoms_repo`, `lancedb_thought_repo` y `lancedb_preferences_repo` ejecuta `embed_batch` + `merge_insert` por lote, manteniendo idempotencia (`reindexed_count == 0` en segunda pasada), fidelidad de `dry_run` y reanudación tras fallo parcial de lote. |
| **AC-3** | `lancedb-memory-adapter` ejecuta `evolution.compact_versions` y `store.embedding_status` con éxito sin `SDDIA_EMBEDDING_PROVIDER` ni `GEMINI_API_KEY` configurados, resolviendo `EmbeddingPort` solo en operaciones que realmente requieren embeddings. |
| **AC-4** | `git diff --stat` confirma `0 B` en `SddIA/sddia-io` y `0 B` en `SddIA/core/memory`; `RUSTFLAGS="-Dwarnings" cargo test --lib` en verde en los crates afectados. |
| **AC-5** | `verify-compiled-capsules --json` (`KA-TOR-01`) pasa por invariante (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-353** (Linear; canal `.SddIA/state/tracker-outbound/AUT-353.jsonl`) |
| Semilla | refinada (`refine-item` `b167f380-…`, verdict `refined`, `open_questions: []`) |
| Dependencias | Ninguna bloqueante (`depends_on: []`) |
| Hueco Gemini | `embed_batch` no sobrescrito; `:embedContent` unitario; default secuencial del puerto |
| Hueco reindex | 4 repos: bucle `embed_text` + `merge_insert` por fila |
| Hueco lazy | `store.embedding_status` ya early-return; `evolution.compact_versions` aún resuelve puerto y abre con embedder |
| Compact vivo | `compact_versions` compacta/poda; no embebe |
| Tests satélite | `fixture_repo` fija `SDDIA_EMBEDDING_PROVIDER=local-hashing` |
| Baseline DoR | `e996e678` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `c153db7e-c690-4550-b393-126a6a4b5732` |

## No objetivos

- Reabrir `EmbeddingPort` / DI (AUT-347), cutover semántico o guardia (AUT-348), o QA/consulta bounded (AUT-349).
- Fallback implícito a `LocalHashingEmbedder`.
- Mutar `sddia-io` o `SddIA/core/memory`.
- Añadir handlers P7 o exigir red Gemini en tests `--lib`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

Ninguna bloqueante (`depends_on: []`).
SSOT: `process/feature.md`, `SddIA/core/memory/src/embedding/port.rs`, `gemini-http-embed`, 4 `lancedb_*_repo`, `lancedb-memory-adapter`.
Norma `features-documentation-pattern`.
Clarificaciones canónicas: `clarify.md`.

## Nota de implementación (plan Dedalo / Tekton)

`compact_versions` de los adapters no usa el embedder tras la apertura; el bloqueo AC-3 es la resolución ansiosa del satélite más `open_with_embedder`. `open()` con hashing está limitado a tests y no es vía productiva. El oráculo de cápsulas es el invariante AC-5, no un conteo numérico fijo. Crates `--lib` afectados previstos: `gemini-http-embed`, `lancedb-memory-adapter` y los 4 `sddia-infrastructure-lancedb-*`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
