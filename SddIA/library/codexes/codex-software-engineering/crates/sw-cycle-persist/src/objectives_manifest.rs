//! ObjectivesManifest — criterios tipados desde objectives.md / YAML (AC-4).

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CriterionEntry {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ObjectivesManifest {
    #[serde(default)]
    pub criteria: Vec<CriterionEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature_name: Option<String>,
}

impl ObjectivesManifest {
    pub fn from_yaml_or_json(raw: &str) -> Result<Self, String> {
        // Prefer frontmatter between ---
        let body = extract_frontmatter(raw).unwrap_or(raw);
        let value: Value = if let Ok(v) = serde_json::from_str(body) {
            v
        } else {
            serde_yaml::from_str(body).map_err(|e| format!("objectives parse: {e}"))?
        };
        Self::from_value(value)
    }

    pub fn from_value(value: Value) -> Result<Self, String> {
        // Acepta `criteria: [...]` o lista derivada de claves acceptance-like.
        if let Some(obj) = value.as_object() {
            if obj.contains_key("criteria") {
                return serde_json::from_value(value)
                    .map_err(|e| format!("ObjectivesManifest: {e}"));
            }
            // Frontmatter mínimo sin criteria → vacío tipado.
            let feature_name = obj
                .get("feature_name")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            return Ok(Self {
                criteria: Vec::new(),
                feature_name,
            });
        }
        Err("objectives: se esperaba objeto".into())
    }

    pub fn open_ids(&self) -> Vec<String> {
        self.criteria
            .iter()
            .filter(|c| {
                let s = c.status.trim().to_ascii_uppercase();
                s.is_empty() || s == "OPEN" || s == "PENDING"
            })
            .map(|c| c.id.clone())
            .collect()
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_criteria_yaml() {
        let raw = r#"
criteria:
  - id: AC-1
    name: persist
    status: OPEN
  - id: AC-2
    name: sha
    status: CLOSED
"#;
        let m = ObjectivesManifest::from_yaml_or_json(raw).unwrap();
        assert_eq!(m.open_ids(), vec!["AC-1".to_string()]);
    }
}
