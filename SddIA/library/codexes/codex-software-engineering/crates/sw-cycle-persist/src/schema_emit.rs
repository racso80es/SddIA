//! Emisión schemars de envelopes SE v2 (paridad MAN-60 / AUT-327).

use crate::dto_v2::envelope_schema::{
    ExecutionEnvelopeSchema, ObjectivesEnvelopeSchema, PlanEnvelopeSchema,
    ValidacionEnvelopeSchema,
};
use schemars::schema_for;
use serde_json::Value;

fn patch_schema_id(mut v: Value, id: &str) -> Value {
    if let Some(obj) = v.as_object_mut() {
        obj.insert(
            "$schema".into(),
            Value::String("https://json-schema.org/draft/2020-12/schema".into()),
        );
        obj.insert("$id".into(), Value::String(id.into()));
    }
    v
}

pub fn emit_objectives_schema() -> Value {
    patch_schema_id(
        serde_json::to_value(schema_for!(ObjectivesEnvelopeSchema)).unwrap_or(Value::Null),
        "sddia.se.objectives",
    )
}

pub fn emit_plan_schema() -> Value {
    patch_schema_id(
        serde_json::to_value(schema_for!(PlanEnvelopeSchema)).unwrap_or(Value::Null),
        "sddia.se.plan",
    )
}

pub fn emit_execution_schema() -> Value {
    patch_schema_id(
        serde_json::to_value(schema_for!(ExecutionEnvelopeSchema)).unwrap_or(Value::Null),
        "sddia.se.execution",
    )
}

pub fn emit_validacion_schema() -> Value {
    patch_schema_id(
        serde_json::to_value(schema_for!(ValidacionEnvelopeSchema)).unwrap_or(Value::Null),
        "sddia.se.validacion",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    #[ignore = "materializa contratos en disco; invocar manualmente en forja"]
    fn write_contract_schemas_to_disk() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../../contracts");
        for (name, emit) in [
            ("sddia.se.objectives", emit_objectives_schema()),
            ("sddia.se.plan", emit_plan_schema()),
            ("sddia.se.execution", emit_execution_schema()),
            ("sddia.se.validacion", emit_validacion_schema()),
        ] {
            let path = dir.join(format!("{name}.schema.json"));
            let mut body = serde_json::to_string_pretty(&emit).unwrap();
            body.push('\n');
            fs::write(&path, body).unwrap();
        }
    }
}