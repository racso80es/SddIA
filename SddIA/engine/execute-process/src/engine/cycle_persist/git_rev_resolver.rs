//! GitRevResolverPort productivo — grafo Git vía `git` en la raíz del repo.

use std::path::{Path, PathBuf};
use std::process::Command;

use sw_cycle_persist::{GitRevError, GitRevResolverPort, GitSha40};

#[derive(Debug, Clone)]
pub struct RepoGitRevResolver {
    root: PathBuf,
}

impl RepoGitRevResolver {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn git_output(&self, args: &[&str]) -> Result<String, GitRevError> {
        let out = Command::new("git")
            .args(args)
            .current_dir(&self.root)
            .output()
            .map_err(|e| GitRevError::Graph(format!("git spawn: {e}")))?;
        if !out.status.success() {
            return Err(GitRevError::Graph(format!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
}

impl GitRevResolverPort for RepoGitRevResolver {
    fn merge_base(&self, a: &GitSha40, b: &GitSha40) -> Result<GitSha40, GitRevError> {
        let raw = self.git_output(&["merge-base", a.as_str(), b.as_str()])?;
        GitSha40::parse(&raw).map_err(|e| GitRevError::Graph(e.to_string()))
    }

    fn is_ancestor(&self, ancestor: &GitSha40, descendant: &GitSha40) -> Result<bool, GitRevError> {
        let out = Command::new("git")
            .args([
                "merge-base",
                "--is-ancestor",
                ancestor.as_str(),
                descendant.as_str(),
            ])
            .current_dir(&self.root)
            .output()
            .map_err(|e| GitRevError::Graph(format!("git spawn: {e}")))?;
        Ok(out.status.success())
    }

    fn diff_digest(&self, base: &GitSha40, head: &GitSha40) -> Result<String, GitRevError> {
        // Digest estable: hash del patch unificado (paridad con sellos existentes vía sha256 externo
        // cuando el caller excluye validacion; aquí digest tipado del rango completo).
        let patch = self.git_output(&[
            "diff",
            "--binary",
            base.as_str(),
            head.as_str(),
        ])?;
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(patch.as_bytes());
        Ok(hex::encode(h.finalize()))
    }

    fn resolve_tree_sha(&self, commit: &GitSha40) -> Result<GitSha40, GitRevError> {
        let raw = self.git_output(&["rev-parse", &format!("{}^{{tree}}", commit.as_str())])?;
        GitSha40::parse(&raw).map_err(|e| GitRevError::Graph(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sw_cycle_persist::FakeGitRevResolver;

    fn sha(nibble: char) -> GitSha40 {
        GitSha40::parse(&nibble.to_string().repeat(40)).unwrap()
    }

    #[test]
    fn fake_git_digest_and_ancestor() {
        let git = FakeGitRevResolver::new();
        let base = sha('a');
        let head = sha('b');
        git.link_parent(&head, &base);
        git.set_diff_digest(&base, &head, "d1");
        assert!(git.is_ancestor(&base, &head).unwrap());
        assert_eq!(git.diff_digest(&base, &head).unwrap(), "d1");
    }
}
