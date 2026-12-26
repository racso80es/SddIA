---
feature_name: embedding-port-contract
created: "2026-12-26"
updated: "2026-12-26"
process: feature
base: main
scope: "EmbeddingPort DOMAIN_BLIND object-safe + EmbeddingDescriptor + EmbeddingError + embedding_contract_suite; LocalHashingEmbedder as port; reexport + EmbeddingDiFactory kernel-safe MAN-36 fail-closed"
branch_name: feat/embedding-port-contract
persist_ref: docs/features/embedding-port-contract
pbi_ref: AUT-347
document_id: PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI
execution_id: "31b7d05b-8abd-4711-8e7d-82bac786ec2b"
refinement_execution_id: "629283fe-e0cb-4a9b-aaec-a1e93c716070"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: embedding-port-contract-kernel-blind-di-failclosed
depends_on: []
baseline_sha: 857d7cf2
tracker_channel: "linear:AUT-347"
---

# Especificación técnica — embedding-port-contract

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI** / canal **AUT-347** (refine `629283fe-…`, verdict `refined`, `open_questions: []`).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `SddIA/core/memory/src/lib.rs` | `EMBEDDING_DIM = 384`; trait `EmbeddingGenerator` con `type Error`; reexport `LocalHashingEmbedder`; **0** `EmbeddingPort` / `EmbeddingDescriptor` / `embedding_contract_suite` | Nace módulo `embedding/`; `EmbeddingGenerator` intacto (**L-PORT** / **L-COMPAT**) |
| `inference_binding.rs` | `LocalHashingEmbedder` implementa `EmbeddingGenerator` + `SemanticInference`; `hashing_embed` + `validate_embedding_dim`; modelo `sddia-local-hashing-v1`, norma `l2`; vacío → `MemoryStoreError::EmbeddingFailed` | Hashing implementa **además** `EmbeddingPort`; el camino legado **no** cambia de error (**L-HASH** / **L-COMPAT**) |
| `error.rs` | `MemoryStoreError::{DimensionMismatch, SchemaIncompatible, StoreCorrupt, EmbeddingFailed, Io}` | **No** se sustituye; `EmbeddingError` es enum nuevo (**L-COMPAT**) |
| `cognitive/{port,contract_suite,mod}.rs` | `CognitiveMemoryPort: Send + Sync` + `run_cognitive_memory_contract_suite` | Espejo object-safe y suite sin I/O; **no** se reabre el puerto cognitivo (**L-SCOPE**) |
| `SddIA/core/memory/Cargo.toml` | `hex`, `semver`, `serde`, `serde_json`, `sha2`, `thiserror` | `0` HTTP/red/ML/`tokio`; `thiserror` ya cubre `EmbeddingError` (**L-DEPS**) |
| `SddIA/sddia-core/Cargo.toml` | `sddia-core-memory` + `sddia-io` + `serde*` / `thiserror`; `0` HTTP/ML/`tokio` | Fábrica DI sin deps nuevas (**L-DEPS**) |
| `sddia-core/src/ports/mod.rs` | `pub mod cognitive_memory;` **sin** glob; solo `event_manager` tiene `pub use …::*` | `pub mod embedding;` **sin** `pub use embedding::*` (**L-REEXPORT**) |
| `ports/cognitive_memory/{mod,memory_factory}.rs` | Reexport wire desde `sddia_core_memory::cognitive::*` + `MemoryDiFactory` (builders inyectados; **sin** lectura de bóveda) | Espejo DI kernel-safe (**L-FACTORY**) |
| `memory_provider_resolve.rs` | Precedencia MAN-36: SO → instancia → global → binding; lecturas `std::env` + dotenv + `capability-bindings.md` | Espejo de **precedencia**; la lectura de capas **no** entra al kernel (**L-FACTORY** / **L-SELECTOR**) |
| `capability-bindings.md` | Filas `memory:*`; **ninguna** `embedding:*` ni clave `embedding.provider` | **No** añadir fila default a `local-hashing` (sería fallback implícito) (**L-FAILCLOSED**) |
| `SddIA/sddia-io/Cargo.toml` | `serde*`, `schemars`, `uuid` | Cero diff (**L-IO**) |
| `execute-process` | Handlers y `match process_name` productivos; dep `sddia-core-memory` ya presente | P7: `0` handlers / ramas / deps nuevas (**L-P7**) |
| Call-sites hashing | Satélite `lancedb-memory-adapter` y `lancedb_atoms_repo` siguen en `EmbeddingGenerator` / `LocalHashingEmbedder` | Cutover productivo **fuera** (**L-SCOPE**) |
| Baseline DoR | `857d7cf2` | Ancla refine-item |

