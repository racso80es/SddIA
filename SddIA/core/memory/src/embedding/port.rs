//! Puerto object-safe de embeddings.

use super::descriptor::EmbeddingDescriptor;
use super::error::EmbeddingError;

pub trait EmbeddingPort: Send + Sync {
    fn embed_text(&self, text: &str) -> Result<Vec<f32>, EmbeddingError>;

    fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbeddingError> {
        if texts.is_empty() {
            return Ok(vec![]);
        }
        texts.iter().map(|t| self.embed_text(t)).collect()
    }

    fn descriptor(&self) -> EmbeddingDescriptor;
}