//! Cierre de criteria en objectives tras validacion V2 APTO (AUT-373 / AUT-382).

use crate::domain_computer::SeDomainComputer;
use crate::dto_v2::objectives::{CriterionStatusV2, ObjectivesPayloadV2};
use crate::dto_v2::validacion::{GlobalVerdictV2, ValidacionPayloadV2};
use crate::fs_dual_store::FsDualArtifactStore;
use crate::persist_ref::PersistRef;
use crate::ports::ArtifactFsPort;
use crate::slots::locator_for;
use sddia_core::ports::cycle_artifact_store::{
    ArtifactProducer, DualArtifactStore, DualPatchStateRequest,
};
use serde_json::Value;

use super::epoch_io::read_payload;

pub fn close_objectives_criteria_from_validacion(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    agent: &str,
    execution_id: &str,
) -> Result<usize, String> {
    let (mut objectives, _): (ObjectivesPayloadV2, Value) =
        read_payload(fs, persist, "objectives")?;
    let (validacion, _): (ValidacionPayloadV2, Value) =
        read_payload(fs, persist, "validacion")?;

    if validacion.global != GlobalVerdictV2::Apto {
        return Ok(0);
    }

    let mut closed_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    for ch in &validacion.checks {
        if ch.outcome.is_closed() {
            closed_ids.insert(ch.id.clone());
        }
    }

    let mut closed_count = 0usize;
    for c in &mut objectives.criteria {
        if c.status == CriterionStatusV2::Open && closed_ids.contains(&c.id) {
            c.status = CriterionStatusV2::Closed;
            closed_count += 1;
        }
    }

    if closed_count == 0 {
        return Ok(0);
    }

    let dir = persist.as_relative_path();
    let loc = locator_for(dir, "objectives").map_err(|e| e.to_string())?;
    let computer = SeDomainComputer::for_kind("objectives").map_err(|e| e.to_string())?;
    let store = FsDualArtifactStore::new(fs);
    let payload_json = serde_json::to_value(&objectives).map_err(|e| e.to_string())?;
    store
        .patch_state(
            DualPatchStateRequest {
                locator: loc,
                payload: payload_json,
                producer: ArtifactProducer {
                    agent: agent.to_string(),
                    execution_id: execution_id.to_string(),
                },
            },
            &computer,
        )
        .map_err(|e| e.to_string())?;
    Ok(closed_count)
}



#[cfg(test)]
mod aut382_tests {
    use super::*;
    use crate::dto_v2::objectives::CriterionStatusV2;
    use crate::ops::epoch_io::{
        write_pair, write_validacion_v2, wire_objectives_relative, GenesisSchema,
        VerdictProjectionInput,
    };
    use crate::ops::agent_writers::materialize_agent_slot_epoch_aware;
    use crate::persist_ref::{PersistKind, PersistRef};
    use crate::testing::FakeArtifactFs;
    use std::collections::BTreeMap;

    fn seed_objectives_ac1_open(fs: &FakeArtifactFs, persist: &PersistRef, slug: &str) {
        let dir = persist.as_relative_path();
        let narr = "# Narrativa\n";
        write_pair(
            fs,
            dir,
            "objectives",
            serde_json::json!({
                "feature_name": slug,
                "process": "feature",
                "criteria": [{"id": "AC-1", "name": "c", "status": "open"}]
            }),
            narr,
            "test",
            "e1",
        )
        .unwrap();
    }

    fn seed_validacion_apto_ac1(fs: &FakeArtifactFs, persist: &PersistRef, slug: &str) {
        let dir = persist.as_relative_path();
        let narr = "# Narrativa\n";
        write_pair(
            fs,
            dir,
            "validacion",
            serde_json::json!({
                "feature_name": slug,
                "branch": "b",
                "global": "apto",
                "checks": [{"id": "AC-1", "name": "c", "outcome": {"kind": "apto"}, "evidence": []}],
                "git_changes": [],
                "pbi_archived": false,
                "non_blocking_findings": []
            }),
            narr,
            "test",
            "e1",
        )
        .unwrap();
    }