## 1. Contexto y decisión

El sustrato de embeddings vive acoplado a `LocalHashingEmbedder` vía `EmbeddingGenerator` (asociado `type Error`, **no** object-safe). Sin puerto, descriptor ni DI, Ola 3 no puede sustituir hashing por un proveedor semántico sin contaminar el núcleo ni degradar en silencio.

Este corte define el contrato y la fábrica. **No** recablea consumidores productivos.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — puerto + descriptor + errores + suite + hashing-as-port + reexport + fábrica fail-closed |
| Puerto | **L-PORT** — `EmbeddingPort: Send + Sync` object-safe; `EmbeddingGenerator` se conserva |
| Descriptor | **L-DESC** — `EmbeddingDescriptor { provider, model, dim, norm }` serializable |
| Errores | **L-ERR** — `EmbeddingError` tipado; `MemoryStoreError` intacto |
| Hashing | **L-HASH** — `local-hashing` / `sddia-local-hashing-v1` / `384` / `l2`; solo tests `--lib` o selección explícita |
| Suite | **L-SUITE** / **L-BATCH** — suite sin I/O; lote vacío → `Ok` de longitud 0 |
| Reexport | **L-REEXPORT** — `pub mod embedding` sin glob |
| Selector | **L-SELECTOR** — `SDDIA_EMBEDDING_PROVIDER` / `embedding.provider`; precedencia MAN-36 sobre capas **ya empaquetadas** |
| Fail-closed | **L-FAILCLOSED** — ausente / desconocido / no registrado / constructor fallido → `ProviderUnavailable`; hashing **nunca** es fallback |
| Fábrica | **L-FACTORY** — registra constructores y resuelve un id **ya seleccionado**; `0` lectura de bóveda / FS / red en kernel |
| Compat | **L-COMPAT** — `EmbeddingGenerator` + `MemoryStoreError` + call-sites hashing |
| Deps / IO / P7 | **L-DEPS** / **L-IO** / **L-P7** |
| Cápsulas | **L-CAPSULE** — invariante `binary_count == crate_count`; sin conteo mágico |
| Alcance | **L-SCOPE** — sin cutover satélite/átomos/ingest/preferencias; sin proveedor semántico |
| Tracker / Git | **L-TRACKER** / **L-GIT** |

**Decisiones Dedalo que Mayeuta dejó abiertas (D5):**

