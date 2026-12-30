---
feature_name: sddia-audit-contracts
created: "2026-12-30"
updated: "2026-12-30"
process: feature
base: main
scope: "Crate satélite sddia-audit-contracts: AuditReportPayload/Derived, WaveZeroMatrix, GitSha40 local, schema envelope sddia.audit.report y paridad schemars en sddia-qa; 0 kernel / 0 B io / 0 execute-process / 0 sw-cycle-persist"
branch_name: feat/sddia-audit-contracts
persist_ref: docs/features/sddia-audit-contracts
pbi_ref: AUT-355
document_id: PBI-AUD-1
execution_id: "a99cddb6-f73d-431a-8f25-da3882a00846"
refinement_execution_id: "2ad29e52-9bda-4246-914d-92a3d501f78e"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: sddia-audit-contracts-pbi-aud-1-satellite-crate
depends_on: []
impacts_doc: true
tracker_channel: ".SddIA/state/tracker-outbound/AUT-355.jsonl"
---

# Especificación técnica — sddia-audit-contracts (`AUT-355`)

Entrada: `objectives.md` (cuerpo = `refined_requirements`) + `clarify.md` (laudos L-*) + semilla **PBI-AUD-1** / canal **AUT-355** (refine `2ad29e52-9bda-4246-914d-92a3d501f78e`, verdict `refined`). Dependencias: ninguna. Esta spec cierra las decisiones que Mayeuta dejó a Dedalo (**D5**): forma del wrapper serializable de `RelRepoPath`/`Slug`, alta de miembro workspace, fila de catálogo, punto de conexión en `sddia-qa`, y la distinción entre `schema_version` del payload (`1.0.0`) y del envelope dual (`2.0.0`). **No** reabre el laudo P1–P4 / Opción 1b.

### Impacto en Documentación

- `SddIA/contracts/contracts-contract.md` — fila nueva `sddia.audit.report` / `1.0.0` / DTO `AuditReportEnvelopeSchema` (catálogo de familia pasa de 18 a 19 schemas JSON).
- Expediente de esta feature: `spec.md` + `plan.md` ahora; `implementation.md` / `execution.md` / `validacion.md` en forja. Patrón v1 (solo `.md`). Sin ficheros nuevos en `docs/todos/`.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `SddIA/crates/` | ENOENT (MCP `fs_list`) | Crear directorio + crate librería (**L-SEDE**) |
| `SddIA/contracts/sddia.audit.report.schema.json` | ausente; catálogo vivo = 18 JSON Schema | Materializar schema + fila (**L-CATALOG** / **L-P4**) |
| `SddIA/Cargo.toml` `members` | sin `crates/*`; `sw-cycle-persist` alta **explícita** (glob no cubre library) | Miembro explícito `crates/sddia-audit-contracts` (**D-WS**) |
| `RelRepoPath` | `parse` DA-2; derives solo `Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash`; **sin** serde / JsonSchema | Wrapper `AuditRelPath` en satélite; validación = `RelRepoPath::parse` (**L-BLIND** / **D-WRAP-PATH**) |
| `Slug` | `parse` kebab 1..64; serde sí; JsonSchema no | Wrapper `AuditSlug` (**D-WRAP-SLUG**) |
| `DerivableState` / `DerivableComputer` / `DerivedMismatch` | ciegos; `compute_derived(payload: &Self) -> Derived` | Impl en satélite + `AuditReportComputer` (**L-DERIVE**) |
| `ArtifactEnvelope<P,D>` + `IntegrityBlock.narrative_sha256` | serde + `deny_unknown_fields`; **sin** JsonSchema en core | Espejo JsonSchema en satélite (patrón `envelope_schema.rs` de `sw-cycle-persist`) sin mutar kernel (**D-ENVELOPE-SCHEMA**) |
| Dual store `SCHEMA_V2` | envelope persistido exige `schema_version == "2.0.0"` | Payload de auditoría permanece `"1.0.0"`; envelope dual `"2.0.0"` (**D-ENV-VER**) |
| `GitSha40` | vive en `sw-cycle-persist/src/git_sha40.rs`; serde + JsonSchema | Copia conceptual local ~35 LOC; **0** dep (**L-SHA** / **D-SHA**) |
| `verify_contracts_parity.rs` `emit_for` | conoce io / cycle / SE / process; **ignora** `sddia.audit.report`; `schema_parity` compara solo `required` + keys de `properties` raíz | Catálogo + brazo `emit_for` + dep path; oráculo `--lib` extra de nested `additionalProperties` (**D-PARITY**) |
| `sddia-qa/Cargo.toml` | ya depende de `sw-cycle-persist` | Añadir `sddia-audit-contracts`; blast radius = binario `sddia-qa` (**L-QA**) |
| `verify-compiled-capsules` `SCAN_ROOTS` | `engine/skills/tools/daemons/interfaces` + `src/main.rs`; **no** escanea `SddIA/crates/` | Crate lib-only **no** incrementa `crate_count`; invariante igualdad sin número mágico (**L-CAPSULE**) |
| `execute-process/Cargo.toml` | 0 dep de auditoría | 0 cambios (**L-P7**) |
| `sddia-io` / `sddia-core` | kernel ciego; io emisores Ola 0 | 0 / 0 B (**L-P3** / **L-IO0**) |
| Git (git-manager) | `?? docs/features/sddia-audit-contracts/` + `?? docs/audits/AUT-355.md` | Ola 0 registra el árbol real; Dedalo no toca el audit |
| Baseline DoR | `4902a985` | Ancla refine-item |

