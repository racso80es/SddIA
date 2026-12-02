//! ArtifactFsPort — I/O textual relativo inyectable.

use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ArtifactFsError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("io error: {0}")]
    Io(String),
}

pub trait ArtifactFsPort: Send + Sync {
    fn read_text(&self, relative_path: &str) -> Result<String, ArtifactFsError>;
    fn write_text(&self, relative_path: &str, content: &str) -> Result<(), ArtifactFsError>;
    fn exists(&self, relative_path: &str) -> bool;
}
