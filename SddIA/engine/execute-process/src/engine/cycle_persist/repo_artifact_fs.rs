//! ArtifactFsPort productivo sobre raíz de repositorio (std::fs solo aquí).

use std::path::{Path, PathBuf};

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

    fn abs(&self, relative_path: &str) -> PathBuf {
        let rel = relative_path.trim().trim_start_matches("./");
        self.root.join(rel)
    }
}

impl ArtifactFsPort for RepoArtifactFs {
    fn read_text(&self, relative_path: &str) -> Result<String, ArtifactFsError> {
        let path = self.abs(relative_path);
        std::fs::read_to_string(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ArtifactFsError::NotFound(relative_path.to_string())
            } else {
                ArtifactFsError::Io(format!("{}: {e}", path.display()))
            }
        })
    }

    fn write_text(&self, relative_path: &str, content: &str) -> Result<(), ArtifactFsError> {
        let path = self.abs(relative_path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| ArtifactFsError::Io(e.to_string()))?;
        }
        std::fs::write(&path, content)
            .map_err(|e| ArtifactFsError::Io(format!("{}: {e}", path.display())))
    }

    fn exists(&self, relative_path: &str) -> bool {
        self.abs(relative_path).is_file()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sw_cycle_persist::testing::FakeArtifactFs;

    #[test]
    fn fake_roundtrip_compat() {
        let fs = FakeArtifactFs::new();
        fs.seed("docs/features/x/validacion.md", "ok");
        assert!(fs.exists("docs/features/x/validacion.md"));
        assert_eq!(fs.read_text("docs/features/x/validacion.md").unwrap(), "ok");
    }

    #[test]
    fn repo_fs_read_write() {
        let dir = std::env::temp_dir().join(format!("sddia-repo-fs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fs = RepoArtifactFs::new(&dir);
        fs.write_text("a/b.txt", "hi").unwrap();
        assert_eq!(fs.read_text("a/b.txt").unwrap(), "hi");
        assert!(fs.exists("a/b.txt"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
