---
feature_name: cognitive-memory-port
created: "2026-12-19"
updated: "2026-12-19"
process: feature
base: main
scope: "Puerto CognitiveMemoryPort DOMAIN_BLIND en sddia-core — MemoryAtom, QueryBudget, mock, suite, MemoryDiFactory"
branch_name: feat/cognitive-memory-port
persist_ref: docs/features/cognitive-memory-port
pbi_ref: AUT-298
document_id: PBI-MEM-01
execution_id: "dd88612e-8cc1-4edf-9895-793ee7cb3f78"
refinement_execution_id: "c032a0a7-5407-47a7-8500-d18be5c27168"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: cognitive-memory-port-kernel-blind-di-mock
tracker_channel: ".SddIA/state/tracker-outbound/AUT-298.jsonl"
---

# Especificación técnica — cognitive-memory-port

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM-01** / canal **AUT-298** (refine `c032a0a7-…`, verdict `refined`).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `sddia-core/src/ports/mod.rs` | Solo `cycle_artifact_store` + `event_manager` | Añadir `cognitive_memory` + reexport |
| `EventManagerPort: Send + Sync` + factory builders | Espejo DI kernel-safe | Paridad estructural (**L-MIRROR** / **L-FACTORY**) |
| `CycleArtifactStorePort` + mock in-memory | Espejo DTO/mock mínimo | Paridad contractual sin I/O |
| `sddia-core/Cargo.toml` | `sddia-io`, `semver`, `serde`, `serde_json`, `thiserror` | **Prohibido** `lancedb`/`arrow`/`tokio` (**AC-3**) |
| `sddia-core-memory` | `KnowledgeChunk` / `VectorStore` / thought-evolution | **No** se toca; no es el puerto Shared Kernel (**L-KERNEL**) |
| Adaptadores LanceDB | Fuera del kernel | Sucesor MEM-02 — fuera de este PR (**L-SCOPE**) |
| Genoma / DA-2 | Sin mandato contractual | **0** `entity-manager` / **0** DA-2 (**L-CRATE**) |

## 1. Contexto y decisión

Introducir la frontera inyectable **`CognitiveMemoryPort`** en el Shared Kernel para que consumidores obtengan `Arc<dyn CognitiveMemoryPort>` vía `MemoryDiFactory` (binding `test` → mock) sin disco ni red. Cierra el vacío que impide el cutover de proveedores (MEM-02+) con contrato DI ciego.

| Vector | Laudo |
|--------|-------|
| Dominio | **L-DOMAIN** — trait `Send + Sync`, marcado DOMAIN_BLIND |
| Átomo | **L-ATOM** — `MemoryAtom` + `trust_tier` cerrado a 3 literales |
| Presupuesto | **L-BUDGET** — `QueryBudget` tipado |
| Errores | **L-ERR** — enum propio del módulo |
| Layout | **L-MIRROR** — submódulo `cognitive_memory/` |
| Mock | **L-MOCK** — `InMemoryMemoryMock` + suite sin I/O |
| Factory | **L-FACTORY** — builders inyectados; sin deps pesadas |
| Kernel | **L-KERNEL** — no `VectorStore`; no LanceDB |
| IO | **L-IO** — cero diff `sddia-io` |
| Cápsulas | **L-CAPSULE** — invariante post-forja |
| Alcance | **L-SCOPE** — fuera MEM-02…05 |
| Crate | **L-CRATE** — solo Shared Kernel + tests; 0 DA-2 |
| Tracker | **L-TRACKER** — AUT-298; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  CONS["consumidor kernel / host test"] --> FACT["MemoryDiFactory"]
  FACT -->|role test| GATE["version_gate ^1.0.0"]
  GATE --> PORT["Arc dyn CognitiveMemoryPort"]
  PORT --> MOCK["InMemoryMemoryMock\nsin disco ni red"]
  HOST["host futuro MEM-02"] -.->|register_builder| FACT
  HOST -.->|adapter LanceDB| ADAPT["fuera de este PBI"]
```

Reglas de capas:

1. **Consumidor** → solo `CognitiveMemoryPort` + tipos de `contract.rs`.
2. **Factory** → rol → binding → `version_gate` → builder inyectado; **no** importa LanceDB/FS.
3. **Mock** → único implementador en este PR; vive in-kernel.
4. **Prohibido** en este ciclo: cablear adapters, mutar genoma, tocar `sddia-io` / `sddia-core-memory` productivamente.

## 3. Layout canónico (**L-MIRROR**)

Árbol nuevo:

```
SddIA/sddia-core/src/ports/cognitive_memory/
  mod.rs
  contract.rs          # MemoryAtom, TrustTier, QueryBudget, req/resp, CONTRACT_*
  port.rs              # trait CognitiveMemoryPort
  error.rs             # CognitiveMemoryError
  memory_mock.rs       # InMemoryMemoryMock
  contract_suite.rs    # run_cognitive_memory_contract_suite
  memory_factory.rs    # MemoryDiFactory + BindingRole + MemoryBuilder
  version_gate.rs      # SemVer gate local (paridad event_manager)
