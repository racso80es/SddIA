use serde::{Deserialize, Serialize};

use crate::ports::cycle_artifact_store::CycleArtifactStoreError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ArtifactKind {
    pub id: String,
    pub paired: bool,
}

impl ArtifactKind {
    pub fn parse(id: impl Into<String>, paired: bool) -> Result<Self, CycleArtifactStoreError> {
        let id = id.into();
        if id.is_empty() || id.contains('/') || id.contains("..") {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "kind.id inválido".into(),
            ));
        }
        Ok(Self { id, paired })
    }
}