//! ValidacionManifest — checks canónicos secuencia; lectura mapa legacy (AC-3).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::git_sha40::GitSha40;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckEntry {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub result: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckResult {
    Apto,
    NoApto,
    Pass,
    Fail,
    Open,
    NotApplicable,
    Other(String),
}

impl CheckResult {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_uppercase().as_str() {
            "APTO" | "PASS" | "OK" | "CLOSED" => Self::Apto,
            "NO_APTO" | "NO-APTO" | "FAIL" | "FAILED" => Self::NoApto,
            "OPEN" | "PENDING" => Self::Open,
            "N/A"
            | "NA"
            | "NOT_APPLICABLE"
            | "NOT-APPLICABLE"
            | "NOT APPLICABLE"
            | "NO_APLICABLE"
            | "NO-APLICABLE"
            | "NO APLICABLE"
            | "SKIPPED"
            | "SKIPPED_ABSENT" => Self::NotApplicable,
            other => Self::Other(other.to_string()),
        }
    }

    pub fn is_closed(&self) -> bool {
        matches!(self, Self::Apto | Self::Pass | Self::NotApplicable)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidacionManifest {
    #[serde(default)]
    pub checks: Vec<CheckEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validated_base_sha: Option<GitSha40>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validated_head_sha: Option<GitSha40>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validated_tree_sha: Option<GitSha40>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub global: Option<String>,
    /// Hallazgos documentados no bloqueantes (Argos / apto_coherence).
    /// Solo eximen en `check_open_acs` cuando `global` es APTO.
    #[serde(default)]
    pub non_blocking_findings: Vec<String>,
}

impl ValidacionManifest {
    pub fn from_yaml_or_json(raw: &str) -> Result<Self, String> {
        let value: Value = if let Ok(v) = serde_json::from_str(raw) {
            v
        } else {
            serde_yaml::from_str(raw).map_err(|e| format!("validacion parse: {e}"))?
        };
        Self::from_value(value)
    }

    pub fn from_value(mut value: Value) -> Result<Self, String> {
        if let Some(obj) = value.as_object_mut() {
            if let Some(checks) = obj.get("checks").cloned() {
                let seq = normalize_checks(checks)?;
                obj.insert("checks".into(), Value::Array(seq));
            }
        }
        serde_json::from_value(value).map_err(|e| format!("ValidacionManifest: {e}"))
    }

    pub fn to_canonical_yaml(&self) -> Result<String, String> {
        serde_yaml::to_string(self).map_err(|e| format!("yaml emit: {e}"))
    }

    pub fn open_check_ids(&self) -> Vec<String> {
        self.checks
            .iter()
            .filter(|c| !CheckResult::parse(&c.result).is_closed())
            .map(|c| c.id.clone())
            .collect()
    }
}

fn normalize_checks(checks: Value) -> Result<Vec<Value>, String> {
    match checks {
        Value::Array(arr) => Ok(arr),
        Value::Object(map) => {
            let mut out = Vec::new();
            for (id, result) in map {
                let result_s = match result {
                    Value::String(s) => s,
                    other => other.to_string(),
                };
                out.push(serde_json::json!({
                    "id": id,
                    "name": id,
                    "result": result_s,
                }));
            }
            Ok(out)
        }
        other => Err(format!("checks debe ser array u objeto, got {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_legacy_map_to_sequence() {
        let raw = r#"
global: APTO
checks:
  AC-1: APTO
  AC-2: OPEN
"#;
        let m = ValidacionManifest::from_yaml_or_json(raw).unwrap();
        assert_eq!(m.checks.len(), 2);
        assert!(m.checks.iter().any(|c| c.id == "AC-1" && c.result == "APTO"));
        assert!(m.checks.iter().any(|c| c.id == "AC-2" && c.result == "OPEN"));
        assert!(m.non_blocking_findings.is_empty());
        let yaml = m.to_canonical_yaml().unwrap();
        assert!(yaml.contains("id:"));
        let round = ValidacionManifest::from_yaml_or_json(&yaml).unwrap();
        assert_eq!(round.checks.len(), 2);
    }

    #[test]
    fn deserializes_non_blocking_findings() {
        let raw = r#"
global: APTO
checks:
  foo: NO_APTO
  bar: APTO
non_blocking_findings:
  - foo
"#;
        let m = ValidacionManifest::from_yaml_or_json(raw).unwrap();
        assert_eq!(m.non_blocking_findings, vec!["foo".to_string()]);
        assert_eq!(m.global.as_deref(), Some("APTO"));
    }

    #[test]
    fn na_parses_as_not_applicable_and_closed() {
        assert_eq!(CheckResult::parse("N/A"), CheckResult::NotApplicable);
        assert_eq!(CheckResult::parse("n/a"), CheckResult::NotApplicable);
        assert!(CheckResult::parse("N/A").is_closed());
        assert!(CheckResult::parse("NOT_APPLICABLE").is_closed());
    }

    #[test]
    fn spanish_no_aplicable_parses_closed() {
        assert_eq!(CheckResult::parse("NO_APLICABLE"), CheckResult::NotApplicable);
        assert_eq!(CheckResult::parse("no-aplicable"), CheckResult::NotApplicable);
        assert_eq!(CheckResult::parse("No Aplicable"), CheckResult::NotApplicable);
        assert!(CheckResult::parse("NO_APLICABLE").is_closed());
        assert_eq!(CheckResult::parse("NO_APTO"), CheckResult::NoApto);
        assert!(!CheckResult::parse("NO_APTO").is_closed());
    }

    #[test]
    fn skipped_parses_as_not_applicable_and_closed() {
        assert_eq!(CheckResult::parse("SKIPPED"), CheckResult::NotApplicable);
        assert_eq!(CheckResult::parse("skipped"), CheckResult::NotApplicable);
        assert_eq!(CheckResult::parse("SKIPPED_ABSENT"), CheckResult::NotApplicable);
        assert_eq!(CheckResult::parse("skipped_absent"), CheckResult::NotApplicable);
        assert!(CheckResult::parse("SKIPPED").is_closed());
        assert!(CheckResult::parse("SKIPPED_ABSENT").is_closed());
    }

    #[test]
    fn skipped_check_not_listed_as_open() {
        let m = ValidacionManifest {
            checks: vec![CheckEntry {
                id: "RUNTIME_BINARY_PARITY".into(),
                name: "parity".into(),
                result: "SKIPPED".into(),
            }],
            validated_base_sha: None,
            validated_head_sha: None,
            validated_tree_sha: None,
            diff_digest: None,
            global: Some("APTO".into()),
            non_blocking_findings: Vec::new(),
        };
        assert!(m.open_check_ids().is_empty());
    }

    #[test]
    fn fail_and_pending_ci_still_open() {
        assert!(!CheckResult::parse("FAIL").is_closed());
        assert!(!CheckResult::parse("PENDING_CI").is_closed());
        assert!(!CheckResult::parse("WEIRD_UNKNOWN").is_closed());
    }

    #[test]
    fn open_check_ids_skip_not_applicable() {
        let m = ValidacionManifest {
            checks: vec![
                CheckEntry {
                    id: "DOC_PLAN".into(),
                    name: "plan".into(),
                    result: "N/A".into(),
                },
                CheckEntry {
                    id: "AC-1".into(),
                    name: "persist".into(),
                    result: "APTO".into(),
                },
            ],
            validated_base_sha: None,
            validated_head_sha: None,
            validated_tree_sha: None,
            diff_digest: None,
            global: Some("APTO".into()),
            non_blocking_findings: Vec::new(),
        };
        assert_eq!(m.open_check_ids(), Vec::<String>::new());
    }

    #[test]
    fn serializes_sequence_canonical() {
        let m = ValidacionManifest {
            checks: vec![CheckEntry {
                id: "AC-1".into(),
                name: "persist".into(),
                result: "APTO".into(),
            }],
            validated_base_sha: None,
            validated_head_sha: None,
            validated_tree_sha: None,
            diff_digest: None,
            global: Some("APTO".into()),
            non_blocking_findings: Vec::new(),
        };
        let yaml = m.to_canonical_yaml().unwrap();
        assert!(yaml.contains("AC-1"));
        assert!(!yaml.contains("AC-1: APTO"));
    }
}
