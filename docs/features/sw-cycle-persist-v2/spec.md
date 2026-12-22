---
feature_name: sw-cycle-persist-v2
created: "2026-12-22"
updated: "2026-12-22"
process: feature
base: main
scope: "Ola 2 Dominio: DTOs v2 estrictos de sw-cycle-persist, PersistRef endurecido, schemars/paridad, FsDualArtifactStore, cápsula capsule-json-io 2.0 y lector v1 RO"
branch_name: feat/sw-cycle-persist-v2
persist_ref: docs/features/sw-cycle-persist-v2
pbi_ref: AUT-327
tracker_ref: AUT-327
execution_id: "6a565ad5-39e4-494f-9ff6-c406ec07406b"
refinement_execution_id: "4612f480-bed3-432c-ac07-2f94108c8384"
norm_ref: features-documentation-pattern
architecture_ref: SDDIA-ARTIFACTS-ARCH-PRINCIPLES v1.3.0 (Ola 2 Dominio)
epic: FORJA-PERSISTENCIA-V2-BLOQUE1
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: sw-cycle-persist-v2-ola2-dominio
depends_on:
  - AUT-326
impacts_doc: true
---

# Especificación técnica — sw-cycle-persist-v2 (`AUT-327`)

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla refinada **AUT-327** (refine `4612f480-…`, verdict `refined`). Dependencia en árbol: **AUT-326** APTO (`DualArtifactStore`, `RelRepoPath`, integridad fail-closed, `write_json_atomic`). Esta spec cierra las decisiones que Mayeuta dejó a Dedalo (**L-DESIGN**): firmas Rust de payload `plan`/`execution`, forma de `CheckOutcome`/`EvidenceAnchor`, cableado disco de `ArtifactFsPort` y coexistencia de ops v1 en el `enum` de cápsula. **No** reabre el laudo.

### Impacto en Documentación

- `SddIA/contracts/sddia.se.{objectives,plan,execution,validacion}.schema.json` — alta Draft 2020-12 de los 4 envelopes v2.
- `SddIA/contracts/contracts-contract.md` — filas de catálogo `sddia.se.*` @ `2.0.0`; los `sddia.cycle.*` v1 permanecen.
- `SddIA/tools/sw-cycle-persist.md` + fila `SddIA/tools/index.md` — vía `entity-manager` (`lifecycle_operation: update`); ops v2 y `meta` obligatorio.
- Este expediente permanece en patrón v1 (solo `.md`) hasta el merge; **prohibido** materializar pares `.json` de fase aquí.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| Crate `sw-cycle-persist` | `Cargo.toml` sin `sddia-core` ni `schemars`; exporta `PersistRef`, `GitSha40`, manifiestos v1 y 5 ops | Consumir Piso 1; añadir DTOs v2; **no** reabrir Core |
| `ObjectivesManifest.criteria` | `#[serde(default)]` opcional; sin `deny_unknown_fields` | DTO v2: `criteria` obligatorio no vacío |
| `CheckEntry.result` | `String` libre; sin `EvidenceAnchor` / `derived` / `integrity` | `CheckOutcome` + `EvidenceAnchor` solo en v2; v1 RO conserva String |
| `PersistRef` | Rechaza vacío/`/`/`..`; no usa `RelRepoPath` ni `Slug` | Endurecer path; Slug estricto en `canonical`; `parse_existing` conserva slugs históricos |
| `GitSha40` | 40 hex; rechaza `HEAD` | Permanece en Piso 2 |
| DTOs `plan` / `execution` | Ausentes | Cerrar firmas en §5 |
| Cápsula | `validate_meta` acepta envelope **sin** `meta`; dispatch `&str`; `StdArtifactFs::write_text` = `std::fs::write` | `meta` obligatorio; `enum` tipado; escritura atómica |
| `CYCLE_SCHEMA_CATALOG` | 4 schemas v1 de ciclo en `sddia-io` | Conservar; añadir catálogo `sddia.se.*` emitido desde `sw-cycle-persist` |
| `sddia-core` | `DOMAIN_BLIND`; `DualArtifactStore` in-memory; **sin** adaptador disco; `ArtifactEnvelope` sin `JsonSchema` | Piso 2 implementa `FsDualArtifactStore`; schemas espejo en dominio |
| Norma documental | `features-documentation-pattern` 1.3.0 autoriza 4 pares solo `schema_version: "2.0.0"` | Entrega de producto; este expediente sigue v1 |
| Cápsulas | `verify-compiled-capsules --json`: `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`, `success: true` | Invariante de cierre; **sin** número mágico |
| Git | `?? docs/features/sw-cycle-persist-v2/` + `?? docs/audits/AUT-327.md` | Ola 0 registra el árbol real; Dedalo no toca el audit |
| Patrones | `directories.patterns` solo indexa `ssot-paths-resolution` | Ningún `[PATTERN-<uuid>]`; no inventar UUID |
| Tool indexada | `sw-cycle-persist.md` v1.0.0 con 10 ops; `meta` obligatorio; `hash_signature` sellado | **Laudo AUT-327 T5:** `version: "1.0.0"` aceptada (bump índice `1.1.0` diferido — `factory.rs`); uuid `c4a8f2e1-…` estable |

