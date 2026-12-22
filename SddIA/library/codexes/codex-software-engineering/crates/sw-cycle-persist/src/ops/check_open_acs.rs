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
fn finding_covers_check_id(finding: &str, check_id: &str) -> bool {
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
        return Ok(Vec::new());
    }
    let loc = locator_for(persist.as_relative_path(), "objectives").map_err(|e| e.to_string())?;
    let store = FsDualArtifactStore::new(fs);
    let computer = SeDomainComputer::for_kind("objectives").map_err(|e| e.to_string())?;
    let read = store
        .read(
            DualReadRequest {
                locator: loc,
                mode: ReadMode::StateOnly,
            },
            &computer,
        )
        .map_err(|e| e.to_string())?;
    let env = match read.envelope {
        Some(e) => e,
        None => return Ok(Vec::new()),
    };
    let payload: ObjectivesPayloadV2 =
        serde_json::from_value(env.payload).map_err(|e| format!("objectives v2: {e}"))?;
    Ok(payload
        .criteria
        .iter()
        .filter(|c| c.status == CriterionStatusV2::Open)
        .map(|c| c.id.clone())
        .collect())
}

pub fn check_open_acs(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<Vec<String>, String> {
    let mut open = Vec::new();
    let epoch = detect_epoch(fs, persist).map_err(|e| e.to_string())?;
    match epoch {
        ExpedienteEpoch::V2Strict => open.extend(open_from_objectives_v2(fs, persist)?),
        ExpedienteEpoch::V1ReadOnly => {
            let obj_path = format!("{}/objectives.md", persist.as_relative_path());
            if fs.exists(&obj_path) {
                let raw = fs
                    .read_text(&obj_path)
                    .map_err(|e| format!("objectives: {e}"))?;
                if let Ok(obj) = ObjectivesManifest::from_yaml_or_json(&raw) {
                    open.extend(obj.open_ids());
                }
            }
        }
    }

    if let Ok(val) = read_validacion(fs, persist) {
        let global_apto = val
            .global
            .as_deref()
            .map(|g| g.trim().eq_ignore_ascii_case("APTO"))
            .unwrap_or(false);
        for c in &val.checks {
            if !matches!(
                CheckResult::parse(&c.result),
                CheckResult::Apto | CheckResult::Pass | CheckResult::NotApplicable
            ) {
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

    open.sort();
    open.dedup();
    Ok(open)
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
