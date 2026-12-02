//! FakeGitRevResolver — grafo programable.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use crate::git_sha40::GitSha40;
use crate::ports::{GitRevError, GitRevResolverPort};

#[derive(Debug, Default)]
struct Inner {
    /// child → parents
    parents: BTreeMap<String, Vec<String>>,
    trees: BTreeMap<String, String>,
    digests: BTreeMap<(String, String), String>,
}

#[derive(Debug, Default)]
pub struct FakeGitRevResolver {
    inner: Mutex<Inner>,
}

impl FakeGitRevResolver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn link_parent(&self, child: &GitSha40, parent: &GitSha40) {
        let mut g = self.inner.lock().expect("fake git lock");
        g.parents
            .entry(child.as_str().to_string())
            .or_default()
            .push(parent.as_str().to_string());
    }

    pub fn set_tree(&self, commit: &GitSha40, tree: &GitSha40) {
        let mut g = self.inner.lock().expect("fake git lock");
        g.trees
            .insert(commit.as_str().to_string(), tree.as_str().to_string());
    }

    pub fn set_diff_digest(&self, base: &GitSha40, head: &GitSha40, digest: impl Into<String>) {
        let mut g = self.inner.lock().expect("fake git lock");
        g.digests.insert(
            (base.as_str().to_string(), head.as_str().to_string()),
            digest.into(),
        );
    }

    fn ancestors_of(g: &Inner, start: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut stack = vec![start.to_string()];
        while let Some(cur) = stack.pop() {
            if !out.insert(cur.clone()) {
                continue;
            }
            if let Some(ps) = g.parents.get(&cur) {
                stack.extend(ps.iter().cloned());
            }
        }
        out
    }
}

impl GitRevResolverPort for FakeGitRevResolver {
    fn merge_base(&self, a: &GitSha40, b: &GitSha40) -> Result<GitSha40, GitRevError> {
        let g = self.inner.lock().expect("fake git lock");
        let aa = Self::ancestors_of(&g, a.as_str());
        let bb = Self::ancestors_of(&g, b.as_str());
        let mut common: Vec<_> = aa.intersection(&bb).cloned().collect();
        common.sort();
        let sha = common
            .into_iter()
            .next()
            .ok_or_else(|| GitRevError::Graph("no merge-base".into()))?;
        GitSha40::parse(&sha).map_err(|e| GitRevError::Graph(e.to_string()))
    }

    fn is_ancestor(&self, ancestor: &GitSha40, descendant: &GitSha40) -> Result<bool, GitRevError> {
        let g = self.inner.lock().expect("fake git lock");
        Ok(Self::ancestors_of(&g, descendant.as_str()).contains(ancestor.as_str()))
    }

    fn diff_digest(&self, base: &GitSha40, head: &GitSha40) -> Result<String, GitRevError> {
        let g = self.inner.lock().expect("fake git lock");
        g.digests
            .get(&(base.as_str().to_string(), head.as_str().to_string()))
            .cloned()
            .ok_or_else(|| {
                GitRevError::NotFound(format!("digest {}..{}", base.as_str(), head.as_str()))
            })
    }

    fn resolve_tree_sha(&self, commit: &GitSha40) -> Result<GitSha40, GitRevError> {
        let g = self.inner.lock().expect("fake git lock");
        let tree = g
            .trees
            .get(commit.as_str())
            .ok_or_else(|| GitRevError::NotFound(commit.as_str().to_string()))?;
        GitSha40::parse(tree).map_err(|e| GitRevError::Graph(e.to_string()))
    }
}
