//! ArtifactFsPort productivo sobre raíz de repositorio (std::fs solo aquí).

use std::path::{Path, PathBuf};

use sddia_core::primitives::RelRepoPath;
use sw_cycle_persist::{ArtifactFsError, ArtifactFsPort};

#[derive(Debug, Clone)]
pub struct RepoArtifactFs {
    root: PathBuf,
}

impl RepoArtifactFs {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn abs(&self, relative_path: &str) -> Result<PathBuf, ArtifactFsError> {
        let trimmed = relative_path.trim().trim_start_matches("./");
        let rel = RelRepoPath::parse(trimmed)
            .map_err(|e| ArtifactFsError::Io(e.to_string()))?;
        Ok(self.root.join(rel.as_str()))
    }
}

impl ArtifactFsPort for RepoArtifactFs {
    fn read_text(&self, relative_path: &str) -> Result<String, ArtifactFsError> {
        let path = self.abs(relative_path)?;
        std::fs::read_to_string(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ArtifactFsError::NotFound(relative_path.to_string())
            } else {
                ArtifactFsError::Io(format!("{}: {e}", path.display()))
            }
        })
    }

    fn write_text(&self, relative_path: &str, content: &str) -> Result<(), ArtifactFsError> {
        let path = self.abs(relative_path)?;
        sw_cycle_persist::write_bytes_atomic(&path, content.as_bytes())
            .map_err(|e| ArtifactFsError::Io(e.to_string()))
    }

    fn exists(&self, relative_path: &str) -> bool {
        self.abs(relative_path)
            .ok()
            .map(|p| p.is_file())
            .unwrap_or(false)
    }
}
