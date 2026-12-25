//! Registro incremental write-ahead + índice active-executions (MAN-34 / KA-STOP-4).

use serde_json::{json, Map, Value};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const ACTIVE_EXECUTIONS_REL: &str = ".SddIA/state/active-executions.json";

/// Normaliza `stop_after` (lista o string legacy) → `Vec<String>`.
pub fn normalize_stop_after(value: &Value) -> Result<Vec<String>, String> {
    match value {
        Value::Null => Ok(Vec::new()),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                Ok(Vec::new())
            } else {
                Ok(vec![t.to_string()])
            }
        }
        Value::Array(arr) => {
            let mut out = Vec::with_capacity(arr.len());
            for (i, item) in arr.iter().enumerate() {
                let s = item
                    .as_str()
                    .ok_or_else(|| format!("stop_after[{i}] debe ser string"))?
                    .trim();
                if !s.is_empty() {
                    out.push(s.to_string());
                }
            }
            Ok(out)
        }
        _ => Err("stop_after debe ser lista de strings o string legacy".into()),
    }
}

/// Lee `stop_after` desde inputs (ausente → `[]`).
pub fn stop_after_from_inputs(inputs: &Value) -> Result<Vec<String>, String> {
    match inputs.get("stop_after") {
        None => Ok(Vec::new()),
        Some(v) => normalize_stop_after(v),
    }
}

pub fn resume_requested(inputs: &Value) -> bool {
    inputs
        .get("resume")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Evidencia de workspace inicializado para waivar seeds (AUT-237 / D2).
/// Fail-closed: path vacío, fichero ausente, JSON inválido o array vacío → false.
/// Preferido: report `workspace_init` con status `executed`|`skipped`.
/// Mínimo aceptable: `phase_reports` array no vacío.
pub fn workspace_initialized_for_seed_waiver(workspace_path: &str) -> bool {
    match load_phase_reports(workspace_path) {
        // D2: Some(arr) no vacío. Preferible que incluya workspace_init executed|skipped
        // (los callers/tests de waiver usan ese shape); fail-closed si vacío/ausente/inválido.
        Ok(Some(arr)) if !arr.is_empty() => true,
        _ => false,
    }
}

fn resolve_workspace_path_for_seed_waiver(
    repo: &Path,
    process_name: &str,
    workspace_template: &str,
    inputs: &Value,
) -> Option<String> {
    if let Ok(Some(ws)) =
        super::workspace::preview_workspace_path(repo, process_name, workspace_template, inputs)
    {
        return Some(ws.to_string_lossy().into_owned());
    }
    let eid = inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    let entry = lookup_active_execution(repo, eid).ok().flatten()?;
    let p = entry
        .get("workspace_path")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    let path = Path::new(p);
    Some(if path.is_absolute() {
        p.to_string()
    } else {
        repo.join(p).to_string_lossy().into_owned()
    })
}

/// Claves obligatorias del contrato que pueden omitirse en `resume` con workspace ya inicializado.
pub fn resume_exempt_required_keys(
    repo: &std::path::Path,
    process_name: &str,
    workspace_template: &str,
    inputs: &Value,
) -> Vec<&'static str> {
    if !resume_requested(inputs) {
        return Vec::new();
    }
    let keys: Vec<&'static str> = match process_name {
        "bug-fix" => vec!["bug_summary"],
        "feature" => vec!["feature_name"],
        "refactorization" => vec!["refactor_goal", "refined_constraints"],
        _ => return Vec::new(),
    };
    let Some(ws) =
        resolve_workspace_path_for_seed_waiver(repo, process_name, workspace_template, inputs)
    else {
        return Vec::new();
    };
    if workspace_initialized_for_seed_waiver(&ws) {
        keys
    } else {
        Vec::new()
    }
}

/// AUT-290: `1..=64` B, ASCII `[A-Za-z0-9_-]`.
pub fn validate_execution_id(eid: &str) -> Result<(), String> {
    let t = eid.trim();
    if t.is_empty() {
        return Err("execution_id vacío".into());
    }
    if t.len() > 64 {
        return Err("execution_id demasiado largo".into());
    }
    if !t
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("execution_id contiene caracteres inválidos".into());
    }
    Ok(())
}

struct FlockGuard {
    _file: File,
}

