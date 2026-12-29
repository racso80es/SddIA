//! Canal 1 Async: boot `--async`, `--resume-execution`, `--cancel-execution` (AUT-290).

use super::cli_detach::{env_truthy, spawn_orphan};
use super::domain_authority;
use super::workspace::preview_workspace_path;
use crate::core::resolver::load_process_def;
use crate::envelope::OrchestratorEnvelope;
use crate::engine::diff_seal::path_str_for_json;
use crate::engine::execution_registry::{
    active_execution_entry_extended, hydrate_persist_ref_from_active_execution,
    hydrate_project_slug_from_active_execution, lookup_active_execution, stop_after_from_inputs,
    update_active_execution_fields, upsert_active_execution, validate_execution_id,
};
use crate::engine::process_signals::terminate_process_group;
use crate::engine::run_process;
use serde_json::{json, Value};
use std::env;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use uuid::Uuid;

const SCHEMA: &str = "1.0.0";
const DEFAULT_GRACE_MS: u64 = 500;

/// D1: usage CLI (stderr). Incluye flags de lifecycle que `parse_args` no lista.
pub fn cli_usage_text() -> &'static str {
    "Uso: execute-process [opciones]\n\
     --process NAME\n\
     --tool NAME\n\
     --action NAME\n\
     --inputs JSON\n\
     --inputs-file PATH\n\
     --async\n\
     --resume-execution\n\
     --cancel-execution\n\
     --execution-id ID\n\
     --grace-ms MS\n\
     --help, -h\n"
}

pub fn argv_requests_help(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| a == "--help" || a == "-h")
}

fn flag_present(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn require_flag_value_not_flag<'a>(args: &'a [String], flag: &str) -> Result<&'a str, String> {
    let idx = args
        .iter()
        .position(|a| a == flag)
        .ok_or_else(|| format!("{flag} requiere valor"))?;
    match args.get(idx + 1) {
        Some(v) if !v.starts_with('-') => Ok(v.as_str()),
        _ => Err(format!("{flag} requiere valor")),
    }
}