1. **Layout:** módulo `SddIA/core/memory/src/embedding/` (espejo de `cognitive/`). En `sddia-core`: `ports/embedding/` con reexport + fábrica.
2. **Nombre fábrica:** `EmbeddingDiFactory` (espejo `MemoryDiFactory`).
3. **Empaquetado MAN-36:** struct `EmbeddingProviderLayers` con `Option<String>` ya resueltos; la fábrica aplica precedencia y **no** abre `.env` ni bindings. El host futuro (Ola 3 sucesor) carga capas; este PR las inyecta en tests `--lib`.
4. **Binding SSOT:** **no** se declara fila `embedding:*` en este corte. Peldaño último = `layers.binding` inyectado. Ausente en todas las capas → `ProviderUnavailable`.

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  CONS["consumidor kernel / test --lib"] --> FACT["EmbeddingDiFactory"]
  LAY["EmbeddingProviderLayers\nSO / instancia / global / binding\nya empaquetados"] --> SEL["select_embedding_provider_id\nMAN-36 puro"]
  SEL --> FACT
  FACT -->|id registrado| PORT["Arc dyn EmbeddingPort"]
  FACT -->|ausente / desconocido / constructor falla| ERR["EmbeddingError::ProviderUnavailable"]
  PORT --> HASH["LocalHashingEmbedder\nsolo selección explícita o suite --lib"]
  HOST["host futuro Ola 3"] -.->|carga bóveda + register_builder| FACT
  HOST -.->|proveedor semántico| SEM["fuera de este PBI"]
  LEG["EmbeddingGenerator / MemoryStoreError\ncall-sites hashing"] -.->|intactos L-COMPAT / L-SCOPE| HASH
```

Reglas de capas:

1. **Contrato** vive en `sddia-core-memory` (`embedding/`). DOMAIN_BLIND: sin LanceDB, sin paths de negocio, sin HTTP/ML.
2. **Hashing** implementa el puerto **y** conserva `EmbeddingGenerator`.
3. **Fábrica** vive en `sddia-core`: builders inyectados; resolución de id; fail-closed. **Prohibido** `std::fs`, dotenv, `capability-bindings.md`, red, `tokio`.
4. **Consumidor de este PR:** tests `--lib` de ambos crates. Call-sites productivos **no** cambian.
5. **Prohibido:** fallback a hashing; glob `pub use embedding::*`; cutover; mutar `sddia-io`; engordar `execute-process`; `docs/todos/`.

## 3. Layout canónico

```
SddIA/core/memory/src/embedding/
  mod.rs               # pub mod + reexports internos
  descriptor.rs        # EmbeddingDescriptor
  error.rs             # EmbeddingError
  port.rs              # trait EmbeddingPort
  contract_suite.rs    # embedding_contract_suite
SddIA/core/memory/src/lib.rs                 # pub mod embedding; reexports públicos
SddIA/core/memory/src/services/inference_binding.rs  # impl EmbeddingPort for LocalHashingEmbedder

SddIA/sddia-core/src/ports/embedding/
  mod.rs                    # reexport puerto/descriptor/errores/suite/hashing + factory
  embedding_factory.rs      # EmbeddingDiFactory + EmbeddingProviderLayers
SddIA/sddia-core/src/ports/mod.rs            # pub mod embedding;  SIN glob
```

`ports/mod.rs` objetivo:

```rust
pub mod cognitive_memory;
pub mod cycle_artifact_store;
pub mod embedding;
pub mod event_manager;

pub use event_manager::*;
// PROHIBIDO: pub use embedding::*;
```

Consumidores de `sddia-core` usan `sddia_core::ports::embedding::{EmbeddingPort, …}`.

Nombre de submódulo fijado: **`embedding`**.

## 4. Contrato Rust

### 4.1 Constantes de proveedor hashing

| Constante | Valor |
|-----------|-------|
| `EMBEDDING_PROVIDER_LOCAL_HASHING` | `local-hashing` |
| `EMBEDDING_MODEL` (existente) | `sddia-local-hashing-v1` |
| `EMBEDDING_DIM` (existente) | `384` |
| `EMBEDDING_NORM` (existente) | `l2` |
| Clave SO | `SDDIA_EMBEDDING_PROVIDER` |
| Clave bóveda | `embedding.provider` (fallback documental de capa: `SDDIA_EMBEDDING_PROVIDER` en el mismo `.env`, espejo `vault_provider_value` de memoria; **el kernel no lee ficheros**) |

### 4.2 `EmbeddingDescriptor` (**L-DESC**)

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddingDescriptor {
    pub provider: String,
    pub model: String,
    pub dim: usize,
    pub norm: String,
}
```

