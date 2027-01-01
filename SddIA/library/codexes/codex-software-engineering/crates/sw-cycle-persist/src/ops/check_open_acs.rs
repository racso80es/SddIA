//! check_open_acs — ACs abiertos cruzando objectives + validacion.
//! En época v2 lee `objectives.json` (D-V1OPS).

use crate::domain_computer::SeDomainComputer;
use crate::dto_v2::objectives::{CriterionStatusV2, ObjectivesPayloadV2};
use crate::epoch::{detect_epoch, ExpedienteEpoch};
use crate::fs_dual_store::FsDualArtifactStore;
use crate::objectives_manifest::ObjectivesManifest;
use crate::ops::read_validacion::read_validacion;
use crate::persist_ref::PersistRef;
use crate::ports::ArtifactFsPort;
use crate::slots::locator_for;
use crate::validacion_manifest::CheckResult;
use sddia_core::ports::cycle_artifact_store::{DualArtifactStore, DualReadRequest, ReadMode};

/// True si `finding` (posiblemente prosa PPR) cubre `check_id` como token/prefijo acotado.
/// Fail-closed ante subcadena (p. ej. `AC-1` no cubre `AC-10`).
pub(crate) fn finding_covers_check_id(finding: &str, check_id: &str) -> bool {
    let finding = finding.trim();
    let check_id = check_id.trim();
    if check_id.is_empty() {
        return false;
    }
    if finding == check_id {
        return true;
    }
    let f = finding.as_bytes();
    let id = check_id.as_bytes();
    let n = id.len();
    if n > f.len() {
        return false;
    }
    for i in 0..=(f.len() - n) {
        if &f[i..i + n] != id {
            continue;
        }
        let left_ok = i == 0 || !is_id_continuation(f[i - 1]);
        let right_ok = i + n == f.len() || !is_id_continuation(f[i + n]);
        if left_ok && right_ok {
            return true;
        }
    }
    false
}

