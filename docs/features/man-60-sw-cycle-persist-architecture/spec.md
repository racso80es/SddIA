---
feature_name: man-60-sw-cycle-persist-architecture
created: "2026-12-02"
process: feature
purpose: Blueprint mecanizable — arquitectura híbrida Core DOMAIN_BLIND + dominio sw-cycle-persist (persistencia documental de ciclo)
base: main
branch_name: feat/man-60-sw-cycle-persist-architecture
persist_ref: docs/features/man-60-sw-cycle-persist-architecture
tracker_ref: MAN-60
document_id: PBI-SW-PERSIST-ARCHITECTURE
execution_id: "e38f81d1-c303-4be6-b2f5-66db39c4b0df"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — man-60-sw-cycle-persist-architecture (`MAN-60`)

Decisiones bloqueadas: `D-P1`..`D-P8` (`clarify.md`). Esta spec fija nombres, firmas, layouts y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Crate/`crates/` bajo `codex-software-engineering` **inexistente** | Solo `process/`, `events/`, `contracts/`, `subscriptions.json` |
| `PersistRef` / `GitSha40` / `ValidacionManifest` **inexistentes** como VO | `persist_ref` hoy es `String` en `execute-process` (`defaults.rs`, `diff_seal.rs`) |
| Escritura canónica plural vs histórico singular | Cúmulo `refactorPath` → `docs/refactors`; histórico vivo en `docs/refactor/man-59-…`; CI `persist_ref_from_docs_path` **ignora** el singular |
| Divergencia checks | Canónico reciente: secuencia `[{id,name,result}]` (p. ej. MAN-59); legacy/consumidores: mapa `Mapping` (`parental_close_gate`, `apto_coherence`) |
| Puerto Core paralelo | `SddIA/sddia-core/src/ports/` hoy solo `event_manager` |
| Plantilla cápsula | `SddIA/tools/sddia-artifacts/` + `sddia-io` + norma `capsule-json-io` v2 |
| Registro librería | Glob `tools/*` **no** cubre `library/…` → alta **explícita** en `members` / `default-members` |

## 1. Core `DOMAIN_BLIND` (`AC-6` / `K-BLIND` / `D-P1`)

### 1.1 Layout del puerto

Nuevo módulo espejo de `event_manager`:

```text
SddIA/sddia-core/src/ports/cycle_artifact_store/
  mod.rs
  port.rs          # trait CycleArtifactStorePort
  contract.rs      # DTOs agnósticos + CONTRACT_ID / VERSION
  error.rs         # thiserror tipado
  memory_mock.rs   # doble in-memory (suite de contrato Core)
```

Registro en `SddIA/sddia-core/src/ports/mod.rs`:

```rust
pub mod event_manager;
pub mod cycle_artifact_store;
pub use event_manager::*;
pub use cycle_artifact_store::*;
```

### 1.2 Tipos Core (agnósticos — cero dominio)

| Tipo | Semántica | Prohibiciones |
|------|-----------|---------------|
| `ArtifactRef` | Opaco (`String` / newtype sin semántica de path). Identifica un artefacto de ciclo sin revelar FS. | Sin `./docs/`, sin extensiones `.md`/`.yaml`, sin ramas/SHAs. |
| `CriteriaState` | Conjunto de criterios con estado `Open` \| `Closed` (id opaco + estado). | Sin leer `objectives.md`; sin YAML. |
| `ValidationVerdict` | Enum cerrado: `Apto` \| `NoApto` \| `Inconcluso` (o equivalente SemVer-estable en contrato). | Sin embeber digest Git ni paths. |
| `ScopeTrimEvidence` | Evidencia opaca de recorte de alcance (bytes/token + `kind` cerrado). | Sin literales de dominio SE. |

### 1.3 Firma del puerto (mínimo Ola 1)

```rust
pub trait CycleArtifactStorePort: Send + Sync {
    fn resolve_ref(&self, req: ResolveArtifactRefRequest)
        -> Result<ArtifactRef, CycleArtifactStoreError>;
    fn get_criteria_state(&self, req: GetCriteriaStateRequest)
        -> Result<CriteriaState, CycleArtifactStoreError>;
    fn get_validation_verdict(&self, req: GetValidationVerdictRequest)
        -> Result<ValidationVerdict, CycleArtifactStoreError>;
    fn record_scope_trim(&self, req: RecordScopeTrimRequest)
        -> Result<ScopeTrimEvidence, CycleArtifactStoreError>;
}
```

