//! Puertos DI de salida — sin std::fs / std::process en dominio.

mod artifact_fs;
mod git_rev_resolver;

pub use artifact_fs::{ArtifactFsError, ArtifactFsPort};
pub use git_rev_resolver::{GitRevError, GitRevResolverPort};
