//! Construcción genérica de stdin JSON para cápsulas desde `phase_invocations` (process-contract §3.1).

use crate::core::resolver::load_process_def;
use serde_json::{Map, Value};
use std::path::Path;

fn phase_invocations_from_process(repo: &Path, process_name: &str) -> Option<Value> {
    let (_, def, _) = load_process_def(repo, process_name).ok()?;
    def.get("phase_invocations")
        .and_then(|v| serde_json::to_value(v).ok())
}

fn invocations_for_phase(inv: &Value, phase_name: &str) -> Option<Value> {
    let arr = inv.as_array()?;
    for block in arr {
        let pname = block
            .get("phase_name")
            .and_then(|v| v.as_str())
            .map(str::trim)?;
        if pname == phase_name.trim() {
            return block.get("invocations").cloned();
        }
    }
    None
}

fn resolve_from_process_input(inputs: &Value, key: &str) -> Option<Value> {
    let k = key.trim();
    if k.is_empty() {
        return None;
    }
    inputs.get(k).cloned()
}

fn resolve_from_process_inputs(inputs: &Value, keys: &[Value]) -> Value {
    let mut map = Map::new();
    let mut names: Vec<String> = keys
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    names.sort();
    for k in names {
        if let Some(v) = inputs.get(&k) {
            map.insert(k, v.clone());
        }
    }
    Value::Object(map)
}

fn build_from_stdin_spec(spec: &Value, inputs: &Value, state: &Value) -> Result<Value, String> {
    if let Some(literal) = spec.as_object() {
        if literal.contains_key("from_process_input") {
            let key = literal
                .get("from_process_input")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            return resolve_from_process_input(inputs, key)
                .ok_or_else(|| format!("from_process_input missing: {key}"));
        }
        if let Some(arr) = literal.get("from_process_inputs").and_then(|v| v.as_array()) {
            return Ok(resolve_from_process_inputs(inputs, arr));
        }
        if let Some(key) = literal.get("from_process_state").and_then(|v| v.as_str()) {
            let k = key.trim();
            if k == "workspace_path" {
                return state
                    .get("workspace_path")
                    .cloned()
                    .or_else(|| inputs.get("workspace_path").cloned())
                    .ok_or_else(|| "workspace_path missing in state".into());
            }
            return state
                .get(k)
                .cloned()
                .ok_or_else(|| format!("from_process_state missing: {k}"));
        }
    }
    if let Some(obj) = spec.as_object() {
        let mut out = Map::new();
        for (k, v) in obj {
            if k == "from_process_input"
                || k == "from_process_inputs"
                || k == "from_process_state"
                || k == "json_dumps"
            {
                continue;
            }
            let built = if v.is_object()
                && (v.get("from_process_input").is_some()
                    || v.get("from_process_inputs").is_some()
                    || v.get("from_process_state").is_some())
            {
                build_from_stdin_spec(v, inputs, state)?
            } else {
                v.clone()
            };
            out.insert(k.clone(), built);
        }
        return Ok(Value::Object(out));
    }
    Err("stdin_spec vacío o no soportado".into())
}

/// Si la fase declara `phase_invocations` para `capsule_id`, devuelve el stdin JSON resuelto.
pub fn resolve_invocation_payload(
    repo: &Path,
    process_name: &str,
    phase_name: &str,
    capsule_id: &str,
    inputs: &Value,
    state: &Value,
) -> Option<Value> {
    if process_name.trim().is_empty() || phase_name.trim().is_empty() {
        return None;
    }
    let inv = phase_invocations_from_process(repo, process_name)?;
    let invocations = invocations_for_phase(&inv, phase_name)?.as_array()?.clone();
    for item in &invocations {
        let cap = item.get("capsule").and_then(|v| v.as_str()).unwrap_or("");
        if cap != capsule_id {
            continue;
        }
        if let Some(lit) = item.get("stdin_json") {
            if lit.is_object() || lit.is_array() {
                return Some(lit.clone());
            }
        }
        if let Some(spec) = item.get("stdin_spec") {
            return build_from_stdin_spec(spec, inputs, state).ok();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;

    fn write_md(root: &Path, rel: &str, body: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        let mut f = std::fs::File::create(p).unwrap();
        f.write_all(body.as_bytes()).unwrap();
    }

    #[test]
    fn resolves_stdin_json_for_phase() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_md(
            root,
            "SddIA/core/cumulo.paths.json",
            r#"{"directories":{"process":"SddIA/process"}}"#,
        );
        write_md(
            root,
            "SddIA/process/demo-audit.md",
            r#"---
name: demo-audit
uuid: "11111111-1111-4111-8111-111111111111"
version: "1.0.0"
contract: process-contract v1.4.0
context: quality-assurance
phase_invocations:
  - phase_name: Snap
    invocations:
      - capsule: tool:sddia-audit-kit
        stdin_json:
          meta:
            schemaVersion: "2.0"
            entityKind: tool
            entityId: sddia-audit-kit
          request:
            op: snapshot
phases:
  - name: Snap
    id: snap
---
"#,
        );
        let payload = resolve_invocation_payload(
            root,
            "demo-audit",
            "Snap",
            "tool:sddia-audit-kit",
            &json!({}),
            &json!({}),
        )
        .expect("payload");
        assert_eq!(
            payload["request"]["op"],
            json!("snapshot")
        );
    }
}