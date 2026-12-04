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

/// Contrato Ola 3 — emit_signal en evaluate_friction_clusters; Ola 2 no emite en ítem/ventana.
pub trait KaizenSignalSinkPort: Send + Sync {
    fn emit_signal(&self, signal: &KaizenRollupSignalDto) -> Result<(), KaizenSignalError>;
}
