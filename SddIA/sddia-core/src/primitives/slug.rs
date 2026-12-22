use serde::{Deserialize, Serialize};

use crate::ports::cycle_artifact_store::CycleArtifactStoreError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Slug(String);

impl Slug {
    pub fn parse(raw: &str) -> Result<Self, CycleArtifactStoreError> {
        if raw.is_empty() || raw.len() > 64 {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "slug longitud 1..64".into(),
            ));
        }
        let ok = raw
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !raw.starts_with('-')
            && !raw.ends_with('-')
            && !raw.contains("--");
        if !ok {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "slug kebab-case inválido".into(),
            ));
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}