## 1. Contexto y decisiones cerradas por Dedalo

Cerrar el hueco Ola 2: DTOs de dominio estrictos, store dual en disco, paridad schemars, cápsula 2.0 y lector v1 RO, consumiendo AUT-326.

| ID | Decisión Dedalo |
|----|-----------------|
| **D-PAYLOAD-OBJ** | `ObjectivesPayloadV2` con `criteria: Vec<CriterionV2>` **obligatorio y no vacío** en `objectives.json`. |
| **D-PAYLOAD-PLAN** | `PlanPayloadV2 { phases: Vec<PlanPhaseV2> }` alineado a frontmatter `phases` de `plan.md`. |
| **D-PAYLOAD-EXEC** | `ExecutionPayloadV2 { items_applied: Vec<ExecutionItemV2>, phases_closed: Vec<String> }` alineado a `execution.md`. |
| **D-PAYLOAD-VAL** | `ValidacionPayloadV2` con `checks: Vec<CheckV2>`, cada uno `outcome: CheckOutcome` + `evidence: Vec<EvidenceAnchor>`. |
| **D-CHECK** | `CheckOutcome` unión etiquetada `kind`: `apto` \| `no_apto` \| `open` \| `pending_ci` \| `not_applicable`. `EvidenceAnchor` unión `kind`: `command` \| `artifact` \| `git` \| `ci`. |
| **D-DERIVED** | Cada payload implementa `DerivableState`. Recálculo determinista; divergencia → `DerivedMismatch`. Cero autocorrección. |
| **D-PERSIST** | `parse_existing` valida el path con `RelRepoPath`. `canonical` exige `Slug` Piso 1 (1..64 kebab). `parse_existing` **no** impone 1..64: hay slugs históricos >64 (`docs/features/arquitecturalinearhu-…`). |
| **D-DISK** | `FsDualArtifactStore` en `sw-cycle-persist` implementa `DualArtifactStore` sobre `&dyn ArtifactFsPort`. Core **no** gana adaptador disco. |
| **D-FS** | Trait `ArtifactFsPort` **conserva** las 3 firmas. `StdArtifactFs::write_text` delega en `sddia_core::atomic_write::write_bytes_atomic`. `FakeArtifactFs` permanece in-memory. |
| **D-EPOCH** | Censo de época = existencia de `{objectives,plan,execution,validacion}.json` bajo el `PersistRef`. Cero JSON → v1 RO. Cualquier JSON → v2 estricto. Slot con solo `.md` junto a JSON → `MixedSchemaVersion`. |
| **D-V1OPS** | Las 5 ops v1 permanecen en el `enum`. En época v2, lecturas v1 proyectan desde JSON; `reseal_validacion` en v2 → error fail-closed (usar `patch_state`/`seal`). |
| **D-ENUM** | `CapsuleOp` internamente etiquetado por `op` (`snake_case`). Variantes v1 + `read`/`write`/`patch_state`/`seal`/`validate`. |
| **D-META** | `meta` **obligatorio**: `schemaVersion: "2.0"`, `entityKind: "tool"`, `entityId: "sw-cycle-persist"`. Ausencia → error; se elimina el atajo de tests sin `meta`. |
| **D-SCHEMA-HOME** | `JsonSchema` y emit viven en `sw-cycle-persist`. **Prohibido** meter tipos SE en `sddia-io`: `sddia-core` hace `pub use sddia_io::*`. Catálogo v1 de ciclo intacto. |
| **D-SCHEMA-ID** | Ids `sddia.se.objectives` \| `sddia.se.plan` \| `sddia.se.execution` \| `sddia.se.validacion` @ `2.0.0`. Ficheros `SddIA/contracts/<id>.schema.json`. El schema describe el **envelope en disco** (espejo serializado; Core no deriva `JsonSchema`). |
| **D-CORE-DEP** | `sw-cycle-persist` depende de `sddia-core` (path) + `schemars = "0.8"`. Cápsula consume helpers vía la librería; puede depender de `sddia-core` si el adaptador FS lo exige. |
| **D-WRITE** | Par v2: `write_bytes_atomic` de `.md` y luego `write_json_atomic` de `.json`. Write dual sobre directorio v1 → `InvalidRequest` (sin migración en caliente). |
| **D-KIND** | `ArtifactKind { id, paired: true }` con `id` ∈ {`objectives`,`plan`,`execution`,`validacion`}. `base_name` = mismo id. `identity.artifact_id` = `{canonical_relative_path}/{id}`. |
| **D-SEAL** | `seal` de `validacion` exige `sealed.payload_sha256 == integrity.state_sha256` (semántica Core). `patch_state` **no** toca narrativa. |
| **D-TOOL-VER** | Tool `sw-cycle-persist` mutada vía `entity-manager` con cuerpo 10 ops, `meta` obligatorio y `hash_signature` `sha256:3712e44d…`; **Laudo T5:** `version: "1.0.0"` en genoma vivo e índice (bump SemVer `1.1.0` + fila índice = deuda Kaizen `factory.rs`); uuid `c4a8f2e1-9b3d-4e7a-8c1f-2d5e6a7b8c9d` estable. |
| **D-V1-TYPES** | `ObjectivesManifest` / `ValidacionManifest` / `CheckEntry` **permanecen** para el lector v1 RO. Los DTOs v2 son tipos nuevos. |