fn exclusive_file_lock(lock_path: &Path) -> Result<FlockGuard, String> {
    if let Some(parent) = lock_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if let Some(name) = lock_path.file_name().and_then(|s| s.to_str()) {
        if name.len() > 128 {
            return Err("nombre de lock excede presupuesto ecryptfs".into());
        }
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(lock_path)
        .map_err(|e| e.to_string())?;
    let fd = file.as_raw_fd();
    let rc = unsafe { libc::flock(fd, libc::LOCK_EX) };
    if rc != 0 {
        return Err(format!("flock LOCK_EX: {}", std::io::Error::last_os_error()));
    }
    Ok(FlockGuard { _file: file })
}

fn unique_tmp_beside(path: &Path) -> Result<PathBuf, String> {
    let parent = path.parent().ok_or_else(|| "ruta índice sin directorio".to_string())?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("active-executions");
    let tmp_name = format!("{stem}.{}.tmp", Uuid::new_v4());
    if tmp_name.len() > 128 {
        return Err("nombre tmp excede presupuesto ecryptfs".into());
    }
    Ok(parent.join(tmp_name))
}

fn atomic_write_json_simple(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    fs::write(&tmp, &body).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

fn atomic_write_json_index(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = unique_tmp_beside(path)?;
    let mut file = File::create(&tmp).map_err(|e| e.to_string())?;
    let body = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    file.write_all(&body).map_err(|e| e.to_string())?;
    let _ = file.sync_all();
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

fn active_executions_lock_path(repo: &Path) -> PathBuf {
    active_executions_path(repo)
        .parent()
        .map(|p| p.join("active-executions.lock"))
        .unwrap_or_else(|| repo.join(".SddIA/state/active-executions.lock"))
}

fn with_active_executions_index_mut<R>(
    repo: &Path,
    f: impl FnOnce(&mut Value) -> Result<R, String>,
) -> Result<R, String> {
    let path = active_executions_path(repo);
    let _guard = exclusive_file_lock(&active_executions_lock_path(repo))?;
    let mut index = load_active_index(repo)?;
    let out = f(&mut index)?;
    atomic_write_json_index(&path, &index)?;
    Ok(out)
}

/// Persistencia atómica de `{workspace}/phase_reports.json`.
pub fn persist_phase_reports_atomic(workspace_path: &str, reports: &[Value]) -> Result<(), String> {
    let ws = workspace_path.trim();
    if ws.is_empty() {
        return Ok(());
    }
    let path = Path::new(ws).join("phase_reports.json");
    atomic_write_json_simple(&path, &Value::Array(reports.to_vec()))
}

pub fn load_phase_reports(workspace_path: &str) -> Result<Option<Vec<Value>>, String> {
    let ws = workspace_path.trim();
    if ws.is_empty() {
        return Ok(None);
    }
    let path = Path::new(ws).join("phase_reports.json");
    if !path.is_file() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    match value {
        Value::Array(arr) => Ok(Some(arr)),
        _ => Err("phase_reports.json no es un array".into()),
    }
}

fn active_executions_path(repo: &Path) -> PathBuf {
    repo.join(ACTIVE_EXECUTIONS_REL)
}

pub fn load_active_index(repo: &Path) -> Result<Value, String> {
    let path = active_executions_path(repo);
    if !path.is_file() {
        return Ok(json!({"version": 1, "executions": {}}));
    }
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut value: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if value.get("version").is_none() {
        value["version"] = json!(1);
    }
    if value.get("executions").is_none() {
        value["executions"] = json!({});
    }
    Ok(value)
}

pub fn upsert_active_execution(
    repo: &Path,
    execution_id: &str,
    entry: Value,
) -> Result<(), String> {
    let eid = execution_id.trim();
    if eid.is_empty() {
        return Ok(());
    }
    validate_execution_id(eid)?;
    with_active_executions_index_mut(repo, |index| {
        let executions = index
            .get_mut("executions")
            .and_then(|v| v.as_object_mut())
            .ok_or_else(|| "active-executions.json inválido".to_string())?;
        let mut entry = entry;
        if usable_project_slug_from_value(entry.get("project_slug")).is_none() {
            if let Some(existing) = executions.get(eid) {
                if let Some(prev) = usable_project_slug_from_value(existing.get("project_slug")) {
                    entry["project_slug"] = json!(prev);
                }
            }
        }
        executions.insert(eid.to_string(), entry);
        Ok(())
    })
}


/// D11: death_reason corto, sin rutas absolutas de host, tope 512 B.
pub fn sanitize_death_reason(raw: &str) -> String {
    let s = raw.trim().replace('\n', " ").replace('\r', " ");
    let mut cleaned = String::new();
    for token in s.split_whitespace() {
        if token.starts_with('/') || token.contains(":\\") {
            cleaned.push_str("<path>");
        } else {
            cleaned.push_str(token);
        }
        cleaned.push(' ');
    }
    let mut out = cleaned.trim().to_string();
    if out.is_empty() {
        out = "process_not_alive".into();
    }
    if out.len() > 512 {
        let mut end = 512;
        while end > 0 && !out.is_char_boundary(end) {
            end -= 1;
        }
        out.truncate(end);
    }
    out
}

/// D10: aborto detach pre-fase. No pisa cancelled ni terminal ya escrito.
pub fn mark_running_failed_pre_phase(
    repo: &Path,
    execution_id: &str,
    reason: &str,
) -> Result<(), String> {
    let eid = execution_id.trim();
    validate_execution_id(eid)?;
    let Some(existing) = lookup_active_execution(repo, eid)? else {
        return Ok(());
    };
    let status = existing.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if status != "running" {
        return Ok(());
    }
    if let Some(ws) = existing.get("workspace_path").and_then(|v| v.as_str()) {
        let ws_fs = workspace_fs_path(repo, ws);
        match load_phase_reports(&ws_fs.to_string_lossy()) {
            Ok(Some(arr)) if !arr.is_empty() => return Ok(()),
            _ => {}
        }
    }
    let death = sanitize_death_reason(reason);
    update_active_execution_fields(
        repo,
        eid,
        &json!({
            "status": "failed",
            "death_reason": death,
        }),
    )?;
    Ok(())
}

/// Fusiona campos en una entrada existente preservando metadatos no incluidos en `patch`.
pub fn update_active_execution_fields(
    repo: &Path,
    execution_id: &str,
    patch: &Value,
) -> Result<Value, String> {
    let eid = execution_id.trim();
    validate_execution_id(eid)?;
    let patch_obj = patch
        .as_object()
        .ok_or_else(|| "patch debe ser objeto JSON".to_string())?;
    with_active_executions_index_mut(repo, |index| {
        let executions = index
            .get_mut("executions")
            .and_then(|v| v.as_object_mut())
            .ok_or_else(|| "active-executions.json inválido".to_string())?;
        let entry = executions
            .get_mut(eid)
            .ok_or_else(|| "execution_id no encontrado".to_string())?;
        if let Some(obj) = entry.as_object_mut() {
            for (k, v) in patch_obj {
                obj.insert(k.clone(), v.clone());
            }
            obj.insert(
                "updated_at".to_string(),
                json!(chrono_like_now()),
            );
            return Ok(entry.clone());
        }
        Err("entrada índice inválida".into())
    })
}

pub fn lookup_active_execution(repo: &Path, execution_id: &str) -> Result<Option<Value>, String> {
    let eid = execution_id.trim();
    if eid.is_empty() {
        return Ok(None);
    }
    let index = load_active_index(repo)?;
    Ok(index
        .get("executions")
        .and_then(Value::as_object)
        .and_then(|m| m.get(eid))
        .cloned())
}

fn persist_ref_input_blank(inputs: &Value) -> bool {
    match inputs.get("persist_ref") {
        None => true,
        Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        Some(_) => false,
    }
}

/// AUT-279: con `resume` y `persist_ref` en blanco, copia `persist_ref` usable del índice activo.
/// Ausencia de id o de entrada = no-op. Fallo de lectura o JSON del índice = `Err`.
pub fn hydrate_persist_ref_from_active_execution(
    repo: &Path,
    inputs: &mut Value,
) -> Result<(), String> {
    if !resume_requested(inputs) {
        return Ok(());
    }
    let Some(eid) = inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return Ok(());
    };
    if !persist_ref_input_blank(inputs) {
        return Ok(());
    }
    let Some(entry) = lookup_active_execution(repo, eid)? else {
        return Ok(());
    };
    let Some(pref) = entry
        .get("persist_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return Ok(());
    };
    let obj = inputs
        .as_object_mut()
        .ok_or_else(|| "process_inputs debe ser objeto JSON".to_string())?;
    obj.insert("persist_ref".to_string(), json!(pref));
    Ok(())
}

fn usable_project_slug_str(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn usable_project_slug_from_value(v: Option<&Value>) -> Option<String> {
    usable_project_slug_str(v.and_then(|x| x.as_str()))
}

fn project_slug_input_blank(inputs: &Value) -> bool {
    usable_project_slug_from_value(inputs.get("project_slug")).is_none()
}

fn stamp_project_slug_on_entry(entry: &mut Value, incoming: Option<&str>, prior: Option<&Value>) {
    let slug = usable_project_slug_str(incoming).or_else(|| {
        prior.and_then(|e| usable_project_slug_from_value(e.get("project_slug")))
    });
    if let Some(s) = slug {
        entry["project_slug"] = json!(s);
    }
}

fn workspace_fs_path(repo: &Path, ws: &str) -> PathBuf {
    let p = Path::new(ws);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        repo.join(ws)
    }
}

/// D2: snapshot de resume para corridas síncronas. No pisa `async_inputs.json` ya escrito.
pub(crate) fn maybe_write_sync_resume_snapshot(workspace_abs: &Path, inputs: &Value) {
    if !inputs.is_object() {
        return;
    }
    if !workspace_abs.is_dir() {
        return;
    }
    let name = "async_inputs.json";
    debug_assert!(name.len() <= 128);
    let path = workspace_abs.join(name);
    if path.is_file() {
        return;
    }
    let tmp_name = "async_inputs.json.tmp";
    if tmp_name.len() > 128 {
        return;
    }
    let tmp = workspace_abs.join(tmp_name);
    if let Ok(body) = serde_json::to_vec_pretty(inputs) {
        if fs::write(&tmp, &body).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }
}

/// AUT-344: con `resume` y `project_slug` en blanco, copia el slug usable del índice activo.
/// Ausencia de id, de entrada o de slug = no-op. Fallo de lectura o JSON del índice = `Err`.
pub fn hydrate_project_slug_from_active_execution(
    repo: &Path,
    inputs: &mut Value,
) -> Result<(), String> {
    if !resume_requested(inputs) {
        return Ok(());
    }
    let Some(eid) = inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return Ok(());
    };
    if !project_slug_input_blank(inputs) {
        return Ok(());
    }
    let Some(entry) = lookup_active_execution(repo, eid)? else {
        return Ok(());
    };
    let Some(slug) = usable_project_slug_from_value(entry.get("project_slug")) else {
        return Ok(());
    };
    let obj = inputs
        .as_object_mut()
        .ok_or_else(|| "process_inputs debe ser objeto JSON".to_string())?;
    obj.insert("project_slug".to_string(), json!(slug));
    Ok(())
}

pub fn active_execution_entry(
    process_name: &str,
    workspace_path: &str,
    persist_ref: Option<&str>,
    status: &str,
    stop_after: &[String],
) -> Value {
    active_execution_entry_extended(process_name, workspace_path, persist_ref, status, stop_after, None, None, false, None)
}

pub fn active_execution_entry_extended(
    process_name: &str,
    workspace_path: &str,
    persist_ref: Option<&str>,
    status: &str,
    stop_after: &[String],
    pid: Option<u32>,
    pgid: Option<u32>,
    async_boot: bool,
    cancelled_at: Option<&str>,
) -> Value {
    let updated_at = chrono_like_now();
    let mut map = Map::new();
    map.insert("process_name".into(), json!(process_name));
    map.insert("workspace_path".into(), json!(workspace_path));
    map.insert("persist_ref".into(), json!(persist_ref));
    map.insert("status".into(), json!(status));
    map.insert("stop_after".into(), json!(stop_after));
    map.insert("updated_at".into(), json!(updated_at));
    if let Some(p) = pid {
        map.insert("pid".into(), json!(p));
    }
    if let Some(g) = pgid {
        map.insert("pgid".into(), json!(g));
    }
    if async_boot {
        map.insert("async".into(), json!(true));
    }
    if let Some(c) = cancelled_at {
        map.insert("cancelled_at".into(), json!(c));
    }
    Value::Object(map)
}

/// Paridad `executor::flush_active` (AUT-335): upsert fail-soft con preservación de metadatos.
pub(crate) fn flush_active_execution(
    repo: &Path,
    process_name: &str,
    execution_id: Option<&str>,
    workspace_path: Option<&str>,
    inputs: &Value,
    status: &str,
    stop_after: &[String],
) {
    let Some(eid) = execution_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return;
    };
    let Some(ws) = workspace_path.map(str::trim).filter(|s| !s.is_empty()) else {
        return;
    };
    let ws_ledger = crate::engine::diff_seal::path_str_for_json(repo, ws)
        .unwrap_or_else(|| ws.to_string());
    if let Ok(Some(existing)) = lookup_active_execution(repo, eid) {
        if existing.get("status").and_then(|v| v.as_str()) == Some("cancelled") {
            return;
        }
    }
    let pref = inputs.get("persist_ref").and_then(|v| v.as_str());
    let mut entry = active_execution_entry(process_name, &ws_ledger, pref, status, stop_after);
    let existing = lookup_active_execution(repo, eid).ok().flatten();
    if let Some(existing) = existing.as_ref() {
        for key in ["pid", "pgid", "async", "cancelled_at", "death_reason"] {
            if let Some(v) = existing.get(key) {
                entry[key] = v.clone();
            }
        }
    }
    stamp_project_slug_on_entry(
        &mut entry,
        inputs.get("project_slug").and_then(|v| v.as_str()),
        existing.as_ref(),
    );
    maybe_write_sync_resume_snapshot(&workspace_fs_path(repo, ws), inputs);
    if let Err(e) = upsert_active_execution(repo, eid, entry) {
        eprintln!("active-executions.json: {e}");
    }
}

