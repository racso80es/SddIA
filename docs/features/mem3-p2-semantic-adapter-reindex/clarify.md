---
feature_name: mem3-p2-semantic-adapter-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
purpose: Estabilización Mayeuta — PBI-CORE-MEM3-P2 adaptador semántico gemini-embedding-001@384, guardia fail-closed y reindex LanceDB
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/mem3-p2-semantic-adapter-reindex
persist_ref: docs/features/mem3-p2-semantic-adapter-reindex
pbi_ref: AUT-348
document_id: PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX
execution_id: "78bcbec2-3fdb-4677-bcc2-51c9733cf0b3"
refinement_execution_id: "8759eb30-555c-4ae1-bf3f-e60aac9ed7ca"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: mem3-p2-semantic-adapter-failclosed-reindex
open_decisions: 0
depends_on:
  - AUT-347
baseline_sha: e1887e18
---

# Clarificación — mem3-p2-semantic-adapter-reindex

Transcript Mayeuta (2026-12-26). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX** / tracker **AUT-348** (`refine-item` `8759eb30-555c-4ae1-bf3f-e60aac9ed7ca`, verdict `refined`, `open_questions: []`).
Dependencia cerrada: **AUT-347** / **PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI** (`embedding-port-contract`, `validacion.md` global APTO; canal `accept-pr` 2026-12-26).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-348.jsonl`.
Baseline DoR semilla: `857d7cf2`. Anclaje Filtro A en árbol vivo: `e1887e18` (workspace-init recreó `feat/mem3-p2-semantic-adapter-reindex` desde `main`; AUT-347 ya aterrizado).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `mem3-p2-semantic-adapter-reindex` |
| Rama | `feat/mem3-p2-semantic-adapter-reindex` |
| `persist_ref` | `docs/features/mem3-p2-semantic-adapter-reindex` |
| `document_id` | `PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX` |
| Tracker | **AUT-348** (Linear) |
| `execution_id` | `78bcbec2-3fdb-4677-bcc2-51c9733cf0b3` |
| Refine previo | `8759eb30-555c-4ae1-bf3f-e60aac9ed7ca` — DoR feature cerrado |
| Dependencias | **AUT-347** (puerto `EmbeddingPort` + descriptor + errores + suite) — APTO y presente en árbol |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `sddia-core-memory` exporta `EmbeddingPort`, `EmbeddingDescriptor`, `EmbeddingError` y `embedding_contract_suite` | `SddIA/core/memory/src/lib.rs`; módulo `embedding/{port,descriptor,error,contract_suite}.rs` |
| `EmbeddingError` ya tiene `ModelMismatch`, `DimensionMismatch`, `EmptyInput`, `ProviderUnavailable`, `InvalidResponse` | `SddIA/core/memory/src/embedding/error.rs` |
| `LocalHashingEmbedder` implementa `EmbeddingPort` (`local-hashing` / `sddia-local-hashing-v1` / `384` / `l2`) y sigue siendo el único builder registrado en `EmbeddingDiFactory` | `inference_binding.rs`; `sddia-core/src/ports/embedding/embedding_factory.rs` |
| Suite contractual exige determinismo, `dim` del descriptor, L2 si `norm == "l2"` y `EmptyInput` en vacío/espacios | `embedding/contract_suite.rs` |
| `0` crate `gemini-http-embed`; `gemini-http-infer` es tool binaria `ureq` + `outbound_lab` + `GEMINI_API_KEY` | listado `SddIA/tools/`; `gemini-http-infer/{Cargo.toml,src/main.rs}` |
| `sddia-io` reexporta `outbound_lab::{lab_mock_gemini_url, lab_mock_outbound_enabled}`; mock URL vía `SDDIA_LAB_MOCK_GEMINI_URL` | `SddIA/sddia-io/src/{lib.rs,outbound_lab.rs}` |
| `load_hierarchical_env_merged` vive en `sddia-aduana` (`OS` gana si ya está; bóveda local sobre global); **no** está en `sddia-io` | `SddIA/engine/sddia-aduana/src/core/env.rs` |
| Satélite `lancedb-memory-adapter` instancia `LocalHashingEmbedder` en `evolution.store`, `evolution.ingest_telemetry` y `thought.search` | `SddIA/tools/lancedb-memory-adapter/src/main.rs` |
| Los 4 `lancedb_*_repo` hashean en rutas productivas: átomos (`embed_text` / `atom_embed_input` JSON crudo), evolution (`embed_event`), thought (`generate_embedding`), preferences (`resolve_embedding` / query_text) | `infrastructure/adapters/lancedb_{atoms,evolution,thought,preferences}_repo/src/lib.rs` |
| Esquemas Lance ya persisten `embedding_model` (`Utf8`), `embedding_dim` (`UInt16`), `embedding_norm` (`Utf8`); las escrituras estampan constantes hashing (`EMBEDDING_MODEL` / `EMBEDDING_DIM` / `EMBEDDING_NORM`) | mismos repos |
| `atom_to_batch` reutiliza `atom_embed_input` para **persistir** la columna `payload` (JSON serializado). `contract_suite` usa `payload: json!({})` | `lancedb_atoms_repo/src/lib.rs`; `cognitive/contract_suite.rs` |
| `compact_versions` existe en atoms, evolution y thought (`Table::optimize`, pin `lancedb = 0.37.1`); **ausente** en preferences | repos + satélite `resolve_compact_table` (`evolution\|memory_atoms\|thought_graph_collection\|all`) |
| Tabla física de preferencias: `user_preferences` (`TABLE_PREFERENCES`); la semilla nombra el modo `preferences` | `lancedb_preferences_repo/src/lib.rs` |
| `Cargo.toml` workspace: `tools/*` en `members`; `lancedb-memory-adapter` **fuera** de `default-members`; `gemini-http-infer` sí está en `default-members` | `SddIA/Cargo.toml` |
| `lancedb-memory-adapter` es crate bin-only (`[[bin]]`, tests en `src/main.rs`, sin `[lib]`) | `tools/lancedb-memory-adapter/Cargo.toml` |
| Bindings de memoria apuntan a `tool:lancedb-memory-adapter`; `0` fila `embedding:*` | `SddIA/core/capability-bindings.md` |
| Semilla + canal | `item.refined.md`; `.SddIA/state/tracker-outbound/AUT-348.jsonl` |
| Git porcelain | MCP `git_status`: único untracked `docs/features/mem3-p2-semantic-adapter-reindex/` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Meter HTTP/`ureq`/Gemini dentro de `sddia-core-memory` o `sddia-core` | *Contaminación termodinámica* | **L-CRATE** — crate lib HTTP aislado (`gemini-http-embed` propuesto) fuera de `default-members`; kernel permanece ciego. |
| L-02 | Fallback silencioso a `LocalHashingEmbedder` si falta clave, mock o proveedor | *Degradación implícita* | **L-FAILCLOSED** — `ProviderUnavailable` / mismatch; hashing solo por inyección explícita de test o selección explícita. |
| L-03 | Crear variante paralela `EmbeddingModelMismatch` | *Duplicar contrato AUT-347* | **L-GUARD** — usar `EmbeddingError::ModelMismatch` y `DimensionMismatch` existentes. |
| L-04 | Consultar/abrir tablas hashing con puerto semántico y devolver vecinos | *Mezcla de espacios vectoriales* | **L-GUARD** — fail-closed al abrir/consultar si `embedding_model` o dimensión ≠ puerto activo. |
| L-05 | Reescribir `atom_embed_input` y con ello la columna persistida `payload` | *Ruptura de store / contract_suite* | **L-PAYLOAD** — `payload` sigue JSON serializado; `extract_atom_payload_text` solo alimenta el embedding; `{}` → `atom_id: <id>`. |
| L-06 | Atribuir `load_hierarchical_env_merged` a `sddia-io` o depender de `sddia-aduana`/`execute-process` | *DoR B1 roto* | **L-KEY** — crate: `api_key` inyectable o `std::env::var("GEMINI_API_KEY")`; satélite: helper local read-only OS ≻ jerarquía de repo; 0 secretos en logs. |
| L-07 | Encender Ollama/OpenAI-compatible por defecto | *Red no pedida* | **L-OLLAMA** — opt-in explícito; apagado = 0 llamadas; fallo = `ProviderUnavailable`. |
| L-08 | Reindexar tablas inexistentes como error, o mutar en `dry_run` | *Operación insegura* | **L-REINDEX** — `all` omite ausentes (`skipped`); `dry_run: true` no muta; segunda pasada `reindexed_count == 0`. |
| L-09 | Asumir `compact_versions` en preferences o dejar de compactar tras reindex | *Hueco vivo* | **L-COMPACT** — invocar compact donde exista; Dedalo confirma o añade homólogo en preferences. |
| L-10 | Nombrar `table: preferences` contra el id físico `user_preferences` sin mapeo | *Desajuste de contrato satélite* | **L-TABLE** — el modo `preferences` de `reindex` opera sobre `TABLE_PREFERENCES` (`user_preferences`); Dedalo fija el alias. |
| L-11 | Diff en `sddia-io`, handlers P7 o binario extra KA-TOR-01 | *Alcance inflado* | **L-IO** / **L-P7** / **L-CAPSULE**. |
| L-12 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-348`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-13 | Tratar el comando `--lib` de la semilla como verde vacío sobre el satélite bin-only | *Oráculo hueco* | **L-ORACLE** — el AC de paquetes permanece; Dedalo hace ejecutable el oráculo (p. ej. target lib de tests) sin relajar ACs. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Sobre AUT-347, entregar adaptador semántico `gemini-embedding-001` @ Matryoshka `384` L2, inyectar `Arc<dyn EmbeddingPort>` en los 4 repos LanceDB y en `lancedb-memory-adapter`, guardar fail-closed modelo/dimensión y ofrecer `reindex` idempotente/resumible. |
| **L-CRATE** | Crate workspace member lib-only, nombre propuesto `gemini-http-embed` (Dedalo confirma), deps previstas `sddia-core-memory`, `sddia-io` (solo `outbound_lab`), `serde`, `serde_json`, `ureq` 2; `0` deps a `execute-process` / `sddia-qa` / `sddia-aduana`; `0` binario nuevo. |
| **L-GEMINI** | Implementa `EmbeddingPort` con `:embedContent` / `:batchEmbedContents`, `outputDimensionality: 384`, normalización L2 en cliente, `descriptor().model == "gemini-embedding-001"`. |
| **L-MOCK** | Tests/suite contra `outbound_lab` (`lab_mock_gemini_url` / `lab_mock_outbound_enabled`) sin red externa. |
| **L-KEY** | Resolución B1 de `GEMINI_API_KEY` según semilla; 0 exposición de secretos. |
| **L-OLLAMA** | Endpoint local opcional desactivado por defecto. |
| **L-INJECT** | Inyección `Arc<dyn EmbeddingPort>` en atoms/evolution/thought/preferences + satélite; 0 `LocalHashingEmbedder` hardcodeado en rutas productivas. |
| **L-STAMP** | Cada fila nueva/reindexada estampa `descriptor.model`, `descriptor.dim`, `descriptor.norm` reales. |
| **L-EXTRACT** | `extract_atom_payload_text` pura/determinista en `lancedb_atoms_repo` con las reglas de la semilla + test unitario (orden, ausencia de ruido JSON, fallback, `EmptyInput`). |
| **L-PAYLOAD** | Columna `payload` conserva JSON; el fallback `atom_id` aplica solo al texto de embedding. |
| **L-GUARD** | Guardia fail-closed con `ModelMismatch` / `DimensionMismatch`; Dedalo elige si la dim se verifica por ancho de vector o por columna, sin romper tablas 384 existentes. |
| **L-REINDEX** | Operación satélite `reindex` con `table` ∈ `evolution\|memory_atoms\|thought_graph_collection\|preferences\|all`, `dry_run`, re-embed solo filas heterogéneas, preservación de campos, reintento/resumen ante HTTP 429. |
| **L-TABLE** | `preferences` → tabla física `user_preferences`. |
| **L-COMPACT** | Tras reindex sin pérdida, `compact_versions` donde exista; preferences: confirmar o añadir. |
| **L-TESTPORT** | Tests `--lib` de repos/satélite inyectan hashing o mock; no exigen red ni clave real. |
| **L-IO** | `0 B` de diff en `SddIA/sddia-io/`. |
| **L-P7** | `0` handlers nuevos y `0` ramas nuevas en `match process_name` de `execute-process`. |
| **L-CAPSULE** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; radio KA-TOR-01: satélite (1 binario); prohibido conteo mágico. |
| **L-ORACLE** | Comando AC de la semilla es contrato de Done; Dedalo evita `--lib` hueco en crate bin-only. |
| **L-DEP** | Bloqueante **AUT-347** — APTO y símbolos vivos. |
| **L-TRACKER** | Canal **AUT-348**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | El adaptador semántico pasa `embedding_contract_suite` contra servidor mock `outbound_lab` (`outbound_lab::{lab_mock_gemini_url, lab_mock_outbound_enabled}`) sin acceso a red externa, devolviendo vectores `L2`-normalizados de dimensión `384` con `descriptor().model == "gemini-embedding-001"`. |
| **AC-2** | La resolución de `GEMINI_API_KEY` verifica: precedencia OS + respaldo jerárquico local en `lancedb-memory-adapter` (helper *read-only* sin depender de `sddia-aduana`/`execute-process`), clave `api_key` inyectable o `std::env::var("GEMINI_API_KEY")` en `gemini-http-embed`, `0` exposición de secretos en logs ni stdout, `0 B` de diff en `SddIA/sddia-io/` y `0` deps de los crates del alcance hacia `execute-process` o `sddia-aduana`. |
| **AC-3** | Ninguna ruta productiva de `lancedb-memory-adapter` ni de los 4 `lancedb_*_repo` instancia `LocalHashingEmbedder` de forma hardcodeada; si una tabla contiene filas de un modelo o dimensión distintos al activo, la consulta vectorial falla *fail-closed* con `EmbeddingError::ModelMismatch` o `EmbeddingError::DimensionMismatch` según corresponda. |
| **AC-4** | La operación `reindex` sobre `evolution`, `memory_atoms`, `thought_graph_collection`, `preferences` y modo `all` (con omit limpio de tablas inexistentes, `skipped`) re-embebe filas heterogéneas preservando `id`, `atom_id`, `status`, `superseded_by`, `payload` y `updated_at_unix_s`, es idempotente en segunda ejecución (`reindexed_count == 0`) y respeta `dry_run: true` sin mutar el store. |
| **AC-5** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p gemini-http-embed -p lancedb-memory-adapter -p sddia-infrastructure-lancedb-atoms -p sddia-infrastructure-lancedb-evolution -p sddia-infrastructure-lancedb-thought -p sddia-infrastructure-lancedb-preferences --lib` pasa en verde, `git diff origin/main -- SddIA/sddia-io/` es `0 B`, y `sddia-qa verify-compiled-capsules --json` cumple `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): suite contractual contra mock; tests de resolución de clave sin fugas; assert de ausencia de `LocalHashingEmbedder` en rutas productivas; tests de guardia mismatch; tests `reindex`/`dry_run`/idempotencia/`all`+`skipped`; test `extract_atom_payload_text`; `verify-compiled-capsules` / KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma AUT-347 vivo, hashing productivo aún acoplado, hueco `reindex`, ausencia de `compact_versions` en preferences y crate semántico aún inexistente.
Nombre final del crate, layout de inyección, forma de verificar dimensión, alias `preferences`→`user_preferences`, compactación de preferences y empaquetado del oráculo `--lib` del satélite los fija Dedalo respetando **L-CRATE** / **L-FAILCLOSED** / **L-GUARD** / **L-PAYLOAD** / **L-REINDEX** / **L-TABLE** / **L-ORACLE** / **L-IO** / **L-P7**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-CORE-MEM3-P2 / AUT-348), este `clarify.md`, `objectives.md`, `process/feature.md`, `SddIA/core/memory/src/embedding/*`, `ports/embedding/*`, repos `lancedb_*_repo`, `tools/lancedb-memory-adapter`, `tools/gemini-http-infer`, `sddia-io/src/outbound_lab.rs`, `sddia-aduana/src/core/env.rs` (solo convención), custodia AUT-347.

Restricciones no relajables: crate HTTP aislado; fail-closed sin fallback hashing; guardia con variantes reales de `EmbeddingError`; payload persistido intacto; `reindex` idempotente/`dry_run`/`all`; `0 B` `sddia-io`; P7; invariante cápsulas sin número mágico; 0 abs host; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