Campos no vacíos; `dim > 0`. Hashing emite exactamente `provider=local-hashing`, `model=sddia-local-hashing-v1`, `dim=384`, `norm=l2`.

### 4.3 `EmbeddingError` (**L-ERR**)

`thiserror`; `Debug, Clone, PartialEq, Eq`:

```rust
pub enum EmbeddingError {
    ModelMismatch { expected: String, actual: String },
    DimensionMismatch { expected: usize, actual: usize },
    EmptyInput,
    ProviderUnavailable { provider: String, reason: String },
    InvalidResponse { reason: String },
}
```

| Variante | Cuándo (este corte) |
|----------|---------------------|
| `EmptyInput` | `embed_text` / cada ítem de `embed_batch` con texto vacío o solo espacios |
| `DimensionMismatch` | vector cuya longitud ≠ `descriptor().dim` |
| `InvalidResponse` | vector nulo (todo ceros), no finito, o L2 incoherente si el implementador lo detecta; hashing zero-norm → aquí |
| `ProviderUnavailable` | selector ausente, id desconocido, builder ausente, constructor `Err` |
| `ModelMismatch` | reservado a implementadores/consumidores que contrasten `descriptor().model`; la suite hashing **no** lo exige si el descriptor es estable |

`MemoryStoreError` **no** gana variantes nuevas.

### 4.4 Trait `EmbeddingPort` (**L-PORT**)

```rust
pub trait EmbeddingPort: Send + Sync {
    fn embed_text(&self, text: &str) -> Result<Vec<f32>, EmbeddingError>;
    fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbeddingError>;
    fn descriptor(&self) -> EmbeddingDescriptor;
}
```

Object-safety: usable como `&dyn EmbeddingPort` y `Arc<dyn EmbeddingPort>`. Sin genéricos, sin `Self` en retornos, sin `type Error` asociado.

Semántica:

| Op | Regla |
|----|-------|
| `embed_text` | Trim; vacío → `EmptyInput`; Ok → `len == descriptor().dim`, finito, no todo-ceros |
| `embed_batch` | **L-BATCH:** `&[]` → `Ok(vec![])`. Cardinalidad de salida = cardinalidad de entrada. Si **cualquier** ítem falla, el lote entero es `Err` (fail-fast; el primer error gana). Cada vector Ok cumple las mismas invariantes que `embed_text` |
| `descriptor` | Inmutable por instancia; coherente con los vectores |

Default permitido de `embed_batch`: bucle sobre `embed_text` (Tekton puede implementarlo así en hashing).

### 4.5 `LocalHashingEmbedder` como puerto (**L-HASH**)

- Reutiliza `hashing_embed` y `validate_embedding_dim`.
- Mapeo de errores **solo** en el impl `EmbeddingPort`:
  - `MemoryStoreError::EmbeddingFailed { reason }` con input vacío / `empty input` → `EmptyInput`
  - `DimensionMismatch` → `EmbeddingError::DimensionMismatch`
  - resto de fallos de hashing → `InvalidResponse { reason }`
- `EmbeddingGenerator::generate_embedding` **sigue** devolviendo `MemoryStoreError` (tests vivos `empty_input_is_rejected` permanecen verdes).
- Hashing **no** se registra solo en `EmbeddingDiFactory::new()`. Registro explícito: `register_local_hashing()` o `register_builder("local-hashing", …)`.

## 5. `embedding_contract_suite` (**L-SUITE** / AC-2)

```rust
pub fn embedding_contract_suite(port: &dyn EmbeddingPort);
```

Sin I/O (`std::fs`, red, tempdir, env, sockets). Casos mínimos:

