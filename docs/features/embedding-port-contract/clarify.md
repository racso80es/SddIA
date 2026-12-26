---
feature_name: embedding-port-contract
created: "2026-12-26"
updated: "2026-12-26"
process: feature
purpose: Estabilización Mayeuta — PBI-CORE-MEM3-P1 EmbeddingPort DI, EmbeddingDescriptor y embedding_contract_suite
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/embedding-port-contract
persist_ref: docs/features/embedding-port-contract
pbi_ref: AUT-347
document_id: PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI
execution_id: "31b7d05b-8abd-4711-8e7d-82bac786ec2b"
refinement_execution_id: "629283fe-e0cb-4a9b-aaec-a1e93c716070"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: embedding-port-contract-kernel-blind-di-failclosed
open_decisions: 0
depends_on: []
baseline_sha: 857d7cf2
---

# Clarificación — embedding-port-contract

Transcript Mayeuta (2026-12-26). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI** / tracker **AUT-347** (`refine-item` `629283fe-e0cb-4a9b-aaec-a1e93c716070`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: tracker Linear (`AUT-347`).
Baseline DoR: `857d7cf2` (refine sobre `add7e77c`; workspace-init recreó `feat/embedding-port-contract` desde `main`; anclaje Filtro A en árbol vivo).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `embedding-port-contract` |
| Rama | `feat/embedding-port-contract` |
| `persist_ref` | `docs/features/embedding-port-contract` |
| `document_id` | `PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI` |
| Tracker | **AUT-347** (Linear) |
| `execution_id` | `31b7d05b-8abd-4711-8e7d-82bac786ec2b` |
| Refine previo | `629283fe-e0cb-4a9b-aaec-a1e93c716070` — DoR feature cerrado |
| Dependencias | Ninguna bloqueante (`depends_on: []`) |
| Stop planning | esta parada: `clarify.md` + `objectives.md`; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `sddia-core-memory` exporta `EMBEDDING_DIM = 384`, trait `EmbeddingGenerator` (asociado `type Error`) y reexporta `LocalHashingEmbedder` | `SddIA/core/memory/src/lib.rs` |
| `LocalHashingEmbedder` implementa `EmbeddingGenerator` + `SemanticInference`; `hashing_embed` + `validate_embedding_dim`; modelo `sddia-local-hashing-v1`, norma `l2` | `SddIA/core/memory/src/services/inference_binding.rs` |
| Texto vacío/espacios hoy falla como `MemoryStoreError::EmbeddingFailed { reason: "empty input" }` — **no** existe `EmbeddingError` | `inference_binding.rs` + `error.rs` |
| `MemoryStoreError` permanece: `DimensionMismatch`, `SchemaIncompatible`, `StoreCorrupt`, `EmbeddingFailed`, `Io` | `SddIA/core/memory/src/error.rs` |
| `0` símbolo `EmbeddingPort` / `EmbeddingDescriptor` / `embedding_contract_suite` en el crate memoria (solo `cognitive/` con `CognitiveMemoryPort` + `run_cognitive_memory_contract_suite`) | `lib.rs`, `cognitive/mod.rs`, `cognitive/port.rs`, `cognitive/contract_suite.rs` |
| `SddIA/core/memory/Cargo.toml`: `hex`, `semver`, `serde`, `serde_json`, `sha2`, `thiserror` — `0` HTTP/red/ML/`tokio` | Cargo memoria |
| `sddia-core` ya depende de `sddia-core-memory` + `sddia-io`; `0` HTTP/ML/`tokio` | `SddIA/sddia-core/Cargo.toml` |
| `ports/mod.rs`: `pub mod cognitive_memory` **sin** reexport glob (solo `event_manager` tiene glob) | `SddIA/sddia-core/src/ports/mod.rs` |
| Reexport cognitivo: `sddia-core` ← `sddia_core_memory::cognitive::*` + `MemoryDiFactory` kernel-safe (builders inyectados; **sin** lectura de bóveda) | `ports/cognitive_memory/mod.rs`, `memory_factory.rs` |
| Precedencia MAN-36 de memoria vive en `execute-process` (`SDDIA_MEMORY_PROVIDER` / `memory.provider`) | `memory_provider_resolve.rs` |
| Bindings SSOT: `memory:evolution-store` / `pref-vector` / `thought-graph` → `tool:lancedb-memory-adapter`; **ninguna** fila `embedding:*` ni clave `embedding.provider` | `SddIA/core/capability-bindings.md` |
| Acoplamiento productivo vivo a hashing: satélite `lancedb-memory-adapter` (`embed_event` / `generate_embedding`) y `lancedb_atoms_repo` (`embed_text` vía `LocalHashingEmbedder`) | `tools/lancedb-memory-adapter/src/main.rs`, `infrastructure/adapters/lancedb_atoms_repo/src/lib.rs` |
| `sddia-io` permanece crate I/O (`serde*`, `schemars`, `uuid`) | `SddIA/sddia-io/Cargo.toml` |
| Semilla + canal | `item.refined.md`; tracker Linear `AUT-347` (refine-item + lifecycle feature) |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Reutilizar `EmbeddingGenerator` (`type Error` asociado) como puerto DI | *No object-safe* | **L-PORT** — nace `EmbeddingPort: Send + Sync` object-safe (`Arc<dyn EmbeddingPort>` / `&dyn EmbeddingPort`); `EmbeddingGenerator` se conserva por compatibilidad. |
| L-02 | Sustituir `MemoryStoreError` o romper call-sites hashing existentes | *Ruptura de contrato* | **L-COMPAT** — `MemoryStoreError` y `EmbeddingGenerator` permanecen; `EmbeddingError` es enum nuevo. |
| L-03 | Meter HTTP/ML/`tokio`/LanceDB en `sddia-core-memory` o `sddia-core` “para el proveedor semántico” | *Contaminación termodinámica* | **L-DEPS** — ambos Cargo mantienen `0` deps HTTP/red/ML/`tokio`. Este PBI **no** introduce el proveedor semántico. |
| L-04 | Fallback silencioso a `LocalHashingEmbedder` si el selector falta, es desconocido o el constructor falla | *Degradación implícita* | **L-FAILCLOSED** — `Err(EmbeddingError::ProviderUnavailable { .. })`; hashing solo por selección explícita o tests `--lib`. |
| L-05 | Copiar I/O de bóveda (`.dev/.env`, `capability-bindings.md`) dentro del Shared Kernel | *Kernel deja de ser ciego* | **L-FACTORY** — fábrica kernel-safe: registra constructores y resuelve un id **ya seleccionado**; fail-closed. La lectura MAN-36 de capas (espejo `memory_provider_resolve.rs`) no arrastra red/`tokio` al kernel; Dedalo fija el empaquetado de valores resueltos respetando precedencia SO → instancia → global → binding. |
| L-06 | Recablear satélite, átomos, ingest o preferencias al nuevo puerto en este PR | *Acreción Ola 3 (2/3, 3/3)* | **L-SCOPE** — este corte define puerto, descriptor, errores, hashing-as-port, suite, reexport y fábrica. Cutover productivo queda fuera. |
| L-07 | Añadir handlers / ramas `match process_name` / deps en `execute-process` | *Violación P7 Cero Engorde* | **L-P7** — `0` handlers nuevos, `0` casos nuevos en `match process_name`, `0` deps nuevas en `execute-process/Cargo.toml`. |
| L-08 | Diff en `sddia-io` “por helpers” | *Alcance inflado* | **L-IO** — `0 B` de diff en `SddIA/sddia-io/`. |
| L-09 | Fijar `42/42` u otro conteo mágico de binarios | *Oráculo frágil* | **L-CAPSULE** — invariante `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| L-10 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-347`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Definir en `sddia-core-memory` el puerto DOMAIN_BLIND object-safe `EmbeddingPort`, `EmbeddingDescriptor`, `EmbeddingError` y `embedding_contract_suite`; implementar `EmbeddingPort` sobre `LocalHashingEmbedder`; reexportar y exponer fábrica DI kernel-safe en `sddia-core` con selector `SDDIA_EMBEDDING_PROVIDER` / `embedding.provider` y fail-closed. |
| **L-PORT** | `pub trait EmbeddingPort: Send + Sync` con `embed_text`, `embed_batch` y `descriptor() -> EmbeddingDescriptor`. |
| **L-DESC** | `EmbeddingDescriptor { provider, model, dim, norm }` serializable (`Debug, Clone, PartialEq, Eq, Serialize, Deserialize`). |
| **L-ERR** | `EmbeddingError` (`thiserror`; `Debug, Clone, PartialEq, Eq`) incluye al menos `ModelMismatch`, `DimensionMismatch`, `EmptyInput`, `ProviderUnavailable`, `InvalidResponse`. |
| **L-HASH** | `LocalHashingEmbedder` implementa `EmbeddingPort` (`provider: "local-hashing"`, `model: "sddia-local-hashing-v1"`, `dim: 384`, `norm: "l2"`) reutilizando `hashing_embed` y `validate_embedding_dim`. |
| **L-SUITE** | `pub fn embedding_contract_suite(port: &dyn EmbeddingPort)` sin I/O: vectores no nulos y finitos; determinismo y cardinalidad de `embed_batch` (lote vacío → `Ok` de longitud 0); `descriptor().dim` = longitud de cada vector; L2 cuando `norm == "l2"`; texto vacío o solo espacios → `EmptyInput`. |
| **L-REEXPORT** | `sddia-core` reexporta puerto, descriptor, errores, `LocalHashingEmbedder` y suite (espejo `ports/cognitive_memory/mod.rs`). Layout de módulo lo fija Dedalo; **prohibido** `pub use embedding::*` si colisiona con el glob de `event_manager`. |
| **L-SELECTOR** | Claves: `SDDIA_EMBEDDING_PROVIDER` (SO) y `embedding.provider` (bóveda). Precedencia MAN-36: entorno → bóveda de instancia → bóveda global → binding registrado. |
| **L-FAILCLOSED** | Proveedor ausente, desconocido, no registrado o constructor fallido → `ProviderUnavailable`. Hashing nunca es fallback implícito. |
| **L-COMPAT** | `EmbeddingGenerator` + `MemoryStoreError` intactos. Call-sites productivos hashing permanecen en este corte. |
| **L-DEPS** | `0` HTTP/red/ML/`tokio` en Cargo de `sddia-core-memory` y `sddia-core`. |
| **L-IO** | Cero diff en `sddia-io`. |
| **L-P7** | Checklist P7: `0` handlers nuevos, `0` ramas nuevas en `match process_name`, `0` deps nuevas en `execute-process`. |
| **L-CAPSULE** | Tras forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Blast radius de implementación: recompilar con `-p` (sin `--workspace`) los binarios dependientes de `sddia-core-memory` listados en la semilla y resellar `release` + `debug` antes de DCC. |
| **L-BATCH** | `embed_batch(&[])` es éxito con vector de salida vacío (cardinalidad coherente). |
| **L-TRACKER** | Canal **AUT-347**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `EmbeddingPort` es object-safe (`Arc<dyn EmbeddingPort>`), `Send + Sync` y DOMAIN_BLIND, con `embed_text`, `embed_batch`, `descriptor() -> EmbeddingDescriptor { provider, model, dim, norm }` y `EmbeddingError::{ModelMismatch, DimensionMismatch, EmptyInput, ProviderUnavailable, InvalidResponse}` tipados. |
| **AC-2** | `LocalHashingEmbedder` implementa `EmbeddingPort` (`sddia-local-hashing-v1`, `dim: 384`, `norm: "l2"`) y `embedding_contract_suite(&LocalHashingEmbedder)` pasa en verde en `< 1 ms` sin red ni I/O. |
| **AC-3** | `sddia-core` reexporta puerto, descriptor, errores y suite, y expone fábrica DI kernel-safe por selector `SDDIA_EMBEDDING_PROVIDER` / `embedding.provider` bajo precedencia MAN-36 con fail-closed (sin fallback silencioso a hashing). |
| **AC-4** | Cargo de `sddia-core-memory` y `sddia-core` mantienen `0` deps HTTP/red/ML/`tokio`; `git diff origin/main -- SddIA/sddia-io/` vacío (`0 B`); `0` handlers nuevos, `0` ramas nuevas en `match process_name` y `0` deps nuevas en `execute-process` (P7). |
| **AC-5** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-core-memory -p sddia-core --lib` pasa en verde para suite contractual y tests de fábrica DI. |
| **AC-6** | En implementación: compilación selectiva `-p` de los binarios dependientes de `sddia-core-memory` en `CARGO_TARGET_DIR=SddIA/target`, resellado `release` y `profile: "debug"`, y `sddia-qa verify-compiled-capsules --json` con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` antes de DCC. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests `--lib` de suite + fábrica; assert object-safety; assert fail-closed; assert Cargo/P7/`sddia-io`; `verify-compiled-capsules` / KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma ausencia del puerto, acoplamiento hashing vivo, factory cognitiva como espejo DI y hueco de selector de embeddings.
Layout de módulos, nombre de la fábrica, forma de inyectar las capas MAN-36 y fila de binding (si Dedalo la declara necesaria para el último peldaño) se fijan en diseño respetando **L-FACTORY** / **L-FAILCLOSED** / **L-SELECTOR** / **L-P7** / **L-SCOPE**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-CORE-MEM3-P1 / AUT-347), este `clarify.md`, `objectives.md`, `SddIA/core/memory/src/{lib.rs,error.rs,services/inference_binding.rs,cognitive/*}`, `SddIA/sddia-core/src/ports/{mod.rs,cognitive_memory/*}`, `memory_provider_resolve.rs`, `capability-bindings.md`.

Restricciones no relajables: puerto object-safe DOMAIN_BLIND; hashing solo explícito; fail-closed; `MemoryStoreError`/`EmbeddingGenerator` intactos; `0` HTTP/ML/`tokio` en núcleo; `0 B` `sddia-io`; P7; sin cutover productivo de satélite/átomos; invariante cápsulas sin número mágico; sin KM ni `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Precedencia MAN-36 (bóveda / entorno)
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
