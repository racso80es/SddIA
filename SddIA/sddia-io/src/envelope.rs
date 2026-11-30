use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Envelope polimórfico discriminado por `schema` + `version` (D-C3).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct TypedEnvelope {
    pub schema: String,
    pub version: String,
    pub data: Value,
}

impl TypedEnvelope {
    pub fn new(schema: impl Into<String>, version: impl Into<String>, data: Value) -> Self {
        Self {
            schema: schema.into(),
            version: version.into(),
            data,
        }
    }
}
