//! verify_diff_seal — coherencia de sello vía GitRevResolverPort.

use crate::git_sha40::GitSha40;
use crate::ops::read_validacion::read_validacion;
use crate::persist_ref::PersistRef;
use crate::ports::{ArtifactFsPort, GitRevResolverPort};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffSealVerdict {
    Coherent,
    DigestMismatch { expected: String, actual: String },
    MissingSeal,
    AncestorViolation,
}

pub fn verify_diff_seal(
    fs: &dyn ArtifactFsPort,
    git: &dyn GitRevResolverPort,
    persist: &PersistRef,
    base: &GitSha40,
    head: &GitSha40,
) -> Result<DiffSealVerdict, String> {
    let manifest = read_validacion(fs, persist)?;
    let Some(expected) = manifest.diff_digest.clone() else {
        return Ok(DiffSealVerdict::MissingSeal);
    };
    if let (Some(vb), Some(vh)) = (&manifest.validated_base_sha, &manifest.validated_head_sha) {
        if vb != base || vh != head {
            // SHA tipados presentes pero distintos del par solicitado → mismatch de sello.
            let actual = git.diff_digest(base, head).map_err(|e| e.to_string())?;
            return Ok(DiffSealVerdict::DigestMismatch { expected, actual });
        }
    }
    if !git
        .is_ancestor(base, head)
        .map_err(|e| e.to_string())?
        && base != head
    {
        return Ok(DiffSealVerdict::AncestorViolation);
    }
    let actual = git.diff_digest(base, head).map_err(|e| e.to_string())?;
    if actual == expected {
        Ok(DiffSealVerdict::Coherent)
    } else {
        Ok(DiffSealVerdict::DigestMismatch { expected, actual })
    }
}
