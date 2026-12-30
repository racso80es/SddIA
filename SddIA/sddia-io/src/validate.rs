use crate::contracts::{
    EvolutionIntentDto, ImprentaArtifactV1, RefineInputDto, RefineOutputDto, ReviewVerdictDto,
};
use crate::envelope::TypedEnvelope;
use schemars::schema_for;
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Error estructurado de contrato (mapeable a `SddiaResponse`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractError {
    pub code: String,
    pub message: String,
    pub schema: Option<String>,
    pub version: Option<String>,
    pub json_pointer: Option<String>,
}

impl ContractError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            schema: None,
            version: None,
            json_pointer: None,
        }
    }

    pub fn with_schema(mut self, schema: impl Into<String>, version: impl Into<String>) -> Self {
        self.schema = Some(schema.into());
        self.version = Some(version.into());
        self
    }

    pub fn with_pointer(mut self, pointer: impl Into<String>) -> Self {
        self.json_pointer = Some(pointer.into());
        self
    }

    pub fn to_feedback(&self) -> String {
        let mut parts = vec![format!("[{}] {}", self.code, self.message)];
        if let (Some(s), Some(v)) = (&self.schema, &self.version) {
            parts.push(format!("schema={s}@{v}"));
        }
        if let Some(p) = &self.json_pointer {
            parts.push(format!("at={p}"));
        }
        parts.join(" | ")
    }
}

/// Valida forma del envelope y lo deserializa.
pub fn validate_envelope(value: &Value) -> Result<TypedEnvelope, ContractError> {
    let obj = value.as_object().ok_or_else(|| {
        ContractError::new("CONTRACT_ENVELOPE_SHAPE", "envelope debe ser objeto JSON")
            .with_pointer("")
    })?;
    let schema = obj
        .get("schema")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            ContractError::new("CONTRACT_ENVELOPE_SCHEMA", "campo 'schema' obligatorio")
                .with_pointer("/schema")
        })?;
    let version = obj
        .get("version")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            ContractError::new("CONTRACT_ENVELOPE_VERSION", "campo 'version' obligatorio")
                .with_pointer("/version")
                .with_schema(schema, "?")
        })?;
    if !obj.contains_key("data") {
        return Err(
            ContractError::new("CONTRACT_ENVELOPE_DATA", "campo 'data' obligatorio")
                .with_pointer("/data")
                .with_schema(schema, version),
        );
    }
    serde_json::from_value(value.clone()).map_err(|e| {
        ContractError::new("CONTRACT_ENVELOPE_PARSE", format!("{e}")).with_schema(schema, version)
    })
}

