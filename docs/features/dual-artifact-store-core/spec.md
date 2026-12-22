---
feature_name: dual-artifact-store-core
created: "2026-12-22"
updated: "2026-12-22"
process: feature
base: main
scope: "Ola 1 Core DOMAIN_BLIND: DualArtifactStore, ArtifactEnvelope, RFC 8785, RelRepoPath, write_json_atomic RAII, contract_suite, CycleArtifactStoreDiFactory y enmienda genómica de features-documentation-pattern"
branch_name: feat/dual-artifact-store-core
persist_ref: docs/features/dual-artifact-store-core
pbi_ref: AUT-326
tracker_ref: AUT-326
execution_id: "2baa3ed9-ac20-4c13-afe0-939b44bc38b4"
refinement_execution_id: "d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d"
norm_ref: features-documentation-pattern
architecture_ref: SDDIA-ARTIFACTS-ARCH-PRINCIPLES v1.3.0 (Ola 1 Core)
epic: FORJA-PERSISTENCIA-V2-BLOQUE1
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: dual-artifact-store-core-ola1-domain-blind
depends_on: []
impacts_doc: true
---

# Especificación técnica — dual-artifact-store-core (`AUT-326`)

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla refinada **AUT-326** (refine `d4bc4f7c-…`, verdict `refined`). Dependencia en árbol: **MAN-60** APTO (`CycleArtifactStorePort` + crate `sw-cycle-persist`). Esta spec cierra las decisiones que Mayeuta dejó a Dedalo (**L-DESIGN**): firmas Rust, modelado domain-blind de `sealed`, encaje de `seal`, elección JCS y superficie de `contract_suite` / `CycleArtifactStoreDiFactory`. **No** reabre el laudo.

### Impacto en Documentación

- `SddIA/library/norms/features-documentation-pattern.md` — enmienda genómica: autorizar 4 pares `.json + .md` solo para `schema_version: "2.0.0"`; alinear versión `1.0.0` vs cuerpo `v1.2.0` a **`1.3.0`**; recalcular `hash_signature`.
- `SddIA/library/norms/index.md` — fila de versión alineada al YAML de la norma.
- Este expediente permanece en patrón v1 (solo `.md`) hasta el merge de la enmienda; **prohibido** materializar pares `.json` de fase en esta feature.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `ports/cycle_artifact_store/` | `mod.rs`, `port.rs`, `error.rs`, `contract.rs`, `memory_mock.rs`. 4 ops + 3 errores. Ausentes: `DualArtifactStore`, envelope, integridad, `RelRepoPath`, `contract_suite`, `CycleArtifactStoreDiFactory` | Añadir trait hermano y módulos; **no** mutar firmas de `CycleArtifactStorePort` (**L-SIBLING**) |
| `CycleArtifactStoreError` | `NotFound`, `InvalidRequest`, `Storage` — enum exhaustive | Ampliar con 5 variantes nuevas + `#[non_exhaustive]` para no romper matches ajenos (**L-ERRORS**) |
| `contract.rs` | Comentario «cero dominio SE»; `ArtifactRef { id: String }` opaco; `CONTRACT_VERSION = "1.0.0"` | Distinguir `Sha256Digest` de Git SHA; bump menor a `1.1.0` por superficie aditiva de errores/dual |
| `InMemoryCycleArtifactStore` | Solo `CycleArtifactStorePort` | Implementar también `DualArtifactStore` (**L-SIBLING** / **L-INMEM**) |
| `sddia-core/Cargo.toml` | `semver`, `serde`, `serde_json`, `thiserror`; sin `sha2`/`hex`/JCS. Dev-dep `tempfile` | Añadir `sha2 = "0.11.0"` y `hex = "0.4.3"` (ya en lock vía `sddia-core-memory`). **Sin** crate JCS (**D-JCS**) |
| `sddia-core-memory` | Ya depende de `sha2 0.11.0` + `hex 0.4.3` | Misma línea de versión; cero divergencia de crate hash |
| `event_manager` / `cognitive_memory` | `contract_suite` + `*DiFactory` (`with_test_role_defaults`, `register_builder`, `resolve`) | Replicar patrón en el puerto de ciclo (**L-PISO**) |
| `ports/mod.rs` | `pub mod cycle_artifact_store` sin glob-export del módulo | Reexportar tipos duales desde `mod.rs` del puerto; el glob actual no se toca salvo necesidad |
| `write_json_atomic` duplicada | `pr_cycle_proofs.rs`: temp `.json.tmp` + rename, sin `sync_all` ni RAII | Promover helper único a `sddia-core`; **no** migrar consumidores (**L-PROMOTE**) |
| Norma documental | `SddIA/library/norms/features-documentation-pattern.md` frontmatter `1.0.0`, cuerpo cita `v1.2.0`; prohíbe `.json` paralelos. Índice lista `version: 1.0.0` | Enmienda vía `entity-manager` → `norm-creator` (`lifecycle_operation: update`); gate `gate-entity-no-anemia` (**L-NORM**) |
| `lib.rs` | `DOMAIN_BLIND: bool = true`; reexport `sddia_io::*` (incluye YAML de I/O de cápsula) | Los módulos **nuevos** de persistencia dual no importan YAML/Git/`docs/`/`tokio`/`lancedb`/`arrow`. El reexport existente de `sddia-io` permanece |
| WASI | Consumidores directos de `sddia-core` excluidos del build wasm | `std::fs` síncrono permitido; `event_manager/contract.rs` ya usa `std::fs` |
| Cápsulas | `verify-compiled-capsules --json`: `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`, `success: true` | Invariante de cierre; **sin** número mágico (**L-CAPSULE**) |
| Git | `?? docs/features/dual-artifact-store-core/` + `?? docs/audits/AUT-326.md` | Ola 0 registra el árbol real; Dedalo no toca el audit |
| Patrones | `directories.patterns` solo indexa `ssot-paths-resolution` | Ningún `[PATTERN-<uuid>]` de Repository/ACL aplica; no inventar UUID |

