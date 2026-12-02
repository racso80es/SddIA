//! GitRevResolverPort — grafo Git inyectable (sin process::Command).

use crate::git_sha40::GitSha40;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GitRevError {
    #[error("rev not found: {0}")]
    NotFound(String),
    #[error("graph error: {0}")]
    Graph(String),
}

pub trait GitRevResolverPort: Send + Sync {
    fn merge_base(&self, a: &GitSha40, b: &GitSha40) -> Result<GitSha40, GitRevError>;
    fn is_ancestor(&self, ancestor: &GitSha40, descendant: &GitSha40) -> Result<bool, GitRevError>;
    fn diff_digest(&self, base: &GitSha40, head: &GitSha40) -> Result<String, GitRevError>;
    fn resolve_tree_sha(&self, commit: &GitSha40) -> Result<GitSha40, GitRevError>;
}