## 1. Contexto y decisiones cerradas por Dedalo

Cerrar el hueco de contrato de auditoría recurrente: tipos fuertes, derivación determinista y schema envelope en paridad, sede satélite, kernel intacto.

| ID | Decisión Dedalo |
|----|-----------------|
| **D-WS** | Alta **explícita** en `SddIA/Cargo.toml` `members`: `"crates/sddia-audit-contracts"`. El crate es **lib-only** (sin `src/main.rs`); **no** entra en `default-members` (no es cápsula residente). |
| **D-WRAP-PATH** | Newtype `AuditRelPath(RelRepoPath)`: `Serialize`/`Deserialize` transparentes vía string + `RelRepoPath::parse`; `JsonSchema` = `{type: string}`. API: `parse`, `as_str`, `as_rel`. |
| **D-WRAP-SLUG** | Newtype `AuditSlug(Slug)`: serde vía string + `Slug::parse`; `JsonSchema` = `{type: string, minLength: 1, maxLength: 64}`. |
| **D-SHA** | `GitSha40` local: 40 hex, normaliza a minúsculas, rechaza vacío / `HEAD` / `REF:` / `/` / `refs/` / longitud ≠ 40 / no-hex. Serde + JsonSchema (`minLength`/`maxLength` 40). **Prohibido** `use sw_cycle_persist`. |
| **D-CONSTREF** | `ConstitutionRef`: string no vacío; rechazo fail-closed de absolutas/`~`/`..`/UNC/unidad Windows; acepta `RelRepoPath` **o** ID de documento (`[A-Za-z0-9][A-Za-z0-9._:-]{0,127}`). |
| **D-FINDING-ID** | `AuditFinding.id`: string no vacío tras trim. Resto de strings de finding/candidate: tal cual semilla (sin recorte extra). |
| **D-VALIDATE** | Invariantes que serde no cubre (`schema_version` exacto, `id` no vacío, líneas, `axes` `1..=4`) viven en `validate_audit_report_payload`. `DerivableComputer` **siempre** valida antes de derivar; fallo → `InvalidRequest`. Deserialización serde cubre tipos, enums y DA-2 de wrappers. |
| **D-PROFILE** | `profile_or_initiative: AuditSlug` abierto (kebab). Los cuatro perfiles nombrados son ejemplos válidos, **no** un enum cerrado. |
| **D-ENV-VER** | `AuditReportPayload.schema_version` = exacto `"1.0.0"` (contrato de auditoría). Envelope dual persistible = `ArtifactEnvelope` con `schema_version` `"2.0.0"` (gate del store). Catálogo de familia: SemVer `1.0.0`, `$id` `sddia.audit.report`. |
| **D-ENVELOPE-SCHEMA** | `AuditReportEnvelopeSchema` espejo JsonSchema del envelope (identity/producer/integrity/seal) + payload/derived de auditoría. `emit_audit_report_schema()` parchea `$schema` Draft 2020-12 y `$id`. Escritura a disco: test `#[ignore]` análogo a `schema_emit.rs` SE; el fichero canónico se commitea. |
| **D-COMPUTER** | `AuditReportComputer` impl `DerivableComputer`: `from_value::<AuditReportPayload>` → validate → `compute_derived` → `to_value`. Errores de parse → `InvalidRequest`. |
| **D-ASSERT** | `assert_derived_matches(payload, stored) -> Result<(), CycleArtifactStoreError>`: si `compute_derived(payload) != stored` → `DerivedMismatch`. Cubre los 3 `AuditVerdict`. |
| **D-PARITY** | `verify_contracts_parity.rs`: constante `AUDIT_SCHEMA_CATALOG`, `check_catalog` adicional, brazo `("sddia.audit.report", "1.0.0")` → `sddia_audit_contracts::emit_audit_report_schema()`. `sddia-qa` gana dep path. **0 B** `sddia-io`. |
| **D-KIND** | Kind opaco de referencia (este corte no cablea writers): `ArtifactKind { id: "audit-report", paired: true }`. Narrativa en `.md` hermano. |
| **D-COUNTS** | `SeverityCounts { critical, high, medium, low: u32 }`; `total_findings = findings.len() as u32`; conteos = histograma de `severity`. `wave_zero_matrix` y `unverified_gaps` **no** entran en conteos; gaps solo eligen `AUDIT_PARTIAL` vs `AUDIT_OK` cuando `total_findings == 0`. |

