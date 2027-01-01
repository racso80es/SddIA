---

feature_name: aut-371-epoch-gates-v1-v2
created: "2027-01-01"
updated: "2027-01-01"
process: feature
phase: Diseño de Blueprint
agent: dedalo
branch_name: feat/aut-371-epoch-gates-v1-v2
persist_ref: docs/features/aut-371-epoch-gates-v1-v2
pbi_ref: AUT-371
tracker_ref: AUT-371
norm_ref: features-documentation-pattern
depends_on:
  - AUT-369
status: ready_for_execution
dedalo_verdict: ok
execution_id: "657be651-7892-4adb-8ad4-a0c6f1f08cf8"
---
# Spec — AUT-371 (PBI-4c): gates deterministas binarios `V1ReadOnly` / `V2Strict` en `execute-process`

Entradas: `objectives.md`, `clarify.md` (D0–D6, AC-1…AC-3), semilla refinada `AUT-371` (hallazgo `WZ-E2-04`, acta `9c8b5eb8`).
Abreviaturas de ruta:
- `EP = SddIA/engine/execute-process/src/engine`
- `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`

---

## 1. Evidencia verificada (Filtro A)

| Hecho verificado | Impacto de diseño | Fuente |
|---|---|---|
| `detect_epoch` (`ExpedienteEpoch::{V1ReadOnly, V2Strict}`) devuelve `Err(MixedSchemaVersion)` si hay `{slot}.json` con `schema_version != "2.0.0"` o `.json` junto a `.md` huérfano de `PAIRED_SLOTS`; devuelve `V2Strict` si hay algún `.json` y `V1ReadOnly` si solo hay `.md`/vacío. No detecta `.json` sin `.md` (`PairIncomplete` solo aflora con `FsDualArtifactStore::read(ReadMode::Full)`) | Todo gate de cierre debe ejecutar `detect_epoch` **y** leer con `ReadMode::Full` todos los slots pareados `.json` presentes antes de cualquier retorno temprano | `SWCP/epoch.rs:L10-L62`, `SWCP/fs_dual_store.rs:L243-L270` |
| `CycleArtifactStoreError` (`#[non_exhaustive]`) define `NotFound`, `InvalidRequest`, `Storage`, `DerivedMismatch`, `PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`, `MixedSchemaVersion` | El helper compartido de `sw-cycle-persist` debe conservar la variante tipada (`CycleArtifactStoreError`) en lugar de degradarla a `String` como hace `SWCP/ops/epoch_io.rs:L53-L116` | `SddIA/sddia-core/src/ports/cycle_artifact_store/error.rs:L6-L24` |
| `apto_coherence.rs` (`L85` `validate_apto_coherence`, `L172` `validate_doc_closure_coherence`) solo importa `ArtifactFsPort`, retorna `Ok` si falta `validacion.md` (`L103`) o si `validacion_global_apto` devuelve `false` (`L196`, `L276-L290`), y exige frontmatter YAML en `validacion.md` (`L119`, `L204-L274`) | Cierra fisuras `F-01`, `F-02` y `F-03` mediante bifurcación `inspect_gate_epoch` al inicio de ambas funciones públicas | `EP/apto_coherence.rs:L85-L290` |
| `parental_close_gate.rs` solo comprueba `.md` en `resolve_persist_ref` (`L113-L117`), retorna `objectives_missing` si falta `objectives.md` (`L183-L186`) antes de detectar época, lee `validacion.md` con `unwrap_or_default` (`L329-L335`) y busca `ciclo cerrado` en prosa | Cierra `F-07`: `resolve_persist_ref` reconoce `.json` de `PAIRED_SLOTS`; en `V2Strict` se valida `Full`, AC abiertos desde DTO v2, `claims_success = (global == Apto)` y refine solo desde artefactos no pareados (`clarify.md`, `scope_refine_proof.md`) | `EP/parental_close_gate.rs:L113-L345` |
| `done_gate.rs` (`L94` `resolve_done_gate`) no llama a `detect_epoch`; `pre_push_check` degrada cualquier fallo con `.unwrap_or(DoneGate::Git)` (`L116`). En `project_binding.rs:L618`, un repo sin `.SddIA/projects/{slug}.md` devuelve `Err("PROJECT_NOT_REGISTERED: ...")` | Cierra `F-04`: `resolve_done_gate` ejecuta `inspect_gate_epoch` + exige `objectives` en `V2Strict`; `pre_push_check` falla cerrado ante `DONE_GATE_V2_*` y errores de configuración sin degradar a `Git`, conservando `L-DEGRADE` (ausencia de `tracker_ref` en v2 íntegro) y compatibilidad `PROJECT_NOT_REGISTERED:` | `EP/done_gate.rs:L94-L125`, `EP/project_binding.rs:L599-L640` |
| `pull_request_review.rs`: `promote_ppr_verdict_after_veredicto` (`L143-L147`) aprueba por `state.verdict`/mensaje antes de disco; `documental_triage_deterministic` (`L405-L429`) fija `verdict: "aprobado"` solo por `.md` y antes del sello; `handoff_accept_pr` (`L666-L693`) confía en `state.verdict` si `validate_apto_coherence` hace no-op; `verify_diff_digest_ppr_from_inputs` (`L32-L47`) llama a `diff_seal::verify_diff_seal_ppr_gate` | Cierra `F-05`, `F-06`, `F-08`: en `V2Strict` la aprobación requiere sobres `Full` + `validacion.json` con `global == Apto` sin abiertos no exentos; el sello v2 pasa por `verify_cycle_diff_seal` (`RepoGitRevResolver::for_persist`) | `EP/pull_request_review.rs:L32-L47,L120-L156,L392-L437,L666-L693` |
| `qa_attestation.rs`: `ppr_verdict_aprobado` (`L312-L339`) aprueba por `state.verdict`/`argos_verdict` antes de disco y lee frontmatter YAML; `try_write_from_ppr` (`L363-L435`) delega el sello a `diff_seal::verify_diff_seal_ppr_gate` (`L386`), que hace no-op sin frontmatter YAML en `HEAD` | Cierra `F-05`, `F-08`: `ppr_verdict_aprobado` (subido a `pub`, 0 LOC) verifica época y sobres `Full` en `V2Strict` (respetando `argos_verdict: block`); `try_write_from_ppr` valida integridad v2 y sello vía `verify_cycle_diff_seal` | `EP/qa_attestation.rs:L312-L435` |
| `RepoGitRevResolver::diff_digest` delega exactamente a `diff_seal::recompute_digest_excluding_validacion`, que excluye `:(exclude){persist}/validacion.md` y `:(exclude)docs/**/validacion.md` pero **no** `validacion.json` | Paridad algorítmica SHA-256 confirmada sin tocar `diff_seal.rs`; la asimetría de exclusión de `validacion.json` queda trazada para **PBI-4d** | `EP/cycle_persist/git_rev_resolver.rs:L76-L86`, `EP/diff_seal.rs:L698-L722`, `SWCP/ops/verify_diff_seal.rs:L18-L46` |
| `map_friction_code` clasifica todo código con prefijo `"apto_coherence"` en `FrictionCodeDto::DocCoherence` | Prefijar las fricciones v2 de `apto_coherence` con `apto_coherence_v2_*` evita `Unclassified` con `0 B` de cambios en `SddIA/sddia-io/` | `SddIA/sddia-io/src/execution_telemetry_contracts.rs:L149-L150` |
| `execute-process/Cargo.toml:26` ya depende de `sw-cycle-persist`; `aut354_ac3_p7_line_budget` fija techo `109_000` LOC excluyendo `tests/` (`106_025 / 109_000` en `HEAD @ 1d1a39f8`, `2_975` LOC libres) | Lógica de dominio v2 alojada en `SWCP/ops/epoch_gates.rs`, cableado delgado en los 5 gates y tests de integración en `SddIA/engine/execute-process/tests/aut371_epoch_gates.rs` | `SddIA/engine/execute-process/Cargo.toml:L26`, `EP/aut354_oracles.rs:L6,L56-L91` |

