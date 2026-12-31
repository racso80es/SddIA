pub mod check;
pub mod envelope_schema;
pub mod execution;
pub mod objectives;
pub mod plan;
pub mod validacion;

pub use check::{CheckOutcome, CheckV2, EvidenceAnchor};
pub use envelope_schema::{
    ExecutionEnvelopeSchema, ObjectivesEnvelopeSchema, PlanEnvelopeSchema,
    ValidacionEnvelopeSchema,
};
pub use execution::{ExecutionDerivedV2, ExecutionItemV2, ExecutionPayloadV2, ItemStatusV2};
pub use objectives::{
    CriterionStatusV2, CriterionV2, ObjectivesDerivedV2, ObjectivesPayloadV2,
};
pub use plan::{PhaseStatusV2, PlanDerivedV2, PlanPayloadV2, PlanPhaseV2};
pub use validacion::{GlobalVerdictV2, ValidacionDerivedV2, ValidacionPayloadV2};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git_sha40::GitSha40;
    use sddia_core::ports::cycle_artifact_store::DerivableState;

    #[test]
    fn objectives_rejects_unknown_field() {
        let raw = r#"{"feature_name":"x","process":"feature","criteria":[{"id":"c1","name":"n","status":"open"}],"extra":1}"#;
        assert!(serde_json::from_str::<ObjectivesPayloadV2>(raw).is_err());
    }

    #[test]
    fn objectives_rejects_empty_criteria() {
        let p = ObjectivesPayloadV2 {
            feature_name: "f".into(),
            process: "feature".into(),
            criteria: vec![],
        };
        assert!(objectives::validate_objectives_payload(&p).is_err());
    }

    #[test]
    fn check_outcome_pending_not_closed() {
        assert!(!CheckOutcome::PendingCi { run_id: None }.is_closed());
        assert!(CheckOutcome::Apto.is_closed());
    }

    #[test]
    fn no_apto_is_not_closed_and_derived_lists_open() {
        assert!(!CheckOutcome::NoApto {
            reason: "x".into()
        }
        .is_closed());
        let payload = validacion::ValidacionPayloadV2 {
            feature_name: "f".into(),
            branch: "b".into(),
            global: validacion::GlobalVerdictV2::NoApto,
            checks: vec![CheckV2 {
                id: "AC-1".into(),
                name: "n".into(),
                outcome: CheckOutcome::NoApto {
                    reason: "fail".into(),
                },
                evidence: vec![],
            }],
            git_changes: vec![],
            pbi_archived: false,
            validated_base_sha: None,
            validated_head_sha: None,
            validated_tree_sha: None,
            diff_digest: None,
            non_blocking_findings: vec![],
        };
        let derived = validacion::ValidacionPayloadV2::compute_derived(&payload);
        assert!(!derived.all_closed);
        assert_eq!(derived.open_check_ids, vec!["AC-1"]);
    }

    #[test]
    fn evidence_artifact_rel_path_rejects_bad_and_roundtrips() {
        use sddia_core::primitives::RelRepoPath;

        let good = format!(
            r#"{{"kind":"artifact","rel_path":"docs/fixes/x/a.log"}}"#
        );
        let anchor: EvidenceAnchor = serde_json::from_str(&good).unwrap();
        match anchor {
            EvidenceAnchor::Artifact { rel_path } => {
                assert_eq!(rel_path.as_str(), "docs/fixes/x/a.log");
            }
            _ => panic!("expected artifact"),
        }
        for bad in [r#""/abs""#, r#""../x""#, r#""a\\b""#, r#""""#] {
            let raw = format!(r#"{{"kind":"artifact","rel_path":{bad}}}"#);
            assert!(serde_json::from_str::<EvidenceAnchor>(&raw).is_err());
        }
        let _ = RelRepoPath::parse("docs/fixes/x/a.log").unwrap();
    }

    #[test]
    fn execution_derived_counts_applied() {
        let p = ExecutionPayloadV2 {
            feature_name: "f".into(),
            items_applied: vec![
                ExecutionItemV2 {
                    id: "i1".into(),
                    task_id: "t".into(),
                    status: ItemStatusV2::Applied,
                    commit_sha: None,
                },
                ExecutionItemV2 {
                    id: "i2".into(),
                    task_id: "t".into(),
                    status: ItemStatusV2::Blocked,
                    commit_sha: None,
                },
            ],
            phases_closed: vec![],
        };
        let d = ExecutionPayloadV2::compute_derived(&p);
        assert_eq!(d.applied_count, 1);
        assert_eq!(d.blocked_ids, vec!["i2"]);
    }

    #[test]
    fn git_sha40_in_execution_roundtrip() {
        let sha = GitSha40::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
        let p = ExecutionPayloadV2 {
            feature_name: "f".into(),
            items_applied: vec![ExecutionItemV2 {
                id: "i".into(),
                task_id: "t".into(),
                status: ItemStatusV2::Applied,
                commit_sha: Some(sha.clone()),
            }],
            phases_closed: vec![],
        };
        let j = serde_json::to_value(&p).unwrap();
        let back: ExecutionPayloadV2 = serde_json::from_value(j).unwrap();
        assert_eq!(back.items_applied[0].commit_sha.as_ref().unwrap(), &sha);
    }
}