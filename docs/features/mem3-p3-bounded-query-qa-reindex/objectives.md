---
feature_name: mem3-p3-bounded-query-qa-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
branch_name: feat/mem3-p3-bounded-query-qa-reindex
persist_ref: docs/features/mem3-p3-bounded-query-qa-reindex
pbi_ref: AUT-349
document_id: PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX
refinement_execution_id: "016586a2-ae05-421b-89a7-f8aab0e5ee56"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: mem3-p3-bounded-query-qa-reindex
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-348
baseline_sha: 11a8db4f
execution_id: "d63f0e08-b078-4085-95c2-cf982b9e3dc1"
---
# Objetivos — mem3-p3-bounded-query-qa-reindex

## Misión

Desbloquear las consultas vectoriales híbridas productivas en `bounded_agent_memory` inyectando el `trust_tier` canónico de los átomos nativos (`core_sovereign` en `sddia.cognitive.native`) y evitando absorber errores de consulta como abstenciones limpias; exponer `embedding_model` y `embedding_dim` reales en `sddia-qa memory-store-status` y en `Vector_Memory_Indexed`; y habilitar la acción `reindex` desde `sddia-qa memory-maintain --json` respetando P7 y la prohibición de dependencias `lancedb`/`arrow`/`tokio` en `sddia-qa`.

**Por qué:** AUT-348 dejó el espacio semántico, la guardia fail-closed y `reindex` en el satélite. El presupuesto bounded sigue con `trust_tier: None`, así que `hard_filter_sql(..., true)` rechaza la consulta híbrida; un `Err` de `query_atoms` se registra como abstención limpia; QA informa `sddia-local-hashing-v1` / `384` por constante; `memory-maintain` no admite `reindex`; y `Vector_Memory_Indexed` sigue emitiendo solo `sddia_core_memory::EMBEDDING_DIM`. Sin este corte, Mayeuta/Dédalo/Argos no consultan memoria híbrida nativa, QA miente el modelo del almacén y el operador no puede reindexar vía QA.

## Punto objetivo

> **O-MEM3-P3:** La consulta bounded nativa lleva `trust_tier: core_sovereign` y atraviesa el filtro híbrido; un error de puerto queda como abstención con `memory_query_error: true`; QA reporta modelo/dim reales por tabla y puede pedir `reindex` al satélite; `Vector_Memory_Indexed` lleva modelo y dim efectivos; `sddia-io` permanece intacto y las cápsulas cumplen el invariante KA-TOR-01.

## Alcance

