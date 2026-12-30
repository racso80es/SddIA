//! Emisión schemars del envelope sddia.audit.report (D-ENVELOPE-SCHEMA).

use crate::envelope_schema::AuditReportEnvelopeSchema;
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

pub fn emit_audit_report_schema() -> Value {
    patch_schema_id(
        serde_json::to_value(schema_for!(AuditReportEnvelopeSchema)).unwrap_or(Value::Null),
        "sddia.audit.report",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn payload_def(schema: &Value) -> &Value {
        schema
            .pointer("/definitions/AuditReportPayload")
            .expect("AuditReportPayload definition")
    }

    #[test]
    fn emit_schema_id_draft_nested_and_verdict() {
        let schema = emit_audit_report_schema();
        assert_eq!(schema["$id"], "sddia.audit.report");
        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        let payload = payload_def(&schema);
        assert_eq!(payload["additionalProperties"], false);
        assert!(payload["properties"]["schema_version"].is_object());
        let verdict = schema
            .pointer("/definitions/AuditVerdict/enum")
            .and_then(|v| v.as_array())
            .cloned()
            .or_else(|| {
                schema
                    .pointer("/definitions/AuditReportDerived/properties/verdict/enum")
                    .and_then(|v| v.as_array())
                    .cloned()
            })
            .expect("verdict enum");
        let mut got: Vec<String> = verdict
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        got.sort();
        let mut expected = vec![
            "AUDIT_FINDINGS".to_string(),
            "AUDIT_OK".to_string(),
            "AUDIT_PARTIAL".to_string(),
        ];
        expected.sort();
        assert_eq!(got, expected);
        let required = schema["required"].as_array().expect("root required");
        for key in [
            "derived",
            "identity",
            "integrity",
            "payload",
            "producer",
            "schema_version",
        ] {
            assert!(
                required.iter().any(|v| v.as_str() == Some(key)),
                "missing required {key}"
            );
        }
        assert_eq!(schema["additionalProperties"], false);
    }

    #[test]
    #[ignore = "materializa contratos en disco; invocar manualmente en forja"]
    fn write_contract_schemas_to_disk() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
        let path = dir.join("sddia.audit.report.schema.json");
        let emit = emit_audit_report_schema();
        let mut body = serde_json::to_string_pretty(&emit).unwrap();
        body.push('\n');
        fs::write(&path, body).unwrap();
    }
}