#[inline]
fn is_id_continuation(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn open_from_objectives_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<Vec<String>, String> {
    let json_path = format!("{}/objectives.json", persist.as_relative_path());
    if !fs.exists(&json_path) {
        return Err("V2Strict: objectives.json ausente".into());
    }
    let loc = locator_for(persist.as_relative_path(), "objectives").map_err(|e| e.to_string())?;
    let store = FsDualArtifactStore::new(fs);
    let computer = SeDomainComputer::for_kind("objectives").map_err(|e| e.to_string())?;
    let read = store
        .read(
            DualReadRequest {
                locator: loc,
                mode: ReadMode::Full,
            },
            &computer,
        )
        .map_err(|e| e.to_string())?;
    let env = read
        .envelope
        .ok_or_else(|| "V2Strict: objectives envelope ausente".to_string())?;
    let payload: ObjectivesPayloadV2 =
        serde_json::from_value(env.payload).map_err(|e| format!("objectives v2: {e}"))?;
    Ok(payload
        .criteria
        .iter()
        .filter(|c| c.status == CriterionStatusV2::Open)
        .map(|c| c.id.clone())
        .collect())
}

fn append_open_checks_from_validacion(open: &mut Vec<String>, val: &crate::validacion_manifest::ValidacionManifest) {
    let global_apto = val
        .global
        .as_deref()
        .map(|g| g.trim().eq_ignore_ascii_case("APTO"))
        .unwrap_or(false);
    for c in &val.checks {
        if !CheckResult::parse(&c.result).is_closed() {
            if global_apto
                && val
                    .non_blocking_findings
                    .iter()
                    .any(|f| finding_covers_check_id(f, &c.id))
            {
                continue;
            }
            if !open.contains(&c.id) {
                open.push(c.id.clone());
            }
        }
    }
}

pub fn check_open_acs(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<Vec<String>, String> {
    let mut open = Vec::new();
    let epoch = detect_epoch(fs, persist).map_err(|e| e.to_string())?;
    let dir = persist.as_relative_path();
    match epoch {
        ExpedienteEpoch::V2Strict => {
            open.extend(open_from_objectives_v2(fs, persist)?);
            let val_json = format!("{dir}/validacion.json");
            let val_md = format!("{dir}/validacion.md");
            if fs.exists(&val_json) || fs.exists(&val_md) {
                let val = read_validacion(fs, persist)?;
                append_open_checks_from_validacion(&mut open, &val);
            }
        }
        ExpedienteEpoch::V1ReadOnly => {
            let obj_path = format!("{dir}/objectives.md");
            if fs.exists(&obj_path) {
                let raw = fs
                    .read_text(&obj_path)
                    .map_err(|e| format!("objectives: {e}"))?;
                if let Ok(obj) = ObjectivesManifest::from_yaml_or_json(&raw) {
                    open.extend(obj.open_ids());
                }
            }
            if let Ok(val) = read_validacion(fs, persist) {
                append_open_checks_from_validacion(&mut open, &val);
            }
        }
    }

    open.sort();
    open.dedup();
    Ok(open)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto_v2::check::{CheckOutcome, CheckV2};
    use crate::dto_v2::validacion::GlobalVerdictV2;
    use crate::testing::FakeArtifactFs;
    use crate::PersistKind;

    fn persist() -> PersistRef {
        PersistRef::canonical(PersistKind::Fix, "aut-274-test").unwrap()
    }

    fn persist_aut313() -> PersistRef {
        PersistRef::canonical(PersistKind::Fix, "aut-313-test").unwrap()
    }

    #[test]
    fn non_blocking_no_apto_with_global_apto_does_not_block() {
        let fs = FakeArtifactFs::new();
        let p = persist();
        fs.seed(
            &format!("{}/validacion.md", p.as_relative_path()),
            r#"---
global: APTO
checks:
  foo: NO_APTO
  bar: APTO
non_blocking_findings:
  - foo
---
"#,
        );
        let open = check_open_acs(&fs, &p).unwrap();
        assert!(!open.contains(&"foo".to_string()));
        assert!(open.is_empty());
    }

    #[test]
    fn no_apto_outside_non_blocking_still_blocks() {
        let fs = FakeArtifactFs::new();
        let p = persist();
        fs.seed(
            &format!("{}/validacion.md", p.as_relative_path()),
            r#"---
global: APTO
checks:
  foo: NO_APTO
  bar: NO_APTO
non_blocking_findings:
  - foo
---
"#,
        );
        let open = check_open_acs(&fs, &p).unwrap();
        assert!(!open.contains(&"foo".to_string()));
        assert!(open.contains(&"bar".to_string()));
    }

    #[test]
    fn non_blocking_does_not_exempt_without_global_apto() {
        let fs = FakeArtifactFs::new();
        let p = persist();
        fs.seed(
            &format!("{}/validacion.md", p.as_relative_path()),
            r#"---
global: NO_APTO
checks:
  foo: NO_APTO
non_blocking_findings:
  - foo
---
"#,
        );
        let open = check_open_acs(&fs, &p).unwrap();
        assert!(open.contains(&"foo".to_string()));
    }

    #[test]
    fn aut313_prose_finding_exempts_check_with_global_apto() {
        let fs = FakeArtifactFs::new();
        let p = persist_aut313();
        fs.seed(
            &format!("{}/validacion.md", p.as_relative_path()),
            r#"---
global: APTO
checks:
  AC-1: NO_APTO
  bar: APTO
non_blocking_findings:
  - "AC-1: hallazgo menor"
---
"#,
        );
        let open = check_open_acs(&fs, &p).unwrap();
        assert!(!open.contains(&"AC-1".to_string()));
        assert!(open.is_empty());
    }

    #[test]
    fn aut313_substring_does_not_false_positive_ac1_vs_ac10() {
        let fs = FakeArtifactFs::new();
        let p = persist_aut313();
        fs.seed(
            &format!("{}/validacion.md", p.as_relative_path()),
            r#"---
global: APTO
checks:
  AC-1: NO_APTO
  AC-10: NO_APTO
non_blocking_findings:
  - "AC-10: prose only"
---
"#,
        );
        let open = check_open_acs(&fs, &p).unwrap();
        assert!(open.contains(&"AC-1".to_string()));
        assert!(!open.contains(&"AC-10".to_string()));
    }

    #[test]
    fn aut313_bare_foo_regression_aut274() {
        let fs = FakeArtifactFs::new();
        let p = persist_aut313();
        fs.seed(
            &format!("{}/validacion.md", p.as_relative_path()),
            r#"---
global: APTO
checks:
  foo: NO_APTO
non_blocking_findings:
  - foo
---
"#,
        );
        let open = check_open_acs(&fs, &p).unwrap();
        assert!(!open.contains(&"foo".to_string()));
    }

    #[test]
    fn aut313_prose_does_not_exempt_without_global_apto() {
        let fs = FakeArtifactFs::new();
        let p = persist_aut313();
        fs.seed(
            &format!("{}/validacion.md", p.as_relative_path()),
            r#"---
global: NO_APTO
checks:
  AC-1: NO_APTO
non_blocking_findings:
  - "AC-1: hallazgo menor"
---
"#,
        );
        let open = check_open_acs(&fs, &p).unwrap();
        assert!(open.contains(&"AC-1".to_string()));
    }

    #[test]
    fn aut313_finding_covers_check_id_matrix() {
        assert!(finding_covers_check_id("AC-1", "AC-1"));
        assert!(finding_covers_check_id("AC-1: hallazgo menor", "AC-1"));
        assert!(finding_covers_check_id("Hallazgo AC-1 (menor)", "AC-1"));
        assert!(!finding_covers_check_id("AC-10: prose", "AC-1"));
        assert!(!finding_covers_check_id("AC-1", "AC-10"));
        assert!(!finding_covers_check_id("foobar", "foo"));
        assert!(finding_covers_check_id("foo", "foo"));
        assert!(finding_covers_check_id("  AC-1  ", "AC-1"));
        assert!(finding_covers_check_id(" AC-1 ", " AC-1 "));
        assert!(!finding_covers_check_id("", "AC-1"));
        assert!(!finding_covers_check_id("   ", "AC-1"));
        assert!(!finding_covers_check_id("AC-1", ""));
        assert!(!finding_covers_check_id("AC-1", "   "));
    }

    fn persist_v2_strict() -> PersistRef {
        PersistRef::canonical(PersistKind::Fix, "aut-369-v2strict").unwrap()
    }

    fn seed_objectives_v2(fs: &FakeArtifactFs, persist: &PersistRef) {
        use crate::domain_computer::SeDomainComputer;
        use crate::dto_v2::objectives::{CriterionStatusV2, CriterionV2, ObjectivesPayloadV2};
        use crate::fs_dual_store::FsDualArtifactStore;
        use sddia_core::ports::cycle_artifact_store::{
            ArtifactIdentity, ArtifactProducer, DualArtifactStore, DualWriteRequest,
        };
        use sddia_core::primitives::ArtifactKind;

        let dir = persist.as_relative_path();
        let payload = ObjectivesPayloadV2 {
            feature_name: "aut-369".into(),
            process: "bug-fix".into(),
            criteria: vec![CriterionV2 {
                id: "OC-1".into(),
                name: "open criterion".into(),
                status: CriterionStatusV2::Closed,
            }],
        };
        let store = FsDualArtifactStore::new(fs);
        let computer = SeDomainComputer::for_kind("objectives").unwrap();
        let kind = ArtifactKind::parse("objectives", true).unwrap();
        store
            .write(
                DualWriteRequest {
                    locator: locator_for(dir, "objectives").unwrap(),
                    payload: serde_json::to_value(&payload).unwrap(),
                    narrative_md: "# objectives\n".into(),
                    identity: ArtifactIdentity {
                        artifact_id: format!("{dir}/objectives"),
                        kind: kind.clone(),
                    },
                    producer: ArtifactProducer {
                        agent: "t".into(),
                        execution_id: "e".into(),
                    },
                },
                &computer,
            )
            .unwrap();
    }

    fn seed_validacion_v2(
        fs: &FakeArtifactFs,
        persist: &PersistRef,
        global: GlobalVerdictV2,
        checks: Vec<CheckV2>,
        non_blocking: Vec<String>,
    ) {
        use crate::domain_computer::SeDomainComputer;
        use crate::dto_v2::validacion::ValidacionPayloadV2;
        use crate::fs_dual_store::FsDualArtifactStore;
        use sddia_core::ports::cycle_artifact_store::{
            ArtifactIdentity, ArtifactProducer, DualArtifactStore, DualWriteRequest,
        };
        use sddia_core::primitives::ArtifactKind;

        let dir = persist.as_relative_path();
        let payload = ValidacionPayloadV2 {
            feature_name: "aut-369".into(),
            branch: "fix/aut-369".into(),
            global,
            checks,
            git_changes: vec![],
            pbi_archived: false,
            validated_base_sha: None,
            validated_head_sha: None,
            validated_tree_sha: None,
            diff_digest: None,
            non_blocking_findings: non_blocking,
        };
        let store = FsDualArtifactStore::new(fs);
        let computer = SeDomainComputer::for_kind("validacion").unwrap();
        let kind = ArtifactKind::parse("validacion", true).unwrap();
        store
            .write(
                DualWriteRequest {
                    locator: locator_for(dir, "validacion").unwrap(),
                    payload: serde_json::to_value(&payload).unwrap(),
                    narrative_md: "# val\n".into(),
                    identity: ArtifactIdentity {
                        artifact_id: format!("{dir}/validacion"),
                        kind,
                    },
                    producer: ArtifactProducer {
                        agent: "t".into(),
                        execution_id: "e".into(),
                    },
                },
                &computer,
            )
            .unwrap();
    }

    #[test]
    fn v2_strict_missing_objectives_json_is_err() {
        let fs = FakeArtifactFs::new();
        let p = persist_v2_strict();
        let dir = p.as_relative_path();
        fs.seed(
            &format!("{dir}/validacion.json"),
            r#"{"schema_version":"2.0.0","identity":{"artifact_id":"a","kind":{"id":"validacion","paired":true}},"producer":{"agent":"t","execution_id":"e"},"payload":{"feature_name":"f","branch":"b","global":"apto","checks":[],"git_changes":[],"pbi_archived":false},"derived":{"all_closed":true,"open_check_ids":[]},"integrity":{"state_sha256":"sha256:0000000000000000000000000000000000000000000000000000000000000000","narrative_sha256":"sha256:0000000000000000000000000000000000000000000000000000000000000000"}}"#,
        );
        let err = check_open_acs(&fs, &p).unwrap_err();
        assert!(err.contains("objectives.json ausente"));
    }

    #[test]
    fn v2_strict_tampered_objectives_md_is_err() {
        let fs = FakeArtifactFs::new();
        let p = persist_v2_strict();
        seed_objectives_v2(&fs, &p);
        let md_path = format!("{}/objectives.md", p.as_relative_path());
        fs.seed(&md_path, "# tampered");
        assert!(check_open_acs(&fs, &p).is_err());
    }

    #[test]
    fn v2_strict_validacion_json_without_md_is_err() {
        let fs = FakeArtifactFs::new();
        let p = persist_v2_strict();
        seed_objectives_v2(&fs, &p);
        let dir = p.as_relative_path();
        let fs2 = FakeArtifactFs::new();
        seed_objectives_v2(&fs2, &p);
        seed_validacion_v2(
            &fs,
            &p,
            GlobalVerdictV2::Apto,
            vec![CheckV2 {
                id: "AC-1".into(),
                name: "n".into(),
                outcome: CheckOutcome::Apto,
                evidence: vec![],
            }],
            vec![],
        );
        let json_path = format!("{dir}/validacion.json");
        fs2.seed(&json_path, &fs.read_text(&json_path).unwrap());
        assert!(check_open_acs(&fs2, &p).is_err());
    }

    #[test]
    fn v2_strict_validacion_corrupt_hash_is_err() {
        let fs = FakeArtifactFs::new();
        let p = persist_v2_strict();
        seed_objectives_v2(&fs, &p);
        seed_validacion_v2(
            &fs,
            &p,
            GlobalVerdictV2::Apto,
            vec![CheckV2 {
                id: "AC-1".into(),
                name: "n".into(),
                outcome: CheckOutcome::Apto,
                evidence: vec![],
            }],
            vec![],
        );
        let dir = p.as_relative_path();
        let json_path = format!("{dir}/validacion.json");
        let mut v: serde_json::Value = serde_json::from_str(&fs.read_text(&json_path).unwrap()).unwrap();
        v["integrity"]["state_sha256"] =
            serde_json::json!("sha256:0000000000000000000000000000000000000000000000000000000000000000");
        let mut body = serde_json::to_string_pretty(&v).unwrap();
        body.push('\n');
        fs.seed(&json_path, &body);
        assert!(check_open_acs(&fs, &p).is_err());
    }

    #[test]
    fn v2_strict_no_apto_in_open_without_exemption() {
        let fs = FakeArtifactFs::new();
        let p = persist_v2_strict();
        seed_objectives_v2(&fs, &p);
        seed_validacion_v2(
            &fs,
            &p,
            GlobalVerdictV2::Apto,
            vec![CheckV2 {
                id: "AC-7".into(),
                name: "n".into(),
                outcome: CheckOutcome::NoApto {
                    reason: "x".into(),
                },
                evidence: vec![],
            }],
            vec![],
        );
        let open = check_open_acs(&fs, &p).unwrap();
        assert!(open.contains(&"AC-7".to_string()));
    }

    #[test]
    fn v2_strict_no_apto_exempt_with_global_apto_and_finding() {
        let fs = FakeArtifactFs::new();
        let p = persist_v2_strict();
        seed_objectives_v2(&fs, &p);
        seed_validacion_v2(
            &fs,
            &p,
            GlobalVerdictV2::Apto,
            vec![CheckV2 {
                id: "AC-7".into(),
                name: "n".into(),
                outcome: CheckOutcome::NoApto {
                    reason: "x".into(),
                },
                evidence: vec![],
            }],
            vec!["AC-7".into()],
        );
        let open = check_open_acs(&fs, &p).unwrap();
        assert!(!open.contains(&"AC-7".to_string()));
    }
}