Laudos Mayeuta no relajables: **L-MISSION**, **L-SEDE**, **L-P1**, **L-DERIVE**, **L-P2**, **L-P3**, **L-BLIND**, **L-P4**, **L-NARR**, **L-CATALOG**, **L-QA**, **L-SCOPE**, **L-CAPSULE**, **L-DA2**, **L-TRACKER**, **L-GIT**, **L-IO0**, **L-SHA**, **L-WAVE**, **L-CLOSED**, **L-P7**.

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  SAT["sddia-audit-contracts\nAuditReportPayload + Derived + WaveZeroMatrix"] --> CORE["sddia-core DOMAIN_BLIND\nRelRepoPath::parse / Slug::parse\nDerivableState / ArtifactEnvelope"]
  SAT --> EMIT["emit_audit_report_schema\nschemars 0.8"]
  EMIT --> DISK["SddIA/contracts/sddia.audit.report.schema.json"]
  QA["sddia-qa verify-contracts-parity"] --> EMIT
  QA --> DISK
  DUAL["DualArtifactStore\nreferencia; writers fuera de alcance"] -.->|tipos compatibles| SAT
  SE["sw-cycle-persist GitSha40"] -.->|solo referencia conceptual| SAT
```

Reglas de capas:

1. **Kernel:** consumo de `RelRepoPath`, `Slug`, `DerivableState`, `DerivableComputer`, `CycleArtifactStoreError`, `ArtifactEnvelope` / identity / producer / integrity. Cero mutación.
2. **Satélite:** única sede de tipos de auditoría, wrappers, `GitSha40`, computer, emisor schema.
3. **QA:** único binario mutado; conecta emisor ↔ disco.
4. **Prohibido:** serde/JsonSchema en primitivas core; emisor en `sddia-io`; deps en `execute-process`; importar `sw-cycle-persist`; `narrative_md` en JSON; writers/handlers; `docs/todos/`.

## 3. Layout del crate

```text
SddIA/crates/sddia-audit-contracts/
  Cargo.toml
  src/
    lib.rs                 # reexports + emit_audit_report_schema
    error.rs               # AuditContractError (thiserror) mapeable a InvalidRequest
    git_sha40.rs           # GitSha40 local
    wrappers.rs            # AuditRelPath, AuditSlug, ConstitutionRef
    enums.rs               # AuditKind, AuditSeverity, AuditCategory, AuditLayer, AuditEffortEst, AuditVerdict
    payload.rs             # AuditReportPayload, AuditFinding, AuditLocation, PbiCandidate, SeverityCounts
    derived.rs             # AuditReportDerived + DerivableState
    wave_zero.rs           # WaveZeroMatrix, WaveZeroAxis
    validate.rs            # validate_audit_report_payload
    computer.rs            # AuditReportComputer + assert_derived_matches
    envelope_schema.rs     # espejos JsonSchema del envelope + AuditReportEnvelopeSchema
    schema_emit.rs         # emit + patch $id/$schema; test ignore de materialización