- Implementaciones de dominio (adaptador que habla `PersistRef` / FS / Git) **viven fuera** de `sddia-core` (crate librería o adapter futuro). Fase 1 solo exige el **trait + mock + contratos**; el adaptador productivos hacia la librería puede quedar stub/no-cableado a `execute-process` (`D-P8`).

### 1.4 Contratos Draft 2020-12 (`SddIA/contracts/`)

| schema id | SemVer | Fichero | DTO Rust (paridad) |
|-----------|--------|---------|--------------------|
| `sddia.cycle.artifact-ref` | `1.0.0` | `sddia.cycle.artifact-ref.schema.json` | `ArtifactRefDto` |
| `sddia.cycle.criteria-state` | `1.0.0` | `sddia.cycle.criteria-state.schema.json` | `CriteriaStateDto` |
| `sddia.cycle.validation-verdict` | `1.0.0` | `sddia.cycle.validation-verdict.schema.json` | `ValidationVerdictDto` |
| `sddia.cycle.scope-trim-evidence` | `1.0.0` | `sddia.cycle.scope-trim-evidence.schema.json` | `ScopeTrimEvidenceDto` |

Reglas de registro (paridad MAN-57):

1. Structs `#[derive(JsonSchema)]` en catálogo emitible (preferencia: módulo `sddia-io`/`contracts` **o** reexport desde `sddia-core` hacia el catálogo que ya consume `verify_contracts_parity` — elegir la vía que ya usa `ola0_schema_catalog()` sin filtrar dominio).
2. Ficheros canónicos bajo `directories.contracts`.
3. Entrada en `ola0_schema_catalog()` + brazo `emit_*_schema()` en `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs`.
4. Fila en `SddIA/contracts/contracts-contract.md` § catálogo.
5. Gate: `sddia-qa verify-contracts-parity --json` → `ok: true` para estos ids.

**Gate de ceguera (oráculo AC-6):** búsqueda determinista (ripgrep/`sddia-qa` helper) sobre `SddIA/sddia-core/` y `SddIA/contracts/` que falle si aparecen literales `docs/features`, `docs/fixes`, `docs/refactor`, `docs/refactors`, `validacion.md`, `objectives.md`, `validated_head_sha`, o patrones de SHA/Git de dominio.

## 2. Crate librería de dominio (`AC-1`..`AC-4` / `D-P2`..`D-P6`)

### 2.1 Ubicación y registro workspace

| Pieza | Valor |
|-------|-------|
| Path | `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/` |
| Package name | `sw-cycle-persist` |
| Edition | `2021` |
| `Cargo.toml` workspace | Añadir a **`members`** y **`default-members`**: `library/codexes/codex-software-engineering/crates/sw-cycle-persist` |
| Codex ancla | `SddIA/library/codexes/codex-software-engineering/` (`subscriptions.json` sin mutación obligatoria en Fase 1) |

Layout sugerido:

```text
crates/sw-cycle-persist/
  Cargo.toml
  src/
    lib.rs
    persist_ref.rs
    git_sha40.rs
    validacion_manifest.rs
    objectives_manifest.rs
    ports/
      mod.rs
      artifact_fs.rs      # ArtifactFsPort
      git_rev_resolver.rs # GitRevResolverPort
    ops/
      mod.rs
      resolve_persist_ref.rs
      read_validacion.rs
      check_open_acs.rs
      verify_diff_seal.rs
      reseal_validacion.rs
    testing/
      mod.rs
      fake_artifact_fs.rs
      fake_git_rev_resolver.rs
```

DI por constructor: servicios de ops reciben `&dyn ArtifactFsPort` + `&dyn GitRevResolverPort` (o generics `F: ArtifactFsPort`). **Prohibido** `std::fs` / `std::process` en módulos de dominio (`persist_ref`, manifests, `ops/*`).

### 2.2 `PersistRef` (`AC-1` / `K-PERSIST` / `D-P3`)

- **Escritura canónica (plural):** `docs/{features,fixes,refactors}/<slug>`.
  - Mapa proceso → raíz: `feature`→`features`, bug-fix→`fixes`, `refactorization`→`refactors` (alineado a Cúmulo `refactorPath`).
- **Lectura retrocompatible:** aceptar también `docs/refactor/<slug>` (singular) al resolver/leer.
- **Invariante:** lectura del alias **no** renombra, mueve ni muta el histórico.
- API tipada (esqueleto):
  - `PersistRef::canonical(kind, slug) -> Self` — siempre plural.
  - `PersistRef::parse_existing(path) -> Result<Self, _>` — acepta plural + alias singular.
  - `fn as_relative_path(&self) -> &str` — path relativo repo.
  - `fn is_legacy_alias(&self) -> bool`.

