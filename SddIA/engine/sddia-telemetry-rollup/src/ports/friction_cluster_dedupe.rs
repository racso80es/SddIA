//! Puerto dedupe clúster fricción (AUT-165) — sin FS en el núcleo.

use crate::types::friction_cluster::FrictionClusterHitDto;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FrictionClusterError {
    #[error("friction cluster dedupe: {0}")]
    Message(String),
}

pub trait FrictionClusterDedupePort: Send + Sync {
    fn already_emitted(&self, dedupe_key: &str) -> Result<bool, FrictionClusterError>;
    fn mark_emitted(
        &self,
        dedupe_key: &str,
        hit: &FrictionClusterHitDto,
    ) -> Result<(), FrictionClusterError>;
}