```

### 3.1 `Cargo.toml`

| Campo | Valor |
|-------|-------|
| `name` | `sddia-audit-contracts` |
| `edition` | `2021` |
| deps | `sddia-core` path `../../sddia-core`; `serde` derive; `serde_json`; `schemars` `0.8` features `derive`; `thiserror` `1.0` |
| prohibido | `sw-cycle-persist`, `sddia-io` (salvo reexport accidental; no añadir), `execute-process`, `tokio`, `lancedb` |

## 4. Wrappers y `GitSha40` (**AC-1** / **L-BLIND** / **L-SHA** / **L-DA2**)

### 4.1 `AuditRelPath`

```rust
pub struct AuditRelPath(sddia_core::primitives::RelRepoPath);
impl AuditRelPath {
    pub fn parse(raw: &str) -> Result<Self, AuditContractError>;
    pub fn as_str(&self) -> &str;
}
```

Deserialize: string → `RelRepoPath::parse` → error serde si falla (incluye `/abs`, `~/x`, `..`, UNC, `C:`, vacío). Serialize: `as_str()`. JsonSchema: string.

### 4.2 `AuditSlug`

```rust
pub struct AuditSlug(sddia_core::primitives::Slug);
impl AuditSlug {
    pub fn parse(raw: &str) -> Result<Self, AuditContractError>;
    pub fn as_str(&self) -> &str;
}
```

### 4.3 `GitSha40`

Misma semántica que la referencia conceptual (`parse` → minúsculas; rechazo simbólicos). Tests: acepta 40 hex mixto → lower; rechaza `HEAD`, corto, no-hex, vacío, `refs/heads/main`.

### 4.4 `ConstitutionRef`

1. Trim; vacío → error.
2. Si parece absoluta (`/` inicial, `~`, `\\`, unidad Windows) → error DA-2.
3. Si `RelRepoPath::parse` ok → aceptar (ruta relativa de repo).
4. Si no: ID de documento `[A-Za-z0-9][A-Za-z0-9._:-]{0,127}` → aceptar.
5. Cualquier otro → error.

## 5. Contrato P1 — payload, derived, enums (**AC-1** / **L-P1** / **L-CLOSED** / **L-DERIVE**)

Todos los structs de esta sección: `#[serde(deny_unknown_fields)]` + `JsonSchema`. Enums: `rename_all` indicado; valores fuera de lista → error serde.

### 5.1 Enums

| Tipo | serde | Variantes |
|------|-------|-----------|
| `AuditKind` | `snake_case` | `SystemDeepAudit`, `WaveZeroProbe` |
| `AuditSeverity` | `snake_case` | `Critical`, `High`, `Medium`, `Low` |
| `AuditCategory` | `snake_case` | `Security`, `ContractDrift`, `DeadCode`, `Coupling`, `Telemetry` |
| `AuditLayer` | `snake_case` | `Core`, `Engine`, `Capsule`, `Genome` |
| `AuditEffortEst` | exacto | `S`, `M` (`rename = "S"` / `"M"`) |
| `AuditVerdict` | `SCREAMING_SNAKE_CASE` | `AuditOk`, `AuditPartial`, `AuditFindings` → `AUDIT_OK` \| `AUDIT_PARTIAL` \| `AUDIT_FINDINGS` |

### 5.2 `AuditReportPayload`