Laudos Mayeuta que permanecen no relajables: **L-CONSUME**, **L-BLIND**, **L-CLIENTS**, **L-DOCS-NOW**, **L-V1RO**, **L-META**, **L-ATOMIC**, **L-HASH**, **L-DTO**, **L-PERSIST**, **L-CHECK**, **L-DERIVED**, **L-SCHEMA**, **L-OPS**, **L-DEP**, **L-CAPSULE**, **L-SCOPE**, **L-TRACKER**, **L-GIT**, **L-DESIGN**.

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  CAP["Cápsula sw-cycle-persist\nmeta 2.0 + CapsuleOp"] --> LIB["sw-cycle-persist Piso 2"]
  LIB --> DTO["DTOs v2 deny_unknown_fields\nDerivableState"]
  LIB --> FSSTORE["FsDualArtifactStore\nDualArtifactStore"]
  LIB --> V1["Lector v1 RO\nmanifiestos YAML"]
  FSSTORE --> PORT["ArtifactFsPort"]
  PORT --> STD["StdArtifactFs\nwrite_bytes_atomic"]
  PORT --> FAKE["FakeArtifactFs"]
  FSSTORE --> CORE["sddia-core\nDualArtifactStore contratos\nRelRepoPath integridad JCS"]
  DTO --> SCH["schemars sddia.se.* 2.0.0"]
  SCH --> QA["sddia-qa verify-contracts-parity"]
  V1 -.->|cero .json| HIST["docs/features|fixes|refactors|refactor"]
