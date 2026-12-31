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

fn resolve_from_process_input(inputs: &Value, key: &str) -> Result<Value, String> {
    let k = key.trim();
    if k.is_empty() {
        return Err("from_process_input: clave vacía".into());
    }
    inputs
        .get(k)
        .cloned()
        .ok_or_else(|| format!("from_process_input missing: {k}"))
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

fn workspace_rel_path(inputs: &Value, state: &Value) -> Result<String, String> {
    state
        .get("workspace_path")
        .and_then(|v| v.as_str())
        .or_else(|| inputs.get("workspace_path").and_then(|v| v.as_str()))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| "workspace_path missing in state".into())
}

fn validate_workspace_filename(name: &str) -> Result<(), String> {
    let n = name.trim();
    if n.is_empty() || n.contains('/') || n.contains('\\') || n.contains("..") {
        return Err("or_workspace_file: nombre inválido".into());
    }
    Ok(())
}

fn read_workspace_artifact(
    repo: &Path,
    inputs: &Value,
    state: &Value,
    name: &str,
) -> Result<Value, String> {
    validate_workspace_filename(name)?;
    let rel_ws = workspace_rel_path(inputs, state)?;
    let path = repo.join(&rel_ws).join(name.trim());
    let raw = std::fs::read_to_string(&path).map_err(|_| {
        format!("PHASE2_ARTIFACT_MISSING: {rel_ws}/{name}")
    })?;
    if name.trim().ends_with(".json") {
        serde_json::from_str(&raw).map_err(|e| format!("workspace JSON inválido ({name}): {e}"))
    } else {
        Ok(Value::String(raw))
    }
}

fn resolve_input_or_workspace_file(
    repo: &Path,
    inputs: &Value,
    state: &Value,
    input_key: &str,
    file_name: &str,
) -> Result<Value, String> {
    if let Some(v) = inputs.get(input_key) {
        if !v.is_null() {
            return Ok(v.clone());
        }
    }
    read_workspace_artifact(repo, inputs, state, file_name)
}

fn is_marker_object(obj: &Map<String, Value>) -> bool {
    obj.contains_key("from_process_input")
        || obj.contains_key("from_process_inputs")
        || obj.contains_key("from_process_state")
        || obj.contains_key("or_workspace_file")
}

fn build_from_stdin_spec(
    repo: &Path,
    spec: &Value,
    inputs: &Value,
    state: &Value,
) -> Result<Value, String> {
    if let Some(s) = spec.as_str() {
        return Ok(Value::String(s.to_string()));
    }
    if let Some(n) = spec.as_number() {
        return Ok(Value::Number(n.clone()));
    }
    if let Some(b) = spec.as_bool() {
        return Ok(Value::Bool(b));
    }
    if let Some(arr) = spec.as_array() {
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            out.push(build_from_stdin_spec(repo, item, inputs, state)?);
        }
        return Ok(Value::Array(out));
    }
    if let Some(obj) = spec.as_object() {
        if let (Some(input_key), Some(file_name)) = (
            obj.get("from_process_input").and_then(|v| v.as_str()),
            obj.get("or_workspace_file").and_then(|v| v.as_str()),
        ) {
            return resolve_input_or_workspace_file(repo, inputs, state, input_key, file_name);
        }
        if obj.len() == 1 {
            if let Some(key) = obj.get("from_process_input").and_then(|v| v.as_str()) {
                return resolve_from_process_input(inputs, key);
            }
        }
        if let Some(arr) = obj.get("from_process_inputs").and_then(|v| v.as_array()) {
            return Ok(resolve_from_process_inputs(inputs, arr));
        }
        if let Some(key) = obj.get("from_process_state").and_then(|v| v.as_str()) {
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
        if is_marker_object(obj) {
            return Err("stdin_spec: marcador incompleto".into());
        }
        let mut out = Map::new();
        for (k, v) in obj {
            if k == "json_dumps" {
                continue;
            }
            out.insert(k.clone(), build_from_stdin_spec(repo, v, inputs, state)?);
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
) -> Result<Option<Value>, String> {
    if process_name.trim().is_empty() || phase_name.trim().is_empty() {
        return Ok(None);
    }
    let Some(inv) = phase_invocations_from_process(repo, process_name) else {
        return Ok(None);
    };
    let Some(invocations) = invocations_for_phase(&inv, phase_name) else {
        return Ok(None);
    };
    let Some(arr) = invocations.as_array() else {
        return Ok(None);
    };
    for item in arr {
        let cap = item.get("capsule").and_then(|v| v.as_str()).unwrap_or("");
        if cap != capsule_id {
            continue;
        }
        if let Some(lit) = item.get("stdin_json") {
            if lit.is_object() || lit.is_array() {
                return Ok(Some(lit.clone()));
            }
        }
        if let Some(spec) = item.get("stdin_spec") {
            return build_from_stdin_spec(repo, spec, inputs, state).map(Some);
        }
    }
    Ok(None)
}