## 1. Contexto y decisiones cerradas por Dedalo

Cerrar el hueco Ola 1: primitiva dual agnóstica en `sddia-core`, hashing canónico, rutas léxicas, escritura atómica RAII, mock dual, suite, factory y autorización normativa de pares v2.

| ID | Decisión Dedalo |
|----|-----------------|
| **D-SEALED** | `sealed` es `Option<SealBlock>` domain-blind en `ArtifactEnvelope<P, D>`. `SealBlock { payload_sha256: Sha256Digest, sealed_at: Rfc3339Timestamp, sealer: String }`. Sin genérico `S` extra: un solo slot opcional basta y mantiene el trait object-safe. |
| **D-SEAL-OP** | `seal` vive en `DualArtifactStore` (quinta op). Trait complementario añadiría una segunda superficie DI sin ganancia de ceguera. |
| **D-JCS** | Implementación JCS mínima RFC 8785 en `sddia-core` sobre `serde_json::Value`. **Cero** crate `jcs` / `serde_jcs` / `json-canon` / `rfc8785`. |
| **D-HASH** | `sha2 0.11.0` + `hex 0.4.3`. Forma canónica `sha256:<hex64 minúsculas>`. |
| **D-TRAIT** | `DualArtifactStore` object-safe: payload/derived como `serde_json::Value`. `DerivableState` es helper de hidratación tipada; el store recibe `&dyn DerivableComputer`. |
| **D-KIND** | `ArtifactKind { id: String, paired: bool }` opaco. **Prohibido** literales `objectives.md` / `docs/` en `sddia-core`. Piso 2 mapeará kinds en Ola 2. |
| **D-LOCATOR** | Identidad de par = `RelRepoPath` de directorio + `ArtifactKind` + `base_name` léxico (sin extensión). |
| **D-ATOMIC-NAME** | Temporal hermano con nombre `w` + 8 hex + `.tmp` (13 B), siempre `<= 128 B`. |
| **D-BYTES** | Además de `write_json_atomic`, helper `write_bytes_atomic` para la narrativa UTF-8 (mismo RAII). |
| **D-CONTRACT** | `CONTRACT_VERSION` del puerto de ciclo pasa a `1.1.0` (aditivo). `REQUIRED_CONTRACT_RANGE = "^1.0.0"`. |
| **D-NORM-VER** | Norma documental alineada a `version: "1.3.0"` (cierra el desfase `1.0.0` / `v1.2.0`; no salta a `2.0.0` porque `schema_version` del envelope es independiente). |
| **D-SUITE** | `run_cycle_port_regression_suite(cycle)` cubre las 4 ops Ola 1 + `run_dual_artifact_store_contract_suite(dual, computer)`. |
| **D-FACTORY** | `CycleArtifactStoreDiFactory::resolve(role) -> Result<CycleArtifactStoreBinding, CycleArtifactStoreError>` con `cycle` + `dual` sobre el mismo `Arc` del mock. |

