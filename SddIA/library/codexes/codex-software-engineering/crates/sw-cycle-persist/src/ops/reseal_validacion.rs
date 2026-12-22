//! reseal_validacion — actualiza sellos conservando cuerpo Markdown y claves extra.
//! En época v2 falla cerrado (usar `patch_state`/`seal`).

use crate::epoch::{detect_epoch, ExpedienteEpoch};
use crate::git_sha40::GitSha40;
use crate::ops::read_validacion::read_validacion;
use crate::persist_ref::PersistRef;
use crate::ports::{ArtifactFsError, ArtifactFsPort, GitRevResolverPort};
use crate::validacion_manifest::ValidacionManifest;
use serde_yaml::{Mapping, Value};

const TYPED_KEYS: [&str; 7] = [
    "checks",
    "validated_base_sha",
    "validated_head_sha",
    "validated_tree_sha",
    "diff_digest",
    "global",
    "non_blocking_findings",
];

fn empty_manifest() -> ValidacionManifest {
    ValidacionManifest {
        checks: Vec::new(),
        validated_base_sha: None,
        validated_head_sha: None,
        validated_tree_sha: None,
        diff_digest: None,
        global: None,
        non_blocking_findings: Vec::new(),
    }
}

/// Frontera `---` / `\n---` alineada a `read_validacion::extract_frontmatter`.
/// Devuelve (yaml interno, sufijo tras el `---` de cierre, incluyendo el salto que le sigue).
fn split_frontmatter_and_suffix(raw: &str) -> (Option<String>, String) {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with("---") {
        return (None, raw.to_string());
    }
    let Some(rest) = trimmed.strip_prefix("---") else {
        return (None, raw.to_string());
    };
    let Some(end) = rest.find("\n---") else {
        return (None, raw.to_string());
    };
    let yaml = rest[..end].trim().to_string();
    let suffix = rest[end + "\n---".len()..].to_string();
    (Some(yaml), suffix)
}

fn original_mapping(yaml: &str) -> Mapping {
    match serde_yaml::from_str::<Value>(yaml) {
        Ok(Value::Mapping(m)) => m,
        _ => Mapping::new(),
    }
}

fn merge_typed_frontmatter(
    mut original: Mapping,
    manifest: &ValidacionManifest,
) -> Result<String, String> {
    let typed = serde_yaml::to_value(manifest).map_err(|e| format!("yaml typed: {e}"))?;
    let typed_map = match typed {
        Value::Mapping(m) => m,
        other => return Err(format!("manifiesto tipado no es mapa: {other:?}")),
    };
    for key in TYPED_KEYS {
        let k = Value::String(key.to_string());
        match typed_map.get(&k) {
            Some(v) => {
                original.insert(k, v.clone());
            }
            None => {
                if matches!(
                    key,
                    "validated_base_sha"
                        | "validated_head_sha"
                        | "validated_tree_sha"
                        | "diff_digest"
                        | "global"
                ) {
                    original.remove(&k);
                }
            }
        }
    }
    serde_yaml::to_string(&Value::Mapping(original)).map_err(|e| format!("yaml emit: {e}"))
}

