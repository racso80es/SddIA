use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DigestError {
    #[error("digest: {0}")]
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigestContext {
    pub execution_id: String,
    pub process_name: String,
    /// Path lógico opaco; I/O solo en adapters.
    pub workspace_ref: String,
    pub phase: String,
}

/// Puerto de salida — digest determinista del estado de workspace (AUT-159).
pub trait StateDigestPort: Send + Sync {
    fn workspace_state_digest(&self, ctx: &DigestContext) -> Result<String, DigestError>;
}