---

## 2. Decisiones de diseño vinculantes (trazadas a `clarify.md` D3)

| ID | Regla normativa |
|---|---|
| **DD-EPOCH** (`L-EPOCH`) | Los cinco gates ejecutan detección explícita de época (`detect_epoch` vía `inspect_gate_epoch`). En `V1ReadOnly` se preserva al 100 % el comportamiento determinista histórico (compatible con el opt-in v2 de `AUT-370`, default `V1` hasta `AUT-372`/`AUT-373`). |
| **DD-ORDER** (`L-ORDER`) | `detect_epoch` + lectura `ReadMode::Full` de todos los slots pareados presentes preceden a cualquier retorno temprano (ausencia de `.md`, `global != APTO`, `state.verdict`, degradación de `done_gate`, `objectives_missing` en `parental_close_gate`). |
| **DD-FULL** (`L-FULL`) | En `V2Strict`, los cinco gates leen exclusivamente con `FsDualArtifactStore::read(ReadMode::Full)` sobre `RepoArtifactFs`/`ArtifactFsPort`. Prohibido `ReadMode::StateOnly` en cierre. |
| **DD-FAIL** (`L-FAIL`) | Las cuatro variantes normativas (`MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`) más `NarrativeIntegrityMismatch`, `NotFound`, `InvalidRequest` y `Storage` producen bloqueo fail-closed determinista propagando la variante tipada y su `friction_id` específico. |
| **DD-PRESENCE** (`L-PRESENCE`) | En `V2Strict`: (1) `objectives` es obligatorio en los 5 gates (ausencia → bloqueo `NotFound`); (2) `validacion` totalmente ausente (ni `.json` ni `.md`) mantiene no-op en `validate_apto_coherence` tras validar el resto de slots `Full`, pero **nunca** cuenta como aprobación en PPR/atestación ni pasa `L-SEAL`; (3) `validacion.json` con `global: apto` sin `execution.json` bloquea (C2); (4) `plan.json` sin `execution.json` bloquea en `doc_closure` si hay fases no `done`; (5) `.json` sin `.md` → `PairIncomplete`; (6) `.md` pareado sin `.json` en dir v2 → `MixedSchemaVersion`. |
| **DD-TYPED-CHECKS** (`L-C2`, `L-C3`, `L-C5`, `L-TRUNK`, `L-DOC`) | En `V2Strict`: C2 bloquea si `execution` falta o `!derived.blocked_ids.is_empty()`; C3 evalúa `plan.payload.phases` (`Done` cerrada, `Pending`/`Blocked` abiertas, `InProgress` cerrada solo si `id` está en `execution.payload.phases_closed`); C5 evalúa criterios `open` en `objectives` + checks no cerrados en `validacion` (con exención acotada `finding_covers_check_id` sobre `non_blocking_findings` cuando `global == Apto`); checks troncales (`F2_DOC_GATE`, `F3_TECH_GATE`, `F4_RBAC_GATE`, `ROOT_TOPOLOGY_CLEAN`, `DOC_HONESTY_*`) exigen `Apto` o `NotApplicable` **sin exención**. No aplica frontmatter YAML ni scraping textual (`C4`, literales `execution.md`, `check_validacion_global_schema`). |
| **DD-VISIBILITY** | Promover `qa_attestation::ppr_verdict_aprobado` y `pull_request_review::verify_diff_digest_ppr_from_inputs` de `pub(crate)` a `pub` (`0` LOC) para permitir invocación directa desde `tests/aut371_epoch_gates.rs`. |
| **DD-LAB** (`L-LAB`) | Las variables de skip de laboratorio (`SDDIA_LAB_SKIP_*`) conservan exactamente su semántica actual. |

---

## 3. Arquitectura del helper compartido en `sw-cycle-persist` (D6.1)

Ubicación: **`SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/epoch_gates.rs`** (exportado en `SWCP/ops/mod.rs` y reexportado en `EP/cycle_persist/mod.rs`). Cero dependencias nuevas en `sw-cycle-persist/Cargo.toml` ni en `execute-process/Cargo.toml`.

Además, en `SWCP/ops/check_open_acs.rs`, cambiar la visibilidad de `finding_covers_check_id` a `pub(crate)` (0 LOC netos) para reutilizar la misma semántica acotada anti-subcadena (`AC-1` no cubre `AC-10`) sin duplicar código.

### 3.1 Tipos y errores tipados (sin degradación a `String`)

