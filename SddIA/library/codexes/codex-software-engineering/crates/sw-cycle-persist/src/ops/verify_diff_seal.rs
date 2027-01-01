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
        if vb != base {
            let actual = git.diff_digest(base, head).map_err(|e| e.to_string())?;
            return Ok(DiffSealVerdict::DigestMismatch { expected, actual });
        }
        if vh != head {
            let ancestor_ok = git
                .is_ancestor(vh, head)
                .map_err(|e| e.to_string())?;
            if !ancestor_ok {
                return Ok(DiffSealVerdict::AncestorViolation);
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::write_pair;
    use crate::{FakeArtifactFs, FakeGitRevResolver, PersistKind, PersistRef};
    use serde_json::json;

    fn persist() -> PersistRef {
        PersistRef::canonical(PersistKind::Fix, "aut-381-vh").unwrap()
    }

    fn sha(c: char) -> GitSha40 {
        GitSha40::parse(&c.to_string().repeat(40)).unwrap()
    }

    fn seed_v2_validacion(fs: &FakeArtifactFs, payload: serde_json::Value) {
        write_pair(
            fs,
            persist().as_relative_path(),
            "objectives",
            json!({
                "feature_name": "aut-381-vh",
                "process": "bug-fix",
                "criteria": [{"id": "AC-1", "name": "uno", "status": "closed"}]
            }),
            "# obj\n",
            "test",
            "381",
        )
        .unwrap();
        write_pair(
            fs,
            persist().as_relative_path(),
            "validacion",
            payload,
            "---\nglobal: APTO\n---\n",
            "test",
            "381",
        )
        .unwrap();
    }

    #[test]
    fn aut381_vh_ancestor_of_head_with_matching_digest_is_coherent() {
        let fs = FakeArtifactFs::new();
        let git = FakeGitRevResolver::new();
        let (base, anchor, tip) = (sha('a'), sha('b'), sha('c'));
        git.link_parent(&anchor, &base);
        git.link_parent(&tip, &anchor);
        git.set_diff_digest(&base, &tip, "digest-ok");
        seed_v2_validacion(
            &fs,
            json!({
                "feature_name": "aut-381-vh",
                "branch": "fix/aut-381",
                "global": "apto",
                "checks": [],
                "git_changes": [],
                "pbi_archived": false,
                "non_blocking_findings": [],
                "diff_digest": "digest-ok",
                "validated_base_sha": base.as_str(),
                "validated_head_sha": anchor.as_str(),
            }),
        );
        let verdict =
            verify_diff_seal(&fs, &git, &persist(), &base, &tip).expect("verify");
        assert_eq!(verdict, DiffSealVerdict::Coherent);
    }

    #[test]
    fn aut381_vh_not_ancestor_is_fail_closed_even_if_digest_matches() {
        let fs = FakeArtifactFs::new();
        let git = FakeGitRevResolver::new();
        let (base, forged, tip) = (sha('a'), sha('f'), sha('c'));
        git.link_parent(&tip, &base);
        git.set_diff_digest(&base, &tip, "digest-ok");
        seed_v2_validacion(
            &fs,
            json!({
                "feature_name": "aut-381-vh",
                "branch": "fix/aut-381",
                "global": "apto",
                "checks": [],
                "git_changes": [],
                "pbi_archived": false,
                "non_blocking_findings": [],
                "diff_digest": "digest-ok",
                "validated_base_sha": base.as_str(),
                "validated_head_sha": forged.as_str(),
            }),
        );
        let verdict =
            verify_diff_seal(&fs, &git, &persist(), &base, &tip).expect("verify");
        assert_eq!(verdict, DiffSealVerdict::AncestorViolation);
    }
}