1. **Descriptor** — `dim > 0`; `provider`/`model`/`norm` no vacíos.
2. **`embed_text`** — vector no nulo, todos finitos, `len == descriptor().dim`.
3. **Determinismo** — dos llamadas con el mismo texto producen el mismo vector.
4. **`embed_batch`** — lote de 2+ textos: misma cardinalidad; cada vector coherente con `dim`; determinismo básico vs `embed_text`.
5. **Lote vacío** — `embed_batch(&[])` → `Ok` con `len == 0`.
6. **L2** — si `descriptor().norm == "l2"`, `||v||_2` ≈ `1.0` (tolerancia `1e-5`, espejo del test hashing vivo).
7. **Vacío** — `""` y `"   "` → `Err(EmbeddingError::EmptyInput)` en `embed_text`; un lote que contenga vacío → `Err(EmptyInput)`.

Test in-módulo memoria:

```rust
#[test]
fn suite_passes_on_local_hashing() {
    let port = LocalHashingEmbedder;
    let t0 = std::time::Instant::now();
    embedding_contract_suite(&port);
    assert!(t0.elapsed() < std::time::Duration::from_millis(1));
}
```

Oráculo AC-2: ese test + `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-core-memory --lib suite_passes_on_local_hashing`.

## 6. Fábrica DI kernel-safe (**L-FACTORY** / **L-SELECTOR** / **L-FAILCLOSED** / AC-3)

### 6.1 Tipos

```rust
pub const ENV_EMBEDDING_PROVIDER: &str = "SDDIA_EMBEDDING_PROVIDER";
pub const VAULT_EMBEDDING_PROVIDER: &str = "embedding.provider";
pub const PROVIDER_LOCAL_HASHING: &str = "local-hashing";

pub type EmbeddingBuilder =
    Box<dyn Fn() -> Result<Arc<dyn EmbeddingPort>, EmbeddingError> + Send + Sync>;

/// Capas MAN-36 ya leídas por el host. None o trim vacío = capa ausente.
#[derive(Debug, Clone, Default)]
pub struct EmbeddingProviderLayers {
    pub so: Option<String>,        // valor de SDDIA_EMBEDDING_PROVIDER
    pub instance: Option<String>,  // embedding.provider (o fallback clave SO) en bóveda instancia
    pub global: Option<String>,    // idem bóveda global
    pub binding: Option<String>,   // peldaño binding inyectado; no se lee SSOT aquí
}

pub struct EmbeddingDiFactory { /* builders: HashMap<String, EmbeddingBuilder> */ }
```

### 6.2 API

| Método | Semántica |
|--------|-----------|
| `new()` | Fábrica **vacía**. **No** registra hashing. |
| `register_builder(id, builder)` | Id normalizado (trim). Id vacío → no-op o error de registro documentado; Dedalo fija: **ignorar id vacío** (no insertar). |
| `register_local_hashing()` | Atajo de tests: registra `local-hashing` → `LocalHashingEmbedder`. |
| `select_embedding_provider_id(layers)` | Precedencia MAN-36 pura: primera capa no vacía entre `so` → `instance` → `global` → `binding`. Si ninguna → `Err(ProviderUnavailable { provider: "", reason: "embedding provider unresolved" })`. |
| `resolve_selected(id)` | Normaliza id; builder ausente → `ProviderUnavailable`; `builder()` `Err` → `ProviderUnavailable` (se preserva `reason`). **Nunca** sustituye por hashing. |
| `resolve(layers)` | `select` + `resolve_selected`. |

Normalización de id: `trim`. Se acepta el literal `local-hashing`. **No** se exige prefijo `tool:` (el selector de embeddings nombra proveedores de puerto, no cápsulas de store).

### 6.3 Qué **no** hace la fábrica

- No llama `std::env::var`.
- No lee ficheros de bóveda dotenv (ni global ni de instancia).
- No parsea `capability-bindings.md`.
- No registra hashing por defecto.
- No degrada a `LocalHashingEmbedder` si el id seleccionado falla.

Lectura productiva de bóveda + recableado de satélite/átomos = sucesor Ola 3 (**L-SCOPE**). Este PR demuestra precedencia y fail-closed inyectando `EmbeddingProviderLayers` en tests `--lib` de `sddia-core`.