```rust
use crate::dto_v2::{
    check::CheckOutcome,
    execution::{ExecutionDerivedV2, ExecutionPayloadV2},
    objectives::{CriterionStatusV2, ObjectivesDerivedV2, ObjectivesPayloadV2},
    plan::{PhaseStatusV2, PlanDerivedV2, PlanPayloadV2},
    validacion::{GlobalVerdictV2, ValidacionDerivedV2, ValidacionPayloadV2},
};
use sddia_core::ports::cycle_artifact_store::CycleArtifactStoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2SlotError {
    /// "epoch" | "objectives" | "plan" | "execution" | "validacion"
    pub slot: &'static str,
    pub error: CycleArtifactStoreError,
}

impl V2SlotError {
    pub fn variant_tag(&self) -> &'static str {
        match self.error {
            CycleArtifactStoreError::MixedSchemaVersion(_) => "mixed_schema",
            CycleArtifactStoreError::PairIncomplete(_) => "pair_incomplete",
            CycleArtifactStoreError::DerivedMismatch(_) => "derived_mismatch",
            CycleArtifactStoreError::StateIntegrityMismatch(_) => "state_integrity",
            CycleArtifactStoreError::NarrativeIntegrityMismatch(_) => "narrative_integrity",
            CycleArtifactStoreError::NotFound(_) => "not_found",
            CycleArtifactStoreError::InvalidRequest(_) => "invalid_request",
            CycleArtifactStoreError::Storage(_) => "storage",
            _ => "storage",
        }
    }

    pub fn variant_name(&self) -> &'static str {
        match self.error {
            CycleArtifactStoreError::MixedSchemaVersion(_) => "MixedSchemaVersion",
            CycleArtifactStoreError::PairIncomplete(_) => "PairIncomplete",
            CycleArtifactStoreError::DerivedMismatch(_) => "DerivedMismatch",
            CycleArtifactStoreError::StateIntegrityMismatch(_) => "StateIntegrityMismatch",
            CycleArtifactStoreError::NarrativeIntegrityMismatch(_) => "NarrativeIntegrityMismatch",
            CycleArtifactStoreError::NotFound(_) => "NotFound",
            CycleArtifactStoreError::InvalidRequest(_) => "InvalidRequest",
            CycleArtifactStoreError::Storage(_) => "Storage",
            _ => "Storage",
        }
    }

    /// Ej.: gate_prefix="apto_coherence" -> "apto_coherence_v2_pair_incomplete"
    pub fn friction_id(&self, gate_prefix: &str) -> String {
        format!("{gate_prefix}_v2_{}", self.variant_tag())
    }

    /// Token determinista para `reasons`: ej. "v2_pair_incomplete:slot=validacion"
    pub fn reason_token(&self) -> String {
        format!("v2_{}:slot={}", self.variant_tag(), self.slot)
    }
}

#[derive(Debug, Clone)]
pub struct V2SlotData<P, D> {
    pub payload: P,
    pub derived: D,
    pub narrative_md: String,
}

#[derive(Debug, Clone)]
pub struct V2ExpedienteSnapshot {
    pub objectives: Option<V2SlotData<ObjectivesPayloadV2, ObjectivesDerivedV2>>,
    pub plan: Option<V2SlotData<PlanPayloadV2, PlanDerivedV2>>,
    pub execution: Option<V2SlotData<ExecutionPayloadV2, ExecutionDerivedV2>>,
    pub validacion: Option<V2SlotData<ValidacionPayloadV2, ValidacionDerivedV2>>,
}

#[derive(Debug, Clone)]
pub enum GateEpochSnapshot {
    V1ReadOnly,
    V2Strict(Box<V2ExpedienteSnapshot>),
}
```

### 3.2 Contrato de `inspect_gate_epoch` y evaluadores de dominio v2

```rust
/// Paso único obligatorio al entrar a cada uno de los 5 gates (DD-ORDER + DD-FULL).
/// 1. Invoca `detect_epoch(fs, persist)`.
///    - Err(e) -> Err(V2SlotError { slot: "epoch", error: e }) (incluye MixedSchemaVersion).
///    - Ok(V1ReadOnly) -> Ok(GateEpochSnapshot::V1ReadOnly).
/// 2. En `V2Strict`, recorre `PAIRED_SLOTS` en orden fijo ["objectives", "plan", "execution", "validacion"]:
///    si existe `{dir}/{slot}.json`, invoca `FsDualArtifactStore::new(fs).read(ReadMode::Full, computer)`.
///    Cualquier error (`PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`,
///    `DerivedMismatch`, `Storage`, `InvalidRequest`) se propaga intacto en `V2SlotError`.
pub fn inspect_gate_epoch(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<GateEpochSnapshot, V2SlotError>;

impl V2ExpedienteSnapshot {
    /// Exige `objectives` presente (DD-PRESENCE). Ausente -> Err(NotFound).
    pub fn require_objectives(
        &self,
    ) -> Result<&V2SlotData<ObjectivesPayloadV2, ObjectivesDerivedV2>, V2SlotError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AptoV2FaultKind {
    Integrity(V2SlotError),
    ExecutionBlocked,
    OpenPhases,
    AcPartial,
    TrunkGate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AptoV2Fault {
    pub kind: AptoV2FaultKind,
    pub message: String,
    pub reasons: Vec<String>,
}

/// Evalúa coherencia APTO v2 sobre el snapshot ya verificado en `ReadMode::Full`.
pub fn evaluate_apto_coherence_v2(snap: &V2ExpedienteSnapshot) -> Result<(), AptoV2Fault>;

/// Evalúa `doc_closure` v2 (sin YAML dup, sin literales textuales, sin schema frontmatter).
pub fn evaluate_doc_closure_v2(snap: &V2ExpedienteSnapshot) -> Result<(), AptoV2Fault>;

/// AC/checks abiertos en v2 sobre el snapshot (reutiliza `finding_covers_check_id`).
pub fn open_acs_v2(snap: &V2ExpedienteSnapshot) -> Result<Vec<String>, V2SlotError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PprVerdictV2Status {
    Approved,
    NotApproved { reason: &'static str, open_ids: Vec<String> },
}

/// Aprobación determinista v2: exige `objectives`, `validacion` presente con `global == Apto`,
/// 0 ACs/checks abiertos no exentos y 0 checks troncales no cerrados.
pub fn evaluate_ppr_verdict_v2(
    snap: &V2ExpedienteSnapshot,
) -> Result<PprVerdictV2Status, V2SlotError>;

/// Verifica `is_trunk_gate_key`: F2_DOC_GATE, F3_TECH_GATE, F4_RBAC_GATE,
/// ROOT_TOPOLOGY_CLEAN o prefijo DOC_HONESTY_ (case-insensitive).
pub fn is_trunk_gate_key_v2(id: &str) -> bool;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2SealFault {
    Integrity(V2SlotError),
    MissingValidacion,
    MissingSeal,
    DigestMismatch { expected: String, actual: String },
    AncestorViolation,
    TreeMismatch { expected: String, actual: String },
    GitError(String),
}

/// Verificación fail-closed de sello v2 apoyada en `verify_diff_seal` (`ReadMode::Full`).
pub fn verify_diff_seal_v2_strict(
    fs: &dyn ArtifactFsPort,
    git: &dyn GitRevResolverPort,
    persist: &PersistRef,
    snap: &V2ExpedienteSnapshot,
    base: &GitSha40,
    head: &GitSha40,
) -> Result<(), V2SealFault>;
```

---

## 4. Matriz canónica de `friction_id` por gate y variante de error (D6.2)

