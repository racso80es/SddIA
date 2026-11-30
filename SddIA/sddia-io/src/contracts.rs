use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// DTO smoke Ola 0 — artefacto documental Imprenta (`imprenta.artifact` / SemVer 1.0.0).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct ImprentaArtifactV1 {
    /// Ruta relativa bajo `persist_ref` o genoma autorizado.
    pub target_path: String,
    /// Claves de frontmatter (serializadas con `serde_yaml`).
    pub frontmatter: BTreeMap<String, Value>,
    pub body_markdown: String,
    /// Id de plantilla autorizada bajo `SddIA/templates/`.
    pub template_id: String,
}

impl ImprentaArtifactV1 {
    pub const SCHEMA_ID: &'static str = "imprenta.artifact";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";

    pub fn from_value(v: &Value) -> Result<Self, String> {
        serde_json::from_value(v.clone()).map_err(|e| format!("ImprentaArtifactV1: {e}"))
    }

    pub fn frontmatter_as_map(&self) -> Map<String, Value> {
        self.frontmatter.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
}

/// Catálogo Ola 0: (schema_id, semver, stem de fichero sin `.schema.json`).
pub fn ola0_schema_catalog() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        ("sddia.envelope", "1.0.0", "sddia.envelope"),
        (ImprentaArtifactV1::SCHEMA_ID, ImprentaArtifactV1::SCHEMA_VERSION, "imprenta.artifact"),
    ]
}