Laudos Mayeuta que permanecen no relajables: **L-SIBLING**, **L-ENVELOPE**, **L-HASH**, **L-DERIVED**, **L-OPS**, **L-ERRORS**, **L-PATH**, **L-ATOMIC**, **L-JCS**, **L-PISO**, **L-PAIR**, **L-SCHEMA**, **L-NORM**, **L-TEST**, **L-CAPSULE**, **L-SCOPE**, **L-TRACKER**, **L-GIT**, **L-INMEM**, **L-PROMOTE**, **L-BLIND**.

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  LLM["Caller: payload + narrative_md"] --> HYD["hydrate_envelope\nDerivableState + JCS + sha2"]
  HYD --> DUAL["DualArtifactStore\nread/write/patch_state/seal/validate"]
  DUAL --> MOCK["InMemoryCycleArtifactStore\nambos traits"]
  DUAL -.->|Ola 2 fuera de alcance| FS["ArtifactFsPort / disco"]
  CYCLE["CycleArtifactStorePort\n4 ops intactas"] --> MOCK
  FAC["CycleArtifactStoreDiFactory"] --> MOCK
  SUITE["contract_suite ciclo + dual"] --> MOCK
  ATOM["write_json_atomic / write_bytes_atomic\nRAII + TempDir tests"] --> CORE["sddia-core DOMAIN_BLIND"]
  PATH["RelRepoPath léxico"] --> CORE
  JCS["jcs RFC 8785 mínimo"] --> CORE
  NORM["entity-manager update norm\nfeatures-documentation-pattern 1.3.0"] --> IDX["library/norms/index.md"]
```

Reglas de capas:

1. **Piso 1 (`sddia-core`):** tipos y ops de esta spec. Cero imports de `codex-software-engineering`, YAML en módulos nuevos, Git, literales `docs/`, `lancedb`, `arrow`, `tokio`.
2. **Piso 2:** `PersistRef`, `GitSha40`, YAML, `docs/`, adaptador `ArtifactFsPort` — **fuera** de este corte.
3. **Disco real Ola 1:** solo tests `TempDir` de escritura atómica.
4. **Documentación de esta feature:** solo `.md` (la autorización v2 es entrega, no licencia de esta fase).

## 3. Layout de módulos

```text
SddIA/sddia-core/src/
  lib.rs                          # pub mod atomic_write; reexports existentes intactos
  atomic_write.rs                 # write_bytes_atomic + write_json_atomic + RAII
  jcs.rs                          # RFC 8785 mínimo
  primitives/
    mod.rs
    rel_repo_path.rs
    sha256_digest.rs
    https_url.rs
    slug.rs
    timestamp.rs
    artifact_kind.rs
  ports/cycle_artifact_store/
    mod.rs                        # reexport dual + suite + factory
    port.rs                       # CycleArtifactStorePort INTACTO
    dual_port.rs                  # trait DualArtifactStore
    envelope.rs                   # ArtifactEnvelope, IntegrityBlock, SealBlock, Producer, Identity
    derivable.rs                  # DerivableState + DerivableComputer
    contract.rs                   # DTOs ciclo + comentario Sha256Digest; CONTRACT_VERSION 1.1.0
    error.rs                      # 3 existentes + 5 nuevas + non_exhaustive
    memory_mock.rs                # ambos traits
    contract_suite.rs             # suite ciclo (regresión) + suite dual
    cycle_store_factory.rs        # CycleArtifactStoreDiFactory
    version_gate.rs               # rango ^1.0.0 sobre 1.1.0
```

`lib.rs` exporta `atomic_write`, `jcs` y `primitives` para tests `--lib` y para que Ola 2 consuma helpers sin pasar por el puerto.

## 4. Primitivas Piso 1 (**AC-1** / **L-PISO** / **L-PATH** / **L-JCS** / **L-ATOMIC**)

### 4.1 `RelRepoPath`

```rust
pub struct RelRepoPath(String);