Todos los `friction_id` de `apto_coherence` comienzan por `apto_coherence_` y quedan clasificados automáticamente en `FrictionCodeDto::DocCoherence` por `sddia-io::map_friction_code` con **`0 B` de cambios en `sddia-io`**.

| Gate (`prefix`) | `MixedSchemaVersion` | `PairIncomplete` | `DerivedMismatch` | `StateIntegrityMismatch` | `NarrativeIntegrityMismatch` | `NotFound` (`objectives` ausente) / `Storage` / `InvalidRequest` |
|---|---|---|---|---|---|---|
| `apto_coherence` (`apto_coherence`) | `apto_coherence_v2_mixed_schema` | `apto_coherence_v2_pair_incomplete` | `apto_coherence_v2_derived_mismatch` | `apto_coherence_v2_state_integrity` | `apto_coherence_v2_narrative_integrity` | `apto_coherence_v2_not_found` / `apto_coherence_v2_storage` / `apto_coherence_v2_invalid_request` |
| `parental_close_gate` (`parental_close`) | `parental_close_v2_mixed_schema` | `parental_close_v2_pair_incomplete` | `parental_close_v2_derived_mismatch` | `parental_close_v2_state_integrity` | `parental_close_v2_narrative_integrity` | `parental_close_v2_not_found` / `parental_close_v2_storage` / `parental_close_v2_invalid_request` |
| `done_gate` (`DONE_GATE`, prefijo en `Err(String)`) | `DONE_GATE_V2_MIXED_SCHEMA` | `DONE_GATE_V2_PAIR_INCOMPLETE` | `DONE_GATE_V2_DERIVED_MISMATCH` | `DONE_GATE_V2_STATE_INTEGRITY` | `DONE_GATE_V2_NARRATIVE_INTEGRITY` | `DONE_GATE_V2_NOT_FOUND` / `DONE_GATE_V2_STORAGE` / `DONE_GATE_V2_INVALID_REQUEST` |
| `pull_request_review` (`ppr_triage` / `ppr_verdict` / `ppr_handoff` / `ppr_diff_seal`) | `ppr_<op>_v2_mixed_schema` | `ppr_<op>_v2_pair_incomplete` | `ppr_<op>_v2_derived_mismatch` | `ppr_<op>_v2_state_integrity` | `ppr_<op>_v2_narrative_integrity` | `ppr_<op>_v2_not_found` / `ppr_<op>_v2_storage` / `ppr_<op>_v2_invalid_request` *(en `handoff_accept_pr`, las faltas de `validate_apto_coherence` propagan `apto_coherence_v2_*`)* |
| `qa_attestation` (`qa_attestation`) | `qa_attestation_v2_mixed_schema` | `qa_attestation_v2_pair_incomplete` | `qa_attestation_v2_derived_mismatch` | `qa_attestation_v2_state_integrity` | `qa_attestation_v2_narrative_integrity` | `qa_attestation_v2_not_found` / `qa_attestation_v2_storage` / `qa_attestation_v2_invalid_request` *(en `try_write_from_ppr`, `validate_apto_coherence` propaga `apto_coherence_v2_*`)* |

**Códigos adicionales deterministas de dominio/sello v2:**
- `apto_coherence` (checks de dominio): reutiliza las constantes existentes `FRICTION_EXECUTION_BLOCKED`, `FRICTION_OPEN_PHASES`, `FRICTION_AC_PARTIAL`, `FRICTION_TRUNK_GATE`.
- `parental_close_gate` (AC abiertos / rewrite): reutiliza `FRICTION_ROLLUP`, `FRICTION_SUCCESS`, `FRICTION_SCOPE_CUT`.
- `pull_request_review` (`documental_triage_deterministic` / `handoff_accept_pr` sin aprobación v2): `ppr_triage_v2_not_apto`, `ppr_handoff_v2_not_apto`.
- Sello `L-SEAL` (`verify_diff_seal_epoch_aware`, usado por `pull_request_review` y `qa_attestation`):
  - `MissingValidacion` → `diff_seal_v2_missing_validacion`
  - `MissingSeal` → `diff_seal_v2_missing_seal`
  - `DigestMismatch` → `diff_seal_v2_digest_mismatch`
  - `AncestorViolation` → `diff_seal_v2_ancestor_violation`
  - `TreeMismatch` → `diff_seal_v2_tree_mismatch`
  - `Integrity(err)` → `err.friction_id("diff_seal")` (p. ej. `diff_seal_v2_pair_incomplete`)

---

## 5. Diseño detallado por gate

### 5.1 `EP/apto_coherence.rs` (AC-1, AC-2; cierra `F-01`, `F-02`, `F-03`)

1. **`validate_apto_coherence(repo, persist_ref)`**:
   - Tras `lab_skip()`, normalización y `PersistRef::parse_existing(persist)`:
   - Invoca `inspect_gate_epoch(&fs, &persist_ref)`:
     - `Err(slot_err)` → retorna `Err(CoherenceFault { friction_id: slot_err.friction_id("apto_coherence"), message: slot_err.to_string(), reasons: vec![slot_err.reason_token()] })` (**antes** de comprobar si existe `validacion.md` — cierra `F-01`).
     - `Ok(GateEpochSnapshot::V2Strict(snap))` → invoca `evaluate_apto_coherence_v2(&snap)` y mapea `AptoV2Fault` a `CoherenceFault`. **No** lee frontmatter YAML de `validacion.md` (cierra `F-03`).
     - `Ok(GateEpochSnapshot::V1ReadOnly)` → flujo v1 existente intacto (L102–L168).
2. **`validate_doc_closure_coherence(repo, persist_ref)`**:
   - Tras `lab_skip()`, normalización y `PersistRef::parse_existing(persist)`:
   - Invoca `inspect_gate_epoch(&fs, &persist_ref)`:
     - `Err(slot_err)` → retorna `Err(CoherenceFault)` fail-closed (**antes** de `collect_doc_closure_structural_faults`, `check_validacion_global_schema` y `validacion_global_apto` — cierra `F-02`).
     - `Ok(GateEpochSnapshot::V2Strict(snap))` → invoca `evaluate_doc_closure_v2(&snap)`:
       1. Exige `objectives` presente.
       2. Evalúa fases abiertas en `plan.json` (si existe): `Pending`/`Blocked` siempre abiertas; `InProgress` abierta si falta `execution.json` o su `id` no está en `execution.payload.phases_closed`. Si falta `execution.json` y hay fases no `Done`, añade `execution_missing` + `open_phase=<id>`.
       3. Si `validacion.json` existe y `global == Apto`, ejecuta `evaluate_apto_coherence_v2(&snap)` (sin el bypass `(!has_plan && !has_exec)` de v1, de modo que `validacion.json` con `global: apto` sin `execution.json` bloquea C2 por `execution_missing`).
       4. No exige YAML, ni `check_validacion_global_schema`, ni escanea literales en `execution.md` (cierra `F-03`).
     - `Ok(GateEpochSnapshot::V1ReadOnly)` → flujo v1 existente intacto (L183–L200).

