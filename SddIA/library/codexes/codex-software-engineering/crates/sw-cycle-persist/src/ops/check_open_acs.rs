//! check_open_acs — ACs abiertos cruzando objectives + validacion.

use crate::objectives_manifest::ObjectivesManifest;
use crate::ops::read_validacion::read_validacion;
use crate::persist_ref::PersistRef;
use crate::ports::ArtifactFsPort;
use crate::validacion_manifest::CheckResult;

pub fn check_open_acs(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<Vec<String>, String> {
    let mut open = Vec::new();

    let obj_path = format!("{}/objectives.md", persist.as_relative_path());
    if fs.exists(&obj_path) {
        let raw = fs
            .read_text(&obj_path)
            .map_err(|e| format!("objectives: {e}"))?;
        if let Ok(obj) = ObjectivesManifest::from_yaml_or_json(&raw) {
            open.extend(obj.open_ids());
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
                if global_apto && val.non_blocking_findings.iter().any(|id| id == &c.id) {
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
}