impl RelRepoPath {
    pub fn parse(raw: &str) -> Result<Self, CycleArtifactStoreError>;
    pub fn as_str(&self) -> &str;
    pub fn parent(&self) -> Option<RelRepoPath>;
    pub fn join_segment(&self, segment: &str) -> Result<RelRepoPath, CycleArtifactStoreError>;
}
```

Rechazo fail-closed (`InvalidRequest`) si:

- vacío o solo `/`;
- absoluto (`/` inicial, `~`, unidad Windows `C:`, UNC `\\`);
- segmento `..` o `.`;
- segmento vacío (`a//b`);
- `\\` como separador;
- caracteres de control (`U+0000..U+001F`, `U+007F`);
- byte NUL.

Parseo **solo léxico**. Cero `std::fs`, cero `canonicalize`, cero seguimiento de symlink (**L-PATH**). Confinamiento físico = Ola 2 / helper de borde.

### 4.2 `Sha256Digest`

```rust
pub struct Sha256Digest(String); // invariante: "sha256:" + 64 hex minúsculas

impl Sha256Digest {
    pub fn of_bytes(bytes: &[u8]) -> Self;
    pub fn of_jcs(value: &serde_json::Value) -> Result<Self, CycleArtifactStoreError>;
    pub fn parse(raw: &str) -> Result<Self, CycleArtifactStoreError>;
    pub fn as_str(&self) -> &str;
}
```

Comentario obligatorio en `contract.rs`:

```rust
//! Sha256Digest = integridad de contenido (RFC 8785 / UTF-8).
//! Distinto de Git SHA (40 hex) — Git SHA no vive en sddia-core.
//! ArtifactRef permanece opaco (id: String) y no es un path.
```

### 4.3 Resto de VOs Piso 1

| Tipo | Regla |
|------|--------|
| `HttpsUrl` | parse exige esquema `https` y host no vacío; rechazo de `http` / relativas |
| `Slug` | `[a-z0-9]+(?:-[a-z0-9]+)*`, 1..64 |
| `Rfc3339Timestamp` | parse RFC 3339; Display canónico UTC |
| `ArtifactKind` | `{ id: String, paired: bool }`; `id` no vacío, sin `/` ni `..` |

### 4.4 JCS RFC 8785 (**D-JCS**)

```rust
pub fn jcs_canonicalize(value: &serde_json::Value) -> Result<Vec<u8>, CycleArtifactStoreError>;
```

Reglas mínimas obligatorias:

1. Salida UTF-8, sin BOM, sin whitespace insignificante.
2. Claves de objeto ordenadas por unidades de código UTF-16 (RFC 8785 §3.2.3).
3. Escape de strings según RFC 8785 (no el pretty-printer de `serde_json`).
4. Números: serialización ECMAScript `NumberToString` / RFC 8785 §3.2.2.2; rechazo de `NaN` / `Infinity` (no JSON).
5. Tests `--lib` con vectores del apéndice RFC 8785 (objetos con claves desordenadas, unicode, enteros).

`state_sha256` = `Sha256Digest::of_bytes(&jcs_canonicalize(&state_object)?)` donde `state_object` es exactamente `{schema_version, identity, producer, derived, payload}` — **sin** `integrity` ni `sealed`.

`narrative_sha256` = SHA-256 exacto de los bytes UTF-8 de la narrativa persistida. **Prohibido** incrustar hashes del `.json` en el `.md`.

### 4.5 Escritura atómica (**D-ATOMIC-NAME** / **D-BYTES**)

```rust
pub fn write_bytes_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), AtomicWriteError>;
pub fn write_json_atomic(path: &std::path::Path, value: &serde_json::Value) -> Result<(), AtomicWriteError>;
```

Algoritmo `write_bytes_atomic`:

1. `create_dir_all` del padre si falta.
2. Crear temporal hermano `w{8hex}.tmp` en el mismo directorio (nombre de fichero `<= 128 B`).
3. Escribir bytes; `File::sync_all`.
4. `rename` POSIX al path final.
5. Guard RAII `TempFileGuard`: en `Drop`, si sigue armado, `remove_file` del temporal. Tras rename exitoso, desarmar.
6. Sin `tokio`. Síncrono `std::fs`.

