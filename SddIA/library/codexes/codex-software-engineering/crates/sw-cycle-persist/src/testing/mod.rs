//! Dobles in-memory para suite DI (< 1 ms/test).

mod fake_artifact_fs;
mod fake_git_rev_resolver;

pub use fake_artifact_fs::FakeArtifactFs;
pub use fake_git_rev_resolver::FakeGitRevResolver;
