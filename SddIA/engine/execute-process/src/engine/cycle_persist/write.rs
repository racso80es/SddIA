//! Helpers writer sobre PersistRef + ArtifactFsPort (MAN-62 Ola 2B).
//! Sin nuevas ops de cápsula; escritura siempre canónica plural.

use sw_cycle_persist::{ArtifactFsPort, PersistRef, ValidacionManifest};

/// Relativo `{persist}/{file}`. Lectura usa `as_relative_path` (respeta alias);
/// para escritura nueva preferir `persist_file_rel_canonical`.
pub fn persist_file_rel(persist: &PersistRef, file: &str) -> String {
    let file = file.trim().trim_start_matches('/');
    format!("{}/{}", persist.as_relative_path(), file)
}

/// Relativo canónico plural `{canonical_relative_path}/{file}` (escritura nueva).
pub fn persist_file_rel_canonical(persist: &PersistRef, file: &str) -> String {
    let file = file.trim().trim_start_matches('/');
    format!("{}/{}", persist.canonical_relative_path(), file)
}

/// Alias documentado en spec (`persist_artifact_rel`).
pub fn persist_artifact_rel(persist: &PersistRef, file: &str) -> String {
    persist_file_rel(persist, file)
}

/// Materializa `objectives.md` bajo path canónico plural (no escribe en alias singular).
pub fn materialize_objectives(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    body: &str,
) -> Result<(), String> {
    let rel = persist_file_rel_canonical(persist, "objectives.md");
    fs.write_text(&rel, body)
        .map_err(|e| format!("materialize_objectives {rel}: {e}"))
}

/// Escribe `validacion.md` canónico (YAML tipado) bajo path plural.
pub fn write_validacion_canonical(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    manifest: &ValidacionManifest,
) -> Result<(), String> {
    let yaml = manifest.to_canonical_yaml()?;
    let rel = persist_file_rel_canonical(persist, "validacion.md");
    // Frontmatter markdown: envolver YAML tipado si no trae cercas.
    let content = if yaml.trim_start().starts_with("---") {
        yaml
    } else {
        format!("---\n{}---\n", yaml)
    };
    fs.write_text(&rel, &content)
        .map_err(|e| format!("write_validacion_canonical {rel}: {e}"))
}

/// Garantiza el directorio canónico: `write_text` del puerto crea parents.
/// Si ya existe `objectives.md` canónico, no-op; si no, escribe un `.gitkeep` relativo canónico.
pub fn ensure_persist_dir(fs: &dyn ArtifactFsPort, persist: &PersistRef) -> Result<(), String> {
    let objectives = persist_file_rel_canonical(persist, "objectives.md");
    if fs.exists(&objectives) {
        return Ok(());
    }
    let keep = persist_file_rel_canonical(persist, ".gitkeep");
    if fs.exists(&keep) {
        return Ok(());
    }
    fs.write_text(&keep, "")
        .map_err(|e| format!("ensure_persist_dir: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sw_cycle_persist::{FakeArtifactFs, PersistKind};

    #[test]
    fn persist_file_rel_respects_alias_read_path() {
        let p = PersistRef::parse_existing("docs/refactor/legacy-x").unwrap();
        assert!(p.is_legacy_alias());
        assert_eq!(
            persist_file_rel(&p, "objectives.md"),
            format!("{}/objectives.md", p.as_relative_path())
        );
        assert_eq!(
            persist_file_rel_canonical(&p, "objectives.md"),
            format!("{}/objectives.md", p.canonical_relative_path())
        );
        assert!(!persist_file_rel_canonical(&p, "objectives.md").contains("/refactor/"));
    }

    #[test]
    fn materialize_objectives_writes_plural() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Refactor, "man-62-w").unwrap();
        materialize_objectives(&fs, &persist, "---\nfeature_name: x\n---\n\nbody\n").unwrap();
        let rel = format!("{}/objectives.md", persist.as_relative_path());
        assert!(fs.exists(&rel));
        assert!(rel.contains(PersistKind::Refactor.canonical_root()));
        assert!(!rel.contains("/refactor/"));
    }

    #[test]
    fn write_validacion_canonical_plural_no_singular() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "t-write").unwrap();
        let manifest = ValidacionManifest::from_yaml_or_json(
            "checks:\n  - id: AC-1\n    result: OPEN\nglobal: null\n",
        )
        .unwrap();
        write_validacion_canonical(&fs, &persist, &manifest).unwrap();
        let rel = format!("{}/validacion.md", persist.canonical_relative_path());
        assert!(fs.exists(&rel));
        let raw = fs.read_text(&rel).unwrap();
        assert!(raw.contains("AC-1"));
        assert!(!rel.contains("docs/refactor/"));
    }
}
