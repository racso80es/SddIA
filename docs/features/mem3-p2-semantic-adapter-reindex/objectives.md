---
feature_name: mem3-p2-semantic-adapter-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
branch_name: feat/mem3-p2-semantic-adapter-reindex
persist_ref: docs/features/mem3-p2-semantic-adapter-reindex
pbi_ref: AUT-348
document_id: PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX
execution_id: "78bcbec2-3fdb-4677-bcc2-51c9733cf0b3"
refinement_execution_id: "8759eb30-555c-4ae1-bf3f-e60aac9ed7ca"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: mem3-p2-semantic-adapter-failclosed-reindex
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-347
baseline_sha: e1887e18
---

# Objetivos — mem3-p2-semantic-adapter-reindex

## Misión

Implementar, sobre el contrato de **AUT-347** (`EmbeddingPort`, `EmbeddingDescriptor`, `EmbeddingError`, `embedding_contract_suite`), un **adaptador semántico aislado** para `gemini-embedding-001` con Matryoshka `outputDimensionality: 384` y normalización `L2`; inyectar `Arc<dyn EmbeddingPort>` en los cuatro repositorios LanceDB y en `lancedb-memory-adapter`; imponer la guardia *fail-closed* ante desajuste de modelo o dimensión; y proveer `reindex` idempotente y resumible sobre el almacén vectorial LanceDB gobernado.

**Por qué:** AUT-347 dejó el puerto object-safe y la fábrica DI, pero el satélite y los cuatro `lancedb_*_repo` siguen instanciando `LocalHashingEmbedder` y estampando `sddia-local-hashing-v1`. No hay crate semántico, ni extracción textual de `atom.payload`, ni guardia por `embedding_model`, ni operación `reindex`. Sin este corte, Ola 3 no puede sustituir hashing por un espacio semántico sin mezclar vectores ni degradar en silencio.

## Punto objetivo

