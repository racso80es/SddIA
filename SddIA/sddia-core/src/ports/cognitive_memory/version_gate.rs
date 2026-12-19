//! Gate SemVer vía dependencia `semver` ya declarada en `sddia-core` (sin nuevas crates).

use semver::{Version, VersionReq};

use super::error::CognitiveMemoryError;
use super::error::F_DI_CONTRACT_VERSION_MISMATCH;

pub fn version_gate(
    required_range: &str,
    implementor_version: &str,
) -> Result<(), CognitiveMemoryError> {
    let req = VersionReq::parse(required_range).map_err(|e| {
        CognitiveMemoryError::InvalidRequest(format!("invalid required_range '{required_range}': {e}"))
    })?;
    let ver = Version::parse(implementor_version).map_err(|e| {
        CognitiveMemoryError::InvalidRequest(format!(
            "invalid implementor_version '{implementor_version}': {e}"
        ))
    })?;

    if req.matches(&ver) {
        Ok(())
    } else {
        Err(CognitiveMemoryError::ContractVersionMismatch {
            message: format!(
                "implementor {implementor_version} does not satisfy {required_range}"
            ),
            seed: F_DI_CONTRACT_VERSION_MISMATCH.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::cognitive_memory::error::CognitiveMemoryError;

    #[test]
    fn accepts_under_caret_1() {
        assert!(version_gate("^1.0.0", "1.0.0").is_ok());
        assert!(version_gate("^1.0.0", "1.0.1").is_ok());
    }

    #[test]
    fn rejects_major_mismatch() {
        match version_gate("^1.0.0", "2.0.0").unwrap_err() {
            CognitiveMemoryError::ContractVersionMismatch { .. } => {}
            other => panic!("expected mismatch, got {other:?}"),
        }
    }
}