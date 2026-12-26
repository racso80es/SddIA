//! Descriptor de proveedor de embeddings (DOMAIN_BLIND).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddingDescriptor {
    pub provider: String,
    pub model: String,
    pub dim: usize,
    pub norm: String,
}

impl EmbeddingDescriptor {
    pub fn validate_shape(&self) -> bool {
        self.dim > 0
            && !self.provider.is_empty()
            && !self.model.is_empty()
            && !self.norm.is_empty()
    }
}