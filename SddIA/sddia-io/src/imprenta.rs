use crate::contracts::ImprentaArtifactV1;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Extensiones de código fuente rechazadas por Imprenta (D-C9).
const FORBIDDEN_SOURCE_EXTS: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "cs", "py", "go", "java", "kt", "cpp", "c", "h",
];

/// Serializa frontmatter YAML desde un DTO ya validado (AC-4 / K-YAML).
pub fn materialize_yaml_frontmatter<T: Serialize>(value: &T) -> Result<String, String> {
    serde_yaml::to_string(value).map_err(|e| format!("serde_yaml: {e}"))
}

/// Ensambla Markdown con frontmatter YAML + cuerpo (sin I/O a disco).
pub fn assemble_markdown(frontmatter_yaml: &str, body_markdown: &str) -> String {
    let fm = frontmatter_yaml.trim_end_matches('\n');
    let body = body_markdown.trim_start_matches('\n');
    format!("---\n{fm}\n---\n\n{body}\n")
}

/// Materializa el documento completo desde `ImprentaArtifactV1` (solo transformación).
pub fn materialize_artifact_markdown(artifact: &ImprentaArtifactV1) -> Result<String, String> {
    let yaml = materialize_yaml_frontmatter(&artifact.frontmatter)?;
    Ok(assemble_markdown(&yaml, &artifact.body_markdown))
}

/// Rechaza rutas / template_id que pretendan emitir código fuente.
pub fn reject_source_code_target(target_path: &str, template_id: &str) -> Result<(), String> {
    let path = Path::new(target_path);
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let lower = ext.to_ascii_lowercase();
        if FORBIDDEN_SOURCE_EXTS.contains(&lower.as_str()) {
            return Err(format!(
                "Imprenta rechaza código fuente (D-C9): extensión .{lower} en target_path"
            ));
        }
    }
    let tid = template_id.trim().to_ascii_lowercase();
    if tid.contains("source") || tid.ends_with(".rs") || tid.contains("codegen") {
        return Err(format!(
            "Imprenta rechaza template_id no documental (D-C9): {template_id}"
        ));
    }
    Ok(())
}

/// Resuelve plantilla autorizada bajo `templates_root`.
pub fn resolve_template_entry(templates_root: &Path, template_id: &str) -> Result<PathBuf, String> {
    let id = template_id.trim();
    if id.is_empty() || id.contains("..") || id.contains('/') || id.contains('\\') {
        return Err(format!("template_id inválido: {template_id}"));
    }
    let dir = templates_root.join(id);
    let meta = dir.join("template.json");
    if !meta.is_file() {
        return Err(format!("plantilla no autorizada o ausente: {id}"));
    }
    let entry = dir.join("artifact.md");
    if entry.is_file() {
        Ok(entry)
    } else {
        Err(format!("plantilla {id} sin artifact.md"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::ReviewVerdictDto;
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn yaml_special_chars_roundtrip() {
        let mut fm = BTreeMap::new();
        fm.insert("title".into(), json!("Nota: valor con dos puntos"));
        fm.insert("quote".into(), json!("dijo \"hola\""));
        fm.insert(
            "multiline".into(),
            json!("línea uno\nlínea dos con ñ y 日本語"),
        );
        fm.insert("colon_space".into(), json!("clave: valor"));

        let artifact = ImprentaArtifactV1 {
            target_path: "docs/features/demo/note.md".into(),
            frontmatter: fm.clone(),
            body_markdown: "Cuerpo con : y \"comillas\"\n".into(),
            template_id: "imprenta-artifact".into(),
        };

        let yaml = materialize_yaml_frontmatter(&artifact.frontmatter).expect("yaml");
        assert!(yaml.contains(':') || yaml.contains('"'), "yaml={yaml}");

        let parsed: BTreeMap<String, serde_json::Value> =
            serde_yaml::from_str(&yaml).expect("parse yaml");
        assert_eq!(parsed.get("title"), fm.get("title"));
        assert_eq!(parsed.get("quote"), fm.get("quote"));
        assert_eq!(parsed.get("colon_space"), fm.get("colon_space"));

        let round: BTreeMap<String, serde_json::Value> =
            serde_yaml::from_str(&serde_yaml::to_string(&parsed).unwrap()).unwrap();
        assert_eq!(round.get("multiline"), fm.get("multiline"));
    }

    #[test]
    fn reject_rs_target() {
        let err = reject_source_code_target("SddIA/foo.rs", "imprenta-artifact").unwrap_err();
        assert!(err.contains("D-C9"), "{err}");
    }

    #[test]
    fn review_verdict_formal_evidence_with_colon_roundtrips() {
        let mut checks = BTreeMap::new();
        checks.insert("TECH".into(), "APTO".into());
        let dto = ReviewVerdictDto {
            schema: ReviewVerdictDto::SCHEMA_ID.into(),
            version: ReviewVerdictDto::SCHEMA_VERSION.into(),
            global: "APTO".into(),
            checks,
            git_changes: Some(vec!["a: b: c".into()]),
            branch: Some("fix/aut-141".into()),
            formal_evidence_detail: Some(
                "verify-process-integrity: OK; notes=a: b: c # hash --- end".into(),
            ),
            verdict: "aprobado".into(),
            blocking_findings: vec![],
            non_blocking_findings: vec![],
            body_markdown: "# Validación\n\nOK con `: ` en cuerpo.\n".into(),
        };
        let artifact = dto.to_imprenta_artifact("docs/fixes/aut-141-ppr-yaml-raii");
        let md = materialize_artifact_markdown(&artifact).expect("md");
        assert!(md.starts_with("---\n"), "{md}");
        let end = md.find("\n---\n").expect("frontmatter end");
        let yaml = &md[4..end];
        let parsed: BTreeMap<String, serde_json::Value> =
            serde_yaml::from_str(yaml).expect("parse frontmatter");
        assert_eq!(
            parsed.get("formal_evidence_detail").and_then(|v| v.as_str()),
            Some("verify-process-integrity: OK; notes=a: b: c # hash --- end")
        );
        assert_eq!(parsed.get("global").and_then(|v| v.as_str()), Some("APTO"));
    }
}