### 5.2 `EP/parental_close_gate.rs` (AC-2, AC-3; cierra `F-07`)

1. **`resolve_persist_ref(repo, parent_ref_or_persist)`**:
   - Para rutas que pasan `looks_like_persist_path(raw)`, acepta el directorio si contiene `objectives.md`, `validacion.md` **o cualquiera de `{objectives,plan,execution,validacion}.json`** (`PAIRED_SLOTS`). Así un expediente v2 con `objectives.json` sin `.md` (`PairIncomplete`) o con `.json` + `.md` huérfano (`MixedSchemaVersion`) siempre resuelve y entra en el gate fail-closed.
   - `scan_persist_for_issue` permanece como búsqueda de identidad por `pbi_ref`/`tracker_ref`/`parent_ref`/`historia_ref` (seguida de `inspect_gate_epoch` en `assert_parental_close_allowed`).
2. **`assert_parental_close_allowed(repo, parent_ref_or_persist, evidence)`**:
   - Tras `lab_skip()` y `resolve_persist_ref`:
   - Parsea `PersistRef::parse_existing(&persist)` e invoca `inspect_gate_epoch(&RepoArtifactFs::new(repo), &pref)` **antes** de `open_acs_for_persist` y `prior_scope_refine`:
     - `Err(slot_err)` → retorna `Err(fault(&slot_err.friction_id("parental_close"), &slot_err.to_string(), vec![slot_err.reason_token(), format!("intent={intent:?}")], Some(persist), child_ref))`.
     - `Ok(GateEpochSnapshot::V2Strict(snap))`:
       1. Exige `snap.require_objectives()` (ausente → `parental_close_v2_not_found`).
       2. `open_acs = open_acs_v2(&snap)?` (sobre `objectives.json` + `validacion.json`, sin leer `.md`).
       3. `prior_refine = prior_scope_refine_unpaired(repo, &persist, evidence.merge_or_stamp_at.as_deref())?` — inspecciona **únicamente** artefactos no pareados (`clarify.md` y `scope_refine_proof.md`); nunca lee `objectives.md`, `execution.md` ni `validacion.md`.
       4. Si `evidence.same_pass_validacion_rewrite && !prior_refine` → `FRICTION_SCOPE_CUT`.
       5. `claims_success = snap.validacion.as_ref().is_some_and(|v| v.payload.global == GlobalVerdictV2::Apto)`. No evalúa elevadores YAML ni busca `ciclo cerrado` en prosa (`L-PARENTAL` (e)).
       6. Si `(matches!(intent, Rollup | SuccessSeal) || claims_success) && !open_acs.is_empty() && !prior_refine` → bloquea con `FRICTION_ROLLUP` / `FRICTION_SUCCESS`.
       7. En otro caso → `Ok(())`.
     - `Ok(GateEpochSnapshot::V1ReadOnly)` → flujo v1 existente intacto.

### 5.3 `EP/done_gate.rs` (AC-2, AC-3; cierra `F-04`)

1. **`resolve_done_gate(repo, persist_ref)`**:
   - Si `PersistRef::parse_existing(persist_ref.trim())` es `Ok(pref)`:
     - Invoca `inspect_gate_epoch(&RepoArtifactFs::new(repo), &pref)`:
       - `Err(slot_err)` → retorna `Err(format!("{}: {slot_err}", slot_err.friction_id("DONE_GATE").to_ascii_uppercase()))`.
       - `Ok(GateEpochSnapshot::V2Strict(snap))`:
         1. `obj = snap.require_objectives().map_err(|e| format!("{}: {e}", e.friction_id("DONE_GATE").to_ascii_uppercase()))?`.
         2. Extrae `project_slug` y `tracker_ref` como metadatos de enlace desde `obj.narrative_md` (ya verificada por `narrative_sha256` en `ReadMode::Full`, vía `cycle_persist::frontmatter_map_from_raw`), con fallback de `tracker_ref` a `spec.md` (no pareado) y de `project_slug` a `"core"`/`"default"` (paridad con `project_slug_from_persist_repo`).
         3. Resuelve `gate = project_binding::done_gate_for_inputs(repo, &json!({ "project_slug": slug }))?`.
         4. Preserva `L-DEGRADE`: si `matches!(gate, DoneGate::Linear | DoneGate::Both)` y `tracker_ref.is_none()`, devuelve `Ok(DoneGate::Git)` (solo tras pasar integridad `Full`).
         5. Devuelve `Ok(gate)`.
       - `Ok(GateEpochSnapshot::V1ReadOnly)` → flujo v1 existente intacto.
2. **`pre_push_check(repo, persist_ref)`**:
   - Sustituye `resolve_done_gate(repo, persist_ref).unwrap_or(DoneGate::Git)` por:
     ```rust
     let gate = match resolve_done_gate(repo, persist_ref) {
         Ok(g) => g,
         Err(e) if e.starts_with("DONE_GATE_V2_") => return Err(e),
         Err(e) if e.starts_with("PROJECT_NOT_REGISTERED:") => DoneGate::Git,
         Err(e) => return Err(e),
     };
     ```
   - Garantiza que ninguna falla v2 (`MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`, `NotFound`, `Storage`) ni error de configuración degrade a `DoneGate::Git`, preservando la compatibilidad v1/v2 íntegra cuando un repo local no tiene registro `.SddIA/projects/{slug}.md`.

### 5.4 `EP/pull_request_review.rs` (AC-2, AC-3; cierra `F-05`, `F-06`, `F-08`)

1. **`promote_ppr_verdict_after_veredicto(repo, state, inputs, phase_reports, veredicto_entry)`**:
   - Tras las guardas de bloqueo existentes (`argos_verdict == block`, `documental_triage_blocked`, `veredicto_status`, `ppr_prior_phases_clear`) y **antes** de leer `state.verdict == "aprobado"` (`L143`) o `veredicto_phase_indicates_approval` (`L147`):
   - Si existe `persist_ref` (en `inputs` o `state`) y parsea como `PersistRef`:
     - Invoca `inspect_gate_epoch(&RepoArtifactFs::new(repo), &pref)`:
       - `Err(slot_err)` → registra `state["ppr_verdict_block_friction"] = json!(slot_err.friction_id("ppr_verdict"))` y retorna `false` (fail-closed).
       - `Ok(GateEpochSnapshot::V2Strict(snap))` → invoca `evaluate_ppr_verdict_v2(&snap)`:
         - `Ok(PprVerdictV2Status::Approved)` → fija `state.verdict = "aprobado"`, `state.argos_verdict = "pass"` y retorna `true`.
         - `Ok(PprVerdictV2Status::NotApproved { .. })` o `Err(slot_err)` → **no** promueve (ni acepta un `state.verdict == "aprobado"` preexistente), retorna `false`.
       - `Ok(GateEpochSnapshot::V1ReadOnly)` → flujo v1 existente intacto.
   - Sin `persist_ref` → flujo actual intacto.
2. **`documental_triage_deterministic(repo, inputs, state)`**:
   - Resuelve `persist` y, si parsea como `PersistRef`, invoca `inspect_gate_epoch(&RepoArtifactFs::new(repo), &pref)` **antes** de comprobar `.md` o mutar `state.verdict`:
     - `Err(slot_err)` → fija `state.qa_profile = PROFILE_DOCS_ONLY`, `state.documental_triage_blocked = true`, `state.friction_id = slot_err.friction_id("ppr_triage")` y retorna `Err(format!("{}: Triaje documental docs-only: {slot_err}", slot_err.friction_id("ppr_triage")))`.
     - `Ok(GateEpochSnapshot::V2Strict(snap))`:
       1. Verifica artefactos documentales no pareados requeridos (`spec.md`, `implementation.md`) y presencia de `plan` (`snap.plan.is_some()`).
       2. Evalúa `evaluate_ppr_verdict_v2(&snap)` (exige `objectives`, `validacion.json` con `global == Apto`, 0 abiertos no exentos, troncales cerrados). Si falla o `NotApproved` → fija `documental_triage_blocked: true` y retorna `Err("ppr_triage_v2_not_apto: ...")` sin fijar `verdict: "aprobado"`.
       3. Ejecuta `verify_diff_digest_ppr_from_inputs(repo, inputs)?` (que en `V2Strict` pasa por `L-SEAL`).
       4. Solo si (1), (2) y (3) pasan → fija `state.verdict = "aprobado"`, `state.argos_verdict = "pass"` y retorna `Ok(...)`.
     - `Ok(GateEpochSnapshot::V1ReadOnly)` → flujo v1 existente intacto.
3. **`verify_diff_digest_ppr_from_inputs(repo, inputs)`** *(promovido a `pub`, 0 LOC)*:
   - Delega a `cycle_persist::verify_diff_seal_epoch_aware(repo, &persist, &head, &target_branch)` (§5.6). En `V1ReadOnly` sigue invocando exactamente `diff_seal::verify_diff_seal_ppr_gate`. En `V2Strict` verifica sello v2 fail-closed (`L-SEAL`).
4. **`handoff_accept_pr(repo, inputs, state)`**:
   - L666 ya invoca `validate_apto_coherence(repo, &persist)` (ahora epoch-aware, bloquea ante los 4+ errores fail-closed y C2/C3/C5/troncales con `apto_coherence_v2_*`).
   - Adicionalmente, para `persist` en `V2Strict` (cuando `validate_apto_coherence` devolvió `Ok` porque `validacion` estaba ausente o `NoApto`), comprueba `evaluate_ppr_verdict_v2(&snap)`: si no es `Approved`, bloquea con `accept_pr_handoff: false`, `accept_pr_handoff_status: "blocked"`, `verdict: "rechazado"`, `friction_id: "ppr_handoff_v2_not_apto"`, cerrando el bypass de `state.verdict == "aprobado"` sin sobre v2 válido.

### 5.5 `EP/qa_attestation.rs` (AC-2, AC-3; cierra `F-05`, `F-08`)

1. **`ppr_verdict_aprobado(repo, state, inputs)`** *(promovido a `pub`, 0 LOC)*:
   - Precedencia de bloqueo (`L-VERDICT`): si `state.get("argos_verdict").and_then(|v| v.as_str()) == Some("block")` → `return false`.
   - Si `resolve_persist_ref(inputs, state)` devuelve `Some(persist)` y `PersistRef::parse_existing(&persist)` es `Ok(pref)`:
     - Invoca `inspect_gate_epoch(&RepoArtifactFs::new(repo), &pref)`:
       - `Err(_)` → `return false` (fail-closed ante los 4+ errores).
       - `Ok(GateEpochSnapshot::V2Strict(snap))` → **no** mira `state.verdict`, `state.argos_verdict: pass` ni YAML; retorna `matches!(evaluate_ppr_verdict_v2(&snap), Ok(PprVerdictV2Status::Approved))`.
       - `Ok(GateEpochSnapshot::V1ReadOnly)` → flujo v1 existente intacto.
   - Sin `persist_ref` (o no parseable) → flujo actual intacto.
2. **`try_write_from_ppr(repo, state, inputs)`**:
   - L365: `ppr_prior_phases_clear` intacto.
   - **Antes** de `ppr_verdict_aprobado` (`L370`), si existe `persist_for_gate`: ejecuta `validate_apto_coherence(repo, persist).map_err(|f| f.to_error_string())?` (garantizando que los errores fail-closed `apto_coherence_v2_*` emerjan explícitamente con su `friction_id` en vez de enmascararse tras `"verdict not aprobado"`!).
   - L370: `if !ppr_verdict_aprobado(repo, state, inputs)` → `Err("verdict not aprobado")` (o, en `V2Strict`, con `qa_attestation_v2_*` si procede).
   - L386: sustituye la llamada directa a `diff_seal::verify_diff_seal_ppr_gate` por `cycle_persist::verify_diff_seal_epoch_aware(repo, persist, &head_sha, &target_branch).map_err(|e| format!("verify_diff_digest: {e}"))?` (§5.6).

### 5.6 Detalle de `L-SEAL` y nota de transferencia a PBI-4d (D6.4)

En `EP/cycle_persist/git_rev_resolver.rs` se añade un método compacto en `RepoGitRevResolver`:

```rust
/// Resuelve merge-base contra `origin/{branch}` con fallback a `{branch}`
/// (paridad exacta con `diff_seal::merge_base_for_ci`).
pub fn resolve_merge_base(&self, target_branch: &str, head: &GitSha40) -> Result<GitSha40, GitRevError>
```

En `EP/cycle_persist/resolve.rs` se añade el puente único:

```rust
pub fn verify_diff_seal_epoch_aware(
    repo: &Path,
    persist_ref: &str,
    head_sha: &str,
    target_branch: &str,
) -> Result<(), String>
```

