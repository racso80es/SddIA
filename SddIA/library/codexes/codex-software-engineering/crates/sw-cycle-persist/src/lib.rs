//! Dominio codex-software-engineering — persistencia documental de ciclo (MAN-60).

pub mod git_sha40;
pub mod objectives_manifest;
pub mod ops;
pub mod persist_ref;
pub mod ports;
pub mod testing;
pub mod validacion_manifest;

pub use git_sha40::{GitSha40, GitSha40Error};
pub use objectives_manifest::{CriterionEntry, ObjectivesManifest};
pub use persist_ref::{PersistKind, PersistRef, PersistRefError};
pub use ports::{ArtifactFsError, ArtifactFsPort, GitRevError, GitRevResolverPort};
pub use testing::{FakeArtifactFs, FakeGitRevResolver};
pub use validacion_manifest::{CheckEntry, CheckResult, ValidacionManifest};
