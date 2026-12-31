//! Workspace dinámico (paridad `workspace_utils`).

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub use crate::core::paths::load_paths_config;

fn documentation_root(cfg: &Value) -> String {
    cfg.get("directories")
        .and_then(|d| d.get("documentation"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "docs".to_string())
}

pub fn resolve_documentation_features_path(_repo: &Path, cfg: &Value) -> String {
    cfg.get("paths")
        .and_then(|p| p.get("featurePath"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{}/features", documentation_root(cfg)))
}

pub fn resolve_documentation_fixes_path(_repo: &Path, cfg: &Value) -> String {
    cfg.get("paths")
        .and_then(|p| p.get("fixPath"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{}/fixes", documentation_root(cfg)))
}

pub fn resolve_documentation_refactors_path(_repo: &Path, cfg: &Value) -> String {
    cfg.get("paths")
        .and_then(|p| p.get("refactorPath"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{}/refactors", documentation_root(cfg)))
}

pub fn resolve_workspaces_root(repo: &Path, cfg: &Value) -> PathBuf {
    if let Some(root) = cfg
        .get("paths")
        .and_then(|p| p.get("workspacesRoot"))
        .and_then(|v| v.as_str())
    {
        let rel = root.trim().replace('\\', "/");
        return repo.join(rel);
    }
    repo.join(".SddIA/workspaces")
}

/// Ruta de workspace previa a `bootstrap_workspace` (resume / validación de inputs).
pub fn preview_workspace_path(
    repo: &Path,
    process_name: &str,
    workspace_template: &str,
    process_inputs: &Value,
) -> Result<Option<PathBuf>, String> {
    if let Some(existing) = process_inputs
        .get("workspace_path")
        .and_then(|v| v.as_str())
    {
        let t = existing.trim();
        if !t.is_empty() {
            let p = PathBuf::from(t);
            return Ok(Some(if p.is_absolute() {
                p
            } else {
                repo.join(p)
            }));
        }
    }
    let execution_id = process_inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            std::env::var("SDDIA_DETACHED_EXECUTION_ID")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        });
    let Some(execution_id) = execution_id else {
        return Ok(None);
    };
    let rel = workspace_template
        .replace("{process_name}", process_name)
        .replace("{execution_id}", &execution_id)
        .replace('\\', "/");
    let ws_path = if rel.starts_with(".SddIA/") || rel.starts_with("SddIA/") {
        repo.join(&rel)
    } else {
        resolve_workspaces_root(repo, &load_paths_config(repo)?).join(&rel)
    };
    Ok(Some(ws_path))
}

/// Ancla FS: absoluto se conserva; relativo se resuelve bajo `repo`.
pub fn resolve_workspace_fs(repo: &Path, ws: &str) -> PathBuf {
    let p = PathBuf::from(ws.trim());
    if p.as_os_str().is_empty() || p.is_absolute() {
        p
    } else {
        repo.join(p)
    }
}

fn workspace_json_from_abs(repo: &Path, abs: &Path) -> Result<String, String> {
    crate::engine::diff_seal::path_for_json(repo, abs)
        .filter(|s| !s.starts_with('/'))
        .ok_or_else(|| "workspace_path fuera del repo".to_string())
}

/// Peek superficial: directorio + fichero `phase_reports.json` presente.
/// Para waiver de seeds (AUT-237) usar `workspace_initialized_for_seed_waiver`
/// (array cargable no vacío / init evidenciado).
pub fn workspace_run_initialized(ws_path: &Path) -> bool {
    ws_path.is_dir() && ws_path.join("phase_reports.json").is_file()
}

pub fn bootstrap_workspace(
    repo: &Path,
    process_name: &str,
    workspace_template: &str,
    process_inputs: &mut Value,
    state: &mut Value,
) -> Result<Value, String> {
    let execution_id = process_inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            std::env::var("SDDIA_DETACHED_EXECUTION_ID")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let correlation_id = process_inputs
        .get("correlation_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            std::env::var("SDDIA_DETACHED_CORRELATION_ID")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        });

    let ws_abs = if let Some(existing) = process_inputs
        .get("workspace_path")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        resolve_workspace_fs(repo, existing)
    } else {
        let rel = workspace_template
            .replace("{process_name}", process_name)
            .replace("{execution_id}", &execution_id)
            .replace('\\', "/");
        if rel.starts_with(".SddIA/") || rel.starts_with("SddIA/") {
            repo.join(&rel)
        } else {
            resolve_workspaces_root(repo, &load_paths_config(repo)?).join(&rel)
        }
    };
    let ws_str = workspace_json_from_abs(repo, &ws_abs)?;
    fs::create_dir_all(&ws_abs).map_err(|e| format!("create_dir_all workspace: {e}"))?;

    if let Some(obj) = state.as_object_mut() {
        obj.insert("execution_id".into(), Value::String(execution_id.clone()));
        obj.insert("workspace_path".into(), Value::String(ws_str.clone()));
        obj.entry("as_of_utc").or_insert_with(|| {
            Value::String(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        });
    }
    if let Some(obj) = process_inputs.as_object_mut() {
        obj.insert("execution_id".into(), Value::String(execution_id.clone()));
        obj.insert("workspace_path".into(), Value::String(ws_str.clone()));
        if let Some(cid) = correlation_id.as_ref() {
            let blank = obj
                .get("correlation_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_none();
            if blank {
                obj.insert("correlation_id".into(), Value::String(cid.clone()));
            }
        }
    }
    if let Some(obj) = state.as_object_mut() {
        if let Some(cid) = correlation_id.as_ref() {
            let blank = obj
                .get("correlation_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_none();
            if blank {
                obj.insert("correlation_id".into(), Value::String(cid.clone()));
            }
        }
    }

    Ok(json!({
        "execution_id": execution_id,
        "workspace_path": ws_str,
        "workspace_template": workspace_template,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aut275_bootstrap_workspace_path_relative_to_repo() {
        let td = tempfile::tempdir().expect("temp");
        let repo = td.path();
        let mut inputs = json!({"execution_id": "aut275-boot"});
        let mut state = json!({});
        let out = bootstrap_workspace(
            repo,
            "bug-fix",
            ".SddIA/workspaces/{process_name}/{execution_id}",
            &mut inputs,
            &mut state,
        )
        .expect("bootstrap");
        for (label, raw) in [
            ("out", out.get("workspace_path")),
            ("state", state.get("workspace_path")),
            ("inputs", inputs.get("workspace_path")),
        ] {
            let s = raw.and_then(|v| v.as_str()).unwrap_or("");
            assert!(!s.is_empty(), "{label} vacío");
            assert!(!s.starts_with('/'), "{label} abs host");
            assert!(s.ends_with("aut275-boot"), "{label} plantilla");
            for seg in s.split('/') {
                assert!(seg.len() <= 128, "segmento > 128 B");
            }
        }
        let rel = out["workspace_path"].as_str().unwrap();
        assert!(repo.join(rel).is_dir());
        let abs = resolve_workspace_fs(repo, rel);
        crate::engine::execution_registry::persist_phase_reports_atomic(
            &abs.to_string_lossy(),
            &[json!({"phase_id": "aut275", "status": "executed"})],
        )
        .expect("persist");
        let report = abs.join("phase_reports.json");
        assert!(report.is_file());
        assert!(report.file_name().unwrap().len() <= 128);
        let loaded = crate::engine::execution_registry::load_phase_reports(&abs.to_string_lossy())
            .expect("load")
            .expect("array");
        assert_eq!(loaded.len(), 1);
    }

    #[test]
    fn aut275_bootstrap_rejects_workspace_outside_repo() {
        let td = tempfile::tempdir().expect("temp");
        let repo = td.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        let outside = td.path().join("outside-ws");
        let mut inputs = json!({
            "execution_id": "aut275-out",
            "workspace_path": outside.to_string_lossy().replace('\\', "/"),
        });
        let mut state = json!({});
        let err = bootstrap_workspace(
            &repo,
            "bug-fix",
            ".SddIA/workspaces/{process_name}/{execution_id}",
            &mut inputs,
            &mut state,
        )
        .expect_err("fuera de repo");
        assert_eq!(err, "workspace_path fuera del repo");
        assert!(state.get("workspace_path").is_none());
    }

    #[test]
    fn aut368_as_of_utc_idempotent_on_bootstrap() {
        let td = tempfile::tempdir().expect("temp");
        let repo = td.path();
        let mut inputs = json!({"execution_id": "aut368"});
        let mut state = json!({"as_of_utc": "2026-01-01T00:00:00Z"});
        bootstrap_workspace(
            repo,
            "bug-fix",
            ".SddIA/workspaces/{process_name}/{execution_id}",
            &mut inputs,
            &mut state,
        )
        .expect("bootstrap");
        assert_eq!(state["as_of_utc"], json!("2026-01-01T00:00:00Z"));
    }
}