| Campo | Tipo |
|-------|------|
| `schema_version` | `String` — validate exige `"1.0.0"` |
| `audit_kind` | `AuditKind` |
| `profile_or_initiative` | `AuditSlug` |
| `base_head_sha` | `GitSha40` |
| `findings` | `Vec<AuditFinding>` |
| `pbi_candidates` | `Vec<PbiCandidate>` |
| `wave_zero_matrix` | `Option<WaveZeroMatrix>` — `skip_serializing_if = "Option::is_none"` |
| `unverified_gaps` | `Vec<String>` |

**Prohibido** campo `narrative_md` (**L-NARR**).

### 5.3 `AuditFinding` / `AuditLocation` / `PbiCandidate`

`AuditFinding`: `id`, `severity`, `category`, `invariant_ref`, `location`, `evidence`, `recommended_action`.

`AuditLocation`: `path: AuditRelPath`, `line_start: u32`, `line_end: u32`. Validate: `line_start >= 1` y `line_end >= line_start`.

`PbiCandidate`: `title`, `layer: AuditLayer`, `effort_est: AuditEffortEst`, `linked_findings: Vec<String>`, `acceptance_hint`.

### 5.4 `AuditReportDerived` + regla

```rust
pub struct SeverityCounts { pub critical: u32, pub high: u32, pub medium: u32, pub low: u32 }
pub struct AuditReportDerived {
    pub counts_by_severity: SeverityCounts,
    pub total_findings: u32,
    pub verdict: AuditVerdict,
}

impl DerivableState for AuditReportPayload {
    type Derived = AuditReportDerived;
    fn compute_derived(payload: &Self) -> Self::Derived { /* D-COUNTS + L-DERIVE */ }
}
```

Regla de veredicto (solo `findings` + `unverified_gaps`):

- `total_findings > 0` → `AUDIT_FINDINGS`
- si no, `!unverified_gaps.is_empty()` → `AUDIT_PARTIAL`
- si no → `AUDIT_OK`

`compute_derived` **ignora** `wave_zero_matrix` (**L-WAVE**).

## 6. Contrato P2 — `WaveZeroMatrix` (**L-P2** / **L-WAVE**)

| Campo | Tipo |
|-------|------|
| `initiative_id` | `AuditSlug` |
| `constitution_ref` | `ConstitutionRef` |
| `axes` | `Vec<WaveZeroAxis>` — validate `1..=4` |
| `pbi_sequence` | `Vec<String>` |

`WaveZeroAxis`: `id`, `title`, `objective`, `summary`, `coupled_paths: Vec<AuditRelPath>`, `linked_findings: Vec<String>`. `deny_unknown_fields`.

Validate si `Some`: `axes.len()` en `1..=4`; cada `coupled_paths` ya filtrado por `AuditRelPath`. Matriz `None` es válida.

## 7. Envelope schema P4 (**AC-3** / **L-P4** / **D-ENVELOPE-SCHEMA** / **D-ENV-VER**)

`AuditReportEnvelopeSchema` (raíz del JSON Schema en disco):

| Campo raíz | Origen |
|-----------|--------|
| `schema_version` | string (valor dual `2.0.0` en persistencia; el schema describe el envelope) |
| `identity` | `ArtifactIdentitySchema { artifact_id, kind: {id, paired} }` |
| `producer` | `ArtifactProducerSchema { agent, execution_id }` |
| `payload` | `AuditReportPayload` |
| `derived` | `AuditReportDerived` |
| `integrity` | `{ state_sha256, narrative_sha256 }` strings |
| `sealed` | opcional `SealBlockSchema` |

Raíz `required` (alineado a `sddia.se.objectives`): `derived`, `identity`, `integrity`, `payload`, `producer`, `schema_version`. `sealed` opcional. Cada objeto: `additionalProperties: false`. `$id`: `sddia.audit.report`. `$schema`: Draft 2020-12. `$id` de fichero / catálogo SemVer: `1.0.0`.

El gate `schema_parity` actual solo cruza `required` y keys de `properties` **raíz**. Por eso AC-3 exige además un test `--lib` que emita el schema y afirme:

