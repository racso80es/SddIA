//! Wrappers serializables de primitivas ciegas del kernel (D-WRAP-PATH / D-WRAP-SLUG / D-CONSTREF).

use sddia_core::primitives::{RelRepoPath, Slug};

use crate::error::AuditContractError;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuditRelPath(RelRepoPath);

impl AuditRelPath {
    pub fn parse(raw: &str) -> Result<Self, AuditContractError> {
        RelRepoPath::parse(raw)
            .map(Self)
            .map_err(AuditContractError::from)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn as_rel(&self) -> &RelRepoPath {
        &self.0
    }
}

impl serde::Serialize for AuditRelPath {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> serde::Deserialize<'de> for AuditRelPath {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}

impl schemars::JsonSchema for AuditRelPath {
    fn schema_name() -> String {
        "AuditRelPath".into()
    }

    fn json_schema(_gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        schemars::schema::SchemaObject {
            instance_type: Some(schemars::schema::InstanceType::String.into()),
            ..Default::default()
        }
        .into()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AuditSlug(Slug);

impl AuditSlug {
    pub fn parse(raw: &str) -> Result<Self, AuditContractError> {
        Slug::parse(raw)
            .map(Self)
            .map_err(AuditContractError::from)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl serde::Serialize for AuditSlug {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> serde::Deserialize<'de> for AuditSlug {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}

impl schemars::JsonSchema for AuditSlug {
    fn schema_name() -> String {
        "AuditSlug".into()
    }

    fn json_schema(_gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        schemars::schema::SchemaObject {
            instance_type: Some(schemars::schema::InstanceType::String.into()),
            string: Some(Box::new(schemars::schema::StringValidation {
                min_length: Some(1),
                max_length: Some(64),
                ..Default::default()
            })),
            ..Default::default()
        }
        .into()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConstitutionRef(String);

fn looks_absolute(raw: &str) -> bool {
    if raw.starts_with('/') || raw.starts_with('~') || raw.contains('\\') {
        return true;
    }
    if raw.len() >= 2 {
        let bytes = raw.as_bytes();
        if bytes.get(1) == Some(&b':')
            && bytes
                .first()
                .map(|b| b.is_ascii_alphabetic())
                .unwrap_or(false)
        {
            return true;
        }
    }
    false
}

fn is_document_id(raw: &str) -> bool {
    let mut chars = raw.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    let rest: String = chars.collect();
    if rest.len() > 127 {
        return false;
    }
    rest.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == ':' || c == '-')
}

impl ConstitutionRef {
    pub fn parse(raw: &str) -> Result<Self, AuditContractError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(AuditContractError::msg("constitution_ref vacío"));
        }
        if looks_absolute(trimmed) {
            return Err(AuditContractError::msg(
                "constitution_ref absoluta o DA-2 prohibida",
            ));
        }
        if RelRepoPath::parse(trimmed).is_ok() {
            return Ok(Self(trimmed.to_string()));
        }
        if is_document_id(trimmed) {
            return Ok(Self(trimmed.to_string()));
        }
        Err(AuditContractError::msg(
            "constitution_ref no es RelRepoPath ni ID de documento",
        ))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl serde::Serialize for ConstitutionRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> serde::Deserialize<'de> for ConstitutionRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}

impl schemars::JsonSchema for ConstitutionRef {
    fn schema_name() -> String {
        "ConstitutionRef".into()
    }

    fn json_schema(_gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        schemars::schema::SchemaObject {
            instance_type: Some(schemars::schema::InstanceType::String.into()),
            ..Default::default()
        }
        .into()
    }
}