```

Reglas de capas:

1. **Piso 1:** se consume; cero mutación de `DualArtifactStore`, envelope, errores o `CycleArtifactStorePort`.
2. **Piso 2:** `PersistRef`, `GitSha40`, YAML, `docs/`, `FsDualArtifactStore`, DTOs v2, schemas `sddia.se.*`.
3. **Ceguera:** `sddia-io` y `sddia-core` no reciben `PersistRef` / `GitSha40` / literales `docs/`.
4. **Documentación de esta feature:** solo `.md`.
5. **Clientes:** `execute-process`, hooks `pre-push` y ciclo v1 de `sddia-qa` **no** se migran.

## 3. Layout de módulos

```text
SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/
  Cargo.toml                      # + sddia-core, schemars
  src/
    lib.rs                        # reexport v1 + v2
    persist_ref.rs                # RelRepoPath + Slug en canonical
    git_sha40.rs                  # intacto en invariante 40 hex; + JsonSchema manual
    objectives_manifest.rs        # v1 RO intacto
    validacion_manifest.rs        # v1 RO intacto
    dto_v2/
      mod.rs
      check.rs                    # CheckOutcome, EvidenceAnchor, CheckV2
      objectives.rs
      plan.rs
      execution.rs
      validacion.rs
      envelope_schema.rs          # espejo JsonSchema del envelope en disco
    epoch.rs                      # censo v1/v2/mixed
    fs_dual_store.rs              # FsDualArtifactStore
    domain_computer.rs            # DerivableComputer por kind.id
    schema_emit.rs                # emit_*_schema v2
    ops/                          # 5 ops v1 + ops v2 de librería
    ports/artifact_fs.rs          # firmas intactas
    testing/fake_artifact_fs.rs
SddIA/tools/sw-cycle-persist/src/main.rs   # meta obligatorio + CapsuleOp
SddIA/tools/sddia-qa/src/verify_contracts_parity.rs  # catálogo sddia.se.*
SddIA/contracts/sddia.se.*.schema.json
```

`std::fs` solo en `StdArtifactFs` (cápsula) y tests `TempDir`. Módulos de dominio siguen sin I/O directo.

## 4. `PersistRef` y `GitSha40` (**AC-1** / **L-PERSIST** / **D-PERSIST**)

```rust
impl PersistRef {
    pub fn canonical(kind: PersistKind, slug: impl Into<String>) -> Result<Self, PersistRefError>;
    pub fn parse_existing(path: &str) -> Result<Self, PersistRefError>;
    pub fn as_rel_repo_path(&self) -> Result<RelRepoPath, PersistRefError>;
}
```

- `canonical`: `Slug::parse` (error Piso 1 mapeado a `PersistRefError::InvalidPath`); path = `RelRepoPath::parse("{root}/{slug}")`.
- `parse_existing`: `RelRepoPath::parse` del path relativo; raíz `docs/{features,fixes,refactors,refactor}`; slug no vacío; lectura de alias `docs/refactor/<slug>` **sin** mutar histórico.
- Charset Slug **no** se exige en `parse_existing` (históricos).
- `GitSha40` permanece 40 hex minúsculas; rechazo `HEAD` / refs simbólicas.

## 5. DTOs v2 y derived (**AC-1** / **AC-2** / **L-DTO** / **L-CHECK** / **L-DERIVED**)

Todos los structs v2: `#[serde(deny_unknown_fields)]` + `JsonSchema`. El fichero en disco es `ArtifactEnvelope<Payload, Derived>` de Core (`schema_version: "2.0.0"`).

