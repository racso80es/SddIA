//! reseal_validacion — escribe ValidacionManifest canónico (checks secuencia).

use crate::git_sha40::GitSha40;
use crate::ops::read_validacion::read_validacion;
use crate::persist_ref::PersistRef;
use crate::ports::{ArtifactFsPort, GitRevResolverPort};
use crate::validacion_manifest::ValidacionManifest;

pub fn reseal_validacion(
    fs: &dyn ArtifactFsPort,
    git: &dyn GitRevResolverPort,
    persist: &PersistRef,
    base: &GitSha40,
    head: &GitSha40,
) -> Result<ValidacionManifest, String> {
    let mut manifest = match read_validacion(fs, persist) {
        Ok(m) => m,
        Err(_) => ValidacionManifest {
            checks: Vec::new(),
            validated_base_sha: None,
            validated_head_sha: None,
            validated_tree_sha: None,
            diff_digest: None,
            global: None,
            non_blocking_findings: Vec::new(),
        },
    };
    let digest = git.diff_digest(base, head).map_err(|e| e.to_string())?;
    let tree = git.resolve_tree_sha(head).ok();
    manifest.validated_base_sha = Some(base.clone());
    manifest.validated_head_sha = Some(head.clone());
    manifest.validated_tree_sha = tree;
    manifest.diff_digest = Some(digest);

    let yaml = manifest.to_canonical_yaml()?;
    let body = format!("---\n{yaml}---\n\n# Validación\n\nSello actualizado por sw-cycle-persist.\n");
    let path = format!("{}/validacion.md", persist.as_relative_path());
    fs.write_text(&path, &body)
        .map_err(|e| format!("write validacion: {e}"))?;
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeArtifactFs, FakeGitRevResolver};
    use crate::PersistKind;

    fn sha(nibble: char) -> GitSha40 {
        GitSha40::parse(&nibble.to_string().repeat(40)).unwrap()
    }

    #[test]
    fn reseal_writes_canonical_sequence_and_seal() {
        let fs = FakeArtifactFs::new();
        let git = FakeGitRevResolver::new();
        let base = sha('a');
        let head = sha('b');
        let tree = sha('c');
        git.link_parent(&head, &base);
        git.set_tree(&head, &tree);
        git.set_diff_digest(&base, &head, "digest-xyz");

        let persist = PersistRef::canonical(PersistKind::Feature, "man-60-test").unwrap();
        fs.seed(
            &format!("{}/validacion.md", persist.as_relative_path()),
            "---\nchecks:\n  AC-1: APTO\n---\n",
        );

        let m = reseal_validacion(&fs, &git, &persist, &base, &head).unwrap();
        assert_eq!(m.diff_digest.as_deref(), Some("digest-xyz"));
        assert_eq!(m.checks.len(), 1);
        assert_eq!(m.checks[0].id, "AC-1");

        let written = fs
            .read_text(&format!("{}/validacion.md", persist.as_relative_path()))
            .unwrap();
        assert!(written.contains("diff_digest"));
        assert!(written.contains("id:"));
    }
}