    #[test]
    fn aut382_materialize_validacion_v2_apto_closes_matching_criteria() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut382-mat").unwrap();
        let body = "---\n---\n\n# Objetivos\n";
        wire_objectives_relative(
            &fs,
            &persist,
            GenesisSchema::V2,
            body,
            "feature",
            "AC-1: uno\n",
            "aut382-mat",
            "seed",
            Some("e-gen"),
        )
        .unwrap();
        seed_validacion_apto_ac1(&fs, &persist, "aut382-mat");
        materialize_agent_slot_epoch_aware(
            &fs,
            &persist,
            "validacion",
            "---\nglobal: APTO\n---\n\n# Val\n",
            "argos",
            "e-val",
        )
        .unwrap();
        let (obj, _): (crate::dto_v2::objectives::ObjectivesPayloadV2, _) =
            crate::ops::epoch_io::read_payload(&fs, &persist, "objectives").unwrap();
        assert_eq!(obj.criteria[0].status, CriterionStatusV2::Closed);
    }

    #[test]
    fn aut382_write_validacion_v2_apto_closes_matching_criteria() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut382-wv2").unwrap();
        let body = "---\n---\n\n# Objetivos\n";
        wire_objectives_relative(
            &fs,
            &persist,
            GenesisSchema::V2,
            body,
            "feature",
            "AC-1: uno\n",
            "aut382-wv2",
            "seed",
            Some("e-gen"),
        )
        .unwrap();
        let mut checks = BTreeMap::new();
        checks.insert("AC-1".into(), "APTO".into());
        let input = VerdictProjectionInput {
            feature_name: "aut382-wv2",
            branch: "b",
            global: "APTO",
            checks: &checks,
            git_changes: None,
            non_blocking_findings: &[],
        };
        write_validacion_v2(&fs, &persist, &input, "# Val\n", "e-ppr").unwrap();
        let (obj, _): (crate::dto_v2::objectives::ObjectivesPayloadV2, _) =
            crate::ops::epoch_io::read_payload(&fs, &persist, "objectives").unwrap();
        assert_eq!(obj.criteria[0].status, CriterionStatusV2::Closed);
    }

    #[test]
    fn aut382_close_no_apto_leaves_criteria_open() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut382-noapto").unwrap();
        seed_objectives_ac1_open(&fs, &persist, "aut382-noapto");
        let dir = persist.as_relative_path();
        let narr = "# Narrativa\n";
        write_pair(
            &fs,
            dir,
            "validacion",
            serde_json::json!({
                "feature_name": "aut382-noapto",
                "branch": "b",
                "global": "no_apto",
                "checks": [{"id": "AC-1", "name": "c", "outcome": {"kind": "apto"}, "evidence": []}],
                "git_changes": [],
                "pbi_archived": false,
                "non_blocking_findings": []
            }),
            narr,
            "test",
            "e1",
        )
        .unwrap();
        assert_eq!(
            close_objectives_criteria_from_validacion(&fs, &persist, "t", "e2").unwrap(),
            0
        );
        let (obj, _): (crate::dto_v2::objectives::ObjectivesPayloadV2, _) =
            crate::ops::epoch_io::read_payload(&fs, &persist, "objectives").unwrap();
        assert_eq!(obj.criteria[0].status, CriterionStatusV2::Open);
    }

    #[test]
    fn aut382_close_idempotent_already_closed_ok_0() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut382-idem").unwrap();
        seed_objectives_ac1_open(&fs, &persist, "aut382-idem");
        seed_validacion_apto_ac1(&fs, &persist, "aut382-idem");
        assert_eq!(
            close_objectives_criteria_from_validacion(&fs, &persist, "t", "e2").unwrap(),
            1
        );
        let (before, _): (crate::dto_v2::objectives::ObjectivesPayloadV2, _) =
            crate::ops::epoch_io::read_payload(&fs, &persist, "objectives").unwrap();
        assert_eq!(
            close_objectives_criteria_from_validacion(&fs, &persist, "t", "e3").unwrap(),
            0
        );
        let (after, _): (crate::dto_v2::objectives::ObjectivesPayloadV2, _) =
            crate::ops::epoch_io::read_payload(&fs, &persist, "objectives").unwrap();
        assert_eq!(before.criteria[0].status, after.criteria[0].status);
    }

    #[test]
    fn aut382_close_missing_objectives_is_err() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut382-miss").unwrap();
        let dir = persist.as_relative_path();
        let narr = "# Narrativa\n";
        write_pair(
            &fs,
            dir,
            "validacion",
            serde_json::json!({
                "feature_name": "aut382-miss",
                "branch": "b",
                "global": "apto",
                "checks": [],
                "git_changes": [],
                "pbi_archived": false,
                "non_blocking_findings": []
            }),
            narr,
            "test",
            "e1",
        )
        .unwrap();
        assert!(close_objectives_criteria_from_validacion(&fs, &persist, "t", "e2").is_err());
    }

    #[test]
    fn aut382_materialize_validacion_v1_does_not_close() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut382-v1").unwrap();
        let dir = persist.as_relative_path();
        fs.write_text(&format!("{dir}/validacion.md"), "---\nglobal: APTO\n---\n")
            .unwrap();
        materialize_agent_slot_epoch_aware(
            &fs,
            &persist,
            "validacion",
            "---\nglobal: APTO\n---\n\n# Val\n",
            "argos",
            "e-val",
        )
        .unwrap();
        assert!(!fs.exists(&format!("{dir}/objectives.json")));
    }
}
