//! Adapter Core — hash determinista del workspace (AUT-159). Sin acoplar Git.

use sha2::{Digest, Sha256};
use sddia_process_guard::ports::state_digest::{DigestContext, DigestError, StateDigestPort};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub struct WorkspaceHashDigestAdapter {
    workspace_dir: PathBuf,
}

impl WorkspaceHashDigestAdapter {
    pub fn new(workspace_dir: PathBuf) -> Self {
        Self { workspace_dir }
    }

    fn hash_tree(root: &Path) -> Result<String, DigestError> {
        let mut entries: Vec<(String, String)> = Vec::new();
        collect_files(root, root, &mut entries, 0)?;
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        let mut hasher = Sha256::new();
        for (rel, file_hash) in entries {
            hasher.update(rel.as_bytes());
            hasher.update([0u8]);
            hasher.update(file_hash.as_bytes());
            hasher.update([0u8]);
        }
        Ok(hex::encode(hasher.finalize()))
    }
}

fn collect_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(String, String)>,
    depth: usize,
) -> Result<(), DigestError> {
    if depth > 6 {
        return Ok(());
    }
    let read = fs::read_dir(dir).map_err(|e| DigestError::Failed(e.to_string()))?;
    for ent in read {
        let ent = ent.map_err(|e| DigestError::Failed(e.to_string()))?;
        let path = ent.path();
        let name = ent.file_name().to_string_lossy().into_owned();
        if name == "." || name == ".." {
            continue;
        }
        if path.is_dir() {
            collect_files(root, &path, out, depth + 1)?;
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        let mut f = fs::File::open(&path).map_err(|e| DigestError::Failed(e.to_string()))?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = f
                .read(&mut buf)
                .map_err(|e| DigestError::Failed(e.to_string()))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        out.push((rel, hex::encode(hasher.finalize())));
    }
    Ok(())
}

impl StateDigestPort for WorkspaceHashDigestAdapter {
    fn workspace_state_digest(&self, _ctx: &DigestContext) -> Result<String, DigestError> {
        if !self.workspace_dir.is_dir() {
            return Ok(hex::encode(Sha256::digest(b"missing-workspace")));
        }
        Self::hash_tree(&self.workspace_dir)
    }
}

/// Adapter opcional codex SE: digest inyectado (p. ej. git_tree_sha). No vive en decisión Core.
pub struct GitTreeDigestAdapter {
    tree_sha: String,
}

impl GitTreeDigestAdapter {
    pub fn new(tree_sha: impl Into<String>) -> Self {
        Self {
            tree_sha: tree_sha.into(),
        }
    }
}

impl StateDigestPort for GitTreeDigestAdapter {
    fn workspace_state_digest(&self, _ctx: &DigestContext) -> Result<String, DigestError> {
        Ok(self.tree_sha.clone())
    }
}