- `$id == "sddia.audit.report"`
- `$schema` Draft 2020-12
- payload nested `additionalProperties == false`
- `payload.schema_version` presente
- enum `verdict` contiene exactamente `AUDIT_OK`, `AUDIT_PARTIAL`, `AUDIT_FINDINGS`

Materialización: pretty JSON + `\n` final en `SddIA/contracts/sddia.audit.report.schema.json`.

Fila en `contracts-contract.md` §3:

`| \`sddia.audit.report\` | \`1.0.0\` | \`sddia.audit.report.schema.json\` | \`AuditReportEnvelopeSchema\` |`

## 8. Validación, computer y DerivedMismatch (**AC-2**)

```rust
pub fn validate_audit_report_payload(p: &AuditReportPayload) -> Result<(), AuditContractError>;
pub fn assert_derived_matches(
    payload: &AuditReportPayload,
    stored: &AuditReportDerived,
) -> Result<(), CycleArtifactStoreError>;
```

`AuditReportComputer` (unit struct) impl `DerivableComputer` para consumo futuro del store. Este corte **no** registra el computer en `execute-process` ni escribe artefactos.

Casos `--lib` mínimos (cada uno in-memory, objetivo `< 1 ms`):

1. Campo desconocido en payload / finding / location / candidate / derived / matrix / axis → error.
2. `location.path` / `coupled_paths` / `constitution_ref` absolutos (`/tmp/x`, `~/x`, `C:\\x`) → error.
3. `base_head_sha`: `HEAD`, corto, no-hex → error; 40 hex mixto → ok normalizado.
4. `line_start = 0` → error; `line_end < line_start` → error; `line_start = 1`, `line_end = 1` → ok.
5. `axes` len 0 y 5 → error; 1 y 4 → ok; matriz ausente → ok.
6. Mismo payload con/sin `wave_zero_matrix` (y con matrices distintas) → `compute_derived` idéntico.
7. `assert_derived_matches` falla con `DerivedMismatch` si se altera `verdict` en cada uno de los 3 estados (construir fixtures: 0 findings + 0 gaps; 0 findings + gap; ≥1 finding).
8. Roundtrip serde de un payload mínimo válido por `audit_kind`.
9. Emisión schema (asserts §7).
10. `Cargo.toml` del satélite no contiene `sw-cycle-persist` (test que lee el manifiesto del crate).

Fixtures de path: relativas tipo `src/lib.rs`. `file_name` de fixtures `<= 128` B.

Comando canónico:

```text
RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-audit-contracts --lib
```

(`SddIA/.cargo/config.toml` ya fija `-Dwarnings`; el env del AC es cinturón.)

## 9. Conexión QA y catálogo (**AC-3** / **AC-4** / **D-PARITY**)

| Pieza | Cambio |
|-------|--------|
| `SddIA/tools/sddia-qa/Cargo.toml` | `sddia-audit-contracts = { path = "../../crates/sddia-audit-contracts" }` |
| `verify_contracts_parity.rs` | `AUDIT_SCHEMA_CATALOG`; `emit_for`; `check_catalog` en `run` |
| `contracts-contract.md` | fila §3 |
| schema disco | generado / commiteado |

Oráculo AC-4 paridad:

```text
SddIA/target/debug/sddia-qa verify-contracts-parity --json
# o release equivalente post-build -p sddia-qa
# ok: true, exitCode 0; checked_schemas incrementa en 1 respecto al baseline Ola 0
```

Rebuild `-p sddia-qa` (debug para el gate de paridad durante forja; release + seal en cierre). **Prohibido** `cargo build --workspace --release`.