`write_json_atomic` serializa JSON compacto o pretty **estable** + `\n` final y delega en `write_bytes_atomic`. La integridad **no** hashea los bytes del fichero `.json`; hashea JCS del objeto de estado.

Errores I/O → `AtomicWriteError` (interno) mapeable a `CycleArtifactStoreError::Storage`.

## 5. Envelope, integridad y derived (**L-ENVELOPE** / **L-HASH** / **L-DERIVED** / **D-SEALED**)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactEnvelope<P, D> {
    pub schema_version: String,          // "2.0.0" en v2
    pub identity: ArtifactIdentity,
    pub producer: ArtifactProducer,
    pub payload: P,
    pub derived: D,
    pub integrity: IntegrityBlock,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<SealBlock>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct IntegrityBlock {
    pub state_sha256: Sha256Digest,
    pub narrative_sha256: Sha256Digest,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SealBlock {
    pub payload_sha256: Sha256Digest,
    pub sealed_at: Rfc3339Timestamp,
    pub sealer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactIdentity {
    pub artifact_id: String,             // opaco; no path docs/
    pub kind: ArtifactKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactProducer {
    pub agent: String,                   // opaco
    pub execution_id: String,            // opaco UUID-texto
}
```

El caller (LLM / Piso 2) aporta solo `payload` + `narrative_md`. Rust hidrata `schema_version`, `identity`, `producer`, `derived`, `integrity`. `sealed` nace `None`.

```rust
pub trait DerivableState: Sized {
    type Derived;
    fn compute_derived(payload: &Self) -> Self::Derived;
}

pub trait DerivableComputer: Send + Sync {
    fn compute_derived(
        &self,
        payload: &serde_json::Value,
    ) -> Result<serde_json::Value, CycleArtifactStoreError>;
}
```

En `write`: `derived := computer.compute_derived(payload)`. En `read`/`validate`: si `compute_derived(payload) != derived` persistido → `DerivedMismatch`. **Cero** autocorrección.

`deny_unknown_fields` aplica en deserialización de escritura/mutación. Campo extra → `InvalidRequest`.

## 6. Trait `DualArtifactStore` (**L-OPS** / **D-TRAIT** / **D-SEAL-OP**)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadMode { StateOnly, NarrativeOnly, Full }

#[derive(Debug, Clone)]
pub struct DualLocator {
    pub directory: RelRepoPath,
    pub kind: ArtifactKind,
    pub base_name: String, // léxico, sin extensión; charset = Slug o equivalente
}

#[derive(Debug, Clone)]
pub struct DualReadRequest {
    pub locator: DualLocator,
    pub mode: ReadMode,
}

#[derive(Debug, Clone)]
pub struct DualReadResult {
    pub envelope: Option<ArtifactEnvelope<serde_json::Value, serde_json::Value>>,
    pub narrative_md: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DualWriteRequest {
    pub locator: DualLocator,
    pub payload: serde_json::Value,
    pub narrative_md: String,
    pub identity: ArtifactIdentity,
    pub producer: ArtifactProducer,
}

#[derive(Debug, Clone)]
pub struct DualPatchStateRequest {
    pub locator: DualLocator,
    pub payload: serde_json::Value,
    pub producer: ArtifactProducer,
}

#[derive(Debug, Clone)]
pub struct DualSealRequest {
    pub locator: DualLocator,
    pub sealer: String,
    pub sealed_at: Rfc3339Timestamp,
}

#[derive(Debug, Clone)]
pub struct DualWriteResult {
    pub envelope: ArtifactEnvelope<serde_json::Value, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct DualValidateRequest {
    pub locator: DualLocator,
    pub expediente_paired_locators: Vec<DualLocator>,
}

#[derive(Debug, Clone)]
pub struct DualValidateResult {
    pub ok: bool,
}

pub trait DualArtifactStore: Send + Sync {
    fn read(
        &self,
        req: DualReadRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualReadResult, CycleArtifactStoreError>;

    fn write(
        &self,
        req: DualWriteRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError>;

    fn patch_state(
        &self,
        req: DualPatchStateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualWriteResult, CycleArtifactStoreError>;

    fn seal(
        &self,
        req: DualSealRequest,
    ) -> Result<DualWriteResult, CycleArtifactStoreError>;

    fn validate(
        &self,
        req: DualValidateRequest,
        computer: &dyn DerivableComputer,
    ) -> Result<DualValidateResult, CycleArtifactStoreError>;
}
```

### 6.1 Semántica por operación

| Op | Efecto | Integridad |
|----|--------|------------|
| `read(StateOnly)` | Devuelve envelope; **no** `stat` de narrativa | Solo `state_sha256` (+ `DerivedMismatch`) |
| `read(NarrativeOnly)` | Devuelve narrativa | Solo `narrative_sha256` |
| `read(Full)` | Par completo | Ambos hashes + derived + XOR si `kind.paired` |
| `write` | Hidrata y persiste par (o solo narrativa si `!paired`) de forma atómica | Recalcula ambos hashes |
| `patch_state` | Reescribe solo estado; **preserva** `narrative_sha256` y bytes de narrativa | Recalcula `state_sha256` + derived; no toca `.md` |
| `seal` | Escribe solo `sealed`; no muta `payload`, `derived` ni narrativa | `sealed.payload_sha256 == integrity.state_sha256`; si ya sellado con el mismo digest → idempotente; digest distinto → `InvalidRequest` |
| `validate` | Solo lectura | XOR, derived, ambos hashes, mixed schema |

`CycleArtifactStorePort` **no** gana métodos. Consumidores actuales no se recablean.

### 6.2 Lectura v1 vs v2 (**L-SCHEMA**)

El mock (y, en Ola 2, el adaptador) observa el `directory` del locator:

- Si **ningún** artefacto `paired` del directorio tiene estado JSON → época v1: `write` dual → `InvalidRequest` (Ola 1 no escribe v1); `read` dual → `NotFound` o error de esquema; lector legacy no forma parte de este puerto.
- Si **cualquiera** de los kinds `paired` del directorio tiene JSON → época v2 estricta. Un artefacto paired sin JSON o un JSON con `schema_version != "2.0.0"` → `MixedSchemaVersion`.
- Mezcla parcial v1/v2 prohibida.

La suite siembra directorios in-memory con kinds opacos `paired: true` (cuatro slots) sin nombres de fase SE.

### 6.3 XOR de par (**L-PAIR**)

En `Full` / `validate` / cierre, un `ArtifactKind { paired: true }` exige estado **y** narrativa. Falta uno → `PairIncomplete`. Kinds `paired: false` solo narrativa. Efímeros cuyo `base_name` empieza por `_` y el nombre `backfill-manifest` se ignoran en el censo de pares.

## 7. Errores (**L-ERRORS**)

```rust
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CycleArtifactStoreError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("derived mismatch: {0}")]
    DerivedMismatch(String),
    #[error("pair incomplete: {0}")]
    PairIncomplete(String),
    #[error("state integrity mismatch: {0}")]
    StateIntegrityMismatch(String),
    #[error("narrative integrity mismatch: {0}")]
    NarrativeIntegrityMismatch(String),
    #[error("mixed schema version: {0}")]
    MixedSchemaVersion(String),
}
```

Mismatch **nunca** degrada a `warn`. `NotFound` / `InvalidRequest` / `Storage` conservan firma de payload `String`.

## 8. Mock, suite y factory (**AC-2** / **AC-3** / **D-SUITE** / **D-FACTORY**)

### 8.1 `InMemoryCycleArtifactStore`

- Sigue implementando `CycleArtifactStorePort` **sin** cambiar esas 4 ops.
- Implementa `DualArtifactStore` sobre `Mutex<BTreeMap<...>>` de envelopes + narrativas, clave = `(directory, kind.id, base_name)`.
- `write` / `patch_state` / `seal` son transacción in-memory (un lock).
- Helpers de test: `seed_legacy_narrative(...)`, `tamper_state_hash(...)`, `drop_narrative(...)` para forzar los 5 errores nuevos.
- Tests de ciclo existentes (`resolve_and_criteria_roundtrip`) permanecen verdes.

### 8.2 `contract_suite`

```rust
pub fn run_cycle_port_regression_suite(port: &dyn CycleArtifactStorePort);
pub fn run_dual_artifact_store_contract_suite(
    store: &dyn DualArtifactStore,
    computer: &dyn DerivableComputer,
);
```

Casos duales mínimos (cada uno `< 1 ms` en memoria):

1. Roundtrip `write` → `read(Full)` atómico.
2. `read(StateOnly)` no exige narrativa presente; en `Full`/`validate` el mismo fixture de medio par → `PairIncomplete`.
3. `patch_state` preserva bytes/hash de narrativa.
4. `seal` no muta payload ni narrativa; `payload_sha256 == state_sha256`.
5. Tamper de `derived` → `DerivedMismatch` sin reescritura.
6. Tamper de estado → `StateIntegrityMismatch`.
7. Tamper de narrativa → `NarrativeIntegrityMismatch`.
8. Medio par → `PairIncomplete`.
9. JSON v2 junto a paired sin JSON / `schema_version` distinto → `MixedSchemaVersion`.
10. `RelRepoPath::parse` rechaza absolutas, `..`, vacíos, controles (anti-DA-2 / anti-traversal).
11. Unknown field en envelope → `InvalidRequest`.
12. Factory `with_test_role_defaults().resolve("test")` devuelve mock que pasa ambas suites.

La regresión de las 4 ops de ciclo se ejecuta sobre el mismo mock.

### 8.3 `CycleArtifactStoreDiFactory`

Espejo de `EventManagerDiFactory` / `MemoryDiFactory`:

```rust
pub struct CycleArtifactStoreBinding {
    pub cycle: Arc<dyn CycleArtifactStorePort>,
    pub dual: Arc<dyn DualArtifactStore>,
}

pub type CycleArtifactStoreBuilder =
    Box<dyn Fn() -> Result<CycleArtifactStoreBinding, CycleArtifactStoreError> + Send + Sync>;

impl CycleArtifactStoreDiFactory {
    pub fn new() -> Self;
    pub fn register_builder(&mut self, provider: impl Into<String>, builder: CycleArtifactStoreBuilder);
    pub fn register_role(&mut self, role: impl Into<String>, binding: BindingRole);
    pub fn with_test_role_defaults() -> Self; // role "test" → mock in-kernel, contrato 1.1.0
    pub fn resolve(&self, role: &str) -> Result<CycleArtifactStoreBinding, CycleArtifactStoreError>;
}
```

`version_gate`: major distinto → `InvalidRequest` (el enum de ciclo no tiene `ContractVersionMismatch`; no se importa el error de `event_manager`). Builder ausente / rol desconocido → `InvalidRequest`.

Cero builders de disco en Ola 1.

## 9. Enmienda normativa (**AC-6** / **L-NORM** / **D-NORM-VER**)

Vía única: `action:execute-process` con `process_name: entity-manager`:

| Input | Valor |
|-------|--------|
| `entity_class` | `norm` |
| `entity_name` | `features-documentation-pattern` |
| `lifecycle_operation` | `update` |
| `semantic_seed` | cuerpo + `tactical_norm_version: "1.3.0"`; `markdown_body_replacements` o equivalente de forja |

Contenido mínimo de la norma resultante:

1. Autorizar pares `.json + .md` **solo** para los 4 slots paired y **solo** si `schema_version: "2.0.0"`.
2. `clarify`, `spec` e `implementation` siguen siendo **solo** `.md`.
3. Históricos v1 permanecen válidos en lectura.
4. Frontmatter `version: "1.3.0"` y cuerpo sin citar `v1.2.0` como versión vigente.
5. `hash_signature` recalculado por la forja (`handoff_hash_signature_new != handoff_hash_signature_old`). **Prohibido** aceptar `idempotent` como mutación aplicada (**KZ-PRM-04**).
6. Actualizar fila `features-documentation-pattern` en `directories.library_norms/index.md`.
7. Conservar headings exigidos por `gate-entity-no-anemia` familia `norm` (`propósito` + `directr`/`alcance`/`oblig`).
8. Registro de evolución del diff material (`sddia-qa evolution-write` / gate-evolution) correlacionado.

**Prohibido** editar el `.md` de la norma a mano fuera de la forja.

Hasta el merge, los artefactos de **esta** feature siguen el patrón v1.

## 10. Criterios de aceptación y oráculos mecánicos

Norma **KZ-PRM-01**: cada AC declara oráculo ejecutable. Captura en rojo (`oracle-red.log` bajo `persist_ref`) **antes** de cambios productivos de Ola 1.

| ID | Criterio | Oráculo mecánico |
|----|----------|-------------------|
| **AC-1** | Primitivas duales, JCS+sha2, `RelRepoPath`, `write_json_atomic` RAII en `sddia-core` con `DOMAIN_BLIND == true` y cero imports de dominio en módulos nuevos | `cargo test -p sddia-core --lib primitives:: jcs:: atomic_write::` + búsqueda determinista (`sddia-qa`/`rg` vía `shell-executor`) de `docs/features`, `docs/fixes`, `PersistRef`, `GitSha40`, `objectives.md`, `validacion.md`, `tokio`, `lancedb`, `arrow` **en los módulos nuevos**; `const { assert!(DOMAIN_BLIND) }` |
| **AC-2** | Trait hermano; puerto de ciclo intacto; mock ambos traits; suite + factory | `cargo test -p sddia-core --lib` casos `dual_port` / `cycle_store_factory` / regresión `resolve_and_criteria_roundtrip`; diff de `port.rs` sin cambios de firma |
| **AC-3** | Suite cubre 5 errores nuevos, roundtrip y anti-traversal sobre el mock | `cargo test -p sddia-core --lib run_dual_artifact_store_contract_suite` (o filtro equivalente) |
| **AC-4** | `--lib` verde; memoria `< 1 ms`/caso; disco solo `TempDir` de atómico; `.tmp` `<= 128 B` | `cargo test -p sddia-core --lib`; asserts de duración en tests in-memory; test TempDir que falle el rename y compruebe ausencia de residual + longitud del nombre temporal |
| **AC-5** | Cápsulas saneadas | `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| **AC-6** | Norma enmendada por vía genómica | `entity-manager` update + `sddia-qa gate-entity-no-anemia --json` + fila índice `1.3.0` + `hash_signature` distinto + texto que autoriza 4 pares solo en `2.0.0` y mantiene clarify/spec/implementation solo `.md` |

Oráculo de ceguera: los tests de Core **no** usan paths `docs/…` ni nombres `objectives.md`; usan `RelRepoPath` tipo `exp/a1` y kinds opacos `slot-0`.

## 11. Touchpoints

| Path | Rol |
|------|-----|
| `SddIA/sddia-core/Cargo.toml` | `sha2`, `hex` |
| `SddIA/Cargo.lock` | resolución (sha2/hex ya presentes; sin crate JCS) |
| `SddIA/sddia-core/src/lib.rs` | `mod` nuevos |
| `SddIA/sddia-core/src/{atomic_write,jcs}.rs` | helpers |
| `SddIA/sddia-core/src/primitives/**` | VOs |
| `SddIA/sddia-core/src/ports/cycle_artifact_store/**` | dual + mock + suite + factory; `port.rs` intacto |
| `SddIA/library/norms/features-documentation-pattern.md` | enmienda vía entity-manager |
| `SddIA/library/norms/index.md` | versión |
| `SddIA/evolution/` + `Evolution_log.md` | registro del diff material |
| `docs/features/dual-artifact-store-core/{spec,plan,implementation,execution,validacion,oracle-red.log}` | cascada + rojo Ola 0 |

**Fuera de touchpoints:** `sddia-io`, `lancedb-memory-adapter`, `sw-cycle-persist`, consumidores de `write_json_atomic`, `ArtifactFsPort`, Corte A, PBI-3, AUT-285/286/288, persistir `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` bajo `docs/`, `docs/todos/`, pares `.json` de este expediente.

## 12. Fuera de alcance

- Extender o sustituir `CycleArtifactStorePort`.
- Adaptador real de disco y migración de consumidores atómicos.
- Tipos de dominio en Shared Kernel.
- Autocorregir `derived` o degradar mismatch a warn.
- Confinamiento por symlink dentro del kernel.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## 13. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-AUT-326, O1–O6, AC-1…6) |
| Semilla | refine `d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d` / **AUT-326** |
| Tracker | `.SddIA/state/tracker-outbound/AUT-326.jsonl` |
| Prerrequisito | `docs/features/man-60-sw-cycle-persist-architecture/` |
| Proceso | `directories.process_domain_roots` → `feature.md` |
| Norma | `directories.library_norms` → `features-documentation-pattern.md` |
| Sucesores | Ola 2: `ArtifactFsPort` + pares v2 + migración de `write_json_atomic` |