### 2.3 `GitSha40` (`AC-2` / `K-SHA` / `D-P4`)

- Newtype `GitSha40([u8; 20])` o wrapper sobre `String` validada.
- Constructor único: `GitSha40::parse(&str) -> Result<Self, GitSha40Error>`.
- Acepta **solo** exactamente 40 caracteres hex (`[0-9a-fA-F]{40}`); normalización canónica a minúsculas en `Display`/`as_str`.
- Rechazo tipado (sin panic): `"HEAD"`, SHAs cortos, no-hex, refs simbólicas, vacíos, >40.
- Campos sellados de dominio (`validated_*_sha` en manifests) usan `GitSha40` — imposibilita literales `HEAD` por tipo.

### 2.4 `ValidacionManifest` / `ObjectivesManifest` (`AC-3` / `K-CHECKS` / `D-P5`)

**`ValidacionManifest`:**

- Campo `checks`: escritura canónica = secuencia YAML/JSON `[{id, name, result}]`.
- Deserialización: aceptar mapa legacy `{ "AC-1": "APTO" | "PASS" | … }` y proyectarlo a secuencia (id=clave; `name`=clave o vacío documentado; `result`=valor).
- Round-trip: legacy → estructura canónica → serialización siempre secuencia.
- Campos de sello tipados con `GitSha40` cuando presentes: `validated_base_sha`, `validated_head_sha`, `validated_tree_sha`, más `diff_digest` (string opaco de dominio, no Core).

**`ObjectivesManifest`:**

- Lectura/escritura tipada de criterios y metadatos de ciclo desde cuerpo/frontmatter de `objectives.md` / superficie equivalente consumida por `check_open_acs`.
- Expuesto a ops; sin I/O directo (pasa por `ArtifactFsPort`).

### 2.5 Puertos DI de salida (`AC-4` / `K-OPS` / `D-P6`)

```rust
pub trait ArtifactFsPort: Send + Sync {
    fn read_text(&self, relative_path: &str) -> Result<String, ArtifactFsError>;
    fn write_text(&self, relative_path: &str, content: &str) -> Result<(), ArtifactFsError>;
    fn exists(&self, relative_path: &str) -> bool;
}

pub trait GitRevResolverPort: Send + Sync {
    fn merge_base(&self, a: &GitSha40, b: &GitSha40) -> Result<GitSha40, GitRevError>;
    fn is_ancestor(&self, ancestor: &GitSha40, descendant: &GitSha40) -> Result<bool, GitRevError>;
    fn diff_digest(&self, base: &GitSha40, head: &GitSha40) -> Result<String, GitRevError>;
    // opcional Fase 1 si hace falta reseal:
    fn resolve_tree_sha(&self, commit: &GitSha40) -> Result<GitSha40, GitRevError>;
}
```

Dobles canónicos (suite &lt; 1 ms/test):

- `FakeArtifactFs` — `BTreeMap<String, String>` in-memory.
- `FakeGitRevResolver` — grafo de commits / digests programables.

### 2.6 Operaciones de librería (cerradas; sin duplicar en cápsula)

| Op | Entrada clave | Salida / efecto |
|----|---------------|-----------------|
| `resolve_persist_ref` | kind/slug o path crudo | `PersistRef` canónico o parse_existing |
| `read_validacion` | `PersistRef` | `ValidacionManifest` (legacy→canónico) |
| `check_open_acs` | `PersistRef` (+ objectives/validacion vía FS) | lista de AC abiertos / booleano tipado |
| `verify_diff_seal` | `PersistRef` + SHAs/digest vía `GitRevResolverPort` | veredicto de sello coherente |
| `reseal_validacion` | `PersistRef` + `GitSha40`s + digest | escribe `ValidacionManifest` canónico (checks secuencia) |

## 3. Cápsula ejecutable (`AC-5` / `K-CAPSULE` / `D-P7`)

### 3.1 Alta conforme `tools-contract.md`