KA-TOR-01: `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. El crate lib-only no entra en `SCAN_ROOTS`; sí puede dejar **stale** el binario `sddia-qa` por path-dep (frescura de fuentes) → rebuild `-p sddia-qa` + seal.

## 10. Criterios de aceptación y oráculos mecánicos

Norma **KZ-PRM-01**: cada AC declara oráculo ejecutable. Captura en rojo (`oracle-red.log` bajo `persist_ref`) **antes** de cambios productivos de Ola 1.

| ID | Criterio | Oráculo mecánico |
|----|----------|-------------------|
| **AC-1** | Crate satélite compilando con tipos cerrados, `GitSha40` local, wrappers, reutilización de primitivas core sin mutarlas | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-audit-contracts --lib` (compile) + `git-manager` diff vacío bajo `SddIA/sddia-core/` |
| **AC-2** | Suite `--lib` de rechazo, DA-2, SHA, líneas, axes, wave-zero, DerivedMismatch ×3 | mismo `cargo test … --lib` con `RUSTFLAGS=-Dwarnings`; casos §8 |
| **AC-3** | Schema envelope en disco + emisor schemars + conexión parity | test `--lib` de emisión (§7) + existencia del fichero + brazo `emit_for` + fila catálogo |
| **AC-4** | Paridad `ok: true` + KA-TOR-01 | `sddia-qa verify-contracts-parity --json` + `verify-compiled-capsules --json` (igualdad, stale/missing 0, success true; sin número mágico) |
| **AC-5** | Barreras de jurisdicción | `git-manager` diff / status: 0 paths bajo `SddIA/sddia-core/`, `SddIA/sddia-io/`, `SddIA/engine/execute-process/`, `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/`; manifiesto satélite sin dep `sw-cycle-persist` |

### 10.1 Invariantes de cierre

- **KA-TOR-01:** igualdad binarios/crates; stale/missing 0; success true.
- **`execution.md`:** sin literales prohibidos de cierre documental (`PARCIAL`, `NO EJECUTADO`, …).
- **`validacion.md`:** mapa plano `AC-n: APTO`.
- **Aislamiento:** 0 secretos; 0 ficheros nuevos `docs/todos/`; 0 rutas absolutas de host en schema/payload de ejemplo.
- **Warnings:** `rust-warning-gate` — cero warnings rustc en crates tocados.

## 11. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/crates/sddia-audit-contracts/**` | **Nuevo** crate librería |
| `SddIA/Cargo.toml` | miembro `crates/sddia-audit-contracts` |
| `SddIA/Cargo.lock` | resolución (schemars ya en lock vía io / sw-cycle-persist) |
| `SddIA/contracts/sddia.audit.report.schema.json` | **Nuevo** schema |
| `SddIA/contracts/contracts-contract.md` | fila catálogo |
| `SddIA/tools/sddia-qa/Cargo.toml` | dep path |
| `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs` | catálogo + `emit_for` |
| `docs/features/sddia-audit-contracts/{spec,plan,implementation,execution,validacion,oracle-red.log}` | cascada + rojo Ola 0 |

**Fuera de touchpoints:** `SddIA/sddia-core/**`, `SddIA/sddia-io/**`, `SddIA/engine/execute-process/**`, `sw-cycle-persist/**`, writers DualArtifactStore de auditoría, handlers, `docs/todos/`, pares `.json` de este expediente, `docs/audits/AUT-355.md`.

## 12. Fuera de alcance

- Mutar kernel, crecer io, tocar orquestador, acoplar códice persist.
- Cablear persistencia/orquestación de informes.
- Incrustar narrativa en JSON.
- Cerrar `profile_or_initiative` a un enum de cuatro perfiles.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.

## 13. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-AUD-1, O1–O5, AC-1…5) |
| Semilla | **PBI-AUD-1** / refine `2ad29e52-9bda-4246-914d-92a3d501f78e` |
| Tracker | **AUT-355** → `.SddIA/state/tracker-outbound/AUT-355.jsonl` |
| Kernel | `RelRepoPath`, `Slug`, `DerivableState`, `ArtifactEnvelope`, `DualArtifactStore` (referencia) |
| Referencia SHA | `sw-cycle-persist/src/git_sha40.rs` (conceptual, 0 dep) |
| Paridad | `verify_contracts_parity.rs`, `contracts-contract.md` |
| Proceso | `feature.md` fase Diseño de Blueprint |
| Norma | `features-documentation-pattern` v1.3.0 |
| Sucesores | writers DualArtifactStore de auditoría; procesos de probe (fuera de este PBI) |