### 6.4 Tests fábrica (oráculos AC-3)

| Caso | Expect |
|------|--------|
| Capas vacías | `ProviderUnavailable` |
| SO = `local-hashing` con builder registrado; instancia/global distintos | gana SO; descriptor `local-hashing` |
| SO ausente; instancia `local-hashing`; global otro | gana instancia |
| SO e instancia ausentes; global `local-hashing` | gana global |
| Solo `binding = local-hashing` con builder | gana binding |
| Id `semantic-missing` (no registrado) | `ProviderUnavailable`; **no** se obtiene hashing |
| SO = `unknown` aunque hashing esté registrado | `ProviderUnavailable`; descriptor hashing **no** aparece |
| Constructor inyectado que devuelve `Err` | `ProviderUnavailable` |
| `EmbeddingDiFactory::new()` sin registro + capas `local-hashing` | `ProviderUnavailable` (hashing no implícito) |

Test de reexport en `sddia-core --lib`: suite hashing vía tipos reexportados + `Arc<dyn EmbeddingPort>`.

## 7. Criterios de aceptación y oráculos mecánicos

Ningún AC se verifica **solo** con grep manual al cierre. Cada oráculo es test o subcomando `sddia-qa`.

| ID | Criterio | Oráculo mecánico ejecutable |
|----|----------|-----------------------------|
| **AC-1** | `EmbeddingPort` object-safe (`Arc<dyn EmbeddingPort>`), `Send + Sync`, DOMAIN_BLIND; `embed_text` / `embed_batch` / `descriptor()`; `EmbeddingDescriptor`; variantes `EmbeddingError` | Tests `--lib` `sddia-core-memory`: función que acepta `&dyn EmbeddingPort` y `Arc<dyn EmbeddingPort>`; serde roundtrip del descriptor; `matches!` de las cinco variantes |
| **AC-2** | Hashing implementa el puerto (`sddia-local-hashing-v1`, `dim: 384`, `norm: "l2"`); suite verde `< 1 ms` sin red ni I/O | Test `suite_passes_on_local_hashing` con `Instant` + `embedding_contract_suite(&LocalHashingEmbedder)` |
| **AC-3** | `sddia-core` reexporta puerto/descriptor/errores/suite; fábrica DI por selector MAN-36 fail-closed | Tests `--lib` `sddia-core` de §6.4 + test de reexport que nombra `ports::embedding::{EmbeddingPort, EmbeddingDescriptor, EmbeddingError, embedding_contract_suite, EmbeddingDiFactory}` |
| **AC-4** | `0` deps HTTP/red/ML/`tokio` en ambos Cargo; `git diff origin/main -- SddIA/sddia-io/` vacío; P7 | Test `--lib` (o bin de test) que lee ambos `Cargo.toml` vía `CARGO_MANIFEST_DIR` y assert ausencia de crates `tokio`/`reqwest`/`hyper`/`ort`/`onnx`/`tch`; evidencia `skill:git-manager` `diff` acotado a `SddIA/sddia-io/` (stdout vacío); test/oráculo P7: `execute-process/Cargo.toml` sin deps nuevas vs baseline y **0** handlers nuevos (conteo de `handlers/*.rs` y casos `process_name` documentado en `execution.md` **además** del test de Cargo) |
| **AC-5** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-core-memory -p sddia-core --lib` verde | Ese comando exacto (norma `rust-warning-gate`) |
| **AC-6** | Compilación `-p` del blast radius, resellado `release` + `debug`, `verify-compiled-capsules` | `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. **Sin** número mágico de binarios |

### 7.1 Ola 0 — oráculo primero (`KZ-PRM-01`)

Antes de cualquier cambio productivo de Ola 1, Tekton captura `docs/features/embedding-port-contract/oracle-red.log` ejecutando los oráculos AC-1…AC-5 (y el comando AC-5). En baseline los símbolos no existen: la captura **debe** quedar en rojo (compile fail o tests ausentes/fallidos). Sin `oracle-red.log` en `persist_ref` **no** se autoriza Ola 1.

