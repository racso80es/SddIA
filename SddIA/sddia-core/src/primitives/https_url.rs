use serde::{Deserialize, Serialize};

use crate::ports::cycle_artifact_store::CycleArtifactStoreError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct HttpsUrl(String);

impl HttpsUrl {
    pub fn parse(raw: &str) -> Result<Self, CycleArtifactStoreError> {
        let trimmed = raw.trim();
        if !trimmed.starts_with("https://") {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "solo esquema https".into(),
            ));
        }
        let rest = &trimmed["https://".len()..];
        let host = rest.split('/').next().unwrap_or("");
        if host.is_empty() {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "host https vacío".into(),
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}