| Dentro | Fuera |
|--------|-------|
| `bounded_agent_memory_budget()` con `trust_tier: CoreSovereign`; híbrido sin rechazo por tier ausente | Relajar `hard_filter_sql` o dejar `trust_tier: None` |
| Distinguir `query_atoms` `Err` (`memory_query_error: true`) de abstención limpia | Crear variante `EmbeddingModelMismatch` o meter `LanceDbAtomsAdapter` en execute-process |
| `memory-store-status --json` con `embedding_model` / `embedding_dim` reales por tabla | Constantes hashing como única fuente del informe |
| Delegación RO / metadato ligero; 0 deps `lancedb`/`arrow`/`tokio` en `sddia-qa` | Abrir Lance desde QA |
| `memory-maintain` admite `reindex` + `dry_run`; `table` omitida → `all`; inválidos fail-closed | Implementar `reindex` Lance dentro de QA |
| Payload `Vector_Memory_Indexed` con modelo y dim efectivos del satélite | Seguir hardcodeando en exclusiva `EMBEDDING_DIM` |
| Conservar presupuesto AUT-307 (4/800) y skip Tekton | Consulta de memoria en fase execution |
| P7 + KA-TOR-01 invariante; `0 B` `sddia-io` | Handlers nuevos / número mágico de binarios como Done |
| Provider Linear: `pbi_ref: AUT-349` | Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Tier canónico + híbrido desbloqueado + error ≠ abstención limpia | AC-1 |
| **O2** | Store-status con modelo/dim reales, DA-2 y 0 deps store | AC-2 |
| **O3** | Maintain acepta `reindex`/`dry_run` y delega al satélite | AC-3 |
| **O4** | VMI con `embedding_dim` y `embedding_model` efectivos | AC-4 |
| **O5** | Tests `--lib` del alcance + `sddia-io` 0 B + cápsulas | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `bounded_agent_memory_budget()` incluye `trust_tier` válido y canónico (`core_sovereign`) y `query_bounded_atoms` con `query_text: Some(...)` permite la búsqueda híbrida KNN del contrato de `LanceDbAtomsAdapter` sin rechazo por `hard_filter_sql` debido a `trust_tier` ausente; si el puerto devuelve `Err` (incluido desajuste de modelo/dimensión referido como `EmbeddingModelMismatch`), `MemoryQuerySampleDto` registra `outcome: "abstain"` con `memory_query_error: true`. Una abstención limpia (consulta Ok sin fragmentos inyectables) permanece `memory_query_error: false`. |
| **AC-2** | `sddia-qa memory-store-status --json` reporta `embedding_model` y `embedding_dim` reales por tabla (no constantes hardcodeadas) con `0` rutas absolutas de host DA-2 y manteniendo en verde el test `cargo_toml_has_no_store_deps` (`0` deps `lancedb`/`arrow`/`tokio`). |
| **AC-3** | `sddia-qa memory-maintain --json` acepta `actions: ["reindex"]` (y `dry_run`), rechaza acciones/tablas inválidas *fail-closed* y propaga el resultado del satélite sin acoplar lógica LanceDB en `sddia-qa`. |
| **AC-4** | Al emitir `Vector_Memory_Indexed`, el payload incluye `embedding_dim` y `embedding_model` efectivos del satélite; deja de usarse en exclusiva `sddia_core_memory::EMBEDDING_DIM`. |
| **AC-5** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa --lib` pasa en verde, `git diff origin/main -- SddIA/sddia-io/` es `0 B`, y `sddia-qa verify-compiled-capsules --json` cumple `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-349** (Linear; canal `.SddIA/state/tracker-outbound/AUT-349.jsonl`) |
| Semilla | **PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX** refinada (`refine-item` `016586a2-…`, verdict `refined`) |
| Dependencia | **AUT-348** / MEM3-P2 — `validacion.md` global APTO; `reindex` y guardia vivos |
| Hueco bounded | `trust_tier: None`; híbrido nativo rechazado; `Err` de `query_atoms` → abstención con `memory_query_error: false` |
| Hueco QA status | Constantes `sddia-local-hashing-v1` / `384` en las 3 tablas vivas |
| Hueco QA maintain | Acciones solo `compact_versions` \| `import_legacy`; satélite ya tiene `reindex` y exige `table` |
| Hueco VMI | Payload con `embedding_dim` hardcode; sin `embedding_model`; ingest satélite aún no reporta descriptor |
| Guardia viva | `EmbeddingError::ModelMismatch` / `DimensionMismatch` (no existe `EmbeddingModelMismatch`) |
| Baseline DoR semilla | `857d7cf2` |
| Anclaje Filtro A | `11a8db4f` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `d63f0e08-b078-4085-95c2-cf982b9e3dc1` |

## No objetivos

- Reabrir AUT-347/AUT-348, el cutover de embeddings o la consulta Tekton.
- Relajar `hard_filter_sql` o crear `EmbeddingModelMismatch`.
- Añadir `lancedb`/`arrow`/`tokio` a `sddia-qa` o a `execute-process`.
- Mutar `sddia-io` o añadir handlers P7.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-348** (PBI-CORE-MEM3-P2) — cerrada APTO; satélite semántico, guardia y `reindex`.
- **AUT-307** — consulta acotada y presupuesto 4/800 (se conserva; se corrige el tier y el sample de error).
- **AUT-306** / **AUT-302** — slugs QA `memory-maintain` / `memory-store-status`.
- SSOT: `process/feature.md`, `bounded_agent_memory.rs`, `lancedb_atoms_repo`, `lancedb-memory-adapter`, `sddia-qa` memory-*, `vector-memory-indexed.md`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Nota de implementación (plan Dedalo / Tekton)

El satélite exige `table` en `reindex`; QA debe propagar `all` si se omite. Las tablas explícitas de este PBI no incluyen `preferences`; `all` conserva el barrido satélite de cuatro tablas. El ingest del satélite hoy no devuelve modelo/dim: Dedalo decide cómo el satélite los reporta para VMI y para store-status, sin hardcode. Los tests AUT-307 siembran `UserVerified`; si el presupuesto pasa a `core_sovereign`, los fixtures de hit nativo se alinean. Radio KA-TOR-01 declarado: `execute-process` y `sddia-qa`; si hace falta tocar el satélite para metadatos, se reseala ese binario. Done = invariante `binary_count == crate_count`, no un conteo mágico.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