Baseline hermético (porcelain, raíz sin `.events`/`orchestration`/`telemetry`/`_lab`, `systemctl --user`, tests con entorno limpio) se registra en `execution.md` al inicio de forja.

### 7.2 Invariantes de cierre

- **KA-TOR-01** / **L-CAPSULE**.
- `execution.md` sin literales prohibidos de `clarify.md`.
- `validacion.md` mapa plano `AC-n: APTO`.
- 0 ficheros nuevos en `docs/todos/`.
- Git solo `skill:git-manager`.

## 8. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/core/memory/src/embedding/**` | Módulo nuevo: descriptor, error, puerto, suite |
| `SddIA/core/memory/src/lib.rs` | `pub mod embedding` + reexports; **conservar** `EmbeddingGenerator` |
| `SddIA/core/memory/src/services/inference_binding.rs` | `impl EmbeddingPort for LocalHashingEmbedder`; tests legado intactos |
| `SddIA/core/memory/Cargo.toml` | Sin deps nuevas |
| `SddIA/sddia-core/src/ports/embedding/**` | Reexport + `EmbeddingDiFactory` + tests |
| `SddIA/sddia-core/src/ports/mod.rs` | `pub mod embedding;` sin glob |
| `SddIA/sddia-core/Cargo.toml` | Sin deps nuevas |
| `docs/features/embedding-port-contract/{spec,plan,implementation,execution,validacion,oracle-red.log,oracle-green.log}` | Blueprint + forja + oráculos |

**Fuera de touchpoints:** `SddIA/sddia-io/**`, `SddIA/engine/execute-process/**` (salvo recompilación `-p` de blast radius), `lancedb-memory-adapter`, `lancedb_atoms_repo`, ingest, preferencias, `capability-bindings.md`, `CognitiveMemoryPort`, `docs/todos/`.

## 9. Blast radius de cápsulas (implementación)

Recompilar con `-p` (sin `--workspace`), `CARGO_TARGET_DIR=SddIA/target`:

`email-watcher`, `event-bus-audit`, `event-watcher`, `execute-process`, `github-bridge-watcher`, `iota-publish-relay`, `kalma2-bridge`, `lancedb-memory-adapter`, `linear-bridge-watcher`, `repo-retention-purger`, `sddia-qa`, `sddia-workspace-server`, `sw-cycle-persist`, `telegram-watcher`.

Resellar `release` y `profile: "debug"`. Oráculo de cierre = invariante AC-6, no un conteo fijo.

## 10. Fuera de alcance

- Recablear call-sites productivos de hashing al nuevo puerto.
- Proveedor semántico, HTTP, ML u ONNX.
- Fallback implícito a `LocalHashingEmbedder`.
- Lectura de bóveda / `std::env` dentro de `sddia-core` o `sddia-core-memory`.
- Fila nueva en `capability-bindings.md` que defaulté hashing.
- Mutar `sddia-io`; reabrir `CognitiveMemoryPort` / MEM-01…05 / MEM2.
- Handlers / `match process_name` / deps nuevas en `execute-process`.
- Semillas Kaizen en `docs/todos/`.

## 11. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM3-P1, O1–O6, AC-1…AC-6) |
| Semilla | **PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI** / refine `629283fe-e0cb-4a9b-aaec-a1e93c716070` |
| Tracker | **AUT-347** (Linear, proyecto `core`) |
| Espejo DI | `ports/cognitive_memory/{mod,memory_factory}.rs` |
| Espejo MAN-36 | `memory_provider_resolve.rs` (precedencia; **no** copiar I/O al kernel) |
| Patrón | `[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]` ssot-paths-resolution — rutas de persistencia y Cúmulo |
| Sucesores | Ola 3 (2/3, 3/3): cutover productivo + proveedor semántico |
