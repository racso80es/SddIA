//! Dominio codex-software-engineering — persistencia documental de ciclo (MAN-60).

pub mod atomic_write;
pub mod domain_computer;
pub mod dto_v2;
pub mod epoch;
pub mod fs_dual_store;
pub mod git_sha40;
pub mod objectives_manifest;
pub mod ops;
pub mod persist_ref;
pub mod ports;
pub mod schema_emit;
pub mod slots;
pub mod testing;
pub mod validacion_manifest;

pub use atomic_write::write_bytes_atomic;
pub use git_sha40::{GitSha40, GitSha40Error};
pub use objectives_manifest::{CriterionEntry, ObjectivesManifest};
pub use persist_ref::{PersistKind, PersistRef, PersistRefError};
pub use ports::{ArtifactFsError, ArtifactFsPort, GitRevError, GitRevResolverPort};
pub use testing::{FakeArtifactFs, FakeGitRevResolver};
pub use validacion_manifest::{CheckEntry, CheckResult, ValidacionManifest};
pub use fs_dual_store::{clear_sealed_block, FsDualArtifactStore};
pub use schema_emit::{
    emit_execution_schema, emit_objectives_schema, emit_plan_schema, emit_validacion_schema,
};