```

`ports/mod.rs`:

```rust
pub mod cycle_artifact_store;
pub mod cognitive_memory;
pub mod event_manager;

pub use event_manager::*;
// reexport selectivo o `pub use cognitive_memory::*;` — Tekton elige
// estilo coherente con cycle_artifact_store (hoy sin glob) vs event_manager (glob).
// Laudo Dedalo: `pub mod cognitive_memory;` + `pub use cognitive_memory::*;`
// para espejo práctico con event_manager (consumidores DI).
```

Nombre de submódulo fijado: **`cognitive_memory`** (no slug alternativo).

## 4. Contrato Rust 1.0.0

### 4.1 Constantes

| Constante | Valor |
|-----------|-------|
| `CONTRACT_ID` | `sddia.cognitive.memory` |
| `CONTRACT_VERSION` | `1.0.0` |
| `REQUIRED_CONTRACT_RANGE` | `^1.0.0` |

Sin schema Genoma / taxonomía en este PBI (**L-CRATE** / **L-SCOPE** — schemas `memory.*` = MEM-03).

### 4.2 `TrustTier` (**L-ATOM**)

```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum TrustTier {
    CoreSovereign,
    UserVerified,
    ExternalCapsule,
}
```

Serialización JSON exactamente: `core_sovereign` | `user_verified` | `external_capsule`.
Cualquier otro literal → `CognitiveMemoryError::InvalidRequest` en límites de entrada (parse / validate).

### 4.3 `MemoryAtom` (**L-ATOM** / **L-DOMAIN**)

DTO DOMAIN_BLIND — sin paths de negocio, sin tipos SE, sin embeddings de primer nivel (evita reintroducir `VectorStore` — **L-KERNEL**):

| Campo | Tipo | Regla |
|-------|------|-------|
| `id` | `String` | No vacío |
| `namespace` | `String` | No vacío; opaco |
| `trust_tier` | `TrustTier` | Enum cerrado |
| `payload` | `serde_json::Value` | Opaco; adapters futuros pueden embeber vectores/meta |
| `updated_at_unix_s` | `i64` | Marca temporal lógica (mock/adapters) |

### 4.4 `QueryBudget` (**L-BUDGET**)

| Campo | Tipo | Regla |
|-------|------|-------|
| `max_results` | `u32` | Obligatorio; `0` → `InvalidRequest` |
| `max_scan` | `Option<u32>` | Tope de candidatos escaneados; si `Some(0)` → `InvalidRequest` |
| `namespace` | `Option<String>` | Filtro exacto opcional |
| `trust_tier` | `Option<TrustTier>` | Filtro exacto opcional |

La suite verifica que el mock **no** devuelve más de `max_results` y respeta filtros.

### 4.5 Errores (**L-ERR**)

```rust
pub enum CognitiveMemoryError {
    ContractVersionMismatch { message: String, seed: String },
    NotFound(String),
    AlreadyExists { id: String },
    InvalidRequest(String),
    BudgetExceeded { detail: String },
    Storage(String),
    InjectedFault(String),
}
```

Semilla DI: `F_DI_CONTRACT_VERSION_MISMATCH` (paridad event_manager).

### 4.6 Trait `CognitiveMemoryPort` (**L-DOMAIN**)

```rust
pub trait CognitiveMemoryPort: Send + Sync {
    fn handshake_version(
        &self,
        req: HandshakeVersionRequest,
    ) -> Result<HandshakeVersionResult, CognitiveMemoryError>;

    fn upsert_atom(
        &self,
        req: UpsertAtomRequest,
    ) -> Result<UpsertAtomResult, CognitiveMemoryError>;

    fn get_atom(
        &self,
        req: GetAtomRequest,
    ) -> Result<MemoryAtom, CognitiveMemoryError>;

    fn query_atoms(
        &self,
        req: QueryAtomsRequest,
    ) -> Result<QueryAtomsResult, CognitiveMemoryError>;

