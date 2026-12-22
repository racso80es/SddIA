//! Digest SHA-256 con forma canónica `sha256:<hex64>`.

use sha2::{Digest, Sha256};

use crate::jcs::jcs_canonicalize;
use crate::ports::cycle_artifact_store::CycleArtifactStoreError;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Sha256Digest(String);

impl Sha256Digest {
    pub fn of_bytes(bytes: &[u8]) -> Self {
        let digest = Sha256::digest(bytes);
        Self(format!("sha256:{}", hex::encode(digest)))
    }

    pub fn of_jcs(value: &serde_json::Value) -> Result<Self, CycleArtifactStoreError> {
        let canon = jcs_canonicalize(value)?;
        Ok(Self::of_bytes(&canon))
    }

    pub fn parse(raw: &str) -> Result<Self, CycleArtifactStoreError> {
        let prefix = "sha256:";
        if !raw.starts_with(prefix) {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "digest debe empezar por sha256:".into(),
            ));
        }
        let hex_part = &raw[prefix.len()..];
        if hex_part.len() != 64 || !hex_part.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "digest sha256: requiere 64 hex".into(),
            ));
        }
        let lower = hex_part.to_ascii_lowercase();
        Ok(Self(format!("sha256:{lower}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}