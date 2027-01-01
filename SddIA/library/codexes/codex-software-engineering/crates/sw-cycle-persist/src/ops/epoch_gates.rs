//! AUT-371: verificar todos los pares antes de decidir el cierre de un expediente.

use super::check_open_acs::finding_covers_check_id;
use super::{slot_json_exists, verify_diff_seal, DiffSealVerdict};
use crate::domain_computer::SeDomainComputer;
use crate::dto_v2::{
    CriterionStatusV2, ExecutionDerivedV2, ExecutionPayloadV2, GlobalVerdictV2,
    ObjectivesDerivedV2, ObjectivesPayloadV2, PhaseStatusV2, PlanDerivedV2, PlanPayloadV2,
    ValidacionDerivedV2, ValidacionPayloadV2,
};
use crate::epoch::{detect_epoch, ExpedienteEpoch};
use crate::slots::{locator_for, PAIRED_SLOTS};
use crate::{ArtifactFsPort, FsDualArtifactStore, GitRevResolverPort, GitSha40, PersistRef};
use sddia_core::ports::cycle_artifact_store::{
    CycleArtifactStoreError as StoreError, DualArtifactStore, DualReadRequest, ReadMode,
};
use serde::de::DeserializeOwned;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2SlotError {
    pub slot: &'static str,
    pub error: StoreError,
}

impl V2SlotError {
    fn variant(&self) -> (&'static str, &'static str) {
        match self.error {
            StoreError::MixedSchemaVersion(_) => ("mixed_schema", "MixedSchemaVersion"),
            StoreError::PairIncomplete(_) => ("pair_incomplete", "PairIncomplete"),
            StoreError::DerivedMismatch(_) => ("derived_mismatch", "DerivedMismatch"),
            StoreError::StateIntegrityMismatch(_) => ("state_integrity", "StateIntegrityMismatch"),
            StoreError::NarrativeIntegrityMismatch(_) => {
                ("narrative_integrity", "NarrativeIntegrityMismatch")
            }
            StoreError::NotFound(_) => ("not_found", "NotFound"),
            StoreError::InvalidRequest(_) => ("invalid_request", "InvalidRequest"),
            _ => ("storage", "Storage"),
        }
    }

    pub fn variant_tag(&self) -> &'static str {
        self.variant().0
    }

    pub fn variant_name(&self) -> &'static str {
        self.variant().1
    }

    pub fn friction_id(&self, gate_prefix: &str) -> String {
        format!("{gate_prefix}_v2_{}", self.variant_tag())
    }

    pub fn reason_token(&self) -> String {
        format!("v2_{}:slot={}", self.variant_tag(), self.slot)
    }
}

impl fmt::Display for V2SlotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}: {}", self.slot, self.variant_name(), self.error)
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

fn read_slot<P: DeserializeOwned, D: DeserializeOwned>(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    slot: &'static str,
) -> Result<Option<V2SlotData<P, D>>, V2SlotError> {
    if !slot_json_exists(fs, persist, slot) {
        return Ok(None);
    }
    let read = || {
        let req = DualReadRequest {
            locator: locator_for(persist.as_relative_path(), slot)?,
            mode: ReadMode::Full,
        };
        let result = FsDualArtifactStore::new(fs).read(req, &SeDomainComputer::for_kind(slot)?)?;
        let env = result
            .envelope
            .ok_or_else(|| StoreError::NotFound(slot.into()))?;
        let invalid = |e: serde_json::Error| StoreError::InvalidRequest(e.to_string());
        Ok(V2SlotData {
            payload: serde_json::from_value(env.payload).map_err(invalid)?,
            derived: serde_json::from_value(env.derived).map_err(invalid)?,
            narrative_md: result
                .narrative_md
                .ok_or_else(|| StoreError::PairIncomplete(slot.into()))?,
        })
    };
    read()
        .map(Some)
        .map_err(|error| V2SlotError { slot, error })
}

pub fn inspect_gate_epoch(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<GateEpochSnapshot, V2SlotError> {
    let epoch = detect_epoch(fs, persist).map_err(|error| V2SlotError {
        slot: "epoch",
        error,
    })?;
    if epoch == ExpedienteEpoch::V1ReadOnly {
        return Ok(GateEpochSnapshot::V1ReadOnly);
    }
    let [objectives, plan, execution, validacion] = PAIRED_SLOTS;
    Ok(GateEpochSnapshot::V2Strict(Box::new(
        V2ExpedienteSnapshot {
            objectives: read_slot(fs, persist, objectives)?,
            plan: read_slot(fs, persist, plan)?,
            execution: read_slot(fs, persist, execution)?,
            validacion: read_slot(fs, persist, validacion)?,
        },
    )))
}

impl V2ExpedienteSnapshot {
    pub fn require_objectives(
        &self,
    ) -> Result<&V2SlotData<ObjectivesPayloadV2, ObjectivesDerivedV2>, V2SlotError> {
        self.objectives.as_ref().ok_or_else(|| V2SlotError {
            slot: "objectives",
            error: StoreError::NotFound("objectives.json".into()),
        })
    }

    pub fn global_apto(&self) -> bool {
        self.validacion
            .as_ref()
            .is_some_and(|v| v.payload.global == GlobalVerdictV2::Apto)
    }
}

pub fn is_trunk_gate_key_v2(id: &str) -> bool {
    let key = id.trim().to_ascii_uppercase();
    matches!(
        key.as_str(),
        "F2_DOC_GATE" | "F3_TECH_GATE" | "F4_RBAC_GATE" | "ROOT_TOPOLOGY_CLEAN"
    ) || key.starts_with("DOC_HONESTY_")
}

pub fn open_acs_v2(snap: &V2ExpedienteSnapshot) -> Result<Vec<String>, V2SlotError> {
    let mut ids: Vec<_> = snap
        .require_objectives()?
        .payload
        .criteria
        .iter()
        .filter(|c| c.status == CriterionStatusV2::Open)
        .map(|c| c.id.clone())
        .collect();
    if let Some(val) = &snap.validacion {
        for check in &val.payload.checks {
            if check.outcome.is_closed() {
                continue;
            }
            let exempt = val.payload.global == GlobalVerdictV2::Apto
                && !is_trunk_gate_key_v2(&check.id)
                && val
                    .payload
                    .non_blocking_findings
                    .iter()
                    .any(|f| finding_covers_check_id(f, &check.id));
            if !exempt {
                ids.push(check.id.clone());
            }
        }
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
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

impl From<V2SlotError> for AptoV2Fault {
    fn from(error: V2SlotError) -> Self {
        Self {
            message: error.to_string(),
            reasons: vec![error.reason_token()],
            kind: AptoV2FaultKind::Integrity(error),
        }
    }
}

fn check_phases(snap: &V2ExpedienteSnapshot) -> Result<(), AptoV2Fault> {
    let Some(plan) = &snap.plan else {
        return Ok(());
    };
    let mut reasons = Vec::new();
    for phase in &plan.payload.phases {
        let closed = match phase.status {
            PhaseStatusV2::Done => true,
            PhaseStatusV2::Pending | PhaseStatusV2::Blocked => false,
            PhaseStatusV2::InProgress => snap
                .execution
                .as_ref()
                .is_some_and(|exec| exec.payload.phases_closed.contains(&phase.id)),
        };
        if !closed {
            reasons.push(format!("open_phase={}", phase.id));
        }
    }
    if reasons.is_empty() {
        return Ok(());
    }
    if snap.execution.is_none() {
        reasons.push("execution_missing".into());
    }
    Err(AptoV2Fault {
        kind: AptoV2FaultKind::OpenPhases,
        message: "Plan v2 con fases abiertas".into(),
        reasons,
    })
}

pub fn evaluate_apto_coherence_v2(snap: &V2ExpedienteSnapshot) -> Result<(), AptoV2Fault> {
    snap.require_objectives()?;
    if !snap.global_apto() {
        return Ok(());
    }
    let reasons: Vec<_> = match &snap.execution {
        None => vec!["execution_missing".into()],
        Some(exec) => exec
            .derived
            .blocked_ids
            .iter()
            .map(|id| format!("blocked_id={id}"))
            .collect(),
    };
    if !reasons.is_empty() {
        return Err(AptoV2Fault {
            kind: AptoV2FaultKind::ExecutionBlocked,
            message: "APTO v2 sin ejecución o con elementos bloqueados".into(),
            reasons,
        });
    }
    check_phases(snap)?;
    let open = open_acs_v2(snap)?;
    if !open.is_empty() {
        let trunk = snap
            .validacion
            .iter()
            .flat_map(|v| &v.payload.checks)
            .any(|c| !c.outcome.is_closed() && is_trunk_gate_key_v2(&c.id));
        return Err(AptoV2Fault {
            kind: if trunk {
                AptoV2FaultKind::TrunkGate
            } else {
                AptoV2FaultKind::AcPartial
            },
            message: "APTO v2 con criterios o checks abiertos".into(),
            reasons: open.into_iter().map(|id| format!("open_ac={id}")).collect(),
        });
    }
    Ok(())
}

pub fn evaluate_doc_closure_v2(snap: &V2ExpedienteSnapshot) -> Result<(), AptoV2Fault> {
    snap.require_objectives()?;
    check_phases(snap)?;
    evaluate_apto_coherence_v2(snap)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PprVerdictV2Status {
    Approved,
    NotApproved {
        reason: &'static str,
        open_ids: Vec<String>,
    },
}

pub fn evaluate_ppr_verdict_v2(
    snap: &V2ExpedienteSnapshot,
) -> Result<PprVerdictV2Status, V2SlotError> {
    let open_ids = open_acs_v2(snap)?;
    let reason = if snap.validacion.is_none() {
        "validacion_missing"
    } else if !snap.global_apto() {
        "global_not_apto"
    } else if !open_ids.is_empty() {
        "open_acs"
    } else {
        return Ok(PprVerdictV2Status::Approved);
    };
    Ok(PprVerdictV2Status::NotApproved { reason, open_ids })
}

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

impl V2SealFault {
    pub fn friction_id(&self) -> String {
        let tag = match self {
            Self::Integrity(e) => return e.friction_id("diff_seal"),
            Self::MissingValidacion => "missing_validacion",
            Self::MissingSeal => "missing_seal",
            Self::DigestMismatch { .. } => "digest_mismatch",
            Self::AncestorViolation => "ancestor_violation",
            Self::TreeMismatch { .. } => "tree_mismatch",
            Self::GitError(_) => "git_error",
        };
        format!("diff_seal_v2_{tag}")
    }
}

pub fn verify_diff_seal_v2_strict(
    fs: &dyn ArtifactFsPort,
    git: &dyn GitRevResolverPort,
    persist: &PersistRef,
    snap: &V2ExpedienteSnapshot,
    base: &GitSha40,
    head: &GitSha40,
) -> Result<(), V2SealFault> {
    snap.require_objectives().map_err(V2SealFault::Integrity)?;
    let val = &snap
        .validacion
        .as_ref()
        .ok_or(V2SealFault::MissingValidacion)?
        .payload;
    if val.diff_digest.is_none() {
        return Err(V2SealFault::MissingSeal);
    }
    // El merge-base calculado siempre es ancestro; comprobar también la base declarada.
    if let Some(declared) = &val.validated_base_sha {
        if declared != base
            && !git
                .is_ancestor(declared, head)
                .map_err(|e| V2SealFault::GitError(e.to_string()))?
        {
            return Err(V2SealFault::AncestorViolation);
        }
    }
    match verify_diff_seal(fs, git, persist, base, head).map_err(V2SealFault::GitError)? {
        DiffSealVerdict::MissingSeal => return Err(V2SealFault::MissingSeal),
        DiffSealVerdict::AncestorViolation => return Err(V2SealFault::AncestorViolation),
        DiffSealVerdict::DigestMismatch { expected, actual } => {
            return Err(V2SealFault::DigestMismatch { expected, actual });
        }
        DiffSealVerdict::Coherent => {}
    }
    if let Some(expected) = &val.validated_tree_sha {
        let anchor = val.validated_head_sha.as_ref().unwrap_or(head);
        let actual = git
            .resolve_tree_sha(anchor)
            .map_err(|e| V2SealFault::GitError(e.to_string()))?;
        if expected != &actual {
            return Err(V2SealFault::TreeMismatch {
                expected: expected.as_str().into(),
                actual: actual.as_str().into(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::write_pair;
    use crate::{FakeArtifactFs, FakeGitRevResolver, PersistKind};
    use sddia_core::primitives::Sha256Digest;
    use serde_json::{json, Value};

    fn persist() -> PersistRef {
        PersistRef::canonical(PersistKind::Fix, "aut-371-test").unwrap()
    }

    fn put(fs: &FakeArtifactFs, slot: &str, payload: Value) {
        write_pair(
            fs,
            persist().as_relative_path(),
            slot,
            payload,
            "# Sin YAML\n",
            "test",
            "371",
        )
        .unwrap();
    }

    fn fixture() -> FakeArtifactFs {
        let fs = FakeArtifactFs::new();
        put(
            &fs,
            "objectives",
            json!({
                "feature_name":"test", "process":"feature",
                "criteria":[{"id":"AC-1","name":"uno","status":"closed"}]
            }),
        );
        fs
    }

    fn snap(fs: &FakeArtifactFs) -> Box<V2ExpedienteSnapshot> {
        let GateEpochSnapshot::V2Strict(s) = inspect_gate_epoch(fs, &persist()).unwrap() else {
            panic!("se esperaba V2Strict");
        };
        s
    }

    fn validation() -> Value {
        json!({
            "feature_name":"test", "branch":"fix/aut-371","global":"apto",
            "checks":[{"id":"AC-1","name":"uno","outcome":{"kind":"apto"},"evidence":[]}],
            "git_changes":[], "pbi_archived":false, "non_blocking_findings":[]
        })
    }

    fn plan(fs: &FakeArtifactFs) {
        put(
            fs,
            "plan",
            json!({
                "feature_name":"test",
                "phases":[{"id":"T1","name":"uno","intent":"test","delegates_to":[],"status":"in_progress"}]
            }),
        );
    }

    #[test]
    fn inspect_gate_epoch_v1_vs_v2_vs_mixed_vs_pair_incomplete() {
        let fs = FakeArtifactFs::new();
        let p = persist();
        let dir = p.as_relative_path();
        fs.seed(&format!("{dir}/plan.md"), "# v1");
        assert!(matches!(
            inspect_gate_epoch(&fs, &p),
            Ok(GateEpochSnapshot::V1ReadOnly)
        ));
        let valid = fixture();
        assert!(snap(&valid).objectives.is_some());
        let path = format!("{dir}/objectives.json");
        fs.seed(&path, &valid.read_text(&path).unwrap());
        assert_eq!(
            inspect_gate_epoch(&fs, &p).unwrap_err().variant_tag(),
            "mixed_schema"
        );
        let orphan = FakeArtifactFs::new();
        orphan.seed(&path, &valid.read_text(&path).unwrap());
        assert_eq!(
            inspect_gate_epoch(&orphan, &p).unwrap_err().variant_tag(),
            "pair_incomplete"
        );
    }

    #[test]
    fn inspect_gate_epoch_propagates_typed_errors() {
        let p = persist();
        let path = format!("{}/objectives.json", p.as_relative_path());
        let md = format!("{}/objectives.md", p.as_relative_path());
        let fs = fixture();
        let raw = fs.read_text(&path).unwrap();
        let err = |fs: &FakeArtifactFs| inspect_gate_epoch(fs, &p).unwrap_err().error;
        let orphan = FakeArtifactFs::new();
        orphan.seed(&path, &raw);
        assert!(matches!(err(&orphan), StoreError::PairIncomplete(_)));
        orphan.seed(&path, "{}");
        assert!(matches!(err(&orphan), StoreError::MixedSchemaVersion(_)));
        fs.seed(&md, "alterado");
        assert!(matches!(
            err(&fs),
            StoreError::NarrativeIntegrityMismatch(_)
        ));
        fs.seed(&md, "# Sin YAML\n");
        let mut env: Value = serde_json::from_str(&raw).unwrap();
        env["derived"]["criterion_count"] = json!(2);
        fs.seed(&path, &env.to_string());
        assert!(matches!(err(&fs), StoreError::StateIntegrityMismatch(_)));
        let mut state = env.clone();
        state.as_object_mut().unwrap().remove("integrity");
        state.as_object_mut().unwrap().remove("sealed");
        env["integrity"]["state_sha256"] = json!(Sha256Digest::of_jcs(&state).unwrap().as_str());
        fs.seed(&path, &env.to_string());
        assert!(matches!(err(&fs), StoreError::DerivedMismatch(_)));
    }

    #[test]
    fn apto_v2_c2_c3_c5_trunk_gates_matrix() {
        let fs = fixture();
        assert!(evaluate_apto_coherence_v2(&snap(&fs)).is_ok());
        put(&fs, "validacion", validation());
        let fault = |s: &V2ExpedienteSnapshot| evaluate_apto_coherence_v2(s).unwrap_err().kind;
        assert_eq!(fault(&snap(&fs)), AptoV2FaultKind::ExecutionBlocked);
        plan(&fs);
        put(
            &fs,
            "execution",
            json!({"feature_name":"test","items_applied":[],"phases_closed":[]}),
        );
        let mut s = snap(&fs);
        assert_eq!(fault(&s), AptoV2FaultKind::OpenPhases);
        s.execution
            .as_mut()
            .unwrap()
            .payload
            .phases_closed
            .push("T1".into());
        evaluate_apto_coherence_v2(&s).unwrap();
        s.objectives.as_mut().unwrap().payload.criteria[0].status = CriterionStatusV2::Open;
        assert_eq!(fault(&s), AptoV2FaultKind::AcPartial);
        s.objectives.as_mut().unwrap().payload.criteria[0].status = CriterionStatusV2::Closed;
        let val = &mut s.validacion.as_mut().unwrap().payload;
        val.checks[0].id = "f3_tech_gate".into();
        val.checks[0].outcome = crate::dto_v2::CheckOutcome::Open;
        val.non_blocking_findings.push("f3_tech_gate".into());
        assert_eq!(fault(&s), AptoV2FaultKind::TrunkGate);
        s.objectives = None;
        assert!(matches!(
            fault(&s),
            AptoV2FaultKind::Integrity(V2SlotError {
                error: StoreError::NotFound(_),
                ..
            })
        ));
    }

    #[test]
    fn doc_closure_v2_plan_without_execution_and_no_yaml_required() {
        let fs = fixture();
        plan(&fs);
        let mut s = snap(&fs);
        let reasons = evaluate_doc_closure_v2(&s).unwrap_err().reasons;
        assert!(reasons.contains(&"execution_missing".into()));
        assert!(reasons.contains(&"open_phase=T1".into()));
        s.plan.as_mut().unwrap().payload.phases[0].status = PhaseStatusV2::Done;
        evaluate_doc_closure_v2(&s).unwrap();
    }

    #[test]
    fn ppr_verdict_v2_requires_validacion_apto_and_closed_checks() {
        let fs = fixture();
        let approved =
            || evaluate_ppr_verdict_v2(&snap(&fs)).unwrap() == PprVerdictV2Status::Approved;
        assert!(!approved());
        let mut v = validation();
        v["global"] = json!("no_apto");
        put(&fs, "validacion", v.clone());
        assert!(!approved());
        v["global"] = json!("apto");
        v["checks"][0]["outcome"]["kind"] = json!("open");
        v["non_blocking_findings"] = json!(["AC-10"]);
        put(&fs, "validacion", v.clone());
        assert!(!approved());
        v["non_blocking_findings"] = json!(["AC-1: menor"]);
        put(&fs, "validacion", v);
        assert!(approved());
    }

    #[test]
    fn verify_diff_seal_v2_missing_mismatch_ancestor_tree_coherent() {
        let fs = fixture();
        let git = FakeGitRevResolver::new();
        let sha = |c: &str| GitSha40::parse(&c.repeat(40)).unwrap();
        let (base, head, tree) = (sha("a"), sha("b"), sha("c"));
        let verify = || verify_diff_seal_v2_strict(&fs, &git, &persist(), &snap(&fs), &base, &head);
        assert_eq!(verify(), Err(V2SealFault::MissingValidacion));
        let mut v = validation();
        put(&fs, "validacion", v.clone());
        assert_eq!(verify(), Err(V2SealFault::MissingSeal));
        v["diff_digest"] = json!("digest");
        v["validated_tree_sha"] = json!(tree.as_str());
        put(&fs, "validacion", v);
        assert_eq!(verify(), Err(V2SealFault::AncestorViolation));
        git.link_parent(&head, &base);
        git.set_diff_digest(&base, &head, "otro");
        assert!(matches!(verify(), Err(V2SealFault::DigestMismatch { .. })));
        git.set_diff_digest(&base, &head, "digest");
        git.set_tree(&head, &sha("d"));
        assert!(matches!(verify(), Err(V2SealFault::TreeMismatch { .. })));
        git.set_tree(&head, &tree);
        verify().unwrap();
    }

    #[test]
    fn aut381_tree_sha_uses_validated_head_anchor_not_tip() {
        let fs = fixture();
        let git = FakeGitRevResolver::new();
        let sha = |c: &str| GitSha40::parse(&c.repeat(40)).unwrap();
        let (base, anchor, tip, tree_anchor, tree_tip) =
            (sha("a"), sha("b"), sha("c"), sha("2"), sha("3"));
        git.link_parent(&anchor, &base);
        git.link_parent(&tip, &anchor);
        git.set_diff_digest(&base, &tip, "digest-anchor");
        git.set_tree(&anchor, &tree_anchor);
        git.set_tree(&tip, &tree_tip);
        let mut v = validation();
        v["diff_digest"] = json!("digest-anchor");
        v["validated_base_sha"] = json!(base.as_str());
        v["validated_head_sha"] = json!(anchor.as_str());
        v["validated_tree_sha"] = json!(tree_anchor.as_str());
        put(&fs, "validacion", v);
        verify_diff_seal_v2_strict(&fs, &git, &persist(), &snap(&fs), &base, &tip).unwrap();
    }

    #[test]
    fn aut381_tree_sha_mismatch_on_anchor_is_tree_mismatch() {
        let fs = fixture();
        let git = FakeGitRevResolver::new();
        let sha = |c: &str| GitSha40::parse(&c.repeat(40)).unwrap();
        let (base, anchor, tip, tree_anchor) = (sha("a"), sha("b"), sha("c"), sha("2"));
        git.link_parent(&anchor, &base);
        git.link_parent(&tip, &anchor);
        git.set_diff_digest(&base, &tip, "digest-anchor");
        git.set_tree(&anchor, &tree_anchor);
        let mut v = validation();
        v["diff_digest"] = json!("digest-anchor");
        v["validated_base_sha"] = json!(base.as_str());
        v["validated_head_sha"] = json!(anchor.as_str());
        v["validated_tree_sha"] = json!(sha("f").as_str());
        put(&fs, "validacion", v);
        assert!(matches!(
            verify_diff_seal_v2_strict(&fs, &git, &persist(), &snap(&fs), &base, &tip),
            Err(V2SealFault::TreeMismatch { .. })
        ));
    }

    #[test]
    fn aut382_apto_coherence_skipped_runtime_binary_parity_ok() {
        use crate::dto_v2::objectives::{CriterionStatusV2, CriterionV2};
        use crate::ops::epoch_io::{write_validacion_v2, VerdictProjectionInput};
        use std::collections::BTreeMap;

        let p = PersistRef::canonical(PersistKind::Fix, "aut-382-skip").unwrap();
        let fs = FakeArtifactFs::new();
        let criteria: Vec<CriterionV2> = (1..=6)
            .map(|n| CriterionV2 {
                id: format!("AC-{n}"),
                name: format!("criterio {n}"),
                status: CriterionStatusV2::Closed,
            })
            .collect();
        write_pair(
            &fs,
            p.as_relative_path(),
            "objectives",
            json!({
                "feature_name": "aut-382",
                "process": "bug-fix",
                "criteria": criteria,
            }),
            "# objectives\n",
            "test",
            "382",
        )
        .unwrap();
        write_pair(
            &fs,
            p.as_relative_path(),
            "plan",
            json!({
                "feature_name": "aut-382",
                "phases": [{
                    "id": "L0",
                    "name": "ola",
                    "intent": "test",
                    "delegates_to": [],
                    "status": "done",
                }],
            }),
            "# plan\n",
            "test",
            "382",
        )
        .unwrap();
        write_pair(
            &fs,
            p.as_relative_path(),
            "execution",
            json!({
                "feature_name": "aut-382",
                "items_applied": [],
                "phases_closed": ["L0"],
            }),
            "# execution\n",
            "test",
            "382",
        )
        .unwrap();
        let mut checks = BTreeMap::new();
        for n in 1..=6 {
            checks.insert(format!("AC-{n}"), "APTO".into());
        }
        checks.insert("RUNTIME_BINARY_PARITY".into(), "SKIPPED".into());
        let input = VerdictProjectionInput {
            feature_name: "aut-382",
            branch: "fix/aut-382",
            global: "APTO",
            checks: &checks,
            git_changes: None,
            non_blocking_findings: &[],
        };
        write_validacion_v2(&fs, &p, &input, "# validacion\n", "382").unwrap();
        let GateEpochSnapshot::V2Strict(s) = inspect_gate_epoch(&fs, &p).unwrap() else {
            panic!("V2Strict");
        };
        evaluate_apto_coherence_v2(&s).unwrap();
        let open = open_acs_v2(&s).unwrap();
        assert!(!open.iter().any(|id| id == "RUNTIME_BINARY_PARITY"));
        assert!(open.is_empty());
    }
}
