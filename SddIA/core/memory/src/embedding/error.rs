//! Errores tipados del puerto de embeddings.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EmbeddingError {
    #[error("model mismatch: expected {expected}, actual {actual}")]
    ModelMismatch { expected: String, actual: String },
    #[error("dimension mismatch: expected {expected}, actual {actual}")]
    DimensionMismatch { expected: usize, actual: usize },
    #[error("empty input")]
    EmptyInput,
    #[error("provider unavailable: {provider}: {reason}")]
    ProviderUnavailable { provider: String, reason: String },
    #[error("invalid response: {reason}")]
    InvalidResponse { reason: String },
}