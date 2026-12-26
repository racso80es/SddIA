pub mod cognitive;
pub mod embedding;
pub mod error;
pub mod models;
pub mod ports;
pub mod services;

pub const EMBEDDING_DIM: usize = 384;

pub use embedding::{
    embedding_contract_suite, EmbeddingDescriptor, EmbeddingError, EmbeddingPort,
    EMBEDDING_PROVIDER_LOCAL_HASHING,
};
pub use error::MemoryStoreError;
pub use services::inference_binding::{EMBEDDING_MODEL, EMBEDDING_NORM, LocalHashingEmbedder};

pub trait EmbeddingGenerator {
    type Error;
    fn generate_embedding(&self, text: &str) -> Result<Vec<f32>, Self::Error>;
}
