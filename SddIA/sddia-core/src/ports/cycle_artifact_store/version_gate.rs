use semver::{Version, VersionReq};

use super::error::CycleArtifactStoreError;

pub fn version_gate(
    required_range: &str,
    implementor_version: &str,
) -> Result<(), CycleArtifactStoreError> {
    let req = VersionReq::parse(required_range).map_err(|e| {
        CycleArtifactStoreError::InvalidRequest(format!("invalid required_range '{required_range}': {e}"))
    })?;
    let ver = Version::parse(implementor_version).map_err(|e| {
        CycleArtifactStoreError::InvalidRequest(format!(
            "invalid implementor_version '{implementor_version}': {e}"
        ))
    })?;
    if req.matches(&ver) {
        Ok(())
    } else {
        Err(CycleArtifactStoreError::InvalidRequest(format!(
            "implementor {implementor_version} does not satisfy {required_range}"
        )))
    }
}