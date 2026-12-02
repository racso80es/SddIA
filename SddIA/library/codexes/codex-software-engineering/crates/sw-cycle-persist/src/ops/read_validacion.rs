//! read_validacion — lee ValidacionManifest vía ArtifactFsPort.

use crate::persist_ref::PersistRef;
use crate::ports::{ArtifactFsError, ArtifactFsPort};
use crate::validacion_manifest::ValidacionManifest;

pub fn read_validacion(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<ValidacionManifest, String> {
    let path = format!("{}/validacion.md", persist.as_relative_path());
    let raw = fs.read_text(&path).map_err(|e| match e {
        ArtifactFsError::NotFound(p) => format!("validacion no encontrada: {p}"),
        ArtifactFsError::Io(m) => m,
    })?;
    // Prefer frontmatter YAML si existe; si no, cuerpo completo.
    let payload = extract_frontmatter(&raw).unwrap_or(raw.as_str());
    ValidacionManifest::from_yaml_or_json(payload)
}

fn extract_frontmatter(raw: &str) -> Option<&str> {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with("---") {
        return None;
    }
    let rest = trimmed.strip_prefix("---")?;
    let end = rest.find("\n---")?;
    Some(rest[..end].trim())
}