> **O-MEM3-P2:** El puerto activo puede ser `gemini-embedding-001` @ 384 L2 vía adaptador HTTP aislado; ninguna ruta productiva LanceDB hardcodea hashing; tablas con modelo/dim distintos fallan cerrado; `reindex` re-embebe filas heterogéneas de forma idempotente y `dry_run` no muta; `sddia-io` permanece intacto y las cápsulas cumplen el invariante KA-TOR-01.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Crate lib HTTP aislado (`gemini-http-embed` propuesto; Dedalo confirma) en `members`, fuera de `default-members` | HTTP/ML/`ureq` dentro de `sddia-core-memory` o `sddia-core` |
| `EmbeddingPort` Gemini (`:embedContent` / `:batchEmbedContents`, 384, L2 cliente) | Fallback silencioso a `LocalHashingEmbedder` |
| Mock `outbound_lab` sin red externa; Ollama/OpenAI-compatible opt-in apagado | Diff en `SddIA/sddia-io/` |
| Resolución B1 de `GEMINI_API_KEY` (inyectable / env / helper local del satélite) | Depender de `sddia-aduana` o `execute-process` desde los crates del alcance |
| Inyección `Arc<dyn EmbeddingPort>` en 4 repos + satélite; sello de descriptor real | Reabrir contrato AUT-347 / MEM-01…05 / MEM2 |
| `extract_atom_payload_text` + fallback `atom_id` solo para embedding | Reescribir la columna persistida `payload` |
| Guardia `ModelMismatch` / `DimensionMismatch` | Variante paralela `EmbeddingModelMismatch` |
| `reindex` (`table`, `dry_run`, `all`/`skipped`, 429, preservación de campos) | Mutar store en `dry_run` o fallar por tabla ausente en `all` |
| `compact_versions` post-reindex; preferences a confirmar/añadir | Handlers nuevos / P7 en `execute-process` |
| P7 + KA-TOR-01 acotado al satélite | Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Adaptador semántico + suite mock 384 L2 | AC-1 |
| **O2** | Resolución de clave sin fugas ni deps prohibidas | AC-2 |
| **O3** | Cero hashing hardcodeado; guardia fail-closed | AC-3 |
| **O4** | `reindex` idempotente, `dry_run`, `all`/`skipped` | AC-4 |
| **O5** | Tests `--lib` del alcance + `sddia-io` 0 B + cápsulas | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | El adaptador semántico pasa `embedding_contract_suite` contra servidor mock `outbound_lab` (`outbound_lab::{lab_mock_gemini_url, lab_mock_outbound_enabled}` en `SddIA/sddia-io/src/outbound_lab.rs`) sin acceso a red externa, devolviendo vectores `L2`-normalizados de dimensión `384` con `descriptor().model == "gemini-embedding-001"`. |
| **AC-2** | La resolución de `GEMINI_API_KEY` verifica: precedencia OS + respaldo jerárquico local en `lancedb-memory-adapter` (helper *read-only* sin depender de `sddia-aduana`/`execute-process`), clave `api_key` inyectable o `std::env::var("GEMINI_API_KEY")` en `gemini-http-embed`, `0` exposición de secretos en logs ni stdout, `0 B` de diff en `SddIA/sddia-io/` y `0` deps de los crates del alcance hacia `execute-process` o `sddia-aduana`. |
| **AC-3** | Ninguna ruta productiva de `lancedb-memory-adapter` ni de los 4 `lancedb_*_repo` instancia `LocalHashingEmbedder` de forma hardcodeada; si una tabla contiene filas de un modelo o dimensión distintos al activo, la consulta vectorial falla *fail-closed* con `EmbeddingError::ModelMismatch` o `EmbeddingError::DimensionMismatch` según corresponda. |
| **AC-4** | La operación `reindex` sobre `evolution`, `memory_atoms`, `thought_graph_collection`, `preferences` y modo `all` (con omit limpio de tablas inexistentes, `skipped`) re-embebe filas heterogéneas preservando `id`, `atom_id`, `status`, `superseded_by`, `payload` y `updated_at_unix_s`, es idempotente en segunda ejecución (`reindexed_count == 0`) y respeta `dry_run: true` sin mutar el store. |
| **AC-5** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p gemini-http-embed -p lancedb-memory-adapter -p sddia-infrastructure-lancedb-atoms -p sddia-infrastructure-lancedb-evolution -p sddia-infrastructure-lancedb-thought -p sddia-infrastructure-lancedb-preferences --lib` pasa en verde, `git diff origin/main -- SddIA/sddia-io/` es `0 B`, y `sddia-qa verify-compiled-capsules --json` cumple `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-348** (Linear; canal `.SddIA/state/tracker-outbound/AUT-348.jsonl`) |
| Semilla | **PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX** refinada (`refine-item` `8759eb30-…`, verdict `refined`) |
| Dependencia | **AUT-347** / MEM3-P1 — `validacion.md` global APTO; `EmbeddingPort` vivo en árbol |
| Hueco vivo | Hashing productivo en satélite y 4 repos; `0` `gemini-http-embed`; `0` `reindex`; preferences sin `compact_versions` |
| Payload átomos | `atom_embed_input` serializa JSON y hoy alimenta embedding **y** columna `payload` |
| Tabla preferences | Física `user_preferences`; modo semilla `preferences` |
| Baseline DoR semilla | `857d7cf2` |
| Anclaje Filtro A | `e1887e18` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `78bcbec2-3fdb-4677-bcc2-51c9733cf0b3` |

## No objetivos

- Introducir HTTP/ML en el kernel o mutar `sddia-io`.
- Fallback implícito a hashing.
- Reabrir `CognitiveMemoryPort`, MEM-02…05 o MEM2.
- Encender Ollama por defecto o exigir red externa en tests `--lib`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-347** (PBI-CORE-MEM3-P1) — cerrada APTO; puerto, descriptor, errores, suite y fábrica DI.
- SSOT: `process/feature.md`, `SddIA/core/memory/src/embedding/*`, repos LanceDB, `lancedb-memory-adapter`, `gemini-http-infer`, `outbound_lab`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Nota de implementación (plan Dedalo / Tekton)

El satélite es crate bin-only: el AC-5 exige que el oráculo `--lib` sea ejecutable y no un verde vacío. `reindex` modo `preferences` opera sobre `user_preferences`. Tras reindex, compactar donde exista `compact_versions`; en preferences, confirmar o añadir el homólogo. Radio KA-TOR-01: `lancedb-memory-adapter` (1 binario) + invariante, no un conteo mágico.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
