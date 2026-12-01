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
        self.frontmatter
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

/// Dictamen tipado de Argos en PPR (`sddia.agent.review-verdict` / SemVer 1.0.0).
/// El LLM emite JSON; Imprenta serializa `validacion.md` (AUT-141).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct ReviewVerdictDto {
    /// Discriminador estable (`sddia.agent.review-verdict`).
    pub schema: String,
    /// SemVer del contrato.
    pub version: String,
    /// `APTO` \| `NO_APTO`.
    pub global: String,
    /// Mapa gate→estado.
    pub checks: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git_changes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// Puede contener `: `, `#`, `---` — no va a YAML plano del LLM.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formal_evidence_detail: Option<String>,
    /// `aprobado` \| `requiere_cambios` \| `rechazado` (u equivalente PPR).
    pub verdict: String,
    pub blocking_findings: Vec<String>,
    pub non_blocking_findings: Vec<String>,
    pub body_markdown: String,
}

impl ReviewVerdictDto {
    pub const SCHEMA_ID: &'static str = "sddia.agent.review-verdict";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";

    pub fn from_value(v: &Value) -> Result<Self, String> {
        serde_json::from_value(v.clone()).map_err(|e| format!("ReviewVerdictDto: {e}"))
    }

    /// Mapea el dictamen a artefacto Imprenta (`validacion.md`).
    pub fn to_imprenta_artifact(&self, persist_ref: &str) -> ImprentaArtifactV1 {
        let rel = persist_ref
            .trim()
            .trim_start_matches("./")
            .trim_end_matches('/');
        let target_path = if rel.is_empty() {
            "validacion.md".to_string()
        } else {
            format!("{rel}/validacion.md")
        };

        let mut frontmatter = BTreeMap::new();
        frontmatter.insert("global".into(), Value::String(self.global.clone()));
        frontmatter.insert("verdict".into(), Value::String(self.verdict.clone()));
        frontmatter.insert(
            "checks".into(),
            Value::Object(
                self.checks
                    .iter()
                    .map(|(k, v)| (k.clone(), Value::String(v.clone())))
                    .collect(),
            ),
        );
        if let Some(branch) = &self.branch {
            frontmatter.insert("branch".into(), Value::String(branch.clone()));
        }
        if let Some(detail) = &self.formal_evidence_detail {
            frontmatter.insert("formal_evidence_detail".into(), Value::String(detail.clone()));
        }
        if let Some(changes) = &self.git_changes {
            frontmatter.insert(
                "git_changes".into(),
                Value::Array(changes.iter().cloned().map(Value::String).collect()),
            );
        }
        if !self.blocking_findings.is_empty() {
            frontmatter.insert(
                "blocking_findings".into(),
                Value::Array(
                    self.blocking_findings
                        .iter()
                        .cloned()
                        .map(Value::String)
                        .collect(),
                ),
            );
        }
        if !self.non_blocking_findings.is_empty() {
            frontmatter.insert(
                "non_blocking_findings".into(),
                Value::Array(
                    self.non_blocking_findings
                        .iter()
                        .cloned()
                        .map(Value::String)
                        .collect(),
                ),
            );
        }

        ImprentaArtifactV1 {
            target_path,
            frontmatter,
            body_markdown: self.body_markdown.clone(),
            template_id: "imprenta-artifact".into(),
        }
    }
}

/// Evidencia técnica inmutable extraída del cuerpo origen (`refine-item` / AUT-140).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
pub struct LockedEvidenceDto {
    pub paths: Vec<String>,
    pub line_refs: Vec<String>,
    pub shas: Vec<String>,
    pub symbols: Vec<String>,
    pub tracker_refs: Vec<String>,
}

/// Entrada tipada al juicio Mayeuta en `refine-item` (`sddia.agent.refine-input` / 1.0.0).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct RefineInputDto {
    pub schema: String,
    pub version: String,
    pub item_type: String,
    pub dor_sections: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracker_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_ref: Option<String>,
    pub source_body_sha256: String,
    pub locked_evidence: LockedEvidenceDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_excerpt: Option<String>,
}

impl RefineInputDto {
    pub const SCHEMA_ID: &'static str = "sddia.agent.refine-input";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";

    pub fn from_value(v: &Value) -> Result<Self, String> {
        serde_json::from_value(v.clone()).map_err(|e| format!("RefineInputDto: {e}"))
    }
}

/// Salida tipada del juicio Mayeuta (`sddia.agent.refine-output` / 1.0.0).
/// No incluye `locked_evidence` (inmutable en Input).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct RefineOutputDto {
    pub schema: String,
    pub version: String,
    /// `refined` \| `needs_clarification`.
    pub verdict: String,
    pub open_questions: Vec<String>,
    /// Debe igualar `item_type` del input (sin perfiles mixtos tipo `pbi+fix`).
    pub dor_profile: String,
    /// Fragmentos DoR: título canónico → markdown.
    pub sections: BTreeMap<String, String>,
}

impl RefineOutputDto {
    pub const SCHEMA_ID: &'static str = "sddia.agent.refine-output";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";

    pub fn from_value(v: &Value) -> Result<Self, String> {
        serde_json::from_value(v.clone()).map_err(|e| format!("RefineOutputDto: {e}"))
    }
}

/// Intent semántico para `sddia-qa evolution-write` (`sddia.evolution.intent` / 1.0.0).
/// Prohibidos: UUID, `relacionado`, `hash_integrity`, fecha o rutas de filename.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EvolutionIntentDto {
    /// Título semántico del cambio.
    pub title: String,
    /// Motivo / porqué del cambio.
    pub motive: String,
    /// Resumen de impacto esperado.
    pub impact_summary: String,
    /// Tipología intent (alta|baja|modificacion o alias legacy → tipo_operacion).
    pub change_type: String,
}

impl EvolutionIntentDto {
    pub const SCHEMA_ID: &'static str = "sddia.evolution.intent";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";

    pub fn from_value(v: &Value) -> Result<Self, String> {
        serde_json::from_value(v.clone()).map_err(|e| format!("EvolutionIntentDto: {e}"))
    }

    pub fn validate_semantic(&self) -> Result<(), String> {
        for (name, val) in [
            ("title", self.title.as_str()),
            ("motive", self.motive.as_str()),
            ("impact_summary", self.impact_summary.as_str()),
            ("change_type", self.change_type.as_str()),
        ] {
            if val.trim().is_empty() {
                return Err(format!("{name} no puede estar vacío"));
            }
        }
        Ok(())
    }
}

/// Catálogo Ola 0 (+ extensión post-Ola0 documentada): (schema_id, semver, stem).
pub fn ola0_schema_catalog() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        ("sddia.envelope", "1.0.0", "sddia.envelope"),
        (
            ImprentaArtifactV1::SCHEMA_ID,
            ImprentaArtifactV1::SCHEMA_VERSION,
            "imprenta.artifact",
        ),
        (
            ReviewVerdictDto::SCHEMA_ID,
            ReviewVerdictDto::SCHEMA_VERSION,
            "sddia.agent.review-verdict",
        ),
        (
            RefineInputDto::SCHEMA_ID,
            RefineInputDto::SCHEMA_VERSION,
            "sddia.agent.refine-input",
        ),
        (
            RefineOutputDto::SCHEMA_ID,
            RefineOutputDto::SCHEMA_VERSION,
            "sddia.agent.refine-output",
        ),
        (
            EvolutionIntentDto::SCHEMA_ID,
            EvolutionIntentDto::SCHEMA_VERSION,
            "sddia.evolution.intent",
        ),
    ]
}

#[cfg(test)]
mod evolution_intent {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_mechanical_fields_in_data() {
        let bad = json!({
            "title": "t",
            "motive": "m",
            "impact_summary": "i",
            "change_type": "modificacion",
            "hash_integrity": "sha256:abc",
            "relacionado": ["SddIA/x"],
            "id_cambio": "11111111-1111-4111-8111-111111111111"
        });
        let err = EvolutionIntentDto::from_value(&bad).expect_err("deny_unknown_fields");
        assert!(err.contains("EvolutionIntentDto"), "{err}");
    }

    #[test]
    fn accepts_semantic_only_payload() {
        let ok = json!({
            "title": "t",
            "motive": "m",
            "impact_summary": "i",
            "change_type": "feature"
        });
        let dto = EvolutionIntentDto::from_value(&ok).expect("ok");
        assert_eq!(dto.change_type, "feature");
        assert!(dto.validate_semantic().is_ok());
    }
}