fn chrono_like_now() -> String {
    // ISO-8601 aproximado sin dependencia chrono: SystemTime → millis.
    use std::time::{SystemTime, UNIX_EPOCH};
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{ms}")
}

/// Verifica artefactos de diseño bajo persist_ref (spec.md + plan.md si aplica).
pub fn design_artifacts_ready(repo: &Path, inputs: &Value, require_plan: bool) -> bool {
    let Some(pref) = inputs.get("persist_ref").and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()) else {
        return false;
    };
    let base = repo.join(pref);
    if !base.join("spec.md").is_file() {
        return false;
    }
    if require_plan && !base.join("plan.md").is_file() {
        return false;
    }
    true
}

pub fn phase_id_of(phase: &Value) -> Option<&str> {
    phase
        .get("id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

pub fn is_valid_phase_id(id: &str) -> bool {
    let mut chars = id.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use std::os::unix::fs::PermissionsExt;
    use tempfile::TempDir;
    use uuid::Uuid;

    fn feat(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Feature, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    #[test]
    fn normalize_stop_after_legacy_string() {
        assert_eq!(
            normalize_stop_after(&json!("design")).unwrap(),
            vec!["design".to_string()]
        );
        assert_eq!(normalize_stop_after(&json!(null)).unwrap(), Vec::<String>::new());
        assert_eq!(
            normalize_stop_after(&json!(["design", "execution"])).unwrap(),
            vec!["design".to_string(), "execution".to_string()]
        );
        assert!(normalize_stop_after(&json!(42)).is_err());
    }

    #[test]
    fn persist_phase_reports_atomic_roundtrip() {
        let dir = std::env::temp_dir().join(format!("sddia-reg-{}", Uuid::new_v4()));
        let reports = vec![json!({"phase_id": "design", "status": "executed"})];
        persist_phase_reports_atomic(dir.to_str().unwrap(), &reports).unwrap();
        let loaded = load_phase_reports(dir.to_str().unwrap()).unwrap().unwrap();
        assert_eq!(loaded[0]["phase_id"], "design");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn active_executions_not_under_docs() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let persist = feat("x");
        upsert_active_execution(
            repo,
            "eid-1",
            active_execution_entry(
                "feature",
                ".SddIA/workspaces/feature/eid-1/",
                Some(persist.as_str()),
                "running",
                &["design".into()],
            ),
        )
        .unwrap();
        let path = repo.join(ACTIVE_EXECUTIONS_REL);
        assert!(path.is_file());
        assert!(!path.starts_with(repo.join("docs")));
        let looked = lookup_active_execution(repo, "eid-1").unwrap().unwrap();
        assert_eq!(looked["process_name"], "feature");
    }

    #[test]
    fn aut237_bug_summary_still_required_resume_without_reports() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aaaaaaaa-bbbb-4ccc-dddd-eeeeeeeeeeee";
        let tpl = ".SddIA/workspaces/{process_name}/{execution_id}/";
        let inputs_resume = json!({"resume": true, "execution_id": eid, "tracker_ref": "AUT-237"});
        assert!(
            resume_exempt_required_keys(repo, "bug-fix", tpl, &inputs_resume).is_empty(),
            "resume sin workspace materializado no exime bug_summary"
        );

        let ws = repo.join(format!(".SddIA/workspaces/bug-fix/{eid}"));
        fs::create_dir_all(&ws).unwrap();
        fs::write(ws.join("phase_reports.json"), "[]").unwrap();
        assert!(
            resume_exempt_required_keys(repo, "bug-fix", tpl, &inputs_resume).is_empty(),
            "array vacío no evidencia init (fail-closed)"
        );
        assert!(!workspace_initialized_for_seed_waiver(ws.to_str().unwrap()));
    }

    #[test]
    fn aut237_bug_summary_waived_on_resume_with_phase_reports() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aaaaaaaa-bbbb-4ccc-dddd-eeeeeeeeeeee";
        let tpl = ".SddIA/workspaces/{process_name}/{execution_id}/";
        let inputs_resume = json!({"resume": true, "execution_id": eid, "tracker_ref": "AUT-237"});
        let ws = repo.join(format!(".SddIA/workspaces/bug-fix/{eid}"));
        fs::create_dir_all(&ws).unwrap();
        fs::write(
            ws.join("phase_reports.json"),
            r#"[{"phase_id":"workspace_init","status":"executed"}]"#,
        )
        .unwrap();
        assert!(workspace_initialized_for_seed_waiver(ws.to_str().unwrap()));
        let keys = resume_exempt_required_keys(repo, "bug-fix", tpl, &inputs_resume);
        assert_eq!(keys, vec!["bug_summary"]);
    }

    #[test]
    fn phase_id_snake_case() {
        assert!(is_valid_phase_id("design"));
        assert!(is_valid_phase_id("workspace_init"));
        assert!(!is_valid_phase_id("Diseño"));
        assert!(!is_valid_phase_id(""));
        assert!(!is_valid_phase_id("1design"));
    }

    fn write_index(repo: &Path, body: &str) {
        let path = repo.join(ACTIVE_EXECUTIONS_REL);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let name = path.file_name().and_then(|s| s.to_str()).unwrap();
        assert!(name.len() <= 128);
        fs::write(&path, body).unwrap();
    }

    fn bugfix_def() -> crate::core::resolver::ProcessDef {
        crate::core::resolver::ProcessDef::new()
    }

    fn run_generic_fn_body(src: &str) -> String {
        let marker = "fn run_generic(";
        let start = src.find(marker).expect("fn run_generic");
        let rest = &src[start..];
        let brace = rest.find('{').expect("brace");
        let mut depth = 0i32;
        for (i, ch) in rest[brace..].char_indices() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    return rest[brace..=brace + i].to_string();
                }
            }
        }
        panic!("unclosed run_generic");
    }

    #[test]
    fn aut279_ac1_resume_hydrates_persist_ref_and_defaults_derive_branch() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut279-ac1";
        let pref = "docs/fixes/aut279-slug";
        write_index(
            repo,
            &format!(
                r#"{{"version":1,"executions":{{"{eid}":{{"process_name":"bug-fix","workspace_path":"ws","persist_ref":"{pref}","status":"running","stop_after":[]}}}}}}"#
            ),
        );
        let mut inputs = json!({
            "resume": true,
            "execution_id": eid,
            "persist_ref": "   "
        });
        hydrate_persist_ref_from_active_execution(repo, &mut inputs).unwrap();
        assert_eq!(inputs["persist_ref"], pref);
        crate::core::defaults::apply_deterministic_process_defaults(
            repo,
            "bug-fix",
            &bugfix_def(),
            &mut inputs,
        )
        .unwrap();
        assert_eq!(inputs["persist_ref"], pref);
        assert_eq!(inputs["branch_name"], "fix/aut279-slug");
        assert_eq!(inputs["base_branch"], "main");
    }

    #[test]
    fn aut279_ac2_explicit_overrides_stay_intact() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut279-ac2";
        write_index(
            repo,
            &format!(
                r#"{{"version":1,"executions":{{"{eid}":{{"persist_ref":"docs/fixes/from-index"}}}}}}"#
            ),
        );
        let mut inputs = json!({
            "resume": true,
            "execution_id": eid,
            "persist_ref": "docs/fixes/explicit-ref",
            "branch_name": "fix/explicit-branch",
            "base_branch": "release"
        });
        hydrate_persist_ref_from_active_execution(repo, &mut inputs).unwrap();
        crate::core::defaults::apply_deterministic_process_defaults(
            repo,
            "bug-fix",
            &bugfix_def(),
            &mut inputs,
        )
        .unwrap();
        assert_eq!(inputs["persist_ref"], "docs/fixes/explicit-ref");
        assert_eq!(inputs["branch_name"], "fix/explicit-branch");
        assert_eq!(inputs["base_branch"], "release");
    }

    #[test]
    fn aut279_ac3_missing_blank_or_unknown_execution_is_noop_and_io_fails_closed() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        write_index(
            repo,
            r#"{"version":1,"executions":{"known":{"persist_ref":"docs/fixes/known"}}}"#,
        );

        let mut missing = json!({"resume": true, "persist_ref": ""});
        hydrate_persist_ref_from_active_execution(repo, &mut missing).unwrap();
        assert_eq!(missing["persist_ref"], "");

        let mut blank_eid = json!({"resume": true, "execution_id": "  ", "persist_ref": null});
        hydrate_persist_ref_from_active_execution(repo, &mut blank_eid).unwrap();
        assert!(blank_eid.get("persist_ref").unwrap().is_null());

        let mut unknown = json!({"resume": true, "execution_id": "missing-eid"});
        hydrate_persist_ref_from_active_execution(repo, &mut unknown).unwrap();
        assert!(unknown.get("persist_ref").is_none());

        let mut unusable = json!({"resume": true, "execution_id": "known"});
        write_index(repo, r#"{"version":1,"executions":{"known":{"persist_ref":"  "}}}"#);
        hydrate_persist_ref_from_active_execution(repo, &mut unusable).unwrap();
        assert!(unusable.get("persist_ref").is_none());

        let mut resume_off = json!({"resume": false, "execution_id": "known"});
        write_index(
            repo,
            r#"{"version":1,"executions":{"known":{"persist_ref":"docs/fixes/known"}}}"#,
        );
        hydrate_persist_ref_from_active_execution(repo, &mut resume_off).unwrap();
        assert!(resume_off.get("persist_ref").is_none());

        let io_root = TempDir::new().unwrap();
        let path = io_root.path().join(ACTIVE_EXECUTIONS_REL);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"{}").unwrap();
        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_mode(0o000);
        fs::set_permissions(&path, perms).unwrap();
        let mut corrupt_inputs = json!({"resume": true, "execution_id": "known"});
        let io_err =
            hydrate_persist_ref_from_active_execution(io_root.path(), &mut corrupt_inputs);
        let mut restore = fs::metadata(&path).unwrap().permissions();
        restore.set_mode(0o644);
        fs::set_permissions(&path, restore).unwrap();
        assert!(io_err.is_err());
        assert!(corrupt_inputs.get("persist_ref").is_none());

        let bad = TempDir::new().unwrap();
        write_index(bad.path(), "{not-json");
        let mut bad_inputs = json!({"resume": true, "execution_id": "known"});
        assert!(hydrate_persist_ref_from_active_execution(bad.path(), &mut bad_inputs).is_err());
        assert!(bad_inputs.get("persist_ref").is_none());
    }

    #[test]
    fn aut335_residual_flush_preserves_pid_pgid() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut335-preserve-eid";
        upsert_active_execution(
            repo,
            eid,
            active_execution_entry_extended(
                "pull-request-review",
                ".SddIA/workspaces/pull-request-review/p",
                None,
                "running",
                &[],
                Some(99),
                Some(88),
                false,
                None,
            ),
        )
        .unwrap();
        flush_active_execution(
            repo,
            "pull-request-review",
            Some(eid),
            Some(".SddIA/workspaces/pull-request-review/p"),
            &json!({}),
            "completed",
            &[],
        );
        let got = lookup_active_execution(repo, eid).unwrap().unwrap();
        assert_eq!(got["pid"], 99);
        assert_eq!(got["pgid"], 88);
        assert_eq!(got["status"], "completed");
    }

    #[test]
    fn aut335_residual_run_generic_indexes_execution() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut335-residual-eid";
        let inputs = json!({"execution_id": eid, "persist_ref": "docs/fixes/aut-335"});
        flush_active_execution(
            repo,
            "pull-request-review",
            Some(eid),
            Some(".SddIA/workspaces/pull-request-review/aut335-residual-eid"),
            &inputs,
            "running",
            &[],
        );
        flush_active_execution(
            repo,
            "pull-request-review",
            Some(eid),
            Some(".SddIA/workspaces/pull-request-review/aut335-residual-eid"),
            &inputs,
            "completed",
            &[],
        );
        let got = lookup_active_execution(repo, eid).unwrap();
        assert!(got.is_some());
        let entry = got.unwrap();
        assert_eq!(entry["process_name"], "pull-request-review");
        assert_eq!(entry["status"], "completed");
        assert!(!entry["workspace_path"]
            .as_str()
            .unwrap_or("/")
            .starts_with('/'));
    }

    #[test]
    fn aut335_execution_status_lookup_after_residual() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut335-f1-equiv";
        flush_active_execution(
            repo,
            "accept-pr",
            Some(eid),
            Some(".SddIA/workspaces/accept-pr/x"),
            &json!({}),
            "running",
            &[],
        );
        assert!(lookup_active_execution(repo, eid).unwrap().is_some());
    }

    #[test]
    fn aut290_registry_lookup_direct_get() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut290-lookup-eid";
        upsert_active_execution(
            repo,
            eid,
            active_execution_entry("feature", "ws-rel", None, "running", &[]),
        )
        .unwrap();
        let got = lookup_active_execution(repo, eid).unwrap().unwrap();
        assert_eq!(got["process_name"], "feature");
        assert!(lookup_active_execution(repo, "missing").unwrap().is_none());
    }

    #[test]
    fn aut279_ac4_both_run_generic_call_hydrate_before_defaults() {
        let executor = include_str!("executor.rs");
        let residual = include_str!("residual_runner.rs");
        for src in [executor, residual] {
            let body = run_generic_fn_body(src);
            let hydrate = body
                .find("hydrate_persist_ref_from_active_execution")
                .expect("hydrate call");
            let defaults = body
                .find("apply_deterministic_process_defaults")
                .expect("defaults call");
            assert!(hydrate < defaults);
        }
    }

    fn write_ws_reports(repo: &Path, process: &str, eid: &str) -> std::path::PathBuf {
        let ws = repo.join(format!(".SddIA/workspaces/{process}/{eid}"));
        fs::create_dir_all(&ws).unwrap();
        fs::write(
            ws.join("phase_reports.json"),
            r#"[{"phase_id":"workspace_init","status":"executed"}]"#,
        )
        .unwrap();
        ws
    }

    #[test]
    fn aut344_flush_persists_project_slug() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut344-flush-slug";
        let ws = ".SddIA/workspaces/bug-fix/aut344-flush-slug";
        fs::create_dir_all(repo.join(ws)).unwrap();
        flush_active_execution(
            repo,
            "bug-fix",
            Some(eid),
            Some(ws),
            &json!({"persist_ref": "docs/fixes/aut-344", "project_slug": " core "}),
            "running",
            &[],
        );
        let got = lookup_active_execution(repo, eid).unwrap().unwrap();
        assert_eq!(got["project_slug"], "core");
    }

    #[test]
    fn aut344_flush_blank_slug_preserves_prior() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut344-flush-keep";
        let ws = ".SddIA/workspaces/bug-fix/aut344-flush-keep";
        fs::create_dir_all(repo.join(ws)).unwrap();
        flush_active_execution(
            repo,
            "bug-fix",
            Some(eid),
            Some(ws),
            &json!({"project_slug": "core"}),
            "running",
            &[],
        );
        flush_active_execution(
            repo,
            "bug-fix",
            Some(eid),
            Some(ws),
            &json!({"project_slug": "  "}),
            "awaiting_agents",
            &[],
        );
        let got = lookup_active_execution(repo, eid).unwrap().unwrap();
        assert_eq!(got["project_slug"], "core");
        assert_eq!(got["status"], "awaiting_agents");
    }

    #[test]
    fn aut344_hydrate_project_slug_on_resume() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut344-hydrate-slug";
        write_index(
            repo,
            &format!(
                r#"{{"version":1,"executions":{{"{eid}":{{"process_name":"bug-fix","workspace_path":"ws","persist_ref":"docs/fixes/aut-344","project_slug":"core","status":"blocked","stop_after":[]}}}}}}"#
            ),
        );
        let mut blank = json!({
            "resume": true,
            "execution_id": eid,
            "project_slug": "   "
        });
        hydrate_project_slug_from_active_execution(repo, &mut blank).unwrap();
        assert_eq!(blank["project_slug"], "core");

        let mut overlay = json!({
            "resume": true,
            "execution_id": eid,
            "project_slug": "piloto"
        });
        hydrate_project_slug_from_active_execution(repo, &mut overlay).unwrap();
        assert_eq!(overlay["project_slug"], "piloto");

        let mut missing = json!({"resume": true, "execution_id": "no-such"});
        hydrate_project_slug_from_active_execution(repo, &mut missing).unwrap();
        assert!(missing.get("project_slug").is_none());
    }

    #[test]
    fn aut344_sync_resume_snapshot_written() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut344-snap";
        let ws_rel = ".SddIA/workspaces/bug-fix/aut344-snap";
        let ws = repo.join(ws_rel);
        fs::create_dir_all(&ws).unwrap();
        let snap = ws.join("async_inputs.json");
        assert!(snap.file_name().unwrap().len() <= 128);
        flush_active_execution(
            repo,
            "bug-fix",
            Some(eid),
            Some(ws_rel),
            &json!({"project_slug": "core", "persist_ref": "docs/fixes/aut-344"}),
            "running",
            &[],
        );
        assert!(snap.is_file());
        let body: Value = serde_json::from_str(&fs::read_to_string(&snap).unwrap()).unwrap();
        assert_eq!(body["project_slug"], "core");
        fs::write(&snap, r#"{"project_slug":"keep-me"}"#).unwrap();
        flush_active_execution(
            repo,
            "bug-fix",
            Some(eid),
            Some(ws_rel),
            &json!({"project_slug": "other"}),
            "running",
            &[],
        );
        let kept: Value = serde_json::from_str(&fs::read_to_string(&snap).unwrap()).unwrap();
        assert_eq!(kept["project_slug"], "keep-me");
    }

    #[test]
    fn aut344_resume_exempt_feature_and_refactor_seeds() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let tpl = ".SddIA/workspaces/{process_name}/{execution_id}/";

        let feat_eid = "aut344-feat-exempt";
        let feat_resume = json!({"resume": true, "execution_id": feat_eid});
        assert!(
            resume_exempt_required_keys(repo, "feature", tpl, &feat_resume).is_empty(),
            "feature sin init = fail-closed"
        );
        write_ws_reports(repo, "feature", feat_eid);
        assert_eq!(
            resume_exempt_required_keys(repo, "feature", tpl, &feat_resume),
            vec!["feature_name"]
        );

        let ref_eid = "aut344-ref-exempt";
        let ref_resume = json!({"resume": true, "execution_id": ref_eid});
        assert!(resume_exempt_required_keys(repo, "refactorization", tpl, &ref_resume).is_empty());
        write_ws_reports(repo, "refactorization", ref_eid);
        assert_eq!(
            resume_exempt_required_keys(repo, "refactorization", tpl, &ref_resume),
            vec!["refactor_goal", "refined_constraints"]
        );

        let bug_eid = "aut344-bug-exempt";
        write_ws_reports(repo, "bug-fix", bug_eid);
        assert_eq!(
            resume_exempt_required_keys(
                repo,
                "bug-fix",
                tpl,
                &json!({"resume": true, "execution_id": bug_eid})
            ),
            vec!["bug_summary"]
        );
        assert!(resume_exempt_required_keys(
            repo,
            "feature",
            tpl,
            &json!({"execution_id": feat_eid})
        )
        .is_empty());
    }

    #[test]
    fn aut344_both_run_generic_hydrate_slug_before_defaults() {
        let executor = include_str!("executor.rs");
        let residual = include_str!("residual_runner.rs");
        for src in [executor, residual] {
            let body = run_generic_fn_body(src);
            let persist = body
                .find("hydrate_persist_ref_from_active_execution")
                .expect("hydrate persist");
            let slug = body
                .find("hydrate_project_slug_from_active_execution")
                .expect("hydrate slug");
            let defaults = body
                .find("apply_deterministic_process_defaults")
                .expect("defaults call");
            assert!(persist < slug, "persist_ref hydrate before slug");
            assert!(slug < defaults, "slug hydrate before defaults");
        }
    }

    #[test]
    fn aut344_hydrate_slug_then_bind_or_blank_on_miss() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let uuid = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
        let client = repo.join("client-demo");
        fs::create_dir_all(client.join(".git")).unwrap();
        fs::create_dir_all(client.join(".SddIA")).unwrap();
        let feat_root = PersistKind::Feature.canonical_root();
        let fix_root = PersistKind::Fix.canonical_root();
        fs::write(
            client.join(".SddIA/project.md"),
            format!(
                "---\nid: demo\nuuid: \"{uuid}\"\ngit_remote: https://example.invalid/demo.git\ndefault_branch: main\ndelivery_mode: branch_pr\ncontract_version: \"1.0.0\"\ncodex_slug: codex-software-engineering\ndocs_layout:\n  features: {feat_root}\n  fixes: {fix_root}\n  todos_pending: docs/todos/pending\n  todos_done: docs/todos/done\n---\n\n# demo\n"
            ),
        )
        .unwrap();
        fs::create_dir_all(repo.join(".SddIA/projects")).unwrap();
        fs::write(
            repo.join(".SddIA/projects/demo.md"),
            format!(
                "---\nid: demo\nuuid: \"{uuid}\"\nproject_root: \"{}\"\nmanifest_ref: .SddIA/project.md\ncodex_slug: codex-software-engineering\nstatus: active\n---\n\n# demo\n",
                client.display()
            ),
        )
        .unwrap();

        let eid = "aut344-bind";
        write_index(
            repo,
            &format!(
                r#"{{"version":1,"executions":{{"{eid}":{{"project_slug":"demo","status":"blocked"}}}}}}"#
            ),
        );
        let mut inputs = json!({"resume": true, "execution_id": eid});
        hydrate_project_slug_from_active_execution(repo, &mut inputs).unwrap();
        assert_eq!(inputs["project_slug"], "demo");
        let bound = crate::engine::project_binding::bind(repo, &inputs)
            .unwrap()
            .expect("bind with hydrated slug");
        assert_eq!(bound.slug, "demo");

        write_index(
            repo,
            r#"{"version":1,"executions":{"aut344-miss":{"status":"blocked"}}}"#,
        );
        let mut miss = json!({"resume": true, "execution_id": "aut344-miss"});
        hydrate_project_slug_from_active_execution(repo, &mut miss).unwrap();
        assert!(miss.get("project_slug").is_none());
        assert!(crate::engine::project_binding::bind(repo, &miss)
            .unwrap()
            .is_none());
    }
}
