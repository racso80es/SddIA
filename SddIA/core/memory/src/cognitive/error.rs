//! Errores tipados del puerto CognitiveMemory.

use thiserror::Error;

/// Semilla de fallo DI por MAJOR mismatch.
pub const F_DI_CONTRACT_VERSION_MISMATCH: &str = "F-DI-CONTRACT-VERSION-MISMATCH";

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CognitiveMemoryError {
    #[error("contract version mismatch: {message} ({seed})")]
    ContractVersionMismatch { message: String, seed: String },

    #[error("not found: {0}")]
    NotFound(String),

    #[error("already exists: {id}")]
    AlreadyExists { id: String },

    #[error("invalid request: {0}")]
    InvalidRequest(String),

    #[error("budget exceeded: {0}")]
    BudgetExceeded(String),

    #[error("storage error: {0}")]
    Storage(String),

    #[error("injected fault: {0}")]
    InjectedFault(String),
}

impl CognitiveMemoryError {
    pub fn version_mismatch(message: impl Into<String>) -> Self {
        Self::ContractVersionMismatch {
            message: message.into(),
            seed: F_DI_CONTRACT_VERSION_MISMATCH.to_string(),
        }
    }
}