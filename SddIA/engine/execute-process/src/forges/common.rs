//! Utilidades compartidas de forja (paridad `execute_process_forges.py`).

use crate::engine::crypto_broker;
use regex::Regex;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn required_str(inputs: &Value, key: &str) -> Result<String, String> {
    match inputs.get(key).and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => Ok(s.trim().to_string()),
        _ => Err(format!("{key} requerido")),
    }
}

pub fn optional_str(inputs: &Value, key: &str) -> Option<String> {
    inputs
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub fn str_field(inputs: &Value, key: &str, default: &str) -> String {
    optional_str(inputs, key).unwrap_or_else(|| default.to_string())
}

/// Resuelve `lifecycle_operation` aceptando `"operation"` como alias (D-E2: canónico prevalece).
pub fn resolve_lifecycle_operation(inputs: &Value, default: &str) -> String {
    optional_str(inputs, "lifecycle_operation")
        .or_else(|| optional_str(inputs, "operation"))
        .unwrap_or_else(|| default.to_string())
}

/// Hash SHA-256 prefijado (`sha256:<hex>`) sobre texto UTF-8 arbitrario.
pub fn sha256_text(text: &str) -> String {
    format!("sha256:{:x}", Sha256::digest(text.as_bytes()))
}

/// JSON canónico: claves ordenadas, separadores `,` `:` sin espacios (paridad Python).
pub fn canon_json_sorted(value: &Value) -> String {
    let sorted = sort_json(value);
    serde_json::to_string(&sorted).expect("canon json")
}

fn sort_json(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            let mut out = Map::new();
            for k in keys {
                if let Some(v) = map.get(&k) {
                    out.insert(k, sort_json(v));
                }
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(sort_json).collect()),
        other => other.clone(),
    }
}

pub fn crypto_raw(repo: &Path, request: &Value) -> Result<Value, String> {
    let out = crypto_broker::run(repo, &json!({ "crypto_request": request }))?;
    out.get("crypto_response")
        .cloned()
        .ok_or_else(|| "crypto_response ausente".into())
}

pub fn generate_uuid(repo: &Path) -> Result<String, String> {
    if let Ok(fixed) = std::env::var("SDDIA_FORGE_LAB_UUID") {
        let t = fixed.trim();
        if !t.is_empty() {
            return Ok(t.to_string());
        }
    }
    let resp = crypto_raw(
        repo,
        &json!({"operation": "GENERATE_UUID", "target_payload": null}),
    )?;
    if let Some(s) = resp.as_str() {
        return Ok(s.to_string());
    }
    resp.get("result")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .ok_or_else(|| "GENERATE_UUID sin resultado".into())
}

pub fn sha256_hex(repo: &Path, payload: &str) -> Result<String, String> {
    if let Ok(fixed) = std::env::var("SDDIA_FORGE_LAB_SHA256") {
        let t = fixed.trim();
        if !t.is_empty() {
            return Ok(t.to_string());
        }
    }
    match crypto_raw(
        repo,
        &json!({
            "operation": "GENERATE_SHA256",
            "target_type": "STRING",
            "target_payload": payload,
        }),
    ) {
        Ok(resp) => {
            if let Some(s) = resp.as_str() {
                return Ok(s.to_string());
            }
            if let Some(s) = resp.get("result").and_then(|v| v.as_str()) {
                return Ok(s.to_string());
            }
            Err("GENERATE_SHA256 sin resultado".into())
        }
        Err(_) => {
            let digest = Sha256::digest(payload.as_bytes());
            Ok(format!("{digest:x}"))
        }
    }
}

pub fn sha256_canon(repo: &Path, canon: &Value) -> Result<String, String> {
    let hex = sha256_hex(repo, &canon_json_sorted(canon))?;
    Ok(format!("sha256:{hex}"))
}

pub fn capability_name(name: &str) -> String {
    let cap = name.replace('-', "_");
    let cap = if cap.len() > 32 { cap[..32].to_string() } else { cap };
    if cap.is_empty() {
        "entity-cap".into()
    } else {
        cap
    }
}

/// Paridad `execute_process_core.parse_frontmatter` (campos usados por forjas).
/// Usa el parser Core (`split("---")`) para soportar valores como `workspace_template: …/---`.
pub fn parse_frontmatter(path: &Path) -> Result<Map<String, Value>, String> {
    let raw = crate::core::parser::parse_frontmatter(path)?;
    let mut map = Map::new();
    for (k, v) in raw {
        let j = serde_json::to_value(&v).map_err(|e| e.to_string())?;
        map.insert(k, j);
    }
    Ok(map)
}

pub fn idempotent_forge_handoff(
    artifact: &Path,
    lifecycle: &str,
) -> Result<Option<Value>, String> {
    if lifecycle != "create" || !artifact.is_file() {
        return Ok(None);
    }
    let fm = parse_frontmatter(artifact)?;
    let uuid = fm
        .get("uuid")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty());
    let Some(uuid) = uuid else {
        return Ok(None);
    };
    Ok(Some(json!({
        "handoff_entity_uuid": uuid,
        "handoff_hash_signature_new": fm.get("hash_signature"),
        "handoff_hash_signature_old": null,
        "handoff_version": fm.get("version"),
        "idempotent": true,
    })))
}

/// Paridad `execute_process_forges._append_row`.
pub fn append_row(index_path: &Path, row: &str, name: &str) -> Result<(), String> {
    if !index_path.is_file() {
        return Ok(());
    }
    let idx = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
    if idx.contains(name) {
        return Ok(());
    }
    let lines: Vec<&str> = idx.split('\n').collect();
    for i in 0..lines.len() {
        let line = lines[i];
        if !line.starts_with('|') {
            continue;
        }
        if i + 1 >= lines.len() {
            break;
        }
        let sep_line = lines[i + 1].trim();
        if sep_line.chars().all(|c| matches!(c, '|' | '-' | ' ' | ':')) {
            let mut out: Vec<String> = lines.iter().map(|s| (*s).to_string()).collect();
            out.insert(i + 2, row.to_string());
            fs::write(index_path, out.join("\n") + "\n").map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    fs::write(index_path, format!("{}\n{row}\n", idx.trim_end()))
        .map_err(|e| e.to_string())
}

/// Quita la fila `` `{name}.md` `` del catálogo. Idempotente si no está.
pub fn remove_catalog_row(index_path: &Path, name: &str) -> Result<bool, String> {
    if !index_path.is_file() {
        return Ok(false);
    }
    let needle = format!("`{name}.md`");
    let idx = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
    let mut removed = false;
    let kept: Vec<&str> = idx
        .lines()
        .filter(|line| {
            let hit = line.contains(&needle);
            if hit {
                removed = true;
            }
            !hit
        })
        .collect();
    if removed {
        let mut out = kept.join("\n");
        if idx.ends_with('\n') {
            out.push('\n');
        }
        fs::write(index_path, out).map_err(|e| e.to_string())?;
    }
    Ok(removed)
}

/// Sincroniza el censo del pie de `daemons/index.md` con las filas del catálogo (L-INDEX-CENSUS).
pub fn sync_daemons_index_census(index_path: &Path) -> Result<(), String> {
    if !index_path.is_file() {
        return Ok(());
    }
    let mut text = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if !t.starts_with("| `") || !t.contains(".md`") {
            continue;
        }
        if let Some(start) = t.find("| `") {
            let rest = &t[start + 3..];
            if let Some(end) = rest.find(".md`") {
                names.push(rest[..end].to_string());
            }
        }
    }
    let n = names.len();
    let list = names.join(", ");
    let sync_line = format!("- **Sincronización:** {n} Centinelas catalogados ({list}).");
    if let Some(idx) = text.find("- **Sincronización:**") {
        if let Some(end) = text[idx..].find('\n') {
            text.replace_range(idx..idx + end, &sync_line);
        }
    }
    fs::write(index_path, text).map_err(|e| e.to_string())
}

pub fn sha256_phases_integrity(phases: &Value) -> String {
    let canon = canon_json_sorted(phases);
    let digest = Sha256::digest(canon.as_bytes());
    format!("sha256:{digest:x}")
}

pub fn refresh_process_hash(process_path: &Path) -> Result<(Option<String>, String), String> {
    let fm = parse_frontmatter(process_path)?;
    let old_hash = fm
        .get("hash_signature")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let phases = fm
        .get("phases")
        .cloned()
        .unwrap_or_else(|| json!([{"name": "Fase inicial", "intent": "update"}]));
    let new_hash = sha256_phases_integrity(&phases);
    let mut text = fs::read_to_string(process_path).map_err(|e| e.to_string())?;
    if old_hash.is_some() {
        static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        let re = RE.get_or_init(|| Regex::new(r"(?m)^hash_signature:\s*.+$").expect("regex"));
        text = re
            .replace(&text, format!("hash_signature: \"{new_hash}\""))
            .into_owned();
    }
    fs::write(process_path, text).map_err(|e| e.to_string())?;
    Ok((old_hash, new_hash))
}

/// SemVer patch bump (`1.2.0` → `1.2.1`).
pub fn bump_semver_patch(version: &str) -> String {
    let trimmed = version.trim();
    let parts: Vec<&str> = trimmed.split('.').collect();
    match parts.as_slice() {
        [maj, min, pat, ..] => {
            let patch: u64 = pat
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap_or(0);
            format!("{maj}.{min}.{}", patch + 1)
        }
        [maj, min] => format!("{maj}.{min}.1"),
        [maj] if !maj.is_empty() => format!("{maj}.0.1"),
        _ => "1.0.1".into(),
    }
}

fn split_md_frontmatter(text: &str) -> Result<(String, String), String> {
    let trimmed = text.strip_prefix('\u{feff}').unwrap_or(text).trim_start();
    if !trimmed.starts_with("---") {
        return Err("frontmatter ausente (sin delimitador inicial)".to_string());
    }
    let after_open = trimmed
        .trim_start_matches("---")
        .trim_start_matches(['\n', '\r']);
    let end = after_open
        .find("\n---\n")
        .or_else(|| after_open.find("\n---\r\n"))
        .ok_or("cierre frontmatter ausente (línea ---)")?;
    let yaml = after_open[..end].trim().to_string();
    let mut body = after_open[end..].to_string();
    if let Some(rest) = body.strip_prefix("\n---\n") {
        body = rest.to_string();
    } else if let Some(rest) = body.strip_prefix("\n---\r\n") {
        body = rest.to_string();
    }
    Ok((yaml, body.trim_start_matches('\n').to_string()))
}

fn join_md_frontmatter(yaml: &str, body: &str) -> String {
    let yaml = yaml.trim_end_matches('\n');
    let body = body.trim_start_matches('\n');
    format!("---\n{yaml}\n---\n\n{body}")
}

/// Resultado de patch update con `process_phases`.
pub struct ProcessPhasesPatchResult {
    pub entity_uuid: String,
    pub old_hash: Option<String>,
    pub new_hash: String,
    pub old_version: String,
    pub new_version: String,
}

/// Update canónico: reemplaza `phases` + bump version + `hash_signature`.
/// Preserva uuid/name/outputs/phase_invocations/context/workspace_template y cuerpo MD.
/// Si `inputs` es `Some`, reemplaza la clave `inputs` del frontmatter.
pub fn patch_process_phases_update(
    process_path: &Path,
    phases: &Value,
    process_version: Option<&str>,
    inputs: Option<&Value>,
    workspace_template: Option<&str>,
    process_context: Option<&Value>,
) -> Result<ProcessPhasesPatchResult, String> {
    if !phases.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
        return Err("process_phases debe ser array no vacío".into());
    }
    let text = fs::read_to_string(process_path).map_err(|e| e.to_string())?;
    let (yaml, body) = split_md_frontmatter(&text)?;
    let fm_val: Value = serde_yaml::from_str(&yaml).map_err(|e| e.to_string())?;
    let mut map = match fm_val {
        Value::Object(m) => m,
        _ => return Err("frontmatter no es objeto YAML".into()),
    };

    let entity_uuid = map
        .get("uuid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if entity_uuid.is_empty() {
        return Err("uuid ausente en frontmatter".into());
    }
    let old_hash = map
        .get("hash_signature")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let old_version = map
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0.0")
        .to_string();
    let new_version = process_version
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| bump_semver_patch(&old_version));
    let new_hash = sha256_phases_integrity(phases);

    map.insert("phases".into(), phases.clone());
    if let Some(ins) = inputs {
        map.insert("inputs".into(), ins.clone());
    }
    if let Some(wt) = workspace_template.filter(|s| !s.is_empty()) {
        map.insert("workspace_template".into(), Value::String(wt.to_string()));
    }
    if let Some(ctx) = process_context.filter(|c| !c.is_null()) {
        map.insert("context".into(), ctx.clone());
    }
    map.insert("version".into(), Value::String(new_version.clone()));
    map.insert("hash_signature".into(), Value::String(new_hash.clone()));

    let yaml_out = serde_yaml::to_string(&Value::Object(map)).map_err(|e| e.to_string())?;
    // serde_yaml may emit a leading "---\n"; strip for double-fence safety
    let yaml_out = yaml_out
        .strip_prefix("---\n")
        .unwrap_or(&yaml_out)
        .trim_end()
        .to_string();
    let body = body.trim_start_matches('\n');
    let mut out = format!("---\n{yaml_out}\n---\n\n{body}");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    fs::write(process_path, out).map_err(|e| e.to_string())?;

    Ok(ProcessPhasesPatchResult {
        entity_uuid,
        old_hash,
        new_hash,
        old_version,
        new_version,
    })
}

/// Update solo de `outputs`: preserva `phases`, `hash_signature`, uuid y cuerpo.
pub fn patch_process_outputs_update(
    process_path: &Path,
    outputs: &Value,
    process_version: Option<&str>,
) -> Result<ProcessPhasesPatchResult, String> {
    if !outputs.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
        return Err("process_outputs debe ser array no vacío".into());
    }
    let text = fs::read_to_string(process_path).map_err(|e| e.to_string())?;
    let (yaml, body) = split_md_frontmatter(&text)?;
    let fm_val: Value = serde_yaml::from_str(&yaml).map_err(|e| e.to_string())?;
    let mut map = match fm_val {
        Value::Object(m) => m,
        _ => return Err("frontmatter no es objeto YAML".into()),
    };

    let entity_uuid = map
        .get("uuid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if entity_uuid.is_empty() {
        return Err("uuid ausente en frontmatter".into());
    }
    let old_hash = map
        .get("hash_signature")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let old_version = map
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0.0")
        .to_string();
    let new_version = process_version
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| bump_semver_patch(&old_version));
    let new_hash = old_hash.clone().unwrap_or_else(|| {
        map.get("phases")
            .map(sha256_phases_integrity)
            .unwrap_or_else(|| "sha256:0".into())
    });

    map.insert("outputs".into(), outputs.clone());
    map.insert("version".into(), Value::String(new_version.clone()));
    map.insert(
        "hash_signature".into(),
        Value::String(new_hash.clone()),
    );

    let yaml_out = serde_yaml::to_string(&Value::Object(map)).map_err(|e| e.to_string())?;
    let yaml_out = yaml_out
        .strip_prefix("---\n")
        .unwrap_or(&yaml_out)
        .trim_end()
        .to_string();
    let body = body.trim_start_matches('\n');
    let mut out = format!("---\n{yaml_out}\n---\n\n{body}");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    fs::write(process_path, out).map_err(|e| e.to_string())?;

    Ok(ProcessPhasesPatchResult {
        entity_uuid,
        old_hash,
        new_hash,
        old_version,
        new_version,
    })
}

/// Actualiza columna Versión en `process/index.md` para `name`.
pub fn update_process_index_version(
    index_path: &Path,
    name: &str,
    new_version: &str,
) -> Result<(), String> {
    if !index_path.is_file() {
        return Ok(());
    }
    let idx = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
    let mut changed = false;
    let mut lines: Vec<String> = Vec::new();
    for line in idx.lines() {
        if !line.starts_with('|') {
            lines.push(line.to_string());
            continue;
        }
        let cols: Vec<&str> = line.split('|').collect();
        // | Name | UUID | Versión | ... → cols[1]=Name
        if cols.len() >= 4 && cols[1].trim() == name {
            let mut new_cols: Vec<String> = cols.iter().map(|c| (*c).to_string()).collect();
            new_cols[3] = format!(" {new_version} ");
            let rebuilt = new_cols.join("|");
            if rebuilt != *line {
                changed = true;
            }
            lines.push(rebuilt);
        } else {
            lines.push(line.to_string());
        }
    }
    if changed {
        let mut out = lines.join("\n");
        if idx.ends_with('\n') && !out.ends_with('\n') {
            out.push('\n');
        }
        fs::write(index_path, out).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn format_action_io_yaml(key: &str, items: &Value) -> String {
    let Some(arr) = items.as_array() else {
        return format!("{key}: []\n");
    };
    if arr.is_empty() {
        return format!("{key}: []\n");
    }
    let mut lines = vec![format!("{key}:")];
    for item in arr {
        if let Some(obj) = item.as_object() {
            for (k, v) in obj {
                let desc = v.as_str().unwrap_or("");
                lines.push(format!("  - \"{k}\": \"{desc}\""));
            }
        }
    }
    lines.join("\n") + "\n"
}

fn format_capabilities_yaml(caps: &Value) -> String {
    let Some(arr) = caps.as_array() else {
        return "capabilities: []\n".to_string();
    };
    if arr.is_empty() {
        return "capabilities: []\n".to_string();
    }
    let mut lines = vec!["capabilities:".to_string()];
    for c in arr {
        if let Some(s) = c.as_str() {
            lines.push(format!("  - \"{s}\""));
        }
    }
    lines.join("\n") + "\n"
}

fn action_integrity_hash(
    name: &str,
    version: &str,
    context: &str,
    inputs: &Value,
    outputs: &Value,
    body: &str,
) -> String {
    let payload = json!({
        "name": name,
        "version": version,
        "context": context,
        "inputs": inputs,
        "outputs": outputs,
        "body": body.trim(),
    });
    let canon = canon_json_sorted(&payload);
    let mut hasher = Sha256::new();
    hasher.update(canon.as_bytes());
    format!("sha256:{:x}", hasher.finalize())
}

fn hash_from_existing_action(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    format!("sha256:{:x}", hasher.finalize())
}

/// Resultado de patch update de acción.
pub struct ActionContentPatchResult {
    pub entity_uuid: String,
    pub old_hash: String,
    pub new_hash: String,
    pub old_version: String,
    pub new_version: String,
    pub context: String,
    pub capabilities: Value,
}

fn is_top_level_yaml_key(line: &str, key: &str) -> bool {
    line.strip_prefix(key)
        .map_or(false, |rest| rest.starts_with(':'))
}

/// Sustituye el bloque de la clave raíz `key` (línea `key:` + líneas indentadas o `- ` de lista)
/// por `block`; si la clave no existe, la añade al final. El resto del YAML queda intacto.
pub fn replace_yaml_key_block(yaml: &str, key: &str, block: &str) -> String {
    let block = block.trim_end_matches('\n');
    let mut out: Vec<String> = Vec::new();
    let mut replaced = false;
    let mut in_block = false;
    for line in yaml.lines() {
        if in_block {
            if line.starts_with(' ') || line.starts_with('\t') || line.starts_with("- ") || line == "-" {
                continue;
            }
            in_block = false;
        }
        if !replaced && is_top_level_yaml_key(line, key) {
            out.extend(block.lines().map(str::to_string));
            replaced = true;
            in_block = true;
            continue;
        }
        out.push(line.to_string());
    }
    if !replaced {
        out.extend(block.lines().map(str::to_string));
    }
    out.join("\n")
}

fn contract_semver(contract: &str) -> Option<String> {
    contract
        .rsplit_once(" v")
        .map(|(_, v)| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn contract_slug(contract: &str) -> &str {
    contract
        .split_whitespace()
        .next()
        .unwrap_or(contract)
        .trim()
}

/// Resuelve la versión del contrato de acciones: input explícito, sufijo SemVer en FM, o SSOT `actions-contract.md`.
fn resolve_actions_contract_version(
    repo: &Path,
    map: &serde_json::Map<String, Value>,
    inputs: &Value,
) -> Result<Option<String>, String> {
    if let Some(v) = optional_str(inputs, "actions_contract_version") {
        return Ok(Some(v));
    }
    if let Some(cv) = map
        .get("contract")
        .and_then(|v| v.as_str())
        .and_then(contract_semver)
    {
        return Ok(Some(cv));
    }
    let slug = map
        .get("contract")
        .and_then(|v| v.as_str())
        .map(contract_slug)
        .unwrap_or("");
    if slug == "actions-contract" {
        let contract_path = repo.join("SddIA/actions/actions-contract.md");
        let text = fs::read_to_string(&contract_path)
            .map_err(|e| format!("actions-contract.md: {e}"))?;
        let (yaml, _) = split_md_frontmatter(&text)?;
        let fm: Value = serde_yaml::from_str(&yaml).map_err(|e| e.to_string())?;
        if let Some(ver) = fm
            .get("contract_version")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Ok(Some(ver.to_string()));
        }
    }
    Ok(None)
}

fn is_uuid_v4(raw: &str) -> bool {
    let s = raw.trim().trim_matches(|c| c == '"' || c == '\'');
    uuid::Uuid::parse_str(s).map(|u| u.get_version_num() == 4).unwrap_or(false)
}

fn index_row_is_separator_or_header(cols: &[&str], match_col: usize) -> bool {
    if cols.len() <= match_col {
        return true;
    }
    let cell = cols[match_col].trim();
    if cell.is_empty() {
        return true;
    }
    let looks_sep = cols.iter().skip(1).filter(|c| !c.trim().is_empty()).all(|c| {
        let t = c.trim();
        !t.is_empty() && t.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')
    });
    if looks_sep {
        return true;
    }
    matches!(
        cell,
        "Name"
            | "UUID"
            | "uuid"
            | "Archivo fuente"
            | "Versión"
            | "version"
    )
}

fn index_cell_matches(cell: &str, match_value: &str) -> bool {
    let cell = cell.trim();
    let mv = match_value.trim();
    if cell == mv {
        return true;
    }
    let strip_ticks = |s: &str| -> String {
        s.trim()
            .trim_matches('`')
            .trim()
            .to_string()
    };
    let cell_bare = strip_ticks(cell);
    let mv_bare = strip_ticks(mv);
    if !cell_bare.is_empty() && cell_bare == mv_bare {
        return true;
    }
    let stem = |s: &str| -> String {
        let b = strip_ticks(s);
        b.strip_suffix(".md").unwrap_or(&b).to_string()
    };
    let cell_stem = stem(cell);
    let mv_stem = stem(mv);
    if !cell_stem.is_empty() && cell_stem == mv_stem {
        return true;
    }
    if cell == format!("`{mv_bare}`") || mv == format!("`{cell_bare}`") {
        return true;
    }
    if cell == format!("`{mv_stem}.md`") || mv == format!("`{cell_stem}.md`") {
        return true;
    }
    if cell_bare == format!("{mv_stem}.md") || mv_bare == format!("{cell_stem}.md") {
        return true;
    }
    false
}

/// Sustituye la celda UUID de una fila de índice markdown (layout parametrizado).
/// `match_col` / `uuid_col` son índices tras `split('|')` (col Name/Archivo = 1, UUID = 2).
pub fn sync_index_entity_uuid(
    index_path: &Path,
    match_col: usize,
    match_value: &str,
    uuid_col: usize,
    new_uuid: &str,
) -> Result<(), String> {
    if !index_path.is_file() {
        return Ok(());
    }
    let idx = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
    let mut changed = false;
    let mut matched = false;
    let mut lines: Vec<String> = Vec::with_capacity(idx.lines().count());
    let need = match_col.max(uuid_col);
    for line in idx.lines() {
        if !line.starts_with('|') {
            lines.push(line.to_string());
            continue;
        }
        let cols: Vec<&str> = line.split('|').collect();
        if cols.len() <= need || index_row_is_separator_or_header(&cols, match_col) {
            lines.push(line.to_string());
            continue;
        }
        if !index_cell_matches(cols[match_col], match_value) {
            lines.push(line.to_string());
            continue;
        }
        matched = true;
        let mut new_cols: Vec<String> = cols.iter().map(|c| (*c).to_string()).collect();
        new_cols[uuid_col] = format!(" `{new_uuid}` ");
        let new_row = new_cols.join("|");
        if line != new_row {
            changed = true;
        }
        lines.push(new_row);
    }
    if !matched {
        return Err(format!(
            "sync_index_entity_uuid: sin fila para match_value={match_value:?} en {}",
            index_path.display()
        ));
    }
    if changed {
        let mut out = lines.join("\n");
        if idx.ends_with('\n') {
            out.push('\n');
        }
        fs::write(index_path, out).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Migra el UUID de una entidad en disco: frontmatter, fila de índice y matriz `eda-coverage.json`.
pub fn migrate_entity_uuid_record(
    repo: &Path,
    index_path: &Path,
    match_col: usize,
    match_value: &str,
    artifact_path: &Path,
    new_uuid: &str,
) -> Result<Value, String> {
    if !is_uuid_v4(new_uuid) {
        return Err(format!(
            "entity_uuid_migrate debe ser UUID v4: {new_uuid}"
        ));
    }
    let text = fs::read_to_string(artifact_path).map_err(|e| e.to_string())?;
    let (yaml, body) = split_md_frontmatter(&text)?;
    let fm: Value = serde_yaml::from_str(&yaml).map_err(|e| e.to_string())?;
    let old_uuid = fm
        .get("uuid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .to_string();
    if old_uuid.is_empty() {
        return Err("uuid ausente en frontmatter para migración".into());
    }
    if old_uuid == new_uuid {
        return Ok(json!({
            "entity_uuid_old": old_uuid,
            "entity_uuid_new": new_uuid,
            "skipped": true,
        }));
    }
    let new_yaml = replace_yaml_key_block(&yaml, "uuid", &format!("uuid: \"{new_uuid}\""));
    let body_joined = if body.is_empty() {
        String::new()
    } else if body.ends_with('\n') {
        body
    } else {
        format!("{body}\n")
    };
    fs::write(artifact_path, join_md_frontmatter(&new_yaml, &body_joined))
        .map_err(|e| e.to_string())?;
    sync_index_entity_uuid(index_path, match_col, match_value, 2, new_uuid)?;
    crate::engine::eda_coverage::transfer_entity_coverage(repo, &old_uuid, new_uuid)?;
    Ok(json!({
        "entity_uuid_old": old_uuid,
        "entity_uuid_new": new_uuid,
    }))
}

/// Aplica `entity_uuid_migrate` del input si está presente.
pub fn apply_entity_uuid_migrate(
    repo: &Path,
    inputs: &Value,
    index_path: &Path,
    match_col: usize,
    match_value: &str,
    artifact_path: &Path,
) -> Result<Option<Value>, String> {
    let Some(new_uuid) = optional_str(inputs, "entity_uuid_migrate") else {
        return Ok(None);
    };
    Ok(Some(migrate_entity_uuid_record(
        repo,
        index_path,
        match_col,
        match_value,
        artifact_path,
        &new_uuid,
    )?))
}

/// Propaga metadatos de migración al handoff JSON de forja.
pub fn merge_migration_handoff(out: &mut Value, migration_meta: &Option<Value>) {
    if let Some(m) = migration_meta {
        if let Value::Object(base) = out {
            base.insert("entity_uuid_migration".into(), m.clone());
            if let Some(u) = m.get("entity_uuid_new").and_then(|v| v.as_str()) {
                base.insert("handoff_entity_uuid".into(), json!(u));
            }
        }
    }
}

/// Match típico de columna Archivo fuente en índices de agent/skill/suite/event.
pub fn index_archivo_md_match(name: &str) -> String {
    format!("`{name}.md`")
}

/// Sustituye la celda UUID de una fila de `actions/index.md` para `name`.
pub fn sync_action_index_entity_uuid(
    index_path: &Path,
    name: &str,
    new_uuid: &str,
) -> Result<(), String> {
    sync_index_entity_uuid(index_path, 1, name, 2, new_uuid)
}

/// Update canónico de acción: aplica solo los campos presentes en `inputs` y conserva el resto del
/// frontmatter existente (inputs/outputs/context/contract/capabilities y claves adicionales).
pub fn patch_action_content_update(
    repo: &Path,
    action_path: &Path,
    inputs: &Value,
) -> Result<ActionContentPatchResult, String> {
    let text = fs::read_to_string(action_path).map_err(|e| e.to_string())?;
    let (yaml, _old_body) = split_md_frontmatter(&text)?;
    let fm_val: Value = serde_yaml::from_str(&yaml).map_err(|e| e.to_string())?;
    let map = match fm_val {
        Value::Object(m) => m,
        _ => return Err("frontmatter no es objeto YAML".into()),
    };

    let name = map
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if name.is_empty() {
        return Err("name ausente en frontmatter".into());
    }
    let entity_uuid = map
        .get("uuid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if entity_uuid.is_empty() {
        return Err("uuid ausente en frontmatter".into());
    }

    let old_version = map
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0.0")
        .to_string();
    let new_version = optional_str(inputs, "action_version")
        .unwrap_or_else(|| bump_semver_patch(&old_version));

    let old_hash = map
        .get("hash_signature")
        .and_then(|v| v.as_str())
        .filter(|s| s.starts_with("sha256:"))
        .map(str::to_string)
        .unwrap_or_else(|| hash_from_existing_action(&text));

    let existing_context = map.get("context").and_then(|v| v.as_str()).map(str::to_string);
    let new_context = optional_str(inputs, "action_context");
    let context = new_context
        .clone()
        .or(existing_context)
        .ok_or("context ausente en frontmatter y no aportado en action_context")?;
    let resolved_contract_ver =
        resolve_actions_contract_version(repo, &map, inputs)?;
    if resolved_contract_ver.is_none() {
        return Err(
            "contract ausente en frontmatter y no aportado en actions_contract_version".into(),
        );
    }
    let new_contract_ver = resolved_contract_ver;

    let new_inputs = inputs.get("action_inputs").cloned();
    let new_outputs = inputs.get("action_outputs").cloned();
    let new_capabilities = inputs.get("action_capabilities").cloned();
    let action_inputs = new_inputs
        .clone()
        .or_else(|| map.get("inputs").cloned())
        .unwrap_or_else(|| json!([]));
    let action_outputs = new_outputs
        .clone()
        .or_else(|| map.get("outputs").cloned())
        .unwrap_or_else(|| json!([]));
    let capabilities = new_capabilities
        .clone()
        .or_else(|| map.get("capabilities").cloned())
        .unwrap_or_else(|| json!([]));

    let body = inputs
        .get("action_body")
        .and_then(|v| v.as_str())
        .or_else(|| inputs.get("orchestration_logic").and_then(|v| v.as_str()))
        .ok_or("action_body u orchestration_logic requerido para update")?
        .trim()
        .to_string();

    let new_hash = action_integrity_hash(
        &name,
        &new_version,
        &context,
        &action_inputs,
        &action_outputs,
        &body,
    );

    let mut new_yaml = replace_yaml_key_block(&yaml, "version", &format!("version: \"{new_version}\""));
    if let Some(ctx) = &new_context {
        new_yaml = replace_yaml_key_block(&new_yaml, "context", &format!("context: \"{ctx}\""));
    }
    if let Some(cv) = &new_contract_ver {
        new_yaml = replace_yaml_key_block(
            &new_yaml,
            "contract",
            &format!("contract: \"actions-contract v{cv}\""),
        );
    }
    if let Some(caps) = &new_capabilities {
        new_yaml = replace_yaml_key_block(&new_yaml, "capabilities", &format_capabilities_yaml(caps));
    }
    if let Some(v) = &new_inputs {
        new_yaml = replace_yaml_key_block(&new_yaml, "inputs", &format_action_io_yaml("inputs", v));
    }
    if let Some(v) = &new_outputs {
        new_yaml = replace_yaml_key_block(&new_yaml, "outputs", &format_action_io_yaml("outputs", v));
    }
    new_yaml = replace_yaml_key_block(
        &new_yaml,
        "hash_signature",
        &format!("hash_signature: \"{new_hash}\""),
    );

    fs::write(action_path, join_md_frontmatter(&new_yaml, &format!("{body}\n")))
        .map_err(|e| e.to_string())?;

    Ok(ActionContentPatchResult {
        entity_uuid,
        old_hash,
        new_hash,
        old_version,
        new_version,
        context,
        capabilities,
    })
}

/// Resumen de una línea para `actions/index.md` (evita celdas multilínea en tablas MD).
/// Toma el primer párrafo de la sección `## …Propósito…`; si no existe, el primer párrafo de prosa.
/// `None` si el texto no aporta prosa: el llamador conserva la descripción vigente.
pub fn sanitize_action_index_description(orchestration: &str) -> Option<String> {
    fn first_paragraph<'a>(lines: impl Iterator<Item = &'a str>) -> String {
        lines
            .map(str::trim)
            .skip_while(|l| l.is_empty())
            .take_while(|l| !l.is_empty() && !l.starts_with('#'))
            .collect::<Vec<_>>()
            .join(" ")
    }
    let lines: Vec<&str> = orchestration.lines().collect();
    let purpose_at = lines.iter().position(|l| {
        l.trim_start()
            .strip_prefix("## ")
            .map_or(false, |t| {
                let t = t.to_lowercase();
                t.contains("propósito") || t.contains("proposito") || t.contains("purpose")
            })
    });
    let mut para = match purpose_at {
        Some(i) => first_paragraph(lines[i + 1..].iter().copied()),
        None => String::new(),
    };
    if para.is_empty() {
        let start = lines
            .iter()
            .position(|l| {
                let t = l.trim();
                !t.is_empty() && !t.starts_with('#')
            })
            .unwrap_or(lines.len());
        para = first_paragraph(lines[start..].iter().copied());
    }
    let collapsed = para.split_whitespace().collect::<Vec<_>>().join(" ").replace('|', "/");
    if collapsed.is_empty() {
        return None;
    }
    Some(if collapsed.chars().count() <= 220 {
        collapsed
    } else {
        collapsed.chars().take(217).collect::<String>() + "..."
    })
}

fn format_index_capabilities(capabilities: &Value) -> String {
    capabilities
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .map(|c| format!("`{c}`"))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default()
}

/// Sincroniza la fila de `name` en `actions/index.md` (Versión, Context, Descripción, Capabilities).
/// Solo reescribe esa fila: conserva la celda UUID existente y el resto del fichero.
/// Con `description: None` mantiene la descripción vigente. Sin fila previa no hace nada.
pub fn sync_action_index_row(
    index_path: &Path,
    name: &str,
    version: &str,
    context: &str,
    description: Option<&str>,
    capabilities: &Value,
) -> Result<(), String> {
    if !index_path.is_file() {
        return Ok(());
    }
    let caps = format_index_capabilities(capabilities);
    let idx = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
    let mut changed = false;
    let mut lines: Vec<String> = Vec::with_capacity(idx.lines().count());
    for line in idx.lines() {
        let cols: Vec<&str> = line.split('|').collect();
        if line.starts_with('|') && cols.len() == 8 && cols[1].trim() == name {
            let desc = description.unwrap_or_else(|| cols[5].trim());
            let new_row = format!(
                "| {name} | {} | {version} | {context} | {desc} | {caps} |",
                cols[2].trim()
            );
            if line != new_row {
                changed = true;
            }
            lines.push(new_row);
            continue;
        }
        lines.push(line.to_string());
    }
    if changed {
        let mut out = lines.join("\n");
        if idx.ends_with('\n') {
            out.push('\n');
        }
        fs::write(index_path, out).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Ejecuta `f` y, si devuelve `Err`, restaura cada path existente a su snapshot byte a byte.
/// Paths ausentes al inicio se eliminan si fueron creados durante `f`.
pub fn with_paths_rollback<T>(
    paths: &[&Path],
    f: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let mut snapshots: Vec<(&Path, Option<Vec<u8>>)> = Vec::with_capacity(paths.len());
    for path in paths {
        let snap = if path.is_file() {
            Some(fs::read(path).map_err(|e| format!("rollback snapshot {}: {e}", path.display()))?)
        } else {
            None
        };
        snapshots.push((*path, snap));
    }
    match f() {
        Ok(v) => Ok(v),
        Err(e) => {
            let mut restore_errs = Vec::new();
            for (path, snap) in snapshots.into_iter().rev() {
                match snap {
                    Some(bytes) => {
                        if let Err(w) = fs::write(path, &bytes) {
                            restore_errs.push(format!("{}: {w}", path.display()));
                        }
                    }
                    None => {
                        if path.exists() {
                            if let Err(w) = fs::remove_file(path) {
                                restore_errs.push(format!("remove {}: {w}", path.display()));
                            }
                        }
                    }
                }
            }
            if restore_errs.is_empty() {
                Err(e)
            } else {
                Err(format!("{e}; rollback falló: {}", restore_errs.join("; ")))
            }
        }
    }
}

/// Ejecuta `f` y, si devuelve `Err`, restaura `path` a su contenido previo byte a byte.
pub fn with_file_rollback<T>(
    path: &Path,
    f: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    with_paths_rollback(&[path], f)
}

/// Actualiza columna Versión en `actions/index.md` para `name`.
pub fn update_action_index_version(
    index_path: &Path,
    name: &str,
    new_version: &str,
) -> Result<(), String> {
    update_process_index_version(index_path, name, new_version)
}

pub fn handoff_create(
    entity_uuid: &str,
    hash_sig: &str,
    version: &str,
    extra: Value,
) -> Value {
    let mut out = json!({
        "handoff_entity_uuid": entity_uuid,
        "handoff_hash_signature_new": hash_sig,
        "handoff_hash_signature_old": null,
        "handoff_version": version,
    });
    if let (Value::Object(base), Value::Object(ext)) = (&mut out, extra) {
        for (k, v) in ext {
            base.insert(k, v);
        }
    }
    out
}

pub fn repo_tool_base(repo: &Path, scope: &str) -> PathBuf {
    if scope == "local" {
        repo.join(".SddIA/tools")
    } else {
        repo.join("SddIA/tools")
    }
}

/// Parche quirúrgico: inserta o actualiza solo la línea `source_sha256`.
/// Preserva el resto del frontmatter byte a byte (sin re-serializar YAML).
pub fn patch_genome_source_sha256(genome_path: &Path, source_sha256: &str) -> Result<(), String> {
    if source_sha256.trim().is_empty() || !source_sha256.starts_with("sha256:") {
        return Err("source_sha256 inválido (esperado prefijo sha256:)".into());
    }
    let text = fs::read_to_string(genome_path).map_err(|e| e.to_string())?;
    let (bom, rest) = if let Some(r) = text.strip_prefix('\u{feff}') {
        ("\u{feff}", r)
    } else {
        ("", text.as_str())
    };
    if !rest.starts_with("---") {
        return Err("frontmatter ausente (sin delimitador inicial)".into());
    }
    let after_open = 3usize;
    let after_open_nl = if rest[after_open..].starts_with("\r\n") {
        after_open + 2
    } else if rest[after_open..].starts_with('\n') {
        after_open + 1
    } else {
        after_open
    };
    let close_rel = rest[after_open_nl..]
        .find("\n---\n")
        .or_else(|| rest[after_open_nl..].find("\n---\r\n"))
        .ok_or_else(|| "cierre frontmatter ausente (línea ---)".to_string())?;
    let fm_start = after_open_nl;
    let fm_end = after_open_nl + close_rel;
    let fm_interior = &rest[fm_start..fm_end];
    let replacement = format!("source_sha256: {source_sha256}");
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"(?m)^source_sha256\s*:.*$").expect("regex"));
    let new_interior = if re.is_match(fm_interior) {
        re.replace(fm_interior, replacement.as_str()).into_owned()
    } else if fm_interior.is_empty() {
        replacement
    } else if fm_interior.ends_with('\n') {
        format!("{fm_interior}{replacement}")
    } else {
        format!("{fm_interior}\n{replacement}")
    };
    let new_text = format!("{bom}{}{new_interior}{}", &rest[..fm_start], &rest[fm_end..]);
    fs::write(genome_path, new_text).map_err(|e| e.to_string())
}

/// Actualiza columna version en `library/norms/index.md` para `name`.
pub fn update_library_norm_index_version(
    index_path: &Path,
    name: &str,
    new_version: &str,
) -> Result<(), String> {
    if !index_path.is_file() {
        return Ok(());
    }
    let idx = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
    let mut changed = false;
    let mut lines: Vec<String> = Vec::new();
    for line in idx.lines() {
        if !line.starts_with('|') {
            lines.push(line.to_string());
            continue;
        }
        let cols: Vec<&str> = line.split('|').collect();
        let matches = cols.len() >= 5
            && (cols[3].trim() == name || cols[1].trim().contains(&format!("{name}.md")));
        if matches {
            let mut new_cols: Vec<String> = cols.iter().map(|c| (*c).to_string()).collect();
            new_cols[4] = format!(" {new_version} ");
            let rebuilt = new_cols.join("|");
            if rebuilt != *line {
                changed = true;
            }
            lines.push(rebuilt);
        } else {
            lines.push(line.to_string());
        }
    }
    if changed {
        let mut out = lines.join("\n");
        if idx.ends_with('\n') && !out.ends_with('\n') {
            out.push('\n');
        }
        fs::write(index_path, out).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn dependencies_from_inputs(inputs: &Value) -> Vec<String> {
    inputs
        .get("tactical_norm_dependencies")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::trim).filter(|s| !s.is_empty()))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub fn format_dependencies_yaml(deps: &[String]) -> String {
    if deps.is_empty() {
        return "dependencies: []\n".to_string();
    }
    let mut lines = vec!["dependencies:".to_string()];
    for dep in deps {
        lines.push(format!("  - \"{dep}\""));
    }
    lines.join("\n") + "\n"
}

pub fn norm_integrity_hash(
    name: &str,
    friction: &str,
    hard_constraints: &str,
    scope: &str,
    deps: &[String],
) -> String {
    let payload = json!({
        "tactical_norm_name": name,
        "friction": friction.trim(),
        "hard_constraints": hard_constraints.trim(),
        "scope": scope,
        "dependencies": deps,
    });
    let canon = canon_json_sorted(&payload);
    let mut hasher = Sha256::new();
    hasher.update(canon.as_bytes());
    format!("sha256:{:x}", hasher.finalize())
}

fn strip_hash_signature_line(raw: &str) -> String {
    raw.lines()
        .filter(|l| !l.trim_start().starts_with("hash_signature:"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn canonical_artifact_hash(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(strip_hash_signature_line(raw).as_bytes());
    format!("sha256:{:x}", hasher.finalize())
}

/// Materializa ficheros de implementación Rust desde blobs de un commit (forja gobernada).
pub fn apply_implementation_source_git_apply(repo: &Path, inputs: &Value) -> Result<(), String> {
    let Some(spec) = inputs.get("implementation_source_git_apply") else {
        return Ok(());
    };
    let commit = spec
        .get("commit")
        .and_then(|v| v.as_str())
        .ok_or("implementation_source_git_apply.commit requerido")?;
    let paths = spec
        .get("paths")
        .and_then(|v| v.as_array())
        .ok_or("implementation_source_git_apply.paths requerido (array)")?;
    for item in paths {
        let rel = item
            .as_str()
            .ok_or("implementation_source_git_apply.paths[] debe ser string")?;
        let rel = rel.trim().trim_start_matches("./");
        if rel.is_empty() || rel.contains("..") {
            return Err(format!("implementation path inválido: {rel}"));
        }
        let spec_ref = format!("{commit}:{rel}");
        let out = Command::new("git")
            .args(["show", &spec_ref])
            .current_dir(repo)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!(
                "git show falló para {spec_ref}: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let full = repo.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&full, &out.stdout).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn apply_markdown_body_replacements(body: &str, replacements: &Value) -> Result<String, String> {
    let Some(arr) = replacements.as_array() else {
        return Err("markdown_body_replacements debe ser array".into());
    };
    let mut out = body.to_string();
    for item in arr {
        let from = item
            .get("from")
            .and_then(|v| v.as_str())
            .ok_or("markdown_body_replacements[].from requerido")?;
        let to = item
            .get("to")
            .and_then(|v| v.as_str())
            .ok_or("markdown_body_replacements[].to requerido")?;
        if !out.contains(from) {
            return Err(format!("markdown_body_replacements: texto no encontrado: {from}"));
        }
        out = out.replacen(from, to, 1);
    }
    Ok(out)
}

pub fn patch_artifact_yaml_replacements(
    artifact_path: &Path,
    replacements: &Value,
) -> Result<(), String> {
    let text = fs::read_to_string(artifact_path).map_err(|e| e.to_string())?;
    let (yaml, body) = split_md_frontmatter(&text)?;
    let new_yaml = apply_markdown_body_replacements(&yaml, replacements)?;
    fs::write(artifact_path, join_md_frontmatter(&new_yaml, &body)).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn patch_artifact_body_replacements(
    artifact_path: &Path,
    replacements: &Value,
) -> Result<(String, String, String, String), String> {
    let text = fs::read_to_string(artifact_path).map_err(|e| e.to_string())?;
    let (yaml, body) = split_md_frontmatter(&text)?;
    let fm_val: Value = serde_yaml::from_str(&yaml).map_err(|e| e.to_string())?;
    let map = match fm_val {
        Value::Object(m) => m,
        _ => return Err("frontmatter no es objeto YAML".into()),
    };
    let entity_uuid = map
        .get("uuid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if entity_uuid.is_empty() {
        return Err("uuid ausente en frontmatter".into());
    }
    let version = map
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0.0")
        .to_string();
    let old_hash = map
        .get("hash_signature")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let new_body = apply_markdown_body_replacements(&body, replacements)?;
    let draft = join_md_frontmatter(&yaml, &new_body);
    let new_hash = canonical_artifact_hash(&draft);
    let new_yaml = if yaml.contains("hash_signature:") {
        static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        let re = RE.get_or_init(|| Regex::new(r"(?m)^hash_signature:\s*.+$").expect("regex"));
        re.replace(&yaml, format!("hash_signature: \"{new_hash}\""))
            .to_string()
    } else {
        format!("{yaml}\nhash_signature: \"{new_hash}\"")
    };
    let new_text = join_md_frontmatter(&new_yaml, &new_body);
    fs::write(artifact_path, new_text).map_err(|e| e.to_string())?;
    Ok((entity_uuid, old_hash, new_hash, version))
}

/// Fusiona capabilities YAML de un daemon (update) y sincroniza la celda del índice.
pub fn merge_daemon_capabilities(
    artifact_path: &Path,
    index_path: &Path,
    daemon_name: &str,
    extra: &[String],
) -> Result<(String, String, String, String), String> {
    let extra: Vec<String> = extra
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if extra.is_empty() {
        return Err("daemon_capabilities vacío".into());
    }
    let text = fs::read_to_string(artifact_path).map_err(|e| e.to_string())?;
    let (yaml, body) = split_md_frontmatter(&text)?;
    let fm_val: Value = serde_yaml::from_str(&yaml).map_err(|e| e.to_string())?;
    let map = match fm_val {
        Value::Object(m) => m,
        _ => return Err("frontmatter no es objeto YAML".into()),
    };
    let entity_uuid = map
        .get("uuid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if entity_uuid.is_empty() {
        return Err("uuid ausente en frontmatter".into());
    }
    let version = map
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0.0")
        .to_string();
    let old_hash = map
        .get("hash_signature")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let existing: Vec<String> = map
        .get("capabilities")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let to_add: Vec<String> = extra
        .into_iter()
        .filter(|c| !existing.iter().any(|e| e == c))
        .collect();
    let mut yaml_new = yaml.clone();
    if !to_add.is_empty() {
        static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        let re = RE.get_or_init(|| {
            Regex::new(r"(?m)^capabilities:\s*\n((?:[ \t]*-[ \t].+\n)+)").expect("regex")
        });
        let Some(caps) = re.captures(&yaml) else {
            return Err("bloque capabilities no encontrado en frontmatter".into());
        };
        let block = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let indent_quoted = block.contains("  - ");
        let mut additions = String::new();
        for cap in &to_add {
            if indent_quoted {
                additions.push_str(&format!("  - \"{cap}\"\n"));
            } else {
                additions.push_str(&format!("- {cap}\n"));
            }
        }
        yaml_new = re
            .replace(&yaml, format!("capabilities:\n{block}{additions}"))
            .into_owned();
    }
    let draft = join_md_frontmatter(&yaml_new, &body);
    let new_hash = canonical_artifact_hash(&draft);
    let yaml_hashed = if yaml_new.contains("hash_signature:") {
        static REH: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        let reh = REH.get_or_init(|| Regex::new(r"(?m)^hash_signature:\s*.+$").expect("regex"));
        reh.replace(&yaml_new, format!("hash_signature: \"{new_hash}\""))
            .into_owned()
    } else {
        format!("{yaml_new}\nhash_signature: \"{new_hash}\"")
    };
    let new_text = join_md_frontmatter(&yaml_hashed, &body);
    fs::write(artifact_path, new_text).map_err(|e| e.to_string())?;

    let mut all_caps = existing;
    all_caps.extend(to_add);
    let cell = all_caps
        .iter()
        .map(|c| format!("`{c}`"))
        .collect::<Vec<_>>()
        .join(", ");
    if index_path.is_file() {
        let idx = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
        let needle = format!("| `{daemon_name}.md` |");
        let mut out_lines: Vec<String> = Vec::new();
        for line in idx.lines() {
            if line.contains(&needle) {
                let parts: Vec<&str> = line.split('|').collect();
                if parts.len() >= 9 {
                    let mut p: Vec<String> = parts.iter().map(|s| (*s).to_string()).collect();
                    p[7] = format!(" {cell} ");
                    out_lines.push(p.join("|"));
                    continue;
                }
            }
            out_lines.push(line.to_string());
        }
        if idx.ends_with('\n') {
            out_lines.push(String::new());
        }
        fs::write(index_path, out_lines.join("\n")).map_err(|e| e.to_string())?;
        sync_daemons_index_census(index_path)?;
    }
    Ok((entity_uuid, old_hash, new_hash, version))
}

/// Recuenta `{name}.md` de una familia ECST y actualiza el pie `Clases`.
pub fn sync_event_family_class_count(family_index: &Path) -> Result<usize, String> {
    if !family_index.is_file() {
        return Ok(0);
    }
    let dir = family_index
        .parent()
        .ok_or("family index sin parent")?;
    let mut n = 0usize;
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let p = entry.map_err(|e| e.to_string())?.path();
        if p.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stem == "index" {
            continue;
        }
        n += 1;
    }
    let mut text = fs::read_to_string(family_index).map_err(|e| e.to_string())?;
    static RE_BOLD: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    static RE_CAT: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re_bold = RE_BOLD.get_or_init(|| Regex::new(r"- \*\*Clases:\*\* \d+ ECST\.").expect("regex"));
    let re_cat = RE_CAT.get_or_init(|| Regex::new(r"- \d+ clases ECST catalogadas").expect("regex"));
    let mut changed = false;
    if re_bold.is_match(&text) {
        text = re_bold
            .replace(&text, format!("- **Clases:** {n} ECST."))
            .into_owned();
        changed = true;
    }
    if re_cat.is_match(&text) {
        text = re_cat
            .replace(&text, format!("- {n} clases ECST catalogadas"))
            .into_owned();
        changed = true;
    }
    if changed {
        fs::write(family_index, text).map_err(|e| e.to_string())?;
    }
    Ok(n)
}

/// Alinea la fila de familia y el total en `SddIA/events/index.md`.
pub fn sync_events_root_family_count(
    repo: &Path,
    family: &str,
    family_n: usize,
) -> Result<(), String> {
    let path = repo.join("SddIA/events/index.md");
    if !path.is_file() {
        return Ok(());
    }
    let mut text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let needle = format!("| `{family}` |");
    let mut lines: Vec<String> = Vec::new();
    let mut domain_n: Option<usize> = None;
    let mut telemetry_n: Option<usize> = None;
    let mut orch_n: Option<usize> = None;
    for line in text.lines() {
        let mut out = line.to_string();
        if line.contains("| `telemetry` |")
            || line.contains("| `orchestration` |")
            || line.contains("| `domain` |")
        {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() >= 5 {
                if let Ok(n) = parts[3].trim().parse::<usize>() {
                    if line.contains("| `telemetry` |") {
                        telemetry_n = Some(n);
                    } else if line.contains("| `orchestration` |") {
                        orch_n = Some(n);
                    } else if line.contains("| `domain` |") {
                        domain_n = Some(n);
                    }
                }
                if line.contains(&needle) {
                    let mut p: Vec<String> = parts.iter().map(|s| (*s).to_string()).collect();
                    p[3] = format!(" {family_n} ");
                    out = p.join("|");
                    match family {
                        "telemetry" => telemetry_n = Some(family_n),
                        "orchestration" => orch_n = Some(family_n),
                        "domain" => domain_n = Some(family_n),
                        _ => {}
                    }
                }
            }
        }
        lines.push(out);
    }
    text = lines.join("\n");
    let d = domain_n.unwrap_or(0);
    let t = telemetry_n.unwrap_or(family_n);
    let o = orch_n.unwrap_or(0);
    let total = d + t + o;
    static RET: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let ret = RET.get_or_init(|| {
        Regex::new(
            r"- \*\*Total Clases:\*\* \d+ ECST \(\d+ domain \+ \d+ telemetry \+ \d+ orchestration\)\.",
        )
        .expect("regex")
    });
    if ret.is_match(&text) {
        text = ret
            .replace(
                &text,
                format!(
                    "- **Total Clases:** {total} ECST ({d} domain + {t} telemetry + {o} orchestration)."
                ),
            )
            .into_owned();
    }
    if !text.ends_with('\n') {
        text.push('\n');
    }
    fs::write(&path, text).map_err(|e| e.to_string())
}

/// Resultado de patch update de norma táctica.
pub struct NormContentPatchResult {
    pub entity_uuid: String,
    pub old_hash: String,
    pub new_hash: String,
    pub old_version: String,
    pub new_version: String,
}

pub fn patch_norm_content_update(
    norm_path: &Path,
    inputs: &Value,
) -> Result<NormContentPatchResult, String> {
    let text = fs::read_to_string(norm_path).map_err(|e| e.to_string())?;
    let (_yaml, old_body) = split_md_frontmatter(&text)?;
    let fm = parse_frontmatter(norm_path)?;
    let name = fm
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or("name ausente en frontmatter")?
        .to_string();
    let entity_uuid = fm
        .get("uuid")
        .and_then(|v| v.as_str())
        .ok_or("uuid ausente en frontmatter")?
        .to_string();
    let old_version = fm
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0.0")
        .to_string();
    let new_version = optional_str(inputs, "tactical_norm_version")
        .unwrap_or_else(|| bump_semver_patch(&old_version));
    let old_hash = fm
        .get("hash_signature")
        .and_then(|v| v.as_str())
        .filter(|s| s.starts_with("sha256:"))
        .map(str::to_string)
        .unwrap_or_else(|| canonical_artifact_hash(&text));

    if let (Some(yaml_rep), Some(body_rep)) = (
        inputs.get("artifact_yaml_replacements"),
        inputs.get("artifact_body_replacements"),
    ) {
        let (yaml, body) = split_md_frontmatter(&text)?;
        let mut new_yaml = apply_markdown_body_replacements(&yaml, yaml_rep)?;
        let new_body = apply_markdown_body_replacements(&body, body_rep)?;
        if let Some(ver) = optional_str(inputs, "tactical_norm_version") {
            static RE_TOP_VER: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
            let re = RE_TOP_VER
                .get_or_init(|| Regex::new(r#"(?m)^version:\s*"[^"]+"\s*$"#).expect("re"));
            new_yaml = re
                .replace(&new_yaml, format!("version: \"{ver}\""))
                .to_string();
        }
        let new_text = join_md_frontmatter(&new_yaml, &new_body);
        fs::write(norm_path, &new_text).map_err(|e| e.to_string())?;
        let new_hash = patch_hash_signature_refresh(norm_path)?.new_hash;
        update_library_norm_index_version(
            &norm_path
                .parent()
                .unwrap()
                .join("index.md"),
            &name,
            &new_version,
        )?;
        return Ok(NormContentPatchResult {
            entity_uuid,
            old_hash,
            new_hash,
            old_version: old_version.clone(),
            new_version,
        });
    }

    if let Some(replacements) = inputs.get("artifact_full_replacements") {
        let (yaml, body) = split_md_frontmatter(&text)?;
        let mut new_yaml = apply_markdown_body_replacements(&yaml, replacements)?;
        let new_body = apply_markdown_body_replacements(&body, replacements)?;
        if let Some(ver) = optional_str(inputs, "tactical_norm_version") {
            static RE_TOP_VER: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
            let re = RE_TOP_VER
                .get_or_init(|| Regex::new(r#"(?m)^version:\s*"[^"]+"\s*$"#).expect("re"));
            new_yaml = re
                .replace(&new_yaml, format!("version: \"{ver}\""))
                .to_string();
        }
        let new_text = join_md_frontmatter(&new_yaml, &new_body);
        fs::write(norm_path, &new_text).map_err(|e| e.to_string())?;
        let new_hash = patch_hash_signature_refresh(norm_path)?.new_hash;
        update_library_norm_index_version(
            &norm_path
                .parent()
                .unwrap()
                .join("index.md"),
            &name,
            &new_version,
        )?;
        return Ok(NormContentPatchResult {
            entity_uuid,
            old_hash,
            new_hash,
            old_version: old_version.clone(),
            new_version,
        });
    }

    if let Some(replacements) = inputs.get("markdown_body_replacements") {
        let (_, _, mut new_hash, _) = patch_artifact_body_replacements(norm_path, replacements)?;
        if let Some(ver) = optional_str(inputs, "tactical_norm_version") {
            let text = fs::read_to_string(norm_path).map_err(|e| e.to_string())?;
            static RE_VER: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
            let re = RE_VER.get_or_init(|| Regex::new(r#"(?m)^version:\s*.+$"#).expect("re"));
            let bumped = re
                .replace(&text, format!("version: \"{ver}\""))
                .to_string();
            fs::write(norm_path, bumped).map_err(|e| e.to_string())?;
            new_hash = patch_hash_signature_refresh(norm_path)?.new_hash;
        }
        return Ok(NormContentPatchResult {
            entity_uuid,
            old_hash,
            new_hash,
            old_version: old_version.clone(),
            new_version,
        });
    }

    let scope = optional_str(inputs, "norm_scope")
        .or_else(|| fm.get("scope").and_then(|v| v.as_str()).map(str::to_string))
        .unwrap_or_else(|| "agnostic".to_string());
    let category = optional_str(inputs, "norm_category")
        .or_else(|| fm.get("category").and_then(|v| v.as_str()).map(str::to_string))
        .unwrap_or_else(|| "workflow".to_string());
    let author = optional_str(inputs, "tactical_norm_author")
        .or_else(|| fm.get("author").and_then(|v| v.as_str()).map(str::to_string))
        .unwrap_or_else(|| "laboratorio".to_string());
    let friction = optional_str(inputs, "tactical_norm_friction").unwrap_or_else(|| {
        old_body
            .split("## Restricciones Duras")
            .next()
            .unwrap_or(&old_body)
            .replace("## Directriz Core", "")
            .trim()
            .to_string()
    });
    let hard_constraints = optional_str(inputs, "tactical_norm_hard_constraints")
        .unwrap_or_else(|| "Ninguna.".to_string());
    let deps = dependencies_from_inputs(inputs);
    let new_hash = norm_integrity_hash(&name, &friction, &hard_constraints, &scope, &deps);
    let dependencies_yaml = format_dependencies_yaml(&deps);
    let body = format!(
        r#"---
uuid: "{entity_uuid}"
name: "{name}"
version: "{new_version}"
nature: "tactical-norm"
author: "{author}"
scope: "{scope}"
category: "{category}"
{dependencies_yaml}hash_signature: "{new_hash}"
---

## Directriz Core

{friction}

## Restricciones Duras (Aduana de Fricción)

{hard_constraints}
"#
    );
    fs::write(norm_path, body).map_err(|e| e.to_string())?;
    Ok(NormContentPatchResult {
        entity_uuid,
        old_hash,
        new_hash,
        old_version,
        new_version,
    })
}

/// Resultado de refresco de `hash_signature` sin mutar cuerpo.
pub struct HashRefreshResult {
    pub entity_uuid: String,
    pub old_hash: String,
    pub new_hash: String,
    pub version: String,
}

pub fn patch_hash_signature_refresh(artifact_path: &Path) -> Result<HashRefreshResult, String> {
    let text = fs::read_to_string(artifact_path).map_err(|e| e.to_string())?;
    let fm = parse_frontmatter(artifact_path)?;
    let entity_uuid = fm
        .get("uuid")
        .and_then(|v| v.as_str())
        .ok_or("uuid ausente en frontmatter")?
        .to_string();
    let version = fm
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0.0")
        .to_string();
    let old_hash = fm
        .get("hash_signature")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let new_hash = canonical_artifact_hash(&text);
    if old_hash == new_hash {
        return Ok(HashRefreshResult {
            entity_uuid,
            old_hash,
            new_hash,
            version,
        });
    }
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"(?m)^hash_signature:\s*.+$").expect("regex"));
    let new_text = if text.contains("hash_signature:") {
        re.replace(&text, format!("hash_signature: \"{new_hash}\""))
            .to_string()
    } else {
        let (yaml, body) = split_md_frontmatter(&text)?;
        let yaml = yaml.trim_end();
        format!("---\n{yaml}\nhash_signature: \"{new_hash}\"\n---\n\n{body}")
    };
    fs::write(artifact_path, new_text).map_err(|e| e.to_string())?;
    Ok(HashRefreshResult {
        entity_uuid,
        old_hash,
        new_hash,
        version,
    })
}

/// Cambia `version` y `jurisdiction` de un Centinela sin regenerar el UUID.
pub fn patch_daemon_declaration(
    artifact_path: &Path,
    index_path: &Path,
    daemon_name: &str,
    version: &str,
    jurisdiction: &str,
) -> Result<(String, String, String, String), String> {
    let version = version.trim();
    let jurisdiction = jurisdiction.trim();
    if version.is_empty() || jurisdiction.is_empty() {
        return Err("version o jurisdiction vacíos".into());
    }
    let text = fs::read_to_string(artifact_path).map_err(|e| e.to_string())?;
    let (yaml, body) = split_md_frontmatter(&text)?;
    let fm_val: Value = serde_yaml::from_str(&yaml).map_err(|e| e.to_string())?;
    let map = match fm_val {
        Value::Object(m) => m,
        _ => return Err("frontmatter no es objeto YAML".into()),
    };
    let entity_uuid = map
        .get("uuid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if entity_uuid.is_empty() {
        return Err("uuid ausente en frontmatter".into());
    }
    let old_hash = map
        .get("hash_signature")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let version_re = Regex::new(r"(?m)^version:\s*.+$").map_err(|e| e.to_string())?;
    let jurisdiction_re = Regex::new(r"(?m)^jurisdiction:\s*.+$").map_err(|e| e.to_string())?;
    if !version_re.is_match(&yaml) || !jurisdiction_re.is_match(&yaml) {
        return Err("version o jurisdiction ausente en frontmatter".into());
    }
    let yaml_version = version_re
        .replace(&yaml, format!("version: {version}"))
        .into_owned();
    let yaml_new = jurisdiction_re
        .replace(&yaml_version, format!("jurisdiction: {jurisdiction}"))
        .into_owned();
    let draft = join_md_frontmatter(&yaml_new, &body);
    let new_hash = canonical_artifact_hash(&draft);
    let hash_re = Regex::new(r"(?m)^hash_signature:\s*.+$").map_err(|e| e.to_string())?;
    let yaml_hashed = if yaml_new.contains("hash_signature:") {
        hash_re
            .replace(&yaml_new, format!("hash_signature: \"{new_hash}\""))
            .into_owned()
    } else {
        format!("{yaml_new}\nhash_signature: \"{new_hash}\"")
    };
    fs::write(artifact_path, join_md_frontmatter(&yaml_hashed, &body)).map_err(|e| e.to_string())?;
    if index_path.is_file() {
        let idx = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
        let needle = format!("| `{daemon_name}.md` |");
        let mut out_lines = Vec::new();
        for line in idx.lines() {
            if line.contains(&needle) {
                let parts: Vec<&str> = line.split('|').collect();
                if parts.len() >= 9 {
                    let mut cells: Vec<String> = parts.iter().map(|s| (*s).to_string()).collect();
                    cells[4] = format!(" {version} ");
                    out_lines.push(cells.join("|"));
                    continue;
                }
            }
            out_lines.push(line.to_string());
        }
        if idx.ends_with('\n') {
            out_lines.push(String::new());
        }
        fs::write(index_path, out_lines.join("\n")).map_err(|e| e.to_string())?;
    }
    Ok((entity_uuid, old_hash, new_hash, version.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canon_json_sorted_matches_python_separators() {
        let v = json!({"b": 1, "a": {"z": 2, "y": 3}});
        assert_eq!(canon_json_sorted(&v), r#"{"a":{"y":3,"z":2},"b":1}"#);
    }

    #[test]
    fn sync_daemons_index_census_updates_footer() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let index = tmp.path().join("index.md");
        fs::write(
            &index,
            "| Archivo fuente | uuid | name |\n|------|------|------|\n| `a.md` | u1 | a |\n| `b.md` | u2 | b |\n\n## Integridad\n\n- **Sincronización:** uno Centinelas.\n",
        )
        .unwrap();
        sync_daemons_index_census(&index).unwrap();
        let text = fs::read_to_string(&index).unwrap();
        assert!(text.contains("2 Centinelas catalogados (a, b)"));
    }

    #[test]
    fn split_md_frontmatter_strips_utf8_bom() {
        let raw = "\u{feff}---\nuuid: \"x\"\n---\n\n# body\n";
        let (yaml, body) = split_md_frontmatter(raw).expect("split");
        assert!(yaml.contains("uuid"));
        assert!(body.contains("# body"));
    }

    #[test]
    fn action_update_resolves_actions_contract_slug_without_semver() {
        let tmp = tempfile::tempdir().unwrap();
        let actions = tmp.path().join("SddIA/actions");
        fs::create_dir_all(&actions).unwrap();
        fs::write(
            actions.join("actions-contract.md"),
            "---\ncontract_version: \"1.3.0\"\n---\n\n# c\n",
        )
        .unwrap();
        let path = actions.join("download-remote-asset.md");
        fs::write(
            &path,
            "---\nuuid: \"11111111-1111-4111-8111-111111111111\"\nname: \"download-remote-asset\"\nversion: \"1.0.0\"\ncontract: \"actions-contract\"\ncontext: \"filesystem-ops\"\ncapabilities: []\ninputs: []\noutputs: []\nhash_signature: \"sha256:00\"\n---\n\n## Propósito\n\nX.\n\n## Límites\n\nY.\n",
        )
        .unwrap();
        patch_action_content_update(
            tmp.path(),
            &path,
            &json!({"action_body": "## Propósito\n\nOk.\n\n## Límites\n\nZ."}),
        )
        .unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("contract: \"actions-contract v1.3.0\""), "{text}");
    }

    #[test]
    fn migrate_entity_uuid_record_rejects_non_v4() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("x.md");
        fs::write(&path, "---\nuuid: \"00000000-0000-4000-8000-000000000099\"\n---\n").unwrap();
        let err = migrate_entity_uuid_record(
            tmp.path(),
            &tmp.path().join("index.md"),
            1,
            "x",
            &path,
            "not-a-v4-uuid",
        )
        .unwrap_err();
        assert!(err.contains("UUID v4"), "{err}");
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("00000000-0000-4000-8000-000000000099"));
    }

    #[test]
    fn migrate_entity_uuid_syncs_index_and_coverage() {
        let tmp = tempfile::tempdir().unwrap();
        let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("repo root");
        let actions = tmp.path().join("SddIA/actions");
        let core = tmp.path().join("SddIA/core");
        fs::create_dir_all(&actions).unwrap();
        fs::create_dir_all(&core).unwrap();
        fs::copy(
            repo_root.join("SddIA/core/cumulo.paths.json"),
            core.join("cumulo.paths.json"),
        )
        .unwrap();
        let old = "d4e5f6a7-b8c9-4d0e-1f2a-3b4c5d6e7f8a";
        let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        fs::write(
            actions.join("demo.md"),
            format!(
                "---\nuuid: \"{old}\"\nname: \"demo\"\nversion: \"1.0.0\"\ncontract: \"actions-contract v1.3.0\"\ncontext: \"filesystem-ops\"\ncapabilities: []\ninputs: []\noutputs: []\nhash_signature: \"sha256:00\"\n---\n\n## Propósito\n\nX.\n\n## Límites\n\nY.\n"
            ),
        )
        .unwrap();
        fs::write(
            actions.join("index.md"),
            format!(
                "## Catálogo\n\n| Name | UUID | Versión | Context | Descripción | Capabilities |\n|------|------|---------|---------|-------------|--------------|\n| demo | `{old}` | 1.0.0 | filesystem-ops | X. | |\n"
            ),
        )
        .unwrap();
        fs::write(
            core.join("eda-coverage.json"),
            format!(
                "{{\"version\":\"1.0.0\",\"coverage_matrix\":{{\"{old}\":{{\"is_covered\":true,\"last_hash\":\"sha256:ab\"}}}}}}"
            ),
        )
        .unwrap();
        migrate_entity_uuid_record(
            tmp.path(),
            &actions.join("index.md"),
            1,
            "demo",
            &actions.join("demo.md"),
            new,
        )
        .unwrap();
        let text = fs::read_to_string(actions.join("demo.md")).unwrap();
        assert!(text.contains(new));
        let idx = fs::read_to_string(actions.join("index.md")).unwrap();
        assert!(idx.contains(new));
        let cov: Value = serde_json::from_str(&fs::read_to_string(core.join("eda-coverage.json")).unwrap()).unwrap();
        assert!(cov["coverage_matrix"].get(new).is_some());
        assert!(cov["coverage_matrix"].get(old).is_none());
    }

    #[test]
    fn split_md_frontmatter_preserves_capability_taxonomy_catalog() {
        // Fixture propia: no acoplar al body vivo (AUT-133 podó `## Directriz Core`).
        let text = r#"---
uuid: "00000000-0000-4000-8000-000000000001"
name: "capability-taxonomy-fixture"
version: "1.0.0"
catalog:
  - id: "eda:event-manager"
    contract: "eda.event_manager"
    version: "2.0.0"
---

## Propósito

Fixture estable para split_md_frontmatter (AUT-168).
"#;
        let (yaml, body) = split_md_frontmatter(&text).expect("split");
        assert!(yaml.contains("catalog:"), "yaml truncado");
        assert!(yaml.contains("eda:event-manager"));
        assert!(body.contains("## Propósito"));
    }

    #[test]
    fn merge_daemon_capabilities_appends_yaml_and_index_cell() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let daemon = tmp.path().join("event-sweeper.md");
        let index = tmp.path().join("index.md");
        fs::write(
            &daemon,
            "---\nuuid: \"3eafa012-2b71-47e5-b47e-467b59a3fd52\"\nname: event-sweeper\nversion: 1.0.0\nhash_signature: sha256:old\ncapabilities:\n- eda-pending-sweep\n- kaizen-dead-letter-alert\n---\n\n# event-sweeper\n\nbody\n",
        )
        .unwrap();
        fs::write(
            &index,
            "| Archivo fuente | uuid | name | version | contract | context | Capabilities | heartbeat_interval_seconds |\n|----------------|------|------|---------|----------|---------|--------------|----------------------------|\n| `event-sweeper.md` | `3eafa012-2b71-47e5-b47e-467b59a3fd52` | event-sweeper | 1.0.0 | daemons-contract v1.0.0 | ecosystem-evolution | `eda-pending-sweep`, `kaizen-dead-letter-alert` | 30 |\n\n## Integridad (última pasada)\n\n- **Sincronización:** 1 Centinelas catalogados (event-sweeper).\n",
        )
        .unwrap();
        merge_daemon_capabilities(
            &daemon,
            &index,
            "event-sweeper",
            &["vitality-probe-sweep".into()],
        )
        .unwrap();
        let md = fs::read_to_string(&daemon).unwrap();
        assert!(md.contains("- vitality-probe-sweep"), "{md}");
        let idx = fs::read_to_string(&index).unwrap();
        assert!(idx.contains("`vitality-probe-sweep`"), "{idx}");
    }

    #[test]
    fn append_row_idempotent_by_name() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let index = tmp.path().join("index.md");
        fs::write(
            &index,
            "| Col |\n|-----|\n| existing |\n",
        )
        .unwrap();
        append_row(&index, "| new-row |", "new-row").unwrap();
        let text = fs::read_to_string(&index).unwrap();
        assert!(text.contains("| new-row |"));
        append_row(&index, "| new-row-duplicate |", "new-row").unwrap();
        assert_eq!(text.matches("| new-row |").count(), 1);
    }

    #[test]
    fn bump_semver_patch_increments() {
        assert_eq!(bump_semver_patch("1.2.0"), "1.2.1");
        assert_eq!(bump_semver_patch("1.1.0"), "1.1.1");
        assert_eq!(bump_semver_patch("1.0.0"), "1.0.1");
    }

    #[test]
    fn parse_frontmatter_reads_uuid_when_workspace_template_ends_with_delimiter() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("dcc-like.md");
        fs::write(
            &path,
            r#"---
uuid: "5417c92c-da7f-4d46-b245-55cf1b17961a"
name: "delivery-close-cycle"
version: "1.2.0"
hash_signature: "sha256:b26d16f7bb9144d6d2e01cf9d89b196285fb9e043178915ae990cc51af184cb4"
workspace_template: .SddIA/workspaces/{process_name}/{execution_id}/---
phases:
  - name: "Fase"
    intent: "Salida explícita."
---

# delivery-close-cycle
"#,
        )
        .unwrap();
        let fm = parse_frontmatter(&path).expect("parse");
        assert_eq!(
            fm.get("uuid").and_then(|v| v.as_str()),
            Some("5417c92c-da7f-4d46-b245-55cf1b17961a")
        );
        assert!(
            fm.get("hash_signature")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .starts_with("sha256:")
        );
        assert_eq!(
            fm.get("name").and_then(|v| v.as_str()),
            Some("delivery-close-cycle")
        );
    }

    #[test]
    fn refresh_process_hash_replaces_quoted_value() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let process = tmp.path().join("quoted-process.md");
        fs::write(
            &process,
            r#"---
uuid: "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee"
name: "quoted-process"
version: "1.0.0"
hash_signature: "sha256:old"
phases:
  - name: "Fase"
    intent: "Salida explícita."
---
# quoted-process
"#,
        )
        .unwrap();

        let (_, expected) = refresh_process_hash(&process).expect("refresh");
        let text = fs::read_to_string(process).expect("read");
        assert!(text.contains(&format!("hash_signature: \"{expected}\"")));
        assert!(!text.contains("sha256:old"));
    }

    #[test]
    #[ignore = "one-off: refresh hash_signature on process YAMLs"]
    fn refresh_process_hash_feature_bugfix() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("repo root");
        for name in ["feature.md", "bug-fix.md", "refactorization.md"] {
            let p = root.join("SddIA/library/codexes/codex-software-engineering/process").join(name);
            let (old, new) = refresh_process_hash(&p).expect("refresh");
            eprintln!("{}: {:?} -> {}", name, old, new);
        }
    }

    #[test]
    fn patch_daemon_declaration_keeps_uuid_and_bumps_index_version() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let artifact = tmp.path().join("event-watcher.md");
        let index = tmp.path().join("index.md");
        fs::write(
            &artifact,
            "---\nuuid: f995cc89-22a7-488d-9b25-ddb1e5e3a4a4\nname: event-watcher\nversion: 1.1.0\nhash_signature: sha256:old\njurisdiction: Aislada\n---\n\n# event-watcher\n",
        )
        .unwrap();
        fs::write(
            &index,
            "| `event-watcher.md` | `f995cc89-22a7-488d-9b25-ddb1e5e3a4a4` | event-watcher | 1.1.0 | daemons-contract v1.0.0 | ecosystem-evolution | `eda-bus-watch` | 30 |\n",
        )
        .unwrap();
        let (uuid, old, new_hash, version) = patch_daemon_declaration(
            &artifact,
            &index,
            "event-watcher",
            "1.2.0",
            "Aislada — reclama ids y no abre el ECST",
        )
        .expect("patch");
        assert_eq!(uuid, "f995cc89-22a7-488d-9b25-ddb1e5e3a4a4");
        assert_eq!(old, "sha256:old");
        assert_eq!(version, "1.2.0");
        assert!(new_hash.starts_with("sha256:"));
        assert_ne!(new_hash, "sha256:old");
        let text = fs::read_to_string(&artifact).unwrap();
        assert!(text.contains("version: 1.2.0"));
        assert!(text.contains("jurisdiction: Aislada — reclama ids y no abre el ECST"));
        assert!(text.contains("f995cc89-22a7-488d-9b25-ddb1e5e3a4a4"));
        let idx = fs::read_to_string(&index).unwrap();
        assert!(idx.contains("| 1.2.0 |"));
    }

    #[test]
    fn patch_genome_source_sha256_preserves_quoted_hash_signature() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("genome.md");
        let original = "---\nname: demo\nhash_signature: \"sha256:deadbeefcafebabe000000000000000000000000000000000000000000000000\"\nsource_sha256: sha256:olddigest00000000000000000000000000000000000000000000000000000000\nversion: 1.0.0\n---\n\n# body\n";
        fs::write(&path, original).unwrap();
        patch_genome_source_sha256(
            &path,
            "sha256:newdigest11111111111111111111111111111111111111111111111111111111",
        )
        .unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            text.contains(
                "hash_signature: \"sha256:deadbeefcafebabe000000000000000000000000000000000000000000000000\""
            ),
            "{text}"
        );
        assert!(text.contains(
            "source_sha256: sha256:newdigest11111111111111111111111111111111111111111111111111111111"
        ));
        assert!(!text.contains("sha256:olddigest"));
        // Resto del frontmatter (salvo source_sha256) idéntico byte a byte.
        let rest_old = original
            .lines()
            .filter(|l| !l.starts_with("source_sha256:"))
            .collect::<Vec<_>>()
            .join("\n");
        let rest_new = text
            .lines()
            .filter(|l| !l.starts_with("source_sha256:"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(rest_old, rest_new);
    }

    #[test]
    fn patch_genome_source_sha256_inserts_missing_key() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("genome.md");
        let original = "---\nname: demo\nhash_signature: \"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\nversion: 1.0.0\n---\n\n# body\n";
        fs::write(&path, original).unwrap();
        patch_genome_source_sha256(
            &path,
            "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        )
        .unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(
            "hash_signature: \"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\""
        ));
        assert!(text.contains(
            "source_sha256: sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
        ));
        assert!(text.contains("version: 1.0.0"));
    }

    #[test]
    fn patch_genome_source_sha256_rejects_invalid_digest() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("genome.md");
        let original = "---\nhash_signature: \"sha256:cc\"\nsource_sha256: sha256:keep\n---\n\n# body\n";
        fs::write(&path, original).unwrap();
        let err = patch_genome_source_sha256(&path, "not-a-digest").unwrap_err();
        assert!(err.contains("inválido"), "{err}");
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }
}

#[cfg(test)]
/// Regresiones AUT-131 (KA-FORGE-1, KA-FORGE-2, KA-FORGE-6 parcial).
mod aut131_forge_integrity_tests {
    use super::*;

    const ACTION: &str = "---\nuuid: \"11111111-1111-4111-8111-111111111111\"\nname: \"demo\"\nversion: \"1.0.0\"\ncontract: \"actions-contract v1.3.0\"\ncontext: \"filesystem-ops\"\ncapabilities:\n  - \"demo_cap\"\ninputs:\n  - \"path\": \"Ruta objetivo\"\noutputs:\n  - \"removed\": \"Entradas borradas\"\ngate: \"^/tmp/cursor-sandbox-cache(/.*)?$\"\nhash_signature: \"sha256:00\"\n---\n\n## Propósito\n\nPurga demo.\n\n## Límites\n\nSolo /tmp.\n";

    const INDEX: &str = "# Índice\n\n## Catálogo\n\n| Name | UUID | Versión | Context | Descripción | Capabilities |\n|------|------|---------|---------|-------------|--------------|\n| other | `u0` | 1.0.0 | x | Otra. | `o` |\n| demo | `11111111-1111-4111-8111-111111111111` | 1.0.0 | filesystem-ops | Purga demo. | `demo_cap` |\n\n## Archivos en carpeta no catalogados como acción\n\n- ninguno\n\n## Integridad (última pasada)\n\nok\n";

    #[test]
    fn replace_yaml_key_block_swaps_lists_and_keeps_rest() {
        let yaml = "a: 1\ninputs:\n  - \"x\": \"y\"\n- \"z\": \"w\"\nb: 2";
        let out = replace_yaml_key_block(yaml, "inputs", "inputs: []");
        assert_eq!(out, "a: 1\ninputs: []\nb: 2");
        let appended = replace_yaml_key_block("a: 1", "gate", "gate: \"g\"");
        assert_eq!(appended, "a: 1\ngate: \"g\"");
        let no_prefix_clash = replace_yaml_key_block("inputs_extra: 1\ninputs: []", "inputs", "inputs: [1]");
        assert_eq!(no_prefix_clash, "inputs_extra: 1\ninputs: [1]");
    }

    #[test]
    fn action_update_preserves_frontmatter_not_in_payload() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("demo.md");
        fs::write(&path, ACTION).unwrap();
        let repo = tmp.path();
        let patch = patch_action_content_update(
            repo,
            &path,
            &json!({"action_body": "## Propósito\n\nPurga demo v2.\n\n## Límites\n\nSolo /tmp."}),
        )
        .unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("contract: \"actions-contract v1.3.0\""), "{text}");
        assert!(text.contains("context: \"filesystem-ops\""), "{text}");
        assert!(text.contains("  - \"path\": \"Ruta objetivo\""), "{text}");
        assert!(text.contains("  - \"removed\": \"Entradas borradas\""), "{text}");
        assert!(text.contains("gate: \"^/tmp/cursor-sandbox-cache(/.*)?$\""), "{text}");
        assert!(text.contains("version: \"1.0.1\""), "{text}");
        assert!(text.contains(&format!("hash_signature: \"{}\"", patch.new_hash)));
        assert!(text.contains("Purga demo v2."));
        assert_eq!(patch.context, "filesystem-ops");
        assert_eq!(patch.capabilities, json!(["demo_cap"]));
    }

    #[test]
    fn action_update_applies_explicit_fields() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("demo.md");
        fs::write(&path, ACTION).unwrap();
        patch_action_content_update(
            tmp.path(),
            &path,
            &json!({
                "action_body": "## Propósito\n\nX.\n\n## Límites\n\nY.",
                "action_context": "knowledge-management",
                "actions_contract_version": "1.4.0",
                "action_inputs": [{"target": "Destino"}],
            }),
        )
        .unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("context: \"knowledge-management\""));
        assert!(text.contains("contract: \"actions-contract v1.4.0\""));
        assert!(text.contains("  - \"target\": \"Destino\""));
        assert!(!text.contains("Ruta objetivo"));
        assert!(text.contains("  - \"removed\": \"Entradas borradas\""));
    }

    #[test]
    fn sync_action_index_row_last_row_keeps_trailing_sections() {
        let tmp = tempfile::tempdir().unwrap();
        let idx = tmp.path().join("index.md");
        fs::write(&idx, INDEX).unwrap();
        sync_action_index_row(&idx, "demo", "1.0.1", "filesystem-ops", Some("Purga demo v2."), &json!(["demo_cap"]))
            .unwrap();
        let text = fs::read_to_string(&idx).unwrap();
        assert!(text.contains("| demo | `11111111-1111-4111-8111-111111111111` | 1.0.1 | filesystem-ops | Purga demo v2. | `demo_cap` |"), "{text}");
        assert!(text.contains("## Archivos en carpeta no catalogados como acción\n\n- ninguno"));
        assert!(text.contains("## Integridad (última pasada)\n\nok\n"));
        assert!(text.contains("| other | `u0` |"));
    }

    #[test]
    fn sync_action_index_row_none_keeps_description() {
        let tmp = tempfile::tempdir().unwrap();
        let idx = tmp.path().join("index.md");
        fs::write(&idx, INDEX).unwrap();
        sync_action_index_row(&idx, "demo", "1.0.1", "filesystem-ops", None, &json!(["demo_cap"])).unwrap();
        let text = fs::read_to_string(&idx).unwrap();
        assert!(text.contains("| 1.0.1 | filesystem-ops | Purga demo. |"), "{text}");
    }

    #[test]
    fn sanitize_description_uses_purpose_without_filler() {
        let s = sanitize_action_index_description(
            "## 1. Propósito\n\nPurga la caché | efímera\ndel sandbox.\n\nSegundo párrafo.\n\n## Límites\n\nX.",
        );
        assert_eq!(s.as_deref(), Some("Purga la caché / efímera del sandbox."));
        assert_eq!(sanitize_action_index_description("## Solo heading\n"), None);
        assert_eq!(sanitize_action_index_description(""), None);
    }

    #[test]
    fn with_file_rollback_restores_on_error() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("f.md");
        fs::write(&path, "original").unwrap();
        let r: Result<(), String> = with_file_rollback(&path, || {
            fs::write(&path, "mutado").unwrap();
            Err("fallo".into())
        });
        assert_eq!(r.unwrap_err(), "fallo");
        assert_eq!(fs::read_to_string(&path).unwrap(), "original");
    }

    #[test]
    fn with_paths_rollback_restores_all_on_error() {
        let tmp = tempfile::tempdir().unwrap();
        let a = tmp.path().join("a.md");
        let b = tmp.path().join("b.md");
        fs::write(&a, "A0").unwrap();
        fs::write(&b, "B0").unwrap();
        let r: Result<(), String> = with_paths_rollback(&[&a, &b], || {
            fs::write(&a, "A1").unwrap();
            fs::write(&b, "B1").unwrap();
            Err("boom".into())
        });
        assert_eq!(r.unwrap_err(), "boom");
        assert_eq!(fs::read_to_string(&a).unwrap(), "A0");
        assert_eq!(fs::read_to_string(&b).unwrap(), "B0");
    }

    #[test]
    fn sync_index_entity_uuid_skills_archivo_fuente_layout() {
        let tmp = tempfile::tempdir().unwrap();
        let idx = tmp.path().join("index.md");
        let old = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
        let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        fs::write(
            &idx,
            format!(
                "| Archivo fuente | uuid | name | version | contract | context | Capabilities |\n|----------------|------|------|---------|----------|---------|--------------|\n| `cryptography-manager.md` | `{old}` | cryptography-manager | 1.0.0 | skills-contract v1.1.0 | x | `cap` |\n"
            ),
        )
        .unwrap();
        sync_index_entity_uuid(&idx, 1, "`cryptography-manager.md`", 2, new).unwrap();
        let text = fs::read_to_string(&idx).unwrap();
        assert!(text.contains(new), "{text}");
        assert!(!text.contains(old), "{text}");
        // resilient: bare name.md also matches
        sync_index_entity_uuid(&idx, 1, "cryptography-manager.md", 2, old).unwrap();
        let text2 = fs::read_to_string(&idx).unwrap();
        assert!(text2.contains(old), "{text2}");
    }
}
