//! GitRevResolverPort productivo — grafo Git vía `git` en la raíz del repo.

use std::path::{Path, PathBuf};
use std::process::Command;

use sw_cycle_persist::{GitRevError, GitRevResolverPort, GitSha40};

#[derive(Debug, Clone)]
pub struct RepoGitRevResolver {
    root: PathBuf,
    persist_ref: Option<String>,
}

impl RepoGitRevResolver {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            persist_ref: None,
        }
    }

    /// Digest de sello L1: enlaza `persist_ref` para excluir `validacion.md`.
    pub fn for_persist(root: impl Into<PathBuf>, persist_ref: impl Into<String>) -> Self {
        Self {
            root: root.into(),
            persist_ref: Some(persist_ref.into()),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Misma preferencia remota/local que `diff_seal::merge_base_for_ci`.
    pub fn resolve_merge_base(
        &self,
        target_branch: &str,
        head: &GitSha40,
    ) -> Result<GitSha40, GitRevError> {
        let branch = target_branch.trim();
        let branch = branch.strip_prefix("refs/heads/").unwrap_or(branch);
        let raw = self
            .git_output(&["merge-base", &format!("origin/{branch}"), head.as_str()])
            .or_else(|_| self.git_output(&["merge-base", branch, head.as_str()]))?;
        GitSha40::parse(&raw).map_err(|e| GitRevError::Graph(e.to_string()))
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
        let persist = self.persist_ref.as_deref().ok_or_else(|| {
            GitRevError::Graph(
                "diff_digest requiere persist_ref enlazado (RepoGitRevResolver::for_persist)".into(),
            )
        })?;
        crate::engine::diff_seal::recompute_digest_excluding_validacion(
            &self.root,
            base.as_str(),
            head.as_str(),
            persist,
        )
        .map_err(GitRevError::Graph)
    }

    fn resolve_tree_sha(&self, commit: &GitSha40) -> Result<GitSha40, GitRevError> {
        let raw = self.git_output(&["rev-parse", &format!("{}^{{tree}}", commit.as_str())])?;
        GitSha40::parse(&raw).map_err(|e| GitRevError::Graph(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::diff_seal::recompute_digest_excluding_validacion;
    use std::fs;
    use std::process::Command;
    use sw_cycle_persist::FakeGitRevResolver;

    fn sha(nibble: char) -> GitSha40 {
        GitSha40::parse(&nibble.to_string().repeat(40)).unwrap()
    }

    fn git_ok(repo: &Path, args: &[&str]) {
        let st = Command::new("git")
            .args(args)
            .current_dir(repo)
            .status()
            .expect("git");
        assert!(st.success(), "git {:?} failed", args);
    }

    fn git_out(repo: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(repo)
            .output()
            .expect("git");
        assert!(out.status.success(), "git {:?}", args);
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn init_repo_with_code_change(repo: &Path, persist: &str) -> (GitSha40, GitSha40) {
        git_ok(repo, &["init", "-q"]);
        git_ok(repo, &["config", "user.email", "t@t"]);
        git_ok(repo, &["config", "user.name", "t"]);
        fs::write(repo.join("code.txt"), "v1\n").unwrap();
        git_ok(repo, &["add", "code.txt"]);
        git_ok(repo, &["commit", "-qm", "base"]);
        git_ok(repo, &["branch", "-M", "main"]);
        git_ok(repo, &["checkout", "-qb", "fix/aut325"]);
        fs::create_dir_all(repo.join(persist)).unwrap();
        fs::write(repo.join("code.txt"), "v2\n").unwrap();
        git_ok(repo, &["add", "code.txt"]);
        git_ok(repo, &["commit", "-qm", "code"]);
        let base = GitSha40::parse(&git_out(repo, &["merge-base", "main", "HEAD"])).unwrap();
        let head = GitSha40::parse(&git_out(repo, &["rev-parse", "HEAD"])).unwrap();
        (base, head)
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

    #[test]
    fn aut325_repo_digest_matches_canonical_excluding_validacion() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = "docs/fixes/aut325";
        let (base, head) = init_repo_with_code_change(repo, persist);
        let git = RepoGitRevResolver::for_persist(repo, persist);
        let d0 = git.diff_digest(&base, &head).unwrap();
        let canonical =
            recompute_digest_excluding_validacion(repo, base.as_str(), head.as_str(), persist)
                .unwrap();
        assert_eq!(d0, canonical);
        assert!(d0.starts_with("sha256:"), "digest L1 debe llevar prefijo sha256:");
        fs::write(
            repo.join(persist).join("validacion.md"),
            "---\nglobal: APTO\n---\n\n# v\n",
        )
        .unwrap();
        git_ok(repo, &["add", &format!("{persist}/validacion.md")]);
        git_ok(repo, &["commit", "-qm", "validacion"]);
        let head2 = GitSha40::parse(&git_out(repo, &["rev-parse", "HEAD"])).unwrap();
        let d1 = git.diff_digest(&base, &head2).unwrap();
        assert_eq!(d0, d1, "mutar solo validacion.md no debe cambiar el digest");
    }

    #[test]
    fn aut325_repo_digest_invariant_across_diff_renames_config() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        git_ok(repo, &["init", "-q"]);
        git_ok(repo, &["config", "user.email", "t@t"]);
        git_ok(repo, &["config", "user.name", "t"]);
        fs::write(repo.join("src_foo.rs"), "body\n").unwrap();
        git_ok(repo, &["add", "src_foo.rs"]);
        git_ok(repo, &["commit", "-qm", "base"]);
        git_ok(repo, &["branch", "-M", "main"]);
        git_ok(repo, &["checkout", "-qb", "fix/rename"]);
        fs::create_dir_all(repo.join("src/foo")).unwrap();
        fs::write(repo.join("src/foo/mod.rs"), "body\n").unwrap();
        fs::remove_file(repo.join("src_foo.rs")).unwrap();
        git_ok(repo, &["add", "-A"]);
        git_ok(repo, &["commit", "-qm", "rename-like"]);
        let persist = "docs/fixes/aut325";
        fs::create_dir_all(repo.join(persist)).unwrap();
        let base = GitSha40::parse(&git_out(repo, &["merge-base", "main", "HEAD"])).unwrap();
        let head = GitSha40::parse(&git_out(repo, &["rev-parse", "HEAD"])).unwrap();
        let git = RepoGitRevResolver::for_persist(repo, persist);
        let mut digests = Vec::new();
        for renames in ["false", "true", "copies"] {
            git_ok(repo, &["config", "diff.renames", renames]);
            digests.push(git.diff_digest(&base, &head).unwrap());
        }
        assert_eq!(digests[0], digests[1], "digest debe ignorar diff.renames local (true)");
        assert_eq!(digests[0], digests[2], "digest debe ignorar diff.renames local (copies)");
        assert!(digests[0].starts_with("sha256:"));
    }

    #[test]
    fn aut325_repo_digest_without_persist_fails_closed() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let git = RepoGitRevResolver::new(tmp.path());
        let base = sha('a');
        let head = sha('b');
        let err = git.diff_digest(&base, &head).unwrap_err();
        match err {
            GitRevError::Graph(msg) => {
                assert!(msg.contains("persist_ref"), "{msg}");
            }
            other => panic!("esperado Graph fail-closed, got {other:?}"),
        }
    }
}