### 5.1 `CheckOutcome` y `EvidenceAnchor` (**D-CHECK**)

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CheckOutcome {
    Apto,
    NoApto { reason: String },
    Open,
    PendingCi { run_id: Option<String> },
    NotApplicable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EvidenceAnchor {
    Command { argv: Vec<String>, exit_code: i32 },
    Artifact { rel_path: String },
    Git { sha: GitSha40 },
    Ci { run_id: String, url: Option<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckV2 {
    pub id: String,
    pub name: String,
    pub outcome: CheckOutcome,
    pub evidence: Vec<EvidenceAnchor>,
}
```

`pending_ci` **no** cuenta como cerrado. `apto` y `not_applicable` sí. `EvidenceAnchor::Artifact.rel_path` debe pasar `RelRepoPath::parse`.

### 5.2 Payloads

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CriterionV2 {
    pub id: String,
    pub name: String,
    pub status: CriterionStatusV2, // open | closed
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObjectivesPayloadV2 {
    pub feature_name: String,
    pub process: String,
    pub criteria: Vec<CriterionV2>, // min 1 en write v2
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObjectivesDerivedV2 {
    pub criterion_count: u32,
    pub open_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanPhaseV2 {
    pub id: String,
    pub name: String,
    pub intent: String,
    pub delegates_to: Vec<String>,
    pub status: PhaseStatusV2, // pending | in_progress | done | blocked
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanPayloadV2 {
    pub feature_name: String,
    pub phases: Vec<PlanPhaseV2>, // min 1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanDerivedV2 {
    pub phase_count: u32,
    pub open_phase_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecutionItemV2 {
    pub id: String,
    pub task_id: String,
    pub status: ItemStatusV2, // applied | skipped | blocked
    pub commit_sha: Option<GitSha40>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecutionPayloadV2 {
    pub feature_name: String,
    pub items_applied: Vec<ExecutionItemV2>,
    pub phases_closed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecutionDerivedV2 {
    pub applied_count: u32,
    pub blocked_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidacionPayloadV2 {
    pub feature_name: String,
    pub branch: String,
    pub global: GlobalVerdictV2, // apto | no_apto
    pub checks: Vec<CheckV2>,
    pub git_changes: Vec<String>,
    pub pbi_archived: bool,
    pub validated_base_sha: Option<GitSha40>,
    pub validated_head_sha: Option<GitSha40>,
    pub validated_tree_sha: Option<GitSha40>,
    pub diff_digest: Option<String>,
    pub non_blocking_findings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidacionDerivedV2 {
    pub open_check_ids: Vec<String>,
    pub all_closed: bool,
}
```

`DerivableState`:

| Payload | `compute_derived` |
|---------|-------------------|
| objectives | `criterion_count = criteria.len()`; `open_ids` = status `open`, ordenados |
| plan | `phase_count`; `open_phase_ids` = status ≠ `done`, ordenados |
| execution | `applied_count` = status `applied`; `blocked_ids` ordenados |
| validacion | `open_check_ids` = outcome no cerrado; `all_closed` = lista vacía |

Write v2 rechaza `criteria` vacío, `phases` vacío, `feature_name` vacío y campo extra (`deny_unknown_fields` → `InvalidRequest`).

## 6. Época, store disco e integridad (**AC-2** / **AC-5** / **L-V1RO** / **L-HASH** / **D-DISK** / **D-EPOCH**)

```rust
pub enum ExpedienteEpoch { V1ReadOnly, V2Strict }

pub fn detect_epoch(fs: &dyn ArtifactFsPort, persist: &PersistRef)
    -> Result<ExpedienteEpoch, CycleArtifactStoreError>;
```

Censo: paths `{persist}/{objectives,plan,execution,validacion}.json`.

| Observación | Resultado |
|-------------|-----------|
| Ningún `.json` de los 4 | `V1ReadOnly` |
| Al menos un `.json` y todos los slots paired presentes tienen JSON `schema_version == "2.0.0"` y par `.md` | `V2Strict` |
| Mezcla: JSON de época + slot paired solo `.md`, o JSON con `schema_version` distinto | `MixedSchemaVersion` |
| JSON paired sin `.md` en `Full`/`validate` | `PairIncomplete` |

`FsDualArtifactStore`:

- Construye `DualLocator { directory: persist.as_rel_repo_path(), kind, base_name }`.
- Delega semántica de hash/derived/sello a la misma receta Core: `state_sha256` = JCS de `{schema_version, identity, producer, derived, payload}`; `narrative_sha256` = SHA-256 UTF-8 del `.md`.
- `read(StateOnly)` no exige narrativa; `Full` sí si `paired`.
- Write dual en época v1 → `InvalidRequest` ("directorio legacy v1").
- `validate` recorre locators paired existentes del expediente + el locator pedido.

Errores Core se propagan **sin** degradar a warn: `DerivedMismatch`, `PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`, `MixedSchemaVersion`.

Lector v1 RO: ops actuales (`read_validacion`, `check_open_acs`, …) sobre `.md`/YAML. Cero escritura de migración. Rutas históricas: `docs/{features,fixes,refactors,refactor}/`.

## 7. Schemas y paridad (**AC-3** / **L-SCHEMA** / **D-SCHEMA-HOME** / **D-SCHEMA-ID**)

1. `schema_emit.rs` emite 4 schemas del envelope v2 (espejo de serialización Core + payload/derived de §5).
2. Ficheros en `directories.contracts`.
3. `verify_contracts_parity.rs`: catálogo adicional `SE_SCHEMA_CATALOG_V2`; `emit_for` llama a `sw_cycle_persist::schema_emit`; **conserva** `CYCLE_SCHEMA_CATALOG` v1.
4. `sddia-io` **no** gana DTOs SE ni emit v2.
5. Filas nuevas en `contracts-contract.md` §3; la prohibición §5 (schemas `sddia.cycle.*` agnósticos) permanece. Los `sddia.se.*` **sí** son dominio y viven fuera de Core.
6. Gate: `sddia-qa verify-contracts-parity --json` → `ok: true`, `errors: []`.

`GitSha40` / `Sha256Digest` / `RelRepoPath` en schema: string con patrón; Piso 2 implementa `JsonSchema` manual donde Core no lo deriva.

## 8. Cápsula (**AC-4** / **L-OPS** / **L-META** / **L-ATOMIC** / **D-ENUM** / **D-META** / **D-FS**)

### 8.1 Envelope

```json
{
  "meta": {
    "schemaVersion": "2.0",
    "entityKind": "tool",
    "entityId": "sw-cycle-persist"
  },
  "request": { "op": "read", "persist_ref": "docs/features/x", "artifact": "objectives", "mode": "full" }
}
```

`validate_meta`: ausencia de `meta` → error. `request` se deserializa a:

```rust
#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum CapsuleOp {
    ResolvePersistRef { kind: Option<String>, slug: Option<String>, path: Option<String> },
    ReadValidacion { persist_ref: String, use_fake_fs: Option<bool>, seed_validacion: Option<String> },
    CheckOpenAcs { persist_ref: String, use_fake_fs: Option<bool> },
    VerifyDiffSeal { persist_ref: String, base_sha: String, head_sha: String, /* digests stub */ },
    ResealValidacion { persist_ref: String, base_sha: String, head_sha: String, /* digests stub */ },
    Read { persist_ref: String, artifact: ArtifactSlot, mode: ReadModeDto },
    Write { persist_ref: String, artifact: ArtifactSlot, payload: Value, narrative_md: String, producer: ProducerDto },
    PatchState { persist_ref: String, artifact: ArtifactSlot, payload: Value, producer: ProducerDto },
    Seal { persist_ref: String, artifact: ArtifactSlot, sealer: String, sealed_at: String },
    Validate { persist_ref: String, artifact: ArtifactSlot },
}
```

`ReadModeDto`: `state_only` | `narrative_only` | `full`. Op desconocida o campo extra → error sin side-effects. `UNKNOWN_OP` se conserva como mensaje para op no perteneciente al conjunto.

### 8.2 Disco

`StdArtifactFs`:

- Resuelve paths vía `RelRepoPath`; rechaza absolutas / `..`.
- `write_text` → `write_bytes_atomic`.
- Dual write usa el store; no `std::fs::write`.

`RequestGit` stub de Fase 1 (digests preinyectados) permanece para ops v1 de sello.

### 8.3 Coexistencia v1

| Época | Ops v1 | Ops v2 |
|-------|--------|--------|
| v1 (cero JSON) | comportamiento actual; `reseal_validacion` escribe `.md` atómico | write/patch/seal → `InvalidRequest` |
| v2 | `read_validacion` / `check_open_acs` / `verify_diff_seal` leen JSON; `reseal_validacion` → error | ops duales |
| mixed | cualquier op de expediente → `MixedSchemaVersion` | igual |

## 9. Mutación genómica de la tool (**D-TOOL-VER**)

Vía única: `action:execute-process` `process_name: entity-manager`:

| Input | Valor |
|-------|--------|
| `entity_class` | `tool` |
| `entity_name` | `sw-cycle-persist` |
| `lifecycle_operation` | `update` |
| semilla | cuerpo con 10 ops; `meta` obligatorio; **`version: "1.0.0"`** (Laudo T5 AUT-327; SemVer índice diferido) |

Exigir `handoff_hash_signature_new != handoff_hash_signature_old`. Rechazar `idempotent` como mutación aplicada (**KZ-PRM-04**). Actualizar fila de índice. **Prohibido** editar el `.md` de la tool a mano.

## 10. Criterios de aceptación y oráculos mecánicos

Norma **KZ-PRM-01**: cada AC declara oráculo ejecutable. Captura en rojo (`oracle-red.log` bajo `persist_ref`) **antes** de cambios productivos de Ola 1.

| ID | Criterio | Oráculo mecánico |
|----|----------|-------------------|
| **AC-1** | 4 DTOs v2 estrictos; `PersistRef`+`RelRepoPath`; `CheckOutcome`+`EvidenceAnchor`; `criteria` obligatorio | `cargo test -p sw-cycle-persist dto_v2:: persist_ref:: git_sha40::` — rechazo unknown field, `criteria` vacío, slug inválido en `canonical`, path `..` |
| **AC-2** | `derived` + integridad fail-closed; sello converge | `cargo test -p sw-cycle-persist fs_dual_store:: epoch::` — tamper derived/state/narrative; `seal` de validacion |
| **AC-3** | 4 schemas schemars + paridad; catálogo v1 intacto | `sddia-qa verify-contracts-parity --json` → `ok: true`; existencia de `sddia.se.*.schema.json`; `CYCLE_SCHEMA_CATALOG` sigue en 4 ids v1 |
| **AC-4** | Cápsula: 5 ops v2 + `meta` + enum + atómico | `cargo test -p sw-cycle-persist-capsule` — `meta` ausente falla; `read`/`write`/`patch_state`/`seal`/`validate`; ausencia de `std::fs::write` en `StdArtifactFs` (búsqueda determinista vía `sddia-qa`/`rg` por `shell-executor`) |
| **AC-5** | v1 RO; mixed → `MixedSchemaVersion`; sin migración | `cargo test -p sw-cycle-persist` fixtures: dir solo `.md`; dir mixto; alias `docs/refactor/` |
| **AC-6** | Suite fail-closed + `cargo test` de 4 crates | `cargo test -p sw-cycle-persist -p sw-cycle-persist-capsule -p sddia-io -p sddia-qa` |
| **AC-7** | Cápsulas saneadas | `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

Captura roja mínima: tests/oráculos que fallen por DTOs v2 ausentes, schemas `sddia.se.*` ausentes, `meta` aún opcional, `std::fs::write` en cápsula.

## 11. Touchpoints

| Path | Rol |
|------|-----|
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/**` | DTOs, PersistRef, store disco, emit, ops |
| `SddIA/tools/sw-cycle-persist/**` | cápsula |
| `SddIA/tools/sw-cycle-persist.md` + `SddIA/tools/index.md` | genoma tool **1.0.0** (Laudo T5); contenido/hash alineados con entity-manager |
| `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs` | catálogo v2 |
| `SddIA/contracts/sddia.se.*.schema.json` + `contracts-contract.md` | paridad |
| `SddIA/Cargo.lock` | `schemars` ya presente vía `sddia-io` |
| `SddIA/evolution/` + `Evolution_log.md` | diff material / tool |
| `docs/features/sw-cycle-persist-v2/{spec,plan,implementation,execution,validacion,oracle-red.log}` | cascada + rojo Ola 0 |

**Fuera de touchpoints:** `sddia-core` (salvo consumo), `sddia-io` (regresión verde, sin DTOs SE), `execute-process`, hooks `pre-push`, migración de consumidores, persistir `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` bajo `docs/`, `docs/todos/`, pares `.json` de este expediente, `docs/audits/AUT-327.md`.

## 12. Fuera de alcance

- Reabrir primitivas Core de AUT-326 o el puerto `CycleArtifactStorePort`.
- Introducir `PersistRef` / `GitSha40` / `docs/` en Shared Kernel o en `sddia-io`.
- Migrar consumidores a pares v2.
- Mutar o migrar en caliente históricos v1.
- Autocorregir `derived` o degradar mismatch a warn.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## 13. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-AUT-327, O1–O7, AC-1…7) |
| Semilla | refine `4612f480-bed3-432c-ac07-2f94108c8384` / **AUT-327** |
| Tracker | `.SddIA/state/tracker-outbound/AUT-327.jsonl` |
| Prerrequisito | `docs/features/dual-artifact-store-core/` (AUT-326 APTO) |
| Contexto Piso 2 v1 | `docs/features/man-60-sw-cycle-persist-architecture/` |
| Proceso | `directories.process_domain_roots` → `feature.md` |
| Norma | `directories.library_norms` → `features-documentation-pattern.md` |
| I/O cápsula | `capsule-json-io` 2.0 |
