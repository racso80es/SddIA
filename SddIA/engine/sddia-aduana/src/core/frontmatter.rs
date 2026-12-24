//! Parser YAML frontmatter de genomas `.md` (D-FM).

use serde_yaml::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub fn parse_frontmatter(md_path: &Path) -> Result<HashMap<String, Value>, String> {
    let text = fs::read_to_string(md_path)
        .map_err(|e| format!("read_to_string {}: {e}", md_path.display()))?;
    let parts: Vec<&str> = text.split("---").collect();
    if parts.len() < 3 {
        return Ok(HashMap::new());
    }
    let fm: Value = serde_yaml::from_str(parts[1].trim()).map_err(|e| e.to_string())?;
    match fm {
        Value::Mapping(m) => {
            let mut out = HashMap::new();
            for (k, v) in m {
                if let Some(key) = k.as_str() {
                    out.insert(key.to_string(), v);
                }
            }
            Ok(out)
        }
        _ => Ok(HashMap::new()),
    }
}