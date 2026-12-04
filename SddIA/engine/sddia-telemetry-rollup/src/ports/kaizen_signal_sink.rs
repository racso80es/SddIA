use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct KaizenRollupSignalDto {
    pub kind: String,
    pub payload: Value,
}

#[derive(Debug, Error)]
pub enum KaizenSignalError {
    #[error("kaizen signal: {0}")]
    Message(String),
}

/// Contrato reservado Ola 3 — Ola 2 inyecta pero no emite en caminos felices.
pub trait KaizenSignalSinkPort: Send + Sync {
    fn emit_signal(&self, signal: &KaizenRollupSignalDto) -> Result<(), KaizenSignalError>;
}