| Pieza | Ruta / regla |
|-------|----------------|
| Crate | `SddIA/tools/sw-cycle-persist/` |
| Definición | `SddIA/tools/sw-cycle-persist.md` (uuid v4 nuevo, `name: sw-cycle-persist`, `io_mode` implícito/`capsule-json-io`, capabilities incl. `capsule-json-io` + `sw-cycle-persist`) |
| Índice | Fila en `SddIA/tools/index.md` |
| Workspace | Cubierto por glob `tools/*` en `members`; añadir **`tools/sw-cycle-persist`** a `default-members` |
| Deps | `sddia-io`, `sw-cycle-persist` (path al crate librería), `serde`/`serde_json` |
| I/O | `read_capsule_json_from_args` → dispatch op → `emit_success` / `emit_error` (plantilla `sddia-artifacts`) |
| Norma | `SddIA/norms/capsule-json-io.md` schemaVersion `2.0` |

### 3.2 Request shape (cerrado)

```json
{
  "meta": {
    "schemaVersion": "2.0",
    "entityKind": "tool",
    "entityId": "sw-cycle-persist"
  },
  "request": {
    "op": "resolve_persist_ref",
    "…": "payload por op"
  }
}
```

Ops admitidas **exactamente**: `resolve_persist_ref` | `read_validacion` | `check_open_acs` | `verify_diff_seal` | `reseal_validacion`. Cualquier otra → error tipado (`UNKNOWN_OP` / equivalente) sin side-effects.

Wiring de adapters en el binario (no en la librería):

- Productivo: adaptadores FS reales / invocación Git **solo** vía `skill:git-manager` (o puerto que lo encapsule) — fuera del núcleo de dominio.
- Tests de contrato de cápsula: pueden inyectar fakes o usar harness de envelope sin tocar Git real.

### 3.3 Tests de contrato cápsula

- Envelope raíz válido / `meta.schemaVersion=2.0` / `entityId=sw-cycle-persist`.
- TTY fail-fast &lt; 50 ms (`sddia-io`).
- Op desconocida → `success: false`, `exitCode != 0`, sin escritura.
- Cada op del conjunto cerrado responde con `result` estructurado.

## 4. Fase 1 — no migración de clientes (`AC-7` / `K-PHASE1` / `D-P8`)

**Prohibido en este PBI:**

- Cablear `execute-process`, `sddia-qa verify-diff-digest`, hooks `pre-push` o scripts a la nueva cápsula/librería.
- Reescritura masiva `docs/refactor/` → `docs/refactors/`.
- Reabrir `MAN-59` / contrato `capsule-json-io` v2.
- Desacople total de `execute-process` vs cápsulas ajenas a Core (`MAN-30`) — **deuda explícita** documentada hacia seguimiento + `PBI-SW-PERSIST-CLIENTS-MIGRATION`.

**Oráculo AC-7:** diff de la feature sin cambios funcionales de cableado en esos clientes; mención de migración diferida en `implementation.md` / `validacion.md` al cierre.

## 5. Oráculos mecánicos (Ola 0 — rojo antes de producto)

| ID | Criterio | Oráculo mecánico |
| :--- | :--- | :--- |
| AC-1 `K-PERSIST` | Write plural + read alias singular sin mutar histórico | `cargo test -p sw-cycle-persist persist_ref::` con `FakeArtifactFs` |
| AC-2 `K-SHA` | Rechazo `HEAD`/corto/no-hex; solo 40 hex | `cargo test -p sw-cycle-persist git_sha40::` |
| AC-3 `K-CHECKS` | Serializa secuencia; deserializa mapa legacy | `cargo test -p sw-cycle-persist validacion_manifest::` |
| AC-4 `K-OPS` | Ops sobre grafos simulados DI | `cargo test -p sw-cycle-persist ops::` (&lt; 1 ms/test) |
| AC-5 `K-CAPSULE` | Envelope v2 + ops cerradas + registro tools/Cargo | `cargo test -p sw-cycle-persist-capsule` (o `-p sw-cycle-persist` bin tests) + assert fila `tools/index.md` + `default-members` |
| AC-6 `K-BLIND` | Core ciego + schemas + paridad | `sddia-qa verify-contracts-parity --json` + gate literales dominio en `sddia-core`/`contracts` |
| AC-7 `K-PHASE1` | Sin migración clientes | Revisión diff / checklist en `validacion.md`; cero cambios de cableado en `execute-process`/`sddia-qa`/hooks |

Captura en rojo previa a materialización productiva: `docs/features/man-60-sw-cycle-persist-architecture/oracle-red.log` (KZ-PRM-01).

## 6. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`.

## 7. Fuera de alcance (reafirmado)

- `PBI-SW-PERSIST-CLIENTS-MIGRATION` (secuencia posterior).
- Deuda `MAN-30` desacople total `execute-process`.
- Semillas bajo `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Mutar histórico singular ni ampliar ops de cápsula fuera de D-P7.