    fn delete_atom(
        &self,
        req: DeleteAtomRequest,
    ) -> Result<(), CognitiveMemoryError>;
}
```

| Op | Semántica |
|----|-----------|
| `handshake_version` | Negociación SemVer vs `CONTRACT_VERSION` |
| `upsert_atom` | Inserta o reemplaza por `id`; valida `namespace`/`trust_tier` |
| `get_atom` | Lectura por `id`; `NotFound` si ausente |
| `query_atoms` | Filtra por budget; orden determinista por `(namespace, id)` |
| `delete_atom` | Borra por `id`; `NotFound` si ausente |

Requests mínimos:

- `UpsertAtomRequest { atom: MemoryAtom }` — el mock puede sobrescribir `updated_at_unix_s` con reloj inyectable.
- `GetAtomRequest { id: String }`
- `QueryAtomsRequest { budget: QueryBudget }`
- `QueryAtomsResult { atoms: Vec<MemoryAtom> }`
- `DeleteAtomRequest { id: String }`
- `HandshakeVersionRequest` / `Result` — espejo de nombres event_manager (`requested_range`, `compatible`, `contract`, `contract_version`).

## 5. `InMemoryMemoryMock` (**L-MOCK**)

| Regla | Detalle |
|-------|---------|
| Almacén | `Mutex<BTreeMap<String, MemoryAtom>>` (u equivalente) |
| I/O | **Cero** `std::fs`, red, tempdir, sockets |
| Reloj | `SystemClock` por defecto; opcional `ManualClock` si se necesita en suite |
| Faults | `FaultInjection { fail_write: bool }` → `InjectedFault` en upsert |
| Orden query | Iteración BTree por `id` tras filtrar namespace/tier; truncate a `max_results`; con `max_scan` presente: resultado truncado a `max_results` tras escanear como máximo `max_scan` candidatos (sin `panic` y sin error `BudgetExceeded` en ese camino) |

## 6. `contract_suite` (**L-MOCK** / AC-2)

Función pública:

```rust
pub fn run_cognitive_memory_contract_suite(port: &dyn CognitiveMemoryPort);
```

Casos mínimos (oráculos mecánicos):

1. **Handshake** — rango `^1.0.0` compatible; MAJOR mismatch → error tipado.
2. **Upsert + get** — roundtrip `namespace` + cada `trust_tier` literal.
3. **Trust cerrado** — construcción/validación rechaza literal inválido (vía API de parse o helper `TrustTier::parse`).
4. **Query budget** — `max_results` respeta tope; filtros namespace/tier exactos.
5. **Delete** — get posterior → `NotFound`.
6. **Sin I/O** — suite ejecutable en `cargo test -p sddia-core` sin tempfile de red/disco (tempfile en crate solo si tests ajenos; esta suite no lo usa).

Test in-módulo:

```rust
#[test]
fn suite_passes_on_memory_mock() {
    let mock = InMemoryMemoryMock::new();
    run_cognitive_memory_contract_suite(&mock);
}
```

## 7. `MemoryDiFactory` (**L-FACTORY** / AC-3)

Espejo estructural de `EventManagerDiFactory`:

| Pieza | Detalle |
|-------|---------|
| `MemoryBuilder` | `Box<dyn Fn() -> Result<Arc<dyn CognitiveMemoryPort>, CognitiveMemoryError> + Send + Sync>` |
| `BindingRole` | `provider`, `provider_version`, `implements_contract_version` |
| `register_builder` / `register_role` | Inyectados desde host/tests |
| `with_test_role_defaults` | Rol `test` → `mock:in-memory-cognitive-memory` → `InMemoryMemoryMock` |
| `resolve(role)` | binding → `version_gate(REQUIRED_CONTRACT_RANGE, …)` → builder |

Tests factory:

- `test` resuelve mock y handshake OK.
- Rol con `implements_contract_version` MAJOR distinto → `ContractVersionMismatch`.

**Cargo:** sin añadir deps; descripción del package puede mencionar el puerto (opcional, no bloqueante).

## 8. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | `CognitiveMemoryPort: Send + Sync` + `MemoryAtom.namespace` + `trust_tier` cerrado a 3 literales | Compila + tests enum/serde + suite |
| **AC-2** | Mock satisface `contract_suite` sin I/O disco/red | `cargo test -p sddia-core` suite |
| **AC-3** | `MemoryDiFactory` resuelve binding inyectado; Cargo sin `lancedb`/`arrow`/`tokio` | Test factory + grep/`cargo tree -p sddia-core` |
| **AC-4** | `sddia-io` sin diff; cápsulas `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; 0 DA-2 | `git diff`/`status` acotado + oráculo cápsulas; sin entity-manager |

## 9. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/sddia-core/src/ports/cognitive_memory/**` | Módulo nuevo completo |
| `SddIA/sddia-core/src/ports/mod.rs` | `pub mod` + reexport |
| `SddIA/sddia-core/Cargo.toml` | Sin deps nuevas; opcional descripción |
| `docs/features/cognitive-memory-port/{spec,plan,implementation,execution}.md` | Blueprint + forja |

**Fuera de touchpoints:** `SddIA/sddia-io/**`, `SddIA/core/memory/**`, `SddIA/infrastructure/adapters/lancedb_*`, genoma/`entity-manager`, `docs/todos/`.

## 10. Fuera de alcance

- Selector de proveedor / retirada hardcodes (**PBI-MEM-02**).
- Schemas `memory.evolution_store` / `memory.pref_vector` / `memory.thought_graph` (**PBI-MEM-03**).
- Poda de símbolos muertos (**PBI-MEM-04**).
- Primitiva `memory-store-status` (**PBI-MEM-05**).
- Convertir `sddia-core-memory` en adaptador LanceDB.
- Reintroducir `VectorStore` en Shared Kernel.
- Diff en `sddia-io`.
- Mutación Genoma / DA-2.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.

## 11. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM, O1–O4) |
| Semilla | **PBI-MEM-01** / refine `c032a0a7-5407-47a7-8500-d18be5c27168` |
| Tracker | **AUT-298** → `.SddIA/state/tracker-outbound/AUT-298.jsonl` |
| Espejo DI | `ports/event_manager/*`, `ports/cycle_artifact_store/*` |
| Sucesores | MEM-02…05 |
