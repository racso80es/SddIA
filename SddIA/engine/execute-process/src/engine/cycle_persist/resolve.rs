//! Helpers de resolución PersistRef / manifiestos tipados (sin literales de prefijo docs).

use super::{
    inspect_gate_epoch, verify_diff_seal_v2_strict, GateEpochSnapshot, RepoArtifactFs,
    RepoGitRevResolver, V2SlotError,
};
use crate::engine::diff_seal;
use std::path::Path;
use sw_cycle_persist::ops::{
    check_open_acs, read_validacion, reseal_validacion, resolve_persist_ref, verify_diff_seal,
    DiffSealVerdict,
};
use sw_cycle_persist::{
    ArtifactFsPort, GitRevResolverPort, GitSha40, PersistKind, PersistRef, PersistRefError,
    ValidacionManifest,
};

/// Raíces canónicas de ciclo derivadas de `PersistKind` (única fuente; no hardcode en callers).
pub fn persist_kind_roots() -> [&'static str; 3] {
    [
        PersistKind::Feature.canonical_root(),
        PersistKind::Fix.canonical_root(),
        PersistKind::Refactor.canonical_root(),
    ]
}

pub fn resolve_cycle_persist_ref(
    kind_or_path: Option<&str>,
    slug: Option<&str>,
) -> Result<PersistRef, PersistRefError> {
    resolve_persist_ref(kind_or_path, slug)
}

/// Prefijo de rama (`feat/` / `fix/` / `refactor/` / …) → PersistRef canónico.
pub fn resolve_from_branch(branch: &str, slug: &str) -> Result<PersistRef, PersistRefError> {
    let b = branch.trim();
    let process = if b.starts_with("feat/") || b.starts_with("feature/") {
        "feature"
    } else if b.starts_with("fix/")
        || b.starts_with("bugfix/")
        || b.starts_with("bug-fix/")
        || b.starts_with("hotfix/")
    {
        "bug-fix"
    } else if b.starts_with("refactor/") {
        "refactorization"
    } else {
        return Err(PersistRefError::UnknownKind(b.to_string()));
    };
    resolve_persist_ref(Some(process), Some(slug))
}

pub fn read_cycle_validacion(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<ValidacionManifest, String> {
    read_validacion(fs, persist)
}

pub fn verify_cycle_diff_seal(
    fs: &dyn ArtifactFsPort,
    git: &dyn GitRevResolverPort,
    persist: &PersistRef,
    base: &GitSha40,
    head: &GitSha40,
) -> Result<DiffSealVerdict, String> {
    verify_diff_seal(fs, git, persist, base, head)
}

pub fn inspect_repo_epoch(repo: &Path, raw: &str) -> Result<GateEpochSnapshot, V2SlotError> {
    let rel = diff_seal::normalize_persist_ref_relative(repo, raw);
    match PersistRef::parse_existing(rel.trim_end_matches('/')) {
        Ok(pref) => inspect_gate_epoch(&RepoArtifactFs::new(repo), &pref),
        Err(_) => Ok(GateEpochSnapshot::V1ReadOnly),
    }
}

pub fn verify_diff_seal_epoch_aware(
    repo: &Path,
    persist_ref: &str,
    head_sha: &str,
    target_branch: &str,
) -> Result<(), String> {
    let legacy = || diff_seal::verify_diff_seal_ppr_gate(repo, persist_ref, head_sha, target_branch);
    let rel = diff_seal::normalize_persist_ref_relative(repo, persist_ref);
    let Ok(pref) = PersistRef::parse_existing(rel.trim_end_matches('/')) else {
        return legacy();
    };
    let fs = RepoArtifactFs::new(repo);
    let epoch = inspect_gate_epoch(&fs, &pref)
        .map_err(|e| format!("{}: {e}", e.friction_id("diff_seal")))?;
    let GateEpochSnapshot::V2Strict(snap) = epoch else {
        return legacy();
    };
    let git = RepoGitRevResolver::for_persist(repo, pref.as_relative_path());
    let head = GitSha40::parse(head_sha).map_err(|e| format!("diff_seal_v2_git_error: {e}"))?;
    let base = git.resolve_merge_base(target_branch, &head)
        .map_err(|e| format!("diff_seal_v2_git_error: {e}"))?;
    verify_diff_seal_v2_strict(&fs, &git, &pref, &snap, &base, &head)
        .map_err(|e| format!("{}: {e:?}", e.friction_id()))
}

pub fn reseal_cycle_validacion(
    fs: &dyn ArtifactFsPort,
    git: &dyn GitRevResolverPort,
    persist: &PersistRef,
    base: &GitSha40,
    head: &GitSha40,
) -> Result<ValidacionManifest, String> {
    reseal_validacion(fs, git, persist, base, head)
}

pub fn open_acs(fs: &dyn ArtifactFsPort, persist: &PersistRef) -> Result<Vec<String>, String> {
    check_open_acs(fs, persist)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sw_cycle_persist::{FakeArtifactFs, FakeGitRevResolver};

    #[test]
    fn roots_come_from_persist_kind() {
        let roots = persist_kind_roots();
        assert_eq!(roots.len(), 3);
        assert!(roots.contains(&PersistKind::Refactor.canonical_root()));
    }

    #[test]
    fn resolve_branch_refactor() {
        let r = resolve_from_branch("refactor/man-61-x", "man-61-x").unwrap();
        assert_eq!(r.as_relative_path(), PersistRef::canonical(PersistKind::Refactor, "man-61-x").unwrap().as_relative_path());
    }

    #[test]
    fn open_acs_via_fake() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "t1").unwrap();
        fs.seed(
            &format!("{}/validacion.md", persist.as_relative_path()),
            "---\nchecks:\n  AC-1: OPEN\n---\n",
        );
        let open = open_acs(&fs, &persist).unwrap();
        assert_eq!(open, vec!["AC-1".to_string()]);
        let _ = FakeGitRevResolver::new();
    }
}
