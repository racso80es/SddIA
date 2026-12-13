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
        for c in &val.checks {
            if !matches!(
                CheckResult::parse(&c.result),
                CheckResult::Apto | CheckResult::Pass | CheckResult::NotApplicable
            ) {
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