fn execution_id_from_overlay(overlay: &Value) -> Option<String> {
    overlay
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

pub struct LifecycleCliFlags {
    pub async_boot: bool,
    pub resume_execution: bool,
    pub cancel_execution: bool,
    pub execution_id: Option<String>,
    pub grace_ms: u64,
    pub raw_detach: bool,
    pub raw_foreground: bool,
}

pub fn parse_lifecycle_flags(args: &[String]) -> LifecycleCliFlags {
    let mut flags = LifecycleCliFlags {
        async_boot: false,
        resume_execution: false,
        cancel_execution: false,
        execution_id: None,
        grace_ms: DEFAULT_GRACE_MS,
        raw_detach: false,
        raw_foreground: false,
    };
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--async" => flags.async_boot = true,
            "--resume-execution" => flags.resume_execution = true,
            "--cancel-execution" => flags.cancel_execution = true,
            "--detach" => flags.raw_detach = true,
            "--foreground" => flags.raw_foreground = true,
            "--execution-id" => {
                i += 1;
                if i < args.len() {
                    flags.execution_id = Some(args[i].clone());
                }
            }
            "--grace-ms" => {
                i += 1;
                if i < args.len() {
                    if let Ok(n) = args[i].parse::<u64>() {
                        flags.grace_ms = n.clamp(50, 30_000);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    flags
}

fn envelope_error(code: &str, message: &str, data: Option<Value>) -> OrchestratorEnvelope {
    OrchestratorEnvelope {
        success: false,
        status_code: 1,
        data: Some({
            let mut d = data.unwrap_or_else(|| json!({}));
            if let Some(obj) = d.as_object_mut() {
                obj.insert("error_code".to_string(), json!(code));
                obj.insert("schema_version".to_string(), json!(SCHEMA));
            }
            d
        }),
        error: Some(message.to_string()),
        execution_report: None,
        exit_code: 1,
    }
}

fn envelope_ok(data: Value, report: Option<Value>) -> OrchestratorEnvelope {
    OrchestratorEnvelope {
        success: true,
        status_code: 0,
        data: Some(data),
        error: None,
        execution_report: report,
        exit_code: 0,
    }
}

fn json_free_of_host_paths(raw: &str) -> bool {
    if raw.contains("/home/") || raw.contains("/Users/") || raw.contains(":\\") {
        return false;
    }
    !raw.contains("/tmp/") && !raw.chars().any(|c| c == '~')
}

fn relativize_ack(repo: &Path, mut value: Value) -> Value {
    if let Some(ws) = value.get("workspace_path").and_then(|v| v.as_str()) {
        if let Some(rel) = path_str_for_json(repo, ws) {
            value["workspace_path"] = json!(rel);
        }
    }
    if let Some(log) = value.get("log_path").and_then(|v| v.as_str()) {
        if let Some(rel) = path_str_for_json(repo, log) {
            value["log_path"] = json!(rel);
        }
    }
    value
}

fn merge_inputs(base: &Value, overlay: &Value) -> Value {
    let mut out = if base.is_object() {
        base.clone()
    } else {
        json!({})
    };
    if let (Some(dst), Some(src)) = (out.as_object_mut(), overlay.as_object()) {
        for (k, v) in src {
            dst.insert(k.clone(), v.clone());
        }
    }
    out
}

#[cfg(unix)]
fn process_group_alive(pgid: u32, pid: u32) -> bool {
    let neg = -(pgid as i32);
    if unsafe { libc::kill(neg, 0) } != 0 {
        return false;
    }
    let stat = format!("/proc/{pid}/stat");
    fs::metadata(&stat).is_ok()
}

#[cfg(not(unix))]
fn process_group_alive(_pgid: u32, _pid: u32) -> bool {
    false
}

pub fn try_run_lifecycle_cli(repo: &Path, args: &[String]) -> Option<OrchestratorEnvelope> {
    let flags = parse_lifecycle_flags(args);
    if flags.cancel_execution {
        return Some(run_cancel(repo, &flags));
    }
    if flags.resume_execution {
        return Some(run_resume(repo, args, &flags));
    }
    if flags.async_boot {
        let Some(process_name) = flag_value(args, "--process") else {
            return Some(envelope_error(
                "INVALID_INPUT",
                "falta --process con --async",
                None,
            ));
        };
        return Some(run_async_boot(repo, args, process_name, &flags));
    }
    None
}

fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(|s| s.as_str())
}

fn load_overlay_inputs(args: &[String]) -> Result<Value, String> {
    let has_file = flag_present(args, "--inputs-file");
    let has_inputs = flag_present(args, "--inputs");
    if has_file && has_inputs {
        return Err("--inputs y --inputs-file son mutuamente excluyentes".into());
    }
    if has_file {
        let path = require_flag_value_not_flag(args, "--inputs-file")?;
        return crate::engine::cli_inputs::read_inputs_file(path);
    }
    if has_inputs {
        let raw = require_flag_value_not_flag(args, "--inputs")?;
        return serde_json::from_str(raw).map_err(|e| format!("JSON inválido: {e}"));
    }
    Ok(json!({}))
}

pub fn run_cancel(repo: &Path, flags: &LifecycleCliFlags) -> OrchestratorEnvelope {
    let Some(eid_owned) = flags.execution_id.clone() else {
        return envelope_error("INVALID_INPUT", "falta --execution-id", None);
    };
    if validate_execution_id(&eid_owned).is_err() {
        return envelope_error("INVALID_INPUT", "execution_id inválido", None);
    }
    let eid = eid_owned.trim();
    let entry = match lookup_active_execution(repo, eid) {
        Ok(v) => v,
        Err(e) => return envelope_error("STORE_ERROR", &e, None),
    };
    let Some(entry) = entry else {
        return envelope_error(
            "NOT_FOUND",
            "execution_id no encontrado",
            Some(json!({"execution_id": eid})),
        );
    };
    let status = entry
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if status == "cancelled" {
        let ack = json!({
            "schema_version": SCHEMA,
            "execution_id": eid,
            "previous_status": "cancelled",
            "status": "cancelled",
            "already_cancelled": true,
            "signal_sent": Value::Null,
            "escalated_sigkill": false,
            "updated_at": entry.get("updated_at").cloned().unwrap_or(Value::Null),
        });
        return envelope_ok(ack, None);
    }
    if matches!(status, "completed" | "failed" | "blocked") {
        return envelope_error(
            "ILLEGAL_STATE_TRANSITION",
            "estado terminal",
            Some(json!({
                "execution_id": eid,
                "current_status": status,
            })),
        );
    }
    let pgid = entry.get("pgid").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let pid = entry.get("pid").and_then(|v| v.as_u64()).unwrap_or(pgid as u64) as u32;
    let mut signal_sent = Value::Null;
    let mut escalated = false;
    let mut was_alive = false;
    #[cfg(unix)]
    if pgid > 1 && process_group_alive(pgid, pid) {
        was_alive = true;
        match terminate_process_group(pgid, flags.grace_ms) {
            Ok(rep) => {
                escalated = rep.escalated_sigkill;
                signal_sent = rep
                    .signal_sent
                    .map(|s| json!(s))
                    .unwrap_or(Value::Null);
            }
            Err(e) => {
                return envelope_error("PROCESS_SIGNAL_FAILED", &e, None);
            }
        }
    }
    #[cfg(not(unix))]
    if was_alive {
        return envelope_error(
            "PROCESS_SIGNAL_FAILED",
            "cancel sin soporte POSIX",
            None,
        );
    }
    let patch = json!({
        "status": "cancelled",
        "cancelled_at": chrono_like_now(),
    });
    let updated = match update_active_execution_fields(repo, eid, &patch) {
        Ok(v) => v,
        Err(e) => return envelope_error("STORE_ERROR", &e, None),
    };
    let ack = json!({
        "schema_version": SCHEMA,
        "execution_id": eid,
        "previous_status": status,
        "status": "cancelled",
        "already_cancelled": false,
        "pgid": pgid,
        "process_was_alive": was_alive,
        "signal_sent": signal_sent,
        "escalated_sigkill": escalated,
        "updated_at": updated.get("updated_at").cloned().unwrap_or(Value::Null),
    });
    envelope_ok(ack, None)
}

pub fn run_resume(repo: &Path, args: &[String], flags: &LifecycleCliFlags) -> OrchestratorEnvelope {
    let overlay = match load_overlay_inputs(args) {
        Ok(v) => v,
        Err(e) => return envelope_error("INVALID_INPUT", &e, None),
    };
    let from_flag = flags
        .execution_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let Some(eid_owned) = from_flag.or_else(|| execution_id_from_overlay(&overlay)) else {
        return envelope_error("INVALID_INPUT", "falta --execution-id", None);
    };
    if validate_execution_id(&eid_owned).is_err() {
        return envelope_error("INVALID_INPUT", "execution_id inválido", None);
    }
    let eid = eid_owned.trim();
    let entry = match lookup_active_execution(repo, eid) {
        Ok(v) => v,
        Err(e) => return envelope_error("STORE_ERROR", &e, None),
    };
    let Some(entry) = entry else {
        return envelope_error(
            "NOT_FOUND",
            "execution_id no encontrado",
            Some(json!({"execution_id": eid})),
        );
    };
    let status = entry
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if !matches!(status, "awaiting_agents" | "interrupted" | "blocked") {
        return envelope_error(
            "ILLEGAL_STATE_TRANSITION",
            "estado no reanudable",
            Some(json!({
                "execution_id": eid,
                "current_status": status,
            })),
        );
    }
    let process_name = match entry.get("process_name").and_then(|v| v.as_str()) {
        Some(n) if !n.trim().is_empty() => n.to_string(),
        _ => return envelope_error("STORE_ERROR", "process_name ausente en índice", None),
    };
    let ws_rel = entry
        .get("workspace_path")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let ws_abs = if Path::new(ws_rel).is_absolute() {
        PathBuf::from(ws_rel)
    } else {
        repo.join(ws_rel)
    };
    let mut inputs = if ws_abs.join("async_inputs.json").is_file() {
        let raw = fs::read_to_string(ws_abs.join("async_inputs.json")).unwrap_or_else(|_| "{}".into());
        serde_json::from_str(&raw).unwrap_or_else(|_| json!({}))
    } else {
        json!({})
    };
    inputs = merge_inputs(&inputs, &overlay);
    if let Some(obj) = inputs.as_object_mut() {
        obj.insert("resume".to_string(), json!(true));
        obj.insert("execution_id".to_string(), json!(eid));
    }
    if let Err(e) = hydrate_persist_ref_from_active_execution(repo, &mut inputs) {
        return envelope_error("STORE_ERROR", &e, None);
    }
    if let Err(e) = hydrate_project_slug_from_active_execution(repo, &mut inputs) {
        return envelope_error("STORE_ERROR", &e, None);
    }
    if flags.async_boot {
        return run_async_boot_with_inputs(repo, args, &process_name, flags, Some(inputs));
    }
    match run_process(repo, &process_name, &inputs) {
        Ok(env) => env,
        Err(e) => envelope_error("STORE_ERROR", &e, None),
    }
}

pub fn run_async_boot(
    repo: &Path,
    args: &[String],
    process_name: &str,
    flags: &LifecycleCliFlags,
) -> OrchestratorEnvelope {
    run_async_boot_with_inputs(repo, args, process_name, flags, None)
}

fn run_async_boot_with_inputs(
    repo: &Path,
    args: &[String],
    process_name: &str,
    flags: &LifecycleCliFlags,
    inputs_override: Option<Value>,
) -> OrchestratorEnvelope {
    if flags.raw_detach || env_truthy("SDDIA_CLI_DETACH") {
        return envelope_error(
            "CONFLICT",
            "--async excluye --detach",
            None,
        );
    }
    let mut inputs = match inputs_override {
        Some(v) => v,
        None => match load_overlay_inputs(args) {
            Ok(v) => v,
            Err(e) => return envelope_error("INVALID_INPUT", &e, None),
        },
    };
    if !inputs.is_object() {
        return envelope_error("INVALID_INPUT", "--inputs debe ser objeto", None);
    }
    let (canonical, _def, _phases) = match load_process_def(repo, process_name) {
        Ok(v) => v,
        Err(e) => return envelope_error("INVALID_INPUT", &e, None),
    };
    if let Err(deny) = domain_authority::assert_process_allowed(repo, &canonical, &inputs) {
        return envelope_error(
            deny.code,
            &deny.to_error_string(),
            Some(json!({"process_name": canonical})),
        );
    }
    let eid = inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .or_else(|| flags.execution_id.clone())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    if validate_execution_id(&eid).is_err() {
        return envelope_error("INVALID_INPUT", "execution_id inválido", None);
    }
    if let Some(obj) = inputs.as_object_mut() {
        obj.insert("execution_id".to_string(), json!(eid));
    }
    let workspace_template = ".SddIA/workspaces/{process_name}/{execution_id}/";
    let ws_path = match preview_workspace_path(repo, &canonical, workspace_template, &inputs) {
        Ok(Some(p)) => p,
        Ok(None) => return envelope_error("STORE_ERROR", "workspace no resoluble", None),
        Err(e) => return envelope_error("STORE_ERROR", &e, None),
    };
    fs::create_dir_all(&ws_path).ok();
    let async_inputs_name = "async_inputs.json";
    assert!(async_inputs_name.len() <= 128);
    let async_inputs_path = ws_path.join(async_inputs_name);
    let body = serde_json::to_vec_pretty(&inputs).unwrap_or_default();
    if fs::write(&async_inputs_path, &body).is_err() {
        return envelope_error("STORE_ERROR", "no se pudo escribir async_inputs.json", None);
    }
    let log_name = "async.log";
    assert!(log_name.len() <= 128);
    let log_path = ws_path.join(log_name);
    let log_file = match OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        Ok(f) => f,
        Err(e) => return envelope_error("STORE_ERROR", &e.to_string(), None),
    };
    let log_err = match log_file.try_clone() {
        Ok(f) => f,
        Err(e) => return envelope_error("STORE_ERROR", &e.to_string(), None),
    };
    let self_exe = match env::current_exe() {
        Ok(p) => p,
        Err(e) => return envelope_error("STORE_ERROR", &e.to_string(), None),
    };
    let mut cmd = Command::new(&self_exe);
    cmd.current_dir(repo)
        .arg("--foreground")
        .arg("--process")
        .arg(&canonical)
        .arg("--inputs-file")
        .arg(&async_inputs_path)
        .env("SDDIA_CLI_FOREGROUND", "1")
        .env("SDDIA_CLI_DETACH", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(log_err));
    let pid = match spawn_orphan(&mut cmd) {
        Ok(p) => p,
        Err(e) => return envelope_error("STORE_ERROR", &e, None),
    };
    let pgid = pid;
    let ws_ledger = path_str_for_json(repo, &ws_path.to_string_lossy()).unwrap_or_else(|| {
        ws_path
            .strip_prefix(repo)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| ws_path.to_string_lossy().into_owned())
    });
    let pref = inputs.get("persist_ref").and_then(|v| v.as_str());
    let stop_after = stop_after_from_inputs(&inputs).unwrap_or_default();
    let mut entry = active_execution_entry_extended(
        &canonical,
        &ws_ledger,
        pref,
        "running",
        &stop_after,
        Some(pid),
        Some(pgid),
        true,
        None,
    );
    if let Some(slug) = inputs
        .get("project_slug")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        entry["project_slug"] = json!(slug);
    }
    if let Err(e) = upsert_active_execution(repo, &eid, entry) {
        let _ = terminate_process_group(pgid, DEFAULT_GRACE_MS);
        return envelope_error("STORE_ERROR", &e, None);
    }
    let log_rel = path_str_for_json(repo, &log_path.to_string_lossy())
        .unwrap_or_else(|| format!("{ws_ledger}/async.log"));
    let mut data = json!({
        "schema_version": SCHEMA,
        "execution_id": eid,
        "async": true,
        "pid": pid,
        "pgid": pgid,
        "process_name": canonical,
        "status": "running",
        "persist_ref": pref,
        "workspace_path": ws_ledger,
        "log_path": log_rel,
    });
    data = relativize_ack(repo, data);
    let serialized = serde_json::to_string(&data).unwrap_or_default();
    if !json_free_of_host_paths(&serialized) {
        let _ = terminate_process_group(pgid, DEFAULT_GRACE_MS);
        return envelope_error(
            "DA2_HOST_PATH_VIOLATION",
            "ACK contiene rutas absolutas de host",
            None,
        );
    }
    envelope_ok(
        data,
        Some(json!({
            "process_name": canonical,
            "phases": [{
                "phase_name": "CLI async",
                "status": "executed",
                "handler": "cli-async",
            }],
        })),
    )
}

