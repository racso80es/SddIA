//! Censo de época v1 RO / v2 estricto / mixed (D-EPOCH).

use crate::persist_ref::PersistRef;
use crate::ports::ArtifactFsPort;
use crate::slots::PAIRED_SLOTS;
use sddia_core::ports::cycle_artifact_store::CycleArtifactStoreError;

const SCHEMA_V2: &str = "2.0.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpedienteEpoch {
    V1ReadOnly,
    V2Strict,
}

pub fn detect_epoch(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<ExpedienteEpoch, CycleArtifactStoreError> {
    let dir = persist
        .as_rel_repo_path()
        .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
    if census_is_mixed(fs, dir.as_str())? {
        return Err(CycleArtifactStoreError::MixedSchemaVersion(
            dir.as_str().to_string(),
        ));
    }
    if any_slot_json(fs, dir.as_str())? {
        Ok(ExpedienteEpoch::V2Strict)
    } else {
        Ok(ExpedienteEpoch::V1ReadOnly)
    }
}

pub fn census_is_mixed(fs: &dyn ArtifactFsPort, directory: &str) -> Result<bool, CycleArtifactStoreError> {
    let mut any_json = false;
    let mut orphan_md = false;
    for slot in PAIRED_SLOTS {
        let json = format!("{directory}/{slot}.json");
        let md = format!("{directory}/{slot}.md");
        let has_j = fs.exists(&json);
        let has_m = fs.exists(&md);
        if has_j {
            any_json = true;
            let raw = fs
                .read_text(&json)
                .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
            let v: serde_json::Value = serde_json::from_str(&raw)
                .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))?;
            let ver = v
                .get("schema_version")
                .and_then(|x| x.as_str())
                .unwrap_or("");
            if ver != SCHEMA_V2 {
                return Ok(true);
            }
        }
        if has_m && !has_j {
            orphan_md = true;
        }
    }
    Ok(any_json && orphan_md)
}

fn any_slot_json(fs: &dyn ArtifactFsPort, directory: &str) -> Result<bool, CycleArtifactStoreError> {
    Ok(PAIRED_SLOTS
        .iter()
        .any(|slot| fs.exists(&format!("{directory}/{slot}.json"))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persist_ref::{PersistKind, PersistRef};
    use crate::testing::FakeArtifactFs;

    #[test]
    fn v1_when_only_md() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "feat-x").unwrap();
        let dir = persist.as_relative_path();
        fs.seed(&format!("{dir}/objectives.md"), "---\n");
        assert_eq!(
            detect_epoch(&fs, &persist).unwrap(),
            ExpedienteEpoch::V1ReadOnly
        );
    }

    #[test]
    fn mixed_when_json_plus_orphan_md_slot() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "feat-mix").unwrap();
        let dir = persist.as_relative_path();
        fs.seed(
            &format!("{dir}/objectives.json"),
            r#"{"schema_version":"2.0.0","identity":{"artifact_id":"a","kind":{"id":"objectives","paired":true}},"producer":{"agent":"t","execution_id":"e"},"payload":{"feature_name":"f","process":"feature","criteria":[{"id":"c","name":"n","status":"open"}]},"derived":{"criterion_count":1,"open_ids":["c"]},"integrity":{"state_sha256":"sha256:0000000000000000000000000000000000000000000000000000000000000000","narrative_sha256":"sha256:0000000000000000000000000000000000000000000000000000000000000000"}}"#,
        );
        fs.seed(&format!("{dir}/plan.md"), "solo md sin json");
        assert!(detect_epoch(&fs, &persist).is_err());
    }

    #[test]
    fn v1_alias_refactor_only_md() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::parse_existing("docs/refactor/legacy-alias").unwrap();
        fs.seed("docs/refactor/legacy-alias/objectives.md", "# v1");
        assert_eq!(
            detect_epoch(&fs, &persist).unwrap(),
            ExpedienteEpoch::V1ReadOnly
        );
    }
}
