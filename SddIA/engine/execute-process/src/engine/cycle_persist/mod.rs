//! Adaptadores L1/L3 para consumir `sw-cycle-persist` (MAN-61 Ola 2A + MAN-62 writers).

mod frontmatter;
mod git_rev_resolver;
mod repo_artifact_fs;
mod resolve;
mod store_adapter;
mod write;

pub use frontmatter::{
    frontmatter_map_from_raw, project_slug_from_persist_repo, read_frontmatter_map,
    read_persist_frontmatter_field, tracker_ref_from_persist_repo,
};
pub use git_rev_resolver::RepoGitRevResolver;
pub use repo_artifact_fs::RepoArtifactFs;
pub use resolve::{
    inspect_repo_epoch, open_acs, persist_kind_roots, read_cycle_validacion, resolve_cycle_persist_ref,
    resolve_from_branch, reseal_cycle_validacion, verify_cycle_diff_seal,
    verify_diff_seal_epoch_aware,
};
pub use store_adapter::SwCyclePersistStoreAdapter;
pub use write::{
    ensure_persist_dir, materialize_objectives, persist_artifact_rel, persist_file_rel,
    persist_file_rel_canonical, write_validacion_canonical,
};

pub use sw_cycle_persist::ops::{
    check_open_acs, read_validacion, reseal_validacion, resolve_persist_ref, verify_diff_seal,
    seal_or_reseal_validacion_v2, ValidacionSealV2, DiffSealVerdict,
};
pub use sw_cycle_persist::clear_sealed_block;
pub use sw_cycle_persist::ops::epoch_gates::*;
pub use sw_cycle_persist::{
    ArtifactFsPort, CheckEntry, CheckResult, CriterionEntry, FakeArtifactFs, FakeGitRevResolver,
    GitRevResolverPort, GitSha40, GitSha40Error, ObjectivesManifest, PersistKind, PersistRef,
    PersistRefError, ValidacionManifest,
};