pub fn reseal_validacion(
    fs: &dyn ArtifactFsPort,
    git: &dyn GitRevResolverPort,
    persist: &PersistRef,
    base: &GitSha40,
    head: &GitSha40,
) -> Result<ValidacionManifest, String> {
    match detect_epoch(fs, persist).map_err(|e| e.to_string())? {
        ExpedienteEpoch::V2Strict => {
            return Err("reseal_validacion prohibido en época v2".into());
        }
        ExpedienteEpoch::V1ReadOnly => {}
    }
    let path = format!("{}/validacion.md", persist.as_relative_path());
    let raw = match fs.read_text(&path) {
        Ok(r) => Some(r),
        Err(ArtifactFsError::NotFound(_)) => None,
        Err(ArtifactFsError::Io(m)) => return Err(m),
    };

    let mut manifest = match read_validacion(fs, persist) {
        Ok(m) => m,
        Err(_) => empty_manifest(),
    };
    let digest = git.diff_digest(base, head).map_err(|e| e.to_string())?;
    let tree = git.resolve_tree_sha(head).ok();
    manifest.validated_base_sha = Some(base.clone());
    manifest.validated_head_sha = Some(head.clone());
    manifest.validated_tree_sha = tree;
    manifest.diff_digest = Some(digest);

    let body = if let Some(raw) = raw.as_deref() {
        let (fm, suffix) = split_frontmatter_and_suffix(raw);
        let original = fm.as_deref().map(original_mapping).unwrap_or_default();
        let yaml = merge_typed_frontmatter(original, &manifest)?;
        if fm.is_some() {
            format!("---\n{yaml}---{suffix}")
        } else {
            format!("---\n{yaml}---\n{suffix}")
        }
    } else {
        let yaml = manifest.to_canonical_yaml()?;
        format!("---\n{yaml}---\n")
    };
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

    fn wired() -> (FakeArtifactFs, FakeGitRevResolver, GitSha40, GitSha40) {
        let fs = FakeArtifactFs::new();
        let git = FakeGitRevResolver::new();
        let base = sha('a');
        let head = sha('b');
        let tree = sha('c');
        git.link_parent(&head, &base);
        git.set_tree(&head, &tree);
        git.set_diff_digest(&base, &head, "digest-xyz");
        (fs, git, base, head)
    }

    #[test]
    fn reseal_writes_canonical_sequence_and_seal() {
        let (fs, git, base, head) = wired();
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
        assert!(
            !written.contains("Sello actualizado por sw-cycle-persist"),
            "no reintroducir cuerpo plantilla si la semilla no lo traía"
        );
    }

    #[test]
    fn aut325_reseal_preserves_body_and_extra_frontmatter() {
        let (fs, git, base, head) = wired();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut325-body").unwrap();
        let seed = "---\nbranch: feat/x\nchecks:\n  - id: AC-1\n    name: AC-1\n    result: APTO\n---\n\n# Dictamen Argos\n\nCuerpo narrativo.\n";
        fs.seed(
            &format!("{}/validacion.md", persist.as_relative_path()),
            seed,
        );

        let m = reseal_validacion(&fs, &git, &persist, &base, &head).unwrap();
        assert_eq!(m.diff_digest.as_deref(), Some("digest-xyz"));
        assert_eq!(m.validated_base_sha.as_ref().map(|s| s.as_str()), Some(base.as_str()));
        assert_eq!(m.validated_head_sha.as_ref().map(|s| s.as_str()), Some(head.as_str()));

        let written = fs
            .read_text(&format!("{}/validacion.md", persist.as_relative_path()))
            .unwrap();
        assert!(written.contains("branch: feat/x"), "{written}");
        assert!(written.contains("# Dictamen Argos"), "{written}");
        assert!(written.contains("Cuerpo narrativo."), "{written}");
        assert!(written.contains("id:"), "{written}");
        assert!(written.contains("digest-xyz"), "{written}");
        assert!(!written.contains("Sello actualizado por sw-cycle-persist"));
    }

    #[test]
    fn aut325_reseal_canonicalizes_legacy_checks_without_dropping_extras() {
        let (fs, git, base, head) = wired();
        let persist = PersistRef::canonical(PersistKind::Fix, "aut325-legacy").unwrap();
        fs.seed(
            &format!("{}/validacion.md", persist.as_relative_path()),
            "---\nchecks:\n  AC-1: APTO\ntracker_ref: AUT-325\n---\n\n# legado\n",
        );

        reseal_validacion(&fs, &git, &persist, &base, &head).unwrap();
        let written = fs
            .read_text(&format!("{}/validacion.md", persist.as_relative_path()))
            .unwrap();
        assert!(written.contains("id:"), "{written}");
        assert!(written.contains("tracker_ref: AUT-325") || written.contains("tracker_ref:AUT-325"), "{written}");
        assert!(written.contains("# legado"), "{written}");
        assert!(!written.contains("AC-1: APTO"), "checks debe quedar en secuencia: {written}");
    }
}