fn chrono_like_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{ms}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::execution_registry::{load_active_index, ACTIVE_EXECUTIONS_REL};
    use tempfile::TempDir;

    #[test]
    fn aut290_validate_execution_id_bounds() {
        assert!(validate_execution_id("abc-123_x").is_ok());
        assert!(validate_execution_id("").is_err());
        assert!(validate_execution_id(&"a".repeat(65)).is_err());
        assert!(validate_execution_id("../x").is_err());
    }

    #[test]
    fn aut290_lock_and_tmp_filename_budget() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let path = repo.join(ACTIVE_EXECUTIONS_REL);
        let lock = repo.join(".SddIA/state/active-executions.lock");
        assert!(lock.file_name().unwrap().len() <= 128);
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let tmp_name = format!("{stem}.{}.tmp", Uuid::new_v4());
        assert!(tmp_name.len() <= 128);
    }

    #[test]
    fn aut290_registry_concurrency_two_upserts() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        for i in 0..4 {
            let eid = format!("aut290-conc-{i}");
            let entry = active_execution_entry_extended(
                "feature",
                ".SddIA/workspaces/feature/x/",
                None,
                "running",
                &[],
                Some(1000 + i),
                Some(1000 + i),
                true,
                None,
            );
            upsert_active_execution(repo, &eid, entry).unwrap();
        }
        let index = load_active_index(repo).unwrap();
        let count = index
            .get("executions")
            .and_then(|v| v.as_object())
            .map(|m| m.len())
            .unwrap_or(0);
        assert_eq!(count, 4);
    }

    #[test]
    fn aut290_async_boot_excludes_detach() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let flags = LifecycleCliFlags {
            async_boot: true,
            resume_execution: false,
            cancel_execution: false,
            execution_id: None,
            grace_ms: 500,
            raw_detach: true,
            raw_foreground: false,
        };
        let env = run_async_boot(repo, &[], "feature", &flags);
        assert!(!env.success);
        assert_eq!(env.exit_code, 1);
        let code = env
            .data
            .as_ref()
            .and_then(|d| d.get("error_code"))
            .and_then(|v| v.as_str());
        assert_eq!(code, Some("CONFLICT"));
    }

    #[test]
    fn aut290_resume_illegal_state_running() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut290-resume-run";
        let entry = active_execution_entry_extended(
            "feature",
            ".SddIA/workspaces/feature/x/",
            Some("docs/features/x"),
            "running",
            &[],
            Some(9),
            Some(9),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
        let flags = LifecycleCliFlags {
            async_boot: false,
            resume_execution: true,
            cancel_execution: false,
            execution_id: Some(eid.into()),
            grace_ms: 500,
            raw_detach: false,
            raw_foreground: false,
        };
        let env = run_resume(repo, &[], &flags);
        assert!(!env.success);
        let code = env
            .data
            .as_ref()
            .and_then(|d| d.get("error_code"))
            .and_then(|v| v.as_str());
        assert_eq!(code, Some("ILLEGAL_STATE_TRANSITION"));
    }

    #[test]
    fn aut290_cancel_idempotent_cancelled() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut290-cancel-idemp";
        let entry = active_execution_entry_extended(
            "feature",
            ".SddIA/workspaces/feature/x/",
            None,
            "cancelled",
            &[],
            Some(11),
            Some(11),
            true,
            Some("1"),
        );
        upsert_active_execution(repo, eid, entry).unwrap();
        let flags = LifecycleCliFlags {
            async_boot: false,
            resume_execution: false,
            cancel_execution: true,
            execution_id: Some(eid.into()),
            grace_ms: 50,
            raw_detach: false,
            raw_foreground: false,
        };
        let env = run_cancel(repo, &flags);
        assert!(env.success);
        assert_eq!(env.exit_code, 0);
        let already = env
            .data
            .as_ref()
            .and_then(|d| d.get("already_cancelled"))
            .and_then(|v| v.as_bool());
        assert_eq!(already, Some(true));
    }

    #[test]
    fn aut312_resume_completed_is_illegal_state() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut312-resume-completed";
        let entry = active_execution_entry_extended(
            "bug-fix",
            ".SddIA/workspaces/bug-fix/x/",
            Some("docs/fixes/aut-312"),
            "completed",
            &[],
            Some(9),
            Some(9),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
        let flags = LifecycleCliFlags {
            async_boot: false,
            resume_execution: true,
            cancel_execution: false,
            execution_id: Some(eid.into()),
            grace_ms: 500,
            raw_detach: false,
            raw_foreground: false,
        };
        let env = run_resume(repo, &[], &flags);
        assert!(!env.success);
        let code = env
            .data
            .as_ref()
            .and_then(|d| d.get("error_code"))
            .and_then(|v| v.as_str());
        assert_eq!(code, Some("ILLEGAL_STATE_TRANSITION"));
    }

    #[test]
    fn aut312_resume_interrupted_gate_allows() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut312-resume-interrupted";
        let entry = active_execution_entry_extended(
            "bug-fix",
            ".SddIA/workspaces/bug-fix/x/",
            Some("docs/fixes/aut-312"),
            "interrupted",
            &[],
            Some(9),
            Some(9),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
        let flags = LifecycleCliFlags {
            async_boot: false,
            resume_execution: true,
            cancel_execution: false,
            execution_id: Some(eid.into()),
            grace_ms: 500,
            raw_detach: false,
            raw_foreground: false,
        };
        let env = run_resume(repo, &[], &flags);
        let code = env
            .data
            .as_ref()
            .and_then(|d| d.get("error_code"))
            .and_then(|v| v.as_str());
        // Puerta AUT-290: interrupted es reanudable; no ILLEGAL_STATE_TRANSITION por estado.
        assert_ne!(code, Some("ILLEGAL_STATE_TRANSITION"));
    }

    #[test]
    fn aut321_resume_blocked_gate_allows() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut321-resume-blocked";
        let entry = active_execution_entry_extended(
            "bug-fix",
            ".SddIA/workspaces/bug-fix/x/",
            Some("docs/fixes/aut-321"),
            "blocked",
            &[],
            Some(9),
            Some(9),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
        let flags = LifecycleCliFlags {
            async_boot: false,
            resume_execution: true,
            cancel_execution: false,
            execution_id: Some(eid.into()),
            grace_ms: 500,
            raw_detach: false,
            raw_foreground: false,
        };
        let env = run_resume(repo, &[], &flags);
        let code = env
            .data
            .as_ref()
            .and_then(|d| d.get("error_code"))
            .and_then(|v| v.as_str());
        assert_ne!(code, Some("ILLEGAL_STATE_TRANSITION"));
    }

    #[test]
    fn aut344_run_resume_calls_hydrate_project_slug() {
        let src = include_str!("cli_async.rs");
        let start = src.find("pub fn run_resume(").expect("run_resume");
        let body = &src[start..];
        let persist = body
            .find("hydrate_persist_ref_from_active_execution")
            .expect("persist hydrate");
        let slug = body
            .find("hydrate_project_slug_from_active_execution")
            .expect("slug hydrate");
        assert!(persist < slug);
    }

    #[test]
    fn aut352_resume_hydrates_execution_id_from_inputs_file() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut352-hydrate-file";
        let entry = active_execution_entry_extended(
            "bug-fix",
            ".SddIA/workspaces/bug-fix/x/",
            Some("docs/fixes/aut-352"),
            "interrupted",
            &[],
            Some(9),
            Some(9),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
        let inputs_path = repo.join("async_inputs.json");
        fs::write(&inputs_path, format!(r#"{{"execution_id":"{eid}"}}"#)).unwrap();
        let args = vec![
            "execute-process".into(),
            "--resume-execution".into(),
            "--inputs-file".into(),
            inputs_path.to_string_lossy().into_owned(),
        ];
        let flags = parse_lifecycle_flags(&args);
        assert!(flags.execution_id.is_none());
        let env = run_resume(repo, &args, &flags);
        let err = env.error.as_deref().unwrap_or("");
        assert_ne!(
            err, "falta --execution-id",
            "resume --inputs-file con execution_id en JSON no debe abortar: {err}"
        );
        let code = env
            .data
            .as_ref()
            .and_then(|d| d.get("error_code"))
            .and_then(|v| v.as_str());
        assert_ne!(
            code,
            Some("INVALID_INPUT"),
            "hydrate desde --inputs-file no debe ser INVALID_INPUT: {err}"
        );
    }

    #[test]
    fn aut352_help_lists_resume_execution() {
        assert!(argv_requests_help(&[
            "execute-process".into(),
            "--help".into()
        ]));
        assert!(argv_requests_help(&["execute-process".into(), "-h".into()]));
        let usage = cli_usage_text();
        for flag in [
            "--async",
            "--resume-execution",
            "--cancel-execution",
            "--execution-id",
            "--grace-ms",
            "--inputs",
            "--inputs-file",
            "--process",
        ] {
            assert!(usage.contains(flag), "usage debe listar {flag}: {usage}");
        }
        assert!(!usage.contains("argumento desconocido"));
        let main_src = include_str!("../main.rs");
        assert!(
            main_src.contains("argv_requests_help"),
            "main debe interceptar --help/-h antes de lifecycle"
        );
        assert!(main_src.contains("cli_usage_text"));
    }

    #[test]
    fn aut352_resume_inputs_file_requires_path() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let args = vec![
            "execute-process".into(),
            "--resume-execution".into(),
            "--inputs-file".into(),
        ];
        let flags = parse_lifecycle_flags(&args);
        let env = run_resume(repo, &args, &flags);
        assert!(!env.success);
        let err = env.error.as_deref().unwrap_or("");
        assert!(
            err.contains("requiere valor"),
            "--inputs-file sin ruta debe ser fail-closed: {err}"
        );
        let code = env
            .data
            .as_ref()
            .and_then(|d| d.get("error_code"))
            .and_then(|v| v.as_str());
        assert_eq!(code, Some("INVALID_INPUT"));
    }

    #[test]
    fn aut352_resume_missing_id_still_invalid() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let inputs_path = repo.join("no-id.json");
        fs::write(&inputs_path, r#"{"persist_ref":"docs/fixes/aut-352"}"#).unwrap();
        let args = vec![
            "execute-process".into(),
            "--resume-execution".into(),
            "--inputs-file".into(),
            inputs_path.to_string_lossy().into_owned(),
        ];
        let flags = parse_lifecycle_flags(&args);
        let env = run_resume(repo, &args, &flags);
        assert_eq!(env.error.as_deref(), Some("falta --execution-id"));
        let code = env
            .data
            .as_ref()
            .and_then(|d| d.get("error_code"))
            .and_then(|v| v.as_str());
        assert_eq!(code, Some("INVALID_INPUT"));
    }

    #[test]
    fn aut352_resume_flag_wins_over_file_id() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid_a = "aut352-flag-a";
        let eid_b = "aut352-file-b";
        let entry_a = active_execution_entry_extended(
            "bug-fix",
            ".SddIA/workspaces/bug-fix/a/",
            Some("docs/fixes/aut-352"),
            "running",
            &[],
            Some(9),
            Some(9),
            true,
            None,
        );
        upsert_active_execution(repo, eid_a, entry_a).unwrap();
        let entry_b = active_execution_entry_extended(
            "bug-fix",
            ".SddIA/workspaces/bug-fix/b/",
            Some("docs/fixes/aut-352"),
            "interrupted",
            &[],
            Some(8),
            Some(8),
            true,
            None,
        );
        upsert_active_execution(repo, eid_b, entry_b).unwrap();
        let inputs_path = repo.join("from-file.json");
        fs::write(&inputs_path, format!(r#"{{"execution_id":"{eid_b}"}}"#)).unwrap();
        let args = vec![
            "execute-process".into(),
            "--resume-execution".into(),
            "--execution-id".into(),
            eid_a.into(),
            "--inputs-file".into(),
            inputs_path.to_string_lossy().into_owned(),
        ];
        let flags = parse_lifecycle_flags(&args);
        assert_eq!(flags.execution_id.as_deref(), Some(eid_a));
        let env = run_resume(repo, &args, &flags);
        let data = env.data.as_ref().expect("data");
        assert_eq!(
            data.get("error_code").and_then(|v| v.as_str()),
            Some("ILLEGAL_STATE_TRANSITION")
        );
        assert_eq!(
            data.get("execution_id").and_then(|v| v.as_str()),
            Some(eid_a),
            "flag debe ganar sobre execution_id del JSON"
        );
        assert_eq!(
            data.get("current_status").and_then(|v| v.as_str()),
            Some("running")
        );
    }

    #[test]
    fn aut352_timeout_ledger_resumable() {
        let reports = vec![json!({
            "phase_name": "Diseño del fix",
            "status": "interrupted",
            "error_code": "PROVIDER_TIMEOUT",
            "error": "agent-runtime-timeout"
        })];
        assert_eq!(
            crate::engine::executor::final_active_status_from_reports(&reports, false),
            "interrupted"
        );
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut352-timeout-resume";
        let entry = active_execution_entry_extended(
            "bug-fix",
            ".SddIA/workspaces/bug-fix/x/",
            Some("docs/fixes/aut-352"),
            "interrupted",
            &[],
            Some(9),
            Some(9),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
        let flags = LifecycleCliFlags {
            async_boot: false,
            resume_execution: true,
            cancel_execution: false,
            execution_id: Some(eid.into()),
            grace_ms: 500,
            raw_detach: false,
            raw_foreground: false,
        };
        let env = run_resume(repo, &[], &flags);
        let code = env
            .data
            .as_ref()
            .and_then(|d| d.get("error_code"))
            .and_then(|v| v.as_str());
        assert_ne!(
            code,
            Some("ILLEGAL_STATE_TRANSITION"),
            "ledger interrupted por timeout debe ser reanudable por estado"
        );
    }
}