Comportamiento determinista:
1. Normaliza `rel` y parsea `PersistRef::parse_existing(&rel)`: si no parsea, delega a `diff_seal::verify_diff_seal_ppr_gate` (compatibilidad v1).
2. Invoca `inspect_gate_epoch(&RepoArtifactFs::new(repo), &pref)`:
   - `Err(slot_err)` → `Err(format!("{}: {slot_err}", slot_err.friction_id("diff_seal")))`.
   - `Ok(GateEpochSnapshot::V1ReadOnly)` → delega exactamente a `diff_seal::verify_diff_seal_ppr_gate(repo, persist_ref, head_sha, target_branch)`.
   - `Ok(GateEpochSnapshot::V2Strict(snap))`:
     - Parsea `head = GitSha40::parse(head_sha)` y crea `git = RepoGitRevResolver::for_persist(repo, pref.as_relative_path())`.
     - Resuelve `base = git.resolve_merge_base(target_branch, &head)`.
     - Invoca `verify_diff_seal_v2_strict(&fs, &git, &pref, &snap, &base, &head)` (que a su vez exige `objectives` + `validacion` presentes e invoca `verify_diff_seal` / `ReadMode::Full` más comprobación de `validated_tree_sha` si existe).
     - Mapea `V2SealFault` fail-closed: `MissingValidacion`, `MissingSeal` (p. ej. `diff_digest: None` emitido por `AUT-370`), `DigestMismatch`, `AncestorViolation`, `TreeMismatch`, `Integrity(e)` → `Err(format!("{friction_id}: ..."))`.

**Nota explícita de transferencia a PBI-4d (`diff_seal.rs` inmutable en AUT-371):**
- `SddIA/engine/execute-process/src/engine/diff_seal.rs` **no se modifica** en AUT-371 (`0` líneas cambiadas).
- `RepoGitRevResolver::diff_digest` delega en `diff_seal::recompute_digest_excluding_validacion` (`L698-L722`), que hoy excluye `:(exclude){persist}/validacion.md` y `:(exclude)docs/**/validacion.md`, pero **no excluye `validacion.json`**.
- Consecuencia aceptada y fail-closed en AUT-371: cualquier expediente v2 cuyo `diff_digest` sea `None` bloquea con `diff_seal_v2_missing_seal`; y si un commit posterior modifica `validacion.json` tras sellar `diff_digest`, el algoritmo devuelve `diff_seal_v2_digest_mismatch` hasta que **PBI-4d** actualice `recompute_digest_excluding_validacion` en `diff_seal.rs` para añadir `:(exclude)docs/**/validacion.json` y el sello de escritura en `validacion.json`.

---

## 6. Barrera P7 «Cero Engorde» y presupuesto delta LOC (D6.3)

Restricciones innegociables (§9.2, 5.º Pilar v1.2.1):
- `0` ficheros tocados en `SddIA/sddia-core/`.
- `0 B` de cambios en `SddIA/sddia-io/` (incluido `imprenta.rs`).
- `0` handlers nuevos en `SddIA/engine/execute-process/src/engine/handlers/`.
- `0` dependencias nuevas en `SddIA/engine/execute-process/Cargo.toml` ni en `sw-cycle-persist/Cargo.toml`.
- `0` cambios en `SddIA/engine/execute-process/src/engine/diff_seal.rs`.
- `0` cambios de esquema en los DTO v2 (`SWCP/dto_v2/`).

Línea base verificada en `HEAD @ 1d1a39f8` (`aut354_ac3_p7_line_budget`, `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000`, `walkdir_rs` cuenta `.rs` bajo `src/` + `Cargo.toml`, excluye `tests/`): **`106_025 / 109_000` LOC (`2_975` LOC libres)**.

| Fichero en ámbito `walkdir_rs` (`execute-process`) | Delta LOC objetivo | Delta LOC máx | Propósito |
|---|---:|---:|---|
| `SddIA/engine/execute-process/Cargo.toml` | `0` | `0` | 0 dependencias nuevas |
| `EP/cycle_persist/mod.rs` | `+8` | `+12` | Reexports de `sw_cycle_persist::ops` (`epoch_gates`) y `verify_diff_seal_epoch_aware` |
| `EP/cycle_persist/git_rev_resolver.rs` | `+14` | `+20` | `RepoGitRevResolver::resolve_merge_base` |
| `EP/cycle_persist/resolve.rs` | `+32` | `+45` | `verify_diff_seal_epoch_aware` (puente `L-SEAL`) |
| `EP/apto_coherence.rs` | `+38` | `+55` | Bifurcación `inspect_gate_epoch` + mapeo `AptoV2Fault → CoherenceFault` |
| `EP/parental_close_gate.rs` | `+48` | `+70` | `resolve_persist_ref` v2 + rama `V2Strict` (`open_acs_v2`, refine no pareado) |
| `EP/done_gate.rs` | `+28` | `+42` | `inspect_gate_epoch` en `resolve_done_gate` + `pre_push_check` fail-closed |
| `EP/pull_request_review.rs` | `+46` | `+70` | `promote_ppr_verdict_after_veredicto`, `documental_triage_deterministic`, `handoff_accept_pr`, `verify_diff_digest_ppr_from_inputs` (`pub`) |
| `EP/qa_attestation.rs` | `+30` | `+50` | `ppr_verdict_aprobado` (`pub`) + `try_write_from_ppr` (`L-VERDICT` + `L-SEAL`) |
| `EP/handlers/*`, `EP/diff_seal.rs` | `0` | `0` | Inmutables |
| **Total `execute-process` (`walkdir_rs`)** | **`+244`** | **`+364`** | **`~106_269` obj / `<= 106_389` máx (`>= 2_611` LOC libres)** |

| Fichero fuera de `walkdir_rs` (0 LOC en P7) | Delta LOC estimado | Propósito |
|---|---:|---|
| `SWCP/ops/epoch_gates.rs` + `SWCP/ops/mod.rs` + `SWCP/ops/check_open_acs.rs` | `+450..+600` | Helper compartido tipado, evaluadores puros v2 y unit tests `--lib` con `FakeArtifactFs`/`FakeGitRevResolver` |
| `SddIA/engine/execute-process/tests/aut371_epoch_gates.rs` | `+600..+850` | Suite de integración completa (`AC-1..AC-3`, 5 gates, `V1ReadOnly`, `V2Strict`, 4+ errores fail-closed, `F-01..F-08`) |

---

## 7. Matriz de pruebas (`L-TEST`)

### 7.1 Unitarias en `sw-cycle-persist` (`--lib`, `FakeArtifactFs` / `FakeGitRevResolver`)

