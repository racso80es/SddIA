---
feature_name: mem3-p3-bounded-query-qa-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
purpose: Estabilización Mayeuta — PBI-CORE-MEM3-P3 trust_tier en bounded_agent_memory, metadatos reales de embedding y reindex vía sddia-qa
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/mem3-p3-bounded-query-qa-reindex
persist_ref: docs/features/mem3-p3-bounded-query-qa-reindex
pbi_ref: AUT-349
document_id: PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX
refinement_execution_id: "016586a2-ae05-421b-89a7-f8aab0e5ee56"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: mem3-p3-bounded-query-qa-reindex
open_decisions: 0
depends_on:
  - AUT-348
baseline_sha: 11a8db4f
execution_id: "d63f0e08-b078-4085-95c2-cf982b9e3dc1"
---
# Clarificación — mem3-p3-bounded-query-qa-reindex

Transcript Mayeuta (2026-12-26). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX** / tracker **AUT-349** (`refine-item` `016586a2-ae05-421b-89a7-f8aab0e5ee56`, verdict `refined`, `open_questions: []`).
Dependencia cerrada: **AUT-348** / **PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX** (`mem3-p2-semantic-adapter-reindex`, `validacion.md` global APTO; crate `gemini-http-embed`, guardia `ModelMismatch`/`DimensionMismatch` y op `reindex` vivos en árbol).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-349.jsonl` + semilla `item.refined.md`.
Baseline DoR semilla: `857d7cf2`. Anclaje Filtro A en árbol vivo: `11a8db4f` (workspace-init recreó `feat/mem3-p3-bounded-query-qa-reindex` desde `main`; AUT-348 ya aterrizado; `head_eq_main_eq_origin: true`).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `mem3-p3-bounded-query-qa-reindex` |
| Rama | `feat/mem3-p3-bounded-query-qa-reindex` |
| `persist_ref` | `docs/features/mem3-p3-bounded-query-qa-reindex` |
| `document_id` | `PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX` |
| Tracker | **AUT-349** (Linear) |
| `execution_id` | `d63f0e08-b078-4085-95c2-cf982b9e3dc1` |
| Refine previo | `016586a2-ae05-421b-89a7-f8aab0e5ee56` — DoR feature cerrado |
| Dependencias | **AUT-348** (adaptador semántico, guardia fail-closed, `reindex` satélite) — APTO y presente en árbol |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `bounded_agent_memory_budget()` fija `top_k: Some(4)`, `max_tokens: Some(800)`, `namespace: sddia.cognitive.native`, `status: active` y **`trust_tier: None`** | `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` |
| Consulta híbrida (`query_text` o `query_embedding`) llama `hard_filter_sql(&req.budget, true)`; si `trust_tier` falta → `InvalidRequest("trust_tier required for satellite hybrid query")` | `lancedb_atoms_repo/src/lib.rs` — `hard_filter_sql` + test `hybrid_requires_trust_tier` |
| Átomos nativos proyectados por el motor usan `TrustTier::CoreSovereign` (`core_sovereign`) en `sddia.cognitive.native` | `memory_atom_project.rs` (`project_recovered_anomalies`, `project_passive_coactivation`) |
| `TrustTier` canónico: `core_sovereign` \| `user_verified` \| `external_capsule` | `SddIA/core/memory/src/cognitive/contract.rs` |
| `query_bounded_atoms` absorbe `port.query_atoms` `Err` como `BoundedMemoryOutcome::Abstain`; `record_bounded_query_and_sample` persiste esa abstención con `memory_query_error: false` | mismo módulo bounded |
| Fallo al **resolver** el puerto sí marca `memory_query_error: true` (`write_error_abstention_sample`); el hueco es el `Err` de `query_atoms` | `enrich_agent_phase_bounded_memory` |
| `BoundedQueryCapsulePort::query_atoms` traduce fallo de cápsula a `InjectedFault("atoms.query capsule failed")`; el satélite propaga `e.to_string()` del adapter (Display `model mismatch` / `dimension mismatch`) | `bounded_agent_memory.rs`; `lancedb-memory-adapter` `atoms_query` |
| `EmbeddingError` vivo: `ModelMismatch`, `DimensionMismatch`, `EmptyInput`, `ProviderUnavailable`, `InvalidResponse`. **No existe** la variante `EmbeddingModelMismatch` | `SddIA/core/memory/src/embedding/error.rs` |
| Consulta productiva sigue vía puerto/cápsula `memory.provider`; `execute-process` Cargo.toml **0** `lancedb`/`arrow`/`tokio` | `execute-process/Cargo.toml` |
| Tests AUT-307 `sample_atom` usan `TrustTier::UserVerified`; el mock in-memory no exige `trust_tier` en híbrido | tests de `bounded_agent_memory.rs` |
| `sddia-qa memory-store-status` declara `EMBEDDING_MODEL = "sddia-local-hashing-v1"` y `EMBEDDING_DIM = 384` y los estampa en **cada** tabla | `memory_store_status.rs` |
| Informe vivo `--json`: 3 tablas (`evolution`, `memory_atoms`, `thought_graph_collection`) todas con `embedding_model: sddia-local-hashing-v1` / `embedding_dim: 384`; `store_rel` relativo; `success: true` | `sddia-qa memory-store-status --json` |
| `sddia-qa` Cargo.toml: **0** deps `lancedb`/`arrow`/`tokio`; tests `cargo_toml_has_no_store_deps` en status y maintain | `SddIA/tools/sddia-qa/Cargo.toml` |
| `normalize_actions` solo admite `compact_versions` \| `import_legacy`; `reindex` hoy es acción desconocida (fail-closed) | `memory_maintain.rs` |
| `validate_table` de maintain admite `evolution\|memory_atoms\|thought_graph_collection\|all`; omitido → `all`; **no** admite `preferences` | mismo módulo |
| Satélite `reindex` exige `request.table`; omitido/null → error `request.table obligatorio para reindex`; tablas: evolution, memory_atoms, thought_graph_collection, preferences/user_preferences, all | `lancedb-memory-adapter/src/lib.rs` `resolve_reindex_table` / `op_reindex` |
| Satélite `reindex` `all` recorre las **cuatro** tablas físicas e incluye `user_preferences`; tabla ausente → `skipped: true` | mismo satélite + tests `ac4_reindex_*` |
| `evolution.ingest_telemetry` resultado vivo: `record_id`, `store_backend`, `table` (y `skipped` si already_indexed). **0** campos `embedding_model` / `embedding_dim` en el JSON del satélite | `evolution_ingest_telemetry` |
| `publish_vector_memory_indexed` emite `embedding_dim: sddia_core_memory::EMBEDDING_DIM` y **omite** `embedding_model` | `memory_evolution_ingest_core.rs` |
| Contrato evento `Vector_Memory_Indexed` v1.1.0: REQUIRED `record_id`/`store_path`/`record_class`; OPTIONAL `embedding_dim`; **sin** `embedding_model` en OPTIONAL | `SddIA/events/domain/vector-memory-indexed.md` |
| AUT-348 APTO; satélite lib+bin; `gemini-http-embed` presente; `docs/audits/AUT-348.md` en árbol | listados + `validacion.md` MEM3-P2 |
| AUT-347 APTO; AUT-307 consulta acotada APTO; AUT-306 maintain APTO; AUT-302 store-status APTO | custodias `validacion.md` |
| P7: `handlers/mod.rs` lista 30 `pub mod`; execute-process 26 deps de manifiesto; 0 Lance en orquestador | `handlers/mod.rs`; Cargo.toml |
| KA-TOR-01 vivo: `binary_count == crate_count == 42`, `stale_count: 0`, `missing_count: 0`, `success: true` | `sddia-qa verify-compiled-capsules --json` |
| Git: rama `feat/mem3-p3-bounded-query-qa-reindex`; HEAD `11a8db4f`; porcelain único untracked `docs/features/mem3-p3-bounded-query-qa-reindex/` | MCP `git_status` + `sddia-qa repo-baseline-status --json` |
| Semilla + canal | `item.refined.md`; `.SddIA/state/tracker-outbound/AUT-349.jsonl` |
| Frontmatter mínimo objectives: `feature_name`, `created`, `process`; clarify: `feature_name`, `created`, `purpose` | `features-documentation-pattern` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Dejar `trust_tier: None` y relajar `hard_filter_sql` para híbrido | *Ruptura del contrato Lance / AUT-303* | **L-TIER** — el presupuesto bounded inyecta `TrustTier::CoreSovereign`; `None` deja de ser admisible en consultas híbridas nativas. |
| L-02 | Filtrar por `user_verified` “porque los tests AUT-307 lo usan” | *Desalineación con átomos nativos* | **L-TIER** — el namespace `sddia.cognitive.native` proyectado por el motor es `core_sovereign`. Dedalo actualiza fixtures de test; no cambia el tier canónico. |
| L-03 | Seguir mapeando `query_atoms` `Err` a abstención limpia | *Observabilidad rota / fail-open cognitivo* | **L-ERR** — `Err` (incluido mismatch de modelo/dim) → `outcome: abstain` + `memory_query_error: true`. Abstención Ok sin fragmentos: `memory_query_error: false`. |
| L-04 | Crear variante `EmbeddingModelMismatch` o acoplar `LanceDbAtomsAdapter` en execute-process para ver el tipo | *Duplicar AUT-347 / P7* | **L-GUARD** — usar el `Err` observable del puerto/cápsula; las variantes reales siguen siendo `ModelMismatch` / `DimensionMismatch`. 0 adapter Lance en execute-process. |
| L-05 | Seguir reportando constantes hashing como única fuente de `memory-store-status` | *Informe falso tras cutover semántico* | **L-META** — modelo y dim **reales por tabla**; constantes prohibidas como única fuente. |
| L-06 | Meter `lancedb`/`arrow`/`tokio` en `sddia-qa` para leer el store | *Guard de deps roto* | **L-QA-DEPS** — delegación RO al satélite o metadato ligero; `cargo_toml_has_no_store_deps` permanece verde. |
| L-07 | Añadir `reindex` ejecutando Lance dentro de QA | *Acoplamiento store* | **L-REINDEX-QA** — QA delega en `memory.provider` la op `reindex` ya entregada por AUT-348. |
| L-08 | Omitir `table` y dejar que el satélite falle por `table` obligatorio | *Contrato satélite vs default QA* | **L-TABLE** — si QA omite `table`, propaga `all`. El satélite sigue exigiendo `table`. |
| L-09 | Admitir `preferences` en QA “porque el satélite `all` la incluye” o rechazar `all` por esa razón | *Alcance inflado / semántica all* | **L-TABLE** — tablas **explícitas** QA = semilla (`evolution\|memory_atoms\|thought_graph_collection\|all`). `preferences` explícita en QA → fail-closed. `all` conserva la semántica satélite (cuatro físicas). |
| L-10 | Inventar modelo/dim en execute-process porque el ingest del satélite hoy no los reporta | *Hardcode residual* | **L-VMI** — el payload lleva modelo y dim **efectivos reportados por el satélite**. Dedalo elige cómo el satélite los expone; prohibido seguir usando en exclusiva `sddia_core_memory::EMBEDDING_DIM`. |
| L-11 | Reabrir MEM3-P1/P2, hashing productivo, o consulta Tekton | *Acreción* | **L-SCOPE** — consumir AUT-348 + AUT-307; 0 cutover nuevo de embeddings; Tekton sigue sin `query_atoms`. |
| L-12 | Diff `sddia-io`, handlers P7 nuevos, o binario extra | *Alcance inflado* | **L-IO** / **L-P7** / **L-CAPSULE**. |
| L-13 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-349`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-14 | Fijar conteo mágico “2 binarios” como oráculo de Done | *Oráculo frágil* | **L-CAPSULE** — Done = `binary_count == crate_count`, `stale/missing: 0`, `success: true`. El radio declarado de la semilla (execute-process + sddia-qa) no congela `crate_count`; si Dedalo toca el satélite para metadatos, se reseala ese binario y el invariante sigue. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Sobre AUT-348, desbloquear la consulta híbrida acotada inyectando `trust_tier` canónico `core_sovereign`; distinguir error de consulta vs abstención limpia; exponer `embedding_model`/`embedding_dim` reales en QA y en `Vector_Memory_Indexed`; habilitar `reindex` en `sddia-qa memory-maintain --json` por delegación al satélite. |
| **L-TIER** | `bounded_agent_memory_budget().trust_tier = Some(TrustTier::CoreSovereign)`. Presupuesto AUT-307 (`top_k=4`, `max_tokens=800`, `max_results=4`, namespace nativo, `status=active`) se conserva. |
| **L-HYBRID** | `query_bounded_atoms` con `query_text: Some(...)` debe poder atravesar `hard_filter_sql(..., true)` sin rechazo por `trust_tier` ausente. |
| **L-ERR** | Si `port.query_atoms` devuelve `Err` (cápsula, storage, mismatch de modelo/dim referido en semilla como `EmbeddingModelMismatch`), `MemoryQuerySampleDto`: `outcome: "abstain"`, `memory_query_error: true`. Consulta Ok sin fragmentos inyectables: abstención limpia, `memory_query_error: false`. |
| **L-GUARD** | No crear `EmbeddingModelMismatch`. El puerto/cápsula sigue siendo la única puerta; execute-process no incorpora `LanceDbAtomsAdapter`. |
| **L-PORT** | Resolución y consulta productivas vía `memory.provider` / cápsula. P7: 0 deps `lancedb`/`arrow`/`tokio` en execute-process; 0 handlers nuevos. |
| **L-META** | `sddia-qa memory-store-status --json` reporta `embedding_model` y `embedding_dim` reales **por tabla**. Prohibido usar `EMBEDDING_MODEL`/`EMBEDDING_DIM` hardcodeados como única fuente del informe. |
| **L-QA-DEPS** | Obtención de metadatos: delegación RO al satélite **o** lectura de metadato ligero. `sddia-qa` mantiene 0 deps `lancedb`/`arrow`/`tokio`. DA-2: 0 rutas absolutas de host. |
| **L-REINDEX-QA** | `memory-maintain --json` admite `actions: ["reindex"]` y `dry_run` opcional; delega op `reindex` al satélite; propaga el resultado; acciones/tablas inválidas fail-closed. Compact/import previos se conservan. |
| **L-TABLE** | `table` QA explícita ∈ `evolution\|memory_atoms\|thought_graph_collection\|all`. Omitida → QA envía `all`. `preferences` no es tabla explícita de este PBI. |
| **L-VMI** | Al emitir `Vector_Memory_Indexed` desde `memory-evolution-ingest`, el payload incluye `embedding_dim` y `embedding_model` efectivos del satélite. Deja de usarse en exclusiva `sddia_core_memory::EMBEDDING_DIM`. |
| **L-EVENT** | El contrato de evento hoy no lista `embedding_model`. Dedalo alinea el payload emitido (y el `.md` de evento si el catálogo es SSOT) sin ampliar a otros emisores. |
| **L-MANIFEST** | Si el contrato IO de `memory-maintain` / `memory-store-status` vive en `capabilities_manifest.rs`, se sincroniza; no se inventan slugs nuevos. |
| **L-TEST** | Tests `--lib` de execute-process y sddia-qa no exigen red ni clave Gemini real. Fixtures bounded que deban hit híbrido/nativo usan `core_sovereign`. |
| **L-TEKTON** | Fase execution / `agent:tekton` sigue sin consultar memoria (AUT-307 intacto). |
| **L-IO** | `0 B` de diff en `SddIA/sddia-io/`. |
| **L-P7** | `0` handlers nuevos y `0` ramas nuevas en `match process_name` de `execute-process`. |
| **L-CAPSULE** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido conteo mágico de binarios como Done. |
| **L-DA2** | 0 rutas absolutas de host en JSON QA / evidencia. |
| **L-DEP** | Bloqueante **AUT-348** — APTO; `reindex` y guardia vivos. |
| **L-SCOPE** | Fuera: reabrir puerto embeddings / cutover hashing / `reindex` interno Lance; consulta en Tekton; deps store en QA; KM desde Mayeuta/Tekton/Argos. |
| **L-TRACKER** | Canal **AUT-349**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `bounded_agent_memory_budget()` incluye `trust_tier` válido y canónico (`core_sovereign`) y `query_bounded_atoms` con `query_text: Some(...)` permite la búsqueda híbrida KNN del contrato de `LanceDbAtomsAdapter` sin rechazo por `hard_filter_sql` debido a `trust_tier` ausente; si el puerto devuelve `Err` (incluido desajuste de modelo/dimensión referido como `EmbeddingModelMismatch`), `MemoryQuerySampleDto` registra `outcome: "abstain"` con `memory_query_error: true`. Una abstención limpia (consulta Ok sin fragmentos inyectables) permanece `memory_query_error: false`. |
| **AC-2** | `sddia-qa memory-store-status --json` reporta `embedding_model` y `embedding_dim` reales por tabla (no constantes hardcodeadas) con `0` rutas absolutas de host DA-2 y manteniendo en verde el test `cargo_toml_has_no_store_deps` (`0` deps `lancedb`/`arrow`/`tokio`). |
| **AC-3** | `sddia-qa memory-maintain --json` acepta `actions: ["reindex"]` (y `dry_run`), rechaza acciones/tablas inválidas *fail-closed* y propaga el resultado del satélite sin acoplar lógica LanceDB en `sddia-qa`. |
| **AC-4** | Al emitir `Vector_Memory_Indexed`, el payload incluye `embedding_dim` y `embedding_model` efectivos del satélite; deja de usarse en exclusiva `sddia_core_memory::EMBEDDING_DIM`. |
| **AC-5** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa --lib` pasa en verde, `git diff origin/main -- SddIA/sddia-io/` es `0 B`, y `sddia-qa verify-compiled-capsules --json` cumple `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): test de presupuesto con `trust_tier == CoreSovereign`; test híbrido contra adapter/cápsula sin rechazo `hard_filter_sql`; test sample `Err` → `memory_query_error: true` vs abstención limpia; informe store-status con modelo/dim no constantes; `reindex`/`dry_run`/fail-closed/default `all`; payload VMI con modelo+dim; `cargo_toml_has_no_store_deps`; `verify-compiled-capsules` / KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma AUT-348 vivo, `trust_tier: None` aún en presupuesto bounded, `Err` de consulta aún absorbido como abstención limpia, QA aún estampa hashing constante, `reindex` aún ausente en maintain, ingest satélite aún sin modelo/dim en el JSON, y VMI aún hardcodea solo `EMBEDDING_DIM`.
La forma de leer metadatos reales (op RO satélite vs metadato ligero), el enriquecimiento del resultado `evolution.ingest_telemetry` / descriptor, el mapeo exacto del `Err` de cápsula hacia el sample, la actualización de fixtures `UserVerified` → `core_sovereign`, el envelope `reindex`+`dry_run`, y si el `.md` de `Vector_Memory_Indexed` gana `embedding_model` OPTIONAL los fija Dedalo respetando **L-TIER** / **L-ERR** / **L-GUARD** / **L-META** / **L-QA-DEPS** / **L-REINDEX-QA** / **L-TABLE** / **L-VMI** / **L-IO** / **L-P7** / **L-CAPSULE**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-CORE-MEM3-P3 / AUT-349), este `clarify.md`, `objectives.md`, `process/feature.md`, `bounded_agent_memory.rs`, `memory_evolution_ingest_core.rs`, `memory_atom_project.rs`, `lancedb_atoms_repo` (`hard_filter_sql`), `lancedb-memory-adapter` (`reindex`, ingest, `atoms.query`), `sddia-qa` (`memory_store_status`, `memory_maintain`, `capabilities_manifest`), contrato `Vector_Memory_Indexed`, custodias AUT-348 / AUT-307 / AUT-306 / AUT-302.

Restricciones no relajables: `trust_tier` canónico `core_sovereign`; error de consulta ≠ abstención limpia; 0 adapter Lance en execute-process; metadatos reales por tabla; 0 deps store en QA; `reindex` por delegación; `table` omitida → `all`; VMI con modelo y dim efectivos; `0 B` `sddia-io`; P7; invariante cápsulas sin número mágico; 0 abs host; Tekton sin query; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
