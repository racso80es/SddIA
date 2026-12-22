use serde::{Deserialize, Serialize};

use crate::ports::cycle_artifact_store::CycleArtifactStoreError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Rfc3339Timestamp(String);

impl Rfc3339Timestamp {
    pub fn parse(raw: &str) -> Result<Self, CycleArtifactStoreError> {
        let trimmed = raw.trim();
        if trimmed.len() < 20 || !trimmed.contains('T') {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "timestamp RFC3339 inválido".into(),
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Rfc3339Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}