- `inspect_gate_epoch_v1_vs_v2_vs_mixed_vs_pair_incomplete`
- `inspect_gate_epoch_propagates_typed_errors` (`MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`)
- `apto_v2_c2_c3_c5_trunk_gates_matrix` (incl. `InProgress` cerrado en `phases_closed` vs abierto; trunk gate NO exento por `non_blocking_findings`; `validacion` ausente = no-op; `objectives` ausente = err `NotFound`)
- `doc_closure_v2_plan_without_execution_and_no_yaml_required`
- `ppr_verdict_v2_requires_validacion_apto_and_closed_checks`
- `verify_diff_seal_v2_missing_mismatch_ancestor_tree_coherent`

### 7.2 Integración en `SddIA/engine/execute-process/tests/aut371_epoch_gates.rs`

Fixtures v2 creados siempre con `FsDualArtifactStore::write` sobre `tempfile::TempDir` (y corrupción controlada solo sobre el fichero objetivo para cada modo de fallo). Sin mutar `env` en paralelo (o usando `LAB_SKIP` ausente).

| Caso de prueba | Gate(s) | Cubre |
|---|---|---|
| `ac1_apto_coherence_v2_valid_without_yaml_frontmatter` | `apto_coherence` (`validate_apto_coherence`, `validate_doc_closure_coherence`) | AC-1, `F-03` |
| `ac1_apto_coherence_v2_blocks_c2_c3_c5_and_trunk_gates` | `apto_coherence` | AC-1, `L-C2/C3/C5/TRUNK` |
| `ac1_apto_coherence_v2_validacion_apto_without_execution_blocks` | `apto_coherence` | AC-1, `L-PRESENCE`, `F-02` |
| `ac2_fail_closed_four_integrity_errors_all_five_gates` (`MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`, más `NarrativeIntegrityMismatch`) | Los 5 gates | AC-2, `F-01`, `F-02`, `F-04`, `F-07` |
| `ac3_parental_close_v2_open_acs_closed_acs_and_unpaired_refine` | `parental_close_gate` | AC-3, `F-07`, `L-PARENTAL` |
| `ac3_parental_close_v2_ignores_prose_and_paired_refine_frontmatter` | `parental_close_gate` | AC-3, `L-PARENTAL` |
| `ac3_done_gate_v2_valid_degrade_and_pre_push_fail_closed` | `done_gate` | AC-3, `F-04`, `L-DONE` |
| `ac3_ppr_verdict_and_promote_ignore_memory_state_in_v2` | `qa_attestation::ppr_verdict_aprobado`, `pull_request_review::promote_ppr_verdict_after_veredicto` | AC-3, `F-05`, `L-VERDICT` |
| `ac3_ppr_docs_only_triage_and_handoff_fail_closed_in_v2` | `pull_request_review::execute_pull_request_review_phase` | AC-3, `F-06`, `L-VERDICT` |
| `ac3_seal_v2_missing_mismatch_ancestor_and_coherent_git_repo` | `pull_request_review::verify_diff_digest_ppr_from_inputs`, `qa_attestation::try_write_from_ppr` | AC-3, `F-08`, `L-SEAL` |
| `ac3_v1_readonly_regression_all_five_gates` | Los 5 gates | AC-3, `L-EPOCH` |

### 7.3 Regresión `--lib` filtrada en `execute-process`

Por bug P1/P2 abierto preexistente (`kalma2.rs:504-526` `plumb-cid`, `tracker_stamp.rs:1443` `LAB-*`), **NUNCA** ejecutar `cargo test -p execute-process --lib` sin filtro. Ejecutar filtros explícitos sobre los módulos tocados (`apto_coherence`, `parental_close_gate`, `done_gate`, `pull_request_review`, `qa_attestation`, `cycle_persist`, `aut354_ac3_p7_line_budget`) además de `-p sw-cycle-persist --lib` y `-p execute-process --test aut371_epoch_gates`.

---

## 8. Oráculos de cierre y verificación (`KA-TOR-01`)

1. **Tests (`sddia-qa run-cargo-test`, `RUSTFLAGS="-Dwarnings"`, `set -o pipefail`, volcado a `/tmp/*.log` + `rc=$?`):**
   - `-p sw-cycle-persist --lib` → 0 failed.
   - `-p execute-process --test aut371_epoch_gates` → 0 failed.
   - `-p execute-process --lib` con filtros (`apto_coherence`, `parental_close_gate`, `done_gate`, `pull_request_review`, `qa_attestation`, `cycle_persist`, `aut354_ac3_p7_line_budget`) → 0 failed.
2. **Paridad de contratos:** `SddIA/target/release/sddia-qa verify-contracts-parity --json` → `ok: true`.
3. **Compilación selectiva + sellado (`release` y `debug`) + `KA-TOR-01`:**
   - 4 binarios del blast radius (`sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts`) compilados con `CARGO_TARGET_DIR=SddIA/target` (sin `--workspace`) y sellados en `release` y `profile: "debug"` con slugs F5 (`sw-cycle-persist`, `execute-process`, `sddia-qa`, `sddia-artifacts`).
   - `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
4. **Barrera P7:** `git diff` vía `skill:git-manager` confirma `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` cambios en `execute-process/Cargo.toml`, `sw-cycle-persist/Cargo.toml`, `diff_seal.rs` y `handlers/`, y `aut354_ac3_p7_line_budget` en verde (`<= 109_000`).

---

## 9. Fuera de alcance y riesgos

- **Fuera de alcance:** `diff_seal.rs` v2 (exclusión de `validacion.json`), DCC, `accept-pr`, CI (`PBI-4d`); suite E2E completa v1/v2 (`PBI-4e`); retirada de scraping v1 (`PBI-5`); escritores v2 de agentes (`plan`, `execution`); cambios de esquema DTO v2; migración de expedientes históricos; semillas en `docs/todos/`.
- **Riesgos y mitigaciones:**
  - *Compatibilidad con `AUT-370`*: los productores v2 siguen opt-in con default `V1` hasta `AUT-372`/`AUT-373`; todos los flujos productivos y CI actuales transitan la rama `V1ReadOnly` sin cambios.
  - *`diff_digest: None` emitido hoy por `AUT-370`*: en `V2Strict` los gates de sello bloquean determinísticamente (`diff_seal_v2_missing_seal`) hasta que PBI-4d implemente el sellado v2.
  - *Presupuesto P7*: margen holgado (`~2_600+` LOC libres); aun así se mantiene la lógica de dominio en `sw-cycle-persist` y las pruebas de integración en `tests/`.

## Ley aplicada

- `features-documentation-pattern`; proceso `feature`; `CONSTITUTION_CORE`.
- Git exclusivamente vía `skill:git-manager`; Barrera P7; `KA-TOR-01`; aduana MCP `sddia-workspace-server`.