/// Validación estructural mínima de `data` según discriminador (Ola 0).
pub fn validate_data_against_schema(
    schema_id: &str,
    version: &str,
    data: &Value,
) -> Result<(), ContractError> {
    match (schema_id, version) {
        ("imprenta.artifact", "1.0.0") => {
            let art = ImprentaArtifactV1::from_value(data).map_err(|e| {
                ContractError::new("CONTRACT_DATA_SHAPE", e)
                    .with_schema(schema_id, version)
                    .with_pointer("/data")
            })?;
            if art.target_path.trim().is_empty() {
                return Err(ContractError::new(
                    "CONTRACT_REQUIRED_FIELD",
                    "target_path no puede estar vacío",
                )
                .with_schema(schema_id, version)
                .with_pointer("/data/target_path"));
            }
            if art.template_id.trim().is_empty() {
                return Err(ContractError::new(
                    "CONTRACT_REQUIRED_FIELD",
                    "template_id no puede estar vacío",
                )
                .with_schema(schema_id, version)
                .with_pointer("/data/template_id"));
            }
            Ok(())
        }
        (ReviewVerdictDto::SCHEMA_ID, ReviewVerdictDto::SCHEMA_VERSION) => {
            let dto = ReviewVerdictDto::from_value(data).map_err(|e| {
                ContractError::new("CONTRACT_DATA_SHAPE", e)
                    .with_schema(schema_id, version)
                    .with_pointer("/data")
            })?;
            if dto.global.trim().is_empty() || dto.verdict.trim().is_empty() {
                return Err(ContractError::new(
                    "CONTRACT_REQUIRED_FIELD",
                    "global y verdict son obligatorios",
                )
                .with_schema(schema_id, version)
                .with_pointer("/data"));
            }
            Ok(())
        }
        (RefineInputDto::SCHEMA_ID, RefineInputDto::SCHEMA_VERSION) => {
            let dto = RefineInputDto::from_value(data).map_err(|e| {
                ContractError::new("CONTRACT_DATA_SHAPE", e)
                    .with_schema(schema_id, version)
                    .with_pointer("/data")
            })?;
            if dto.item_type.trim().is_empty() || dto.source_body_sha256.trim().is_empty() {
                return Err(ContractError::new(
                    "CONTRACT_REQUIRED_FIELD",
                    "item_type y source_body_sha256 son obligatorios",
                )
                .with_schema(schema_id, version)
                .with_pointer("/data"));
            }
            Ok(())
        }
        (RefineOutputDto::SCHEMA_ID, RefineOutputDto::SCHEMA_VERSION) => {
            let dto = RefineOutputDto::from_value(data).map_err(|e| {
                ContractError::new("CONTRACT_DATA_SHAPE", e)
                    .with_schema(schema_id, version)
                    .with_pointer("/data")
            })?;
            if dto.verdict.trim().is_empty() || dto.dor_profile.trim().is_empty() {
                return Err(ContractError::new(
                    "CONTRACT_REQUIRED_FIELD",
                    "verdict y dor_profile son obligatorios",
                )
                .with_schema(schema_id, version)
                .with_pointer("/data"));
            }
            if dto.verdict != "refined" && dto.verdict != "needs_clarification" {
                return Err(ContractError::new(
                    "CONTRACT_ENUM",
                    "verdict debe ser refined o needs_clarification",
                )
                .with_schema(schema_id, version)
                .with_pointer("/data/verdict"));
            }
            if data.get("locked_evidence").is_some() {
                return Err(ContractError::new(
                    "CONTRACT_FORBIDDEN_FIELD",
                    "RefineOutputDto no admite locked_evidence",
                )
                .with_schema(schema_id, version)
                .with_pointer("/data/locked_evidence"));
            }
            Ok(())
        }
        (EvolutionIntentDto::SCHEMA_ID, EvolutionIntentDto::SCHEMA_VERSION) => {
            const FORBIDDEN: &[&str] = &[
                "hash_integrity",
                "relacionado",
                "id_cambio",
                "fecha",
                "contrato_version",
            ];
            if let Some(obj) = data.as_object() {
                for key in FORBIDDEN {
                    if obj.contains_key(*key) {
                        return Err(ContractError::new(
                            "CONTRACT_FORBIDDEN_FIELD",
                            format!("EvolutionIntentDto no admite campo '{key}'"),
                        )
                        .with_schema(schema_id, version)
                        .with_pointer(format!("/data/{key}")));
                    }
                }
            }
            let dto = EvolutionIntentDto::from_value(data).map_err(|e| {
                ContractError::new("CONTRACT_DATA_SHAPE", e)
                    .with_schema(schema_id, version)
                    .with_pointer("/data")
            })?;
            dto.validate_semantic().map_err(|e| {
                ContractError::new("CONTRACT_REQUIRED_FIELD", e)
                    .with_schema(schema_id, version)
                    .with_pointer("/data")
            })?;
            Ok(())
        }
        ("sddia.envelope", "1.0.0") => {
            // El envelope ya se validó; data libre en Ola 0.
            Ok(())
        }
        _ => Err(ContractError::new(
            "CONTRACT_SCHEMA_UNKNOWN",
            format!("schema no catalogado en Ola 0: {schema_id}@{version}"),
        )
        .with_schema(schema_id, version)),
    }
}

/// Carga un `.schema.json` desde `directories.contracts`.
pub fn load_schema_file(contracts_dir: &Path, stem: &str) -> Result<Value, ContractError> {
    let path = contracts_dir.join(format!("{stem}.schema.json"));
    let raw = fs::read_to_string(&path).map_err(|e| {
        ContractError::new(
            "CONTRACT_SCHEMA_IO",
            format!("no se pudo leer {}: {e}", path.display()),
        )
    })?;
    serde_json::from_str(&raw).map_err(|e| {
        ContractError::new(
            "CONTRACT_SCHEMA_JSON",
            format!("JSON inválido en {}: {e}", path.display()),
        )
    })
}

/// Schema emitido por schemars para el DTO smoke (paridad).
pub fn emit_imprenta_artifact_schema() -> Value {
    let schema = schema_for!(ImprentaArtifactV1);
    serde_json::to_value(schema).unwrap_or(Value::Null)
}

pub fn emit_typed_envelope_schema() -> Value {
    let schema = schema_for!(TypedEnvelope);
    serde_json::to_value(schema).unwrap_or(Value::Null)
}

pub fn emit_review_verdict_schema() -> Value {
    let schema = schema_for!(ReviewVerdictDto);
    serde_json::to_value(schema).unwrap_or(Value::Null)
}

pub fn emit_refine_input_schema() -> Value {
    let schema = schema_for!(RefineInputDto);
    serde_json::to_value(schema).unwrap_or(Value::Null)
}

pub fn emit_refine_output_schema() -> Value {
    let schema = schema_for!(RefineOutputDto);
    serde_json::to_value(schema).unwrap_or(Value::Null)
}

pub fn emit_evolution_intent_schema() -> Value {
    let schema = schema_for!(EvolutionIntentDto);
    serde_json::to_value(schema).unwrap_or(Value::Null)
}
