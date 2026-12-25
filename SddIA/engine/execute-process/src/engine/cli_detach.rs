//! Fire-and-forget del CLI operador: PEC temprano + spawn huérfano (L-CLI-DETACH-ALLOWLIST).

use super::fractal::{load_fractal_dirs, write_fractal_event};
use super::workspace::{load_paths_config, resolve_workspaces_root};
use crate::engine::execution_registry::{
    active_execution_entry_extended, stop_after_from_inputs, upsert_active_execution,
    validate_execution_id,
};
use crate::engine::process_signals::terminate_process_group;
use crate::envelope::OrchestratorEnvelope;
use chrono::Utc;
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use uuid::Uuid;

const DEFAULT_ALLOWLIST: &[&str] = &["pull-request-review"];
const DETACH_STORE_GRACE_MS: u64 = 500;

pub fn env_truthy(key: &str) -> bool {
    std::env::var(key)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

#[derive(Debug, Clone, PartialEq)]
pub struct DetachPolicy {
    pub foreground: bool,
    pub force_detach: bool,
    pub allowlist: Vec<String>,
}

impl DetachPolicy {
    pub fn from_env() -> Self {
        let mut allowlist: Vec<String> = DEFAULT_ALLOWLIST.iter().map(|s| (*s).to_string()).collect();
        if let Ok(extra) = std::env::var("SDDIA_CLI_DETACH_PROCESSES") {
            for p in extra.split(',') {
                let t = p.trim();
                if !t.is_empty() && !allowlist.iter().any(|x| x == t) {
                    allowlist.push(t.to_string());
                }
            }
        }
        Self {
            foreground: env_truthy("SDDIA_CLI_FOREGROUND"),
            force_detach: env_truthy("SDDIA_CLI_DETACH"),
            allowlist,
        }
    }

    pub fn should_detach(&self, process_name: &str) -> bool {
        if self.foreground {
            return false;
        }
        if self.force_detach {
            return true;
        }
        self.allowlist.iter().any(|p| p == process_name)
    }
}

fn iso_now() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn emit_detach_pec(
    repo: &Path,
    process_name: &str,
    execution_id: &str,
    correlation_id: &str,
) -> Result<Value, String> {
    let (_, orch_dir, _, _) = load_fractal_dirs(repo);
    let orch_id = Uuid::new_v4().to_string();
    let payload = json!({
        "process_name": process_name,
        "status": "success",
        "execution_id": execution_id,
        "correlation_id": correlation_id,
        "cycle_phase": "awaiting_agents",
        "detach": true,
        "emitter_hint": "cli-detach-ack",
    });
    let orch_event = json!({
        "event_id": orch_id,
        "event_type": "Process_Execution_Completed",
        "event_family": "orchestration",
        "timestamp": iso_now(),
        "emitter_agent": "execute-process",
        "payload": payload,
        "delivery_state": {},
    });
    write_fractal_event(repo, &orch_event, &orch_dir)
}

pub fn spawn_orphan(cmd: &mut Command) -> Result<u32, String> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let child = cmd.spawn().map_err(|e| format!("spawn detach: {e}"))?;
    Ok(child.id())
}

/// AUT-335: indexa la ejecución detach en `active-executions.json` (fail-closed).
/// `async` permanece ausente (detach ≠ `--async`). `pgid == pid` (líder `process_group(0)`).
pub(crate) fn register_detach_execution(
    repo: &Path,
    process_name: &str,
    execution_id: &str,
    workspace_path: &str,
    persist_ref: Option<&str>,
    stop_after: &[String],
    pid: u32,
) -> Result<(), String> {
    validate_execution_id(execution_id)?;
    let entry = active_execution_entry_extended(
        process_name,
        workspace_path,
        persist_ref,
        "running",
        stop_after,
        Some(pid),
        Some(pid),
        false,
        None,
    );
    upsert_active_execution(repo, execution_id, entry)
}

fn child_log_path(repo: &Path, process_name: &str, execution_id: &str) -> Result<PathBuf, String> {
    let cfg = load_paths_config(repo).unwrap_or(json!({}));
    let ws = resolve_workspaces_root(repo, &cfg)
        .join(process_name)
        .join(execution_id);
    fs::create_dir_all(&ws).map_err(|e| e.to_string())?;
    Ok(ws.join("detached.log"))
}

fn child_args() -> Vec<String> {
    std::env::args()
        .skip(1)
        .filter(|a| a != "--detach")
        .collect()
}

fn blank_str(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        _ => false,
    }
}

fn set_if_blank(obj: &mut serde_json::Map<String, Value>, key: &str, value: &str) {
    if blank_str(obj.get(key)) {
        obj.insert(key.to_string(), json!(value));
    }
}

/// D9: reescribe argv del hijo para incluir execution_id y correlation_id resueltos.
pub fn rewrite_child_args_with_identity(
    args: &[String],
    execution_id: &str,
    correlation_id: &str,
) -> Result<Vec<String>, String> {
    let mut inputs = None;
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--inputs" {
            let raw = args.get(i + 1).ok_or("--inputs requiere valor")?;
            inputs = Some(serde_json::from_str::<Value>(raw).map_err(|e| format!("JSON inválido: {e}"))?);
            i += 2;
            continue;
        }
        if a == "--inputs-file" {
            let path = args.get(i + 1).ok_or("--inputs-file requiere valor")?;
            let text = fs::read_to_string(path).map_err(|e| format!("--inputs-file {path}: {e}"))?;
            let text = text.trim_start_matches('\u{feff}');
            inputs = Some(serde_json::from_str::<Value>(text).map_err(|e| format!("JSON inválido: {e}"))?);
            i += 2;
            continue;
        }
        out.push(a.clone());
        i += 1;
    }
    let mut obj = match inputs {
        Some(Value::Object(m)) => m,
        Some(_) => return Err("--inputs debe ser objeto JSON".into()),
        None => serde_json::Map::new(),
    };
    set_if_blank(&mut obj, "execution_id", execution_id);
    set_if_blank(&mut obj, "correlation_id", correlation_id);
    let encoded = serde_json::to_string(&Value::Object(obj)).map_err(|e| e.to_string())?;
    out.push("--inputs".into());
    out.push(encoded);
    Ok(out)
}

/// B2: si el hijo detach aborta pre-fase y el ledger sigue running, marca failed.
pub fn mark_detached_child_failed_pre_phase(repo: &Path, execution_id: &str, reason: &str) {
    let _ = crate::engine::execution_registry::mark_running_failed_pre_phase(
        repo,
        execution_id,
        reason,
    );
}

pub fn maybe_mark_detached_pre_phase_failure(reason: &str) {
    let eid = match std::env::var("SDDIA_DETACHED_EXECUTION_ID") {
        Ok(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => return,
    };
    let Ok(repo) = crate::core::repo::find_repo_root() else {
        return;
    };
    mark_detached_child_failed_pre_phase(&repo, &eid, reason);
}

/// Si aplica allowlist/flag: deposita PEC, spawnea hijo foreground y devuelve acuse.
pub fn maybe_detach(
    repo: &Path,
    process_name: &str,
    process_inputs: &Value,
) -> Result<Option<OrchestratorEnvelope>, String> {
    if !DetachPolicy::from_env().should_detach(process_name) {
        return Ok(None);
    }
    let execution_id = process_inputs
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let correlation_id = process_inputs
        .get("correlation_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| execution_id.clone());

    validate_execution_id(&execution_id)?;
    let stop_after = stop_after_from_inputs(process_inputs)?;

    let seal = emit_detach_pec(repo, process_name, &execution_id, &correlation_id)?;
    let event_id = seal
        .get("event_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let log_path = child_log_path(repo, process_name, &execution_id)?;
    let log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| format!("detached.log: {e}"))?;
    let log_err = log_file.try_clone().map_err(|e| format!("detached.log dup: {e}"))?;

    let self_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let child_argv = rewrite_child_args_with_identity(&child_args(), &execution_id, &correlation_id)?;
    let mut cmd = Command::new(&self_exe);
    cmd.args(child_argv)
        .current_dir(repo)
        .env("SDDIA_CLI_FOREGROUND", "1")
        .env("SDDIA_CLI_DETACH", "0")
        .env("SDDIA_DETACHED_EXECUTION_ID", &execution_id)
        .env("SDDIA_DETACHED_CORRELATION_ID", &correlation_id)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(log_err));

    let pid = spawn_orphan(&mut cmd)?;
    let ws_abs = log_path
        .parent()
        .ok_or_else(|| "workspace detach ausente".to_string())?;
    let ws_rel = crate::engine::diff_seal::path_str_for_json(repo, &ws_abs.to_string_lossy())
        .filter(|s| !s.starts_with('/'))
        .unwrap_or_else(|| {
            format!(".SddIA/workspaces/{process_name}/{execution_id}")
        });
    let persist_ref = process_inputs
        .get("persist_ref")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Err(e) = register_detach_execution(
        repo,
        process_name,
        &execution_id,
        &ws_rel,
        persist_ref,
        &stop_after,
        pid,
    ) {
        let _ = terminate_process_group(pid, DETACH_STORE_GRACE_MS);
        return Err(e);
    }

    let log_rel = log_path
        .strip_prefix(repo)
        .unwrap_or(&log_path)
        .to_string_lossy()
        .replace('\\', "/");

    Ok(Some(OrchestratorEnvelope {
        success: true,
        status_code: 0,
        data: Some(json!({
            "status": "accepted",
            "detached": true,
            "process_name": process_name,
            "execution_id": execution_id,
            "correlation_id": correlation_id,
            "event_id": event_id,
            "pid": pid,
            "log_path": log_rel,
            "orchestration": seal,
        })),
        error: None,
        execution_report: Some(json!({
            "process_name": process_name,
            "phases": [{
                "phase_name": "CLI detach",
                "status": "accepted",
                "handler": "cli-detach",
                "detached": true,
            }],
        })),
        exit_code: 0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::execution_registry::{
        lookup_active_execution, ACTIVE_EXECUTIONS_REL,
    };
    use std::os::unix::fs::PermissionsExt;
    use std::time::Instant;
    use tempfile::TempDir;

    #[test]
    fn foreground_wins_over_force_and_allowlist() {
        let p = DetachPolicy {
            foreground: true,
            force_detach: true,
            allowlist: vec!["pull-request-review".into()],
        };
        assert!(!p.should_detach("pull-request-review"));
    }

    #[test]
    fn allowlist_detaches_ppr_not_radamanto() {
        let p = DetachPolicy {
            foreground: false,
            force_detach: false,
            allowlist: vec!["pull-request-review".into()],
        };
        assert!(p.should_detach("pull-request-review"));
        assert!(!p.should_detach("radamanto-batch"));
        assert!(!p.should_detach("feature"));
    }

    #[test]
    fn force_detach_any_process() {
        let p = DetachPolicy {
            foreground: false,
            force_detach: true,
            allowlist: vec![],
        };
        assert!(p.should_detach("feature"));
    }

    #[test]
    fn emit_detach_pec_writes_orchestration_not_instance_customization() {
        let (_fs, tmp) = crate::engine::eda_port::test_lab::fs_lab_tempdir();
        let repo = tmp.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_fractal":{"telemetry":"telemetry","orchestration":"orchestration","domain":"domain"},"eda_instance":{"customization":".SddIA/events"}}"#,
        )
        .unwrap();
        let seal = emit_detach_pec(repo, "pull-request-review", "exec-1", "corr-1").expect("pec");
        let orch_id = seal.get("event_id").and_then(|v| v.as_str()).unwrap();
        let ev = crate::engine::eda_port::test_lab::ecst_for_event_id(repo, orch_id);
        assert!(!orch_id.contains(".SddIA/events"));
        assert_eq!(ev["event_type"], "Process_Execution_Completed");
        assert_eq!(ev["payload"]["cycle_phase"], "awaiting_agents");
        assert_eq!(ev["payload"]["detach"], true);
        assert_eq!(ev["emitter_agent"], "execute-process");
    }

    #[test]
    fn spawn_orphan_returns_before_child_sleep() {
        let mut cmd = Command::new("sleep");
        cmd.arg("2")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let t0 = Instant::now();
        let pid = spawn_orphan(&mut cmd).expect("spawn");
        let elapsed = t0.elapsed().as_millis();
        assert!(pid > 0);
        assert!(
            elapsed < 500,
            "padre no debe join al hijo: {elapsed} ms"
        );
        let _ = Command::new("kill").arg(pid.to_string()).status();
    }

    fn maybe_detach_fn_body(src: &str) -> String {
        let marker = "pub fn maybe_detach(";
        let start = src.find(marker).expect("fn maybe_detach");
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
        panic!("unclosed maybe_detach");
    }

    #[test]
    fn aut335_detach_registers_running_with_pid() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut335-detach-reg";
        let ws = ".SddIA/workspaces/pull-request-review/aut335-detach-reg";
        register_detach_execution(
            repo,
            "pull-request-review",
            eid,
            ws,
            Some("docs/audits/aut-335-lab"),
            &[],
            4242,
        )
        .expect("register");
        let got = lookup_active_execution(repo, eid).unwrap().expect("hit");
        assert_eq!(got["status"], "running");
        assert_eq!(got["process_name"], "pull-request-review");
        assert_eq!(got["pid"], 4242);
        assert_eq!(got["pgid"], 4242);
        assert_eq!(got["workspace_path"], ws);
        assert!(got.get("async").is_none(), "detach no marca async");
        let src = include_str!("cli_detach.rs");
        let body = maybe_detach_fn_body(src);
        let spawn = body.find("spawn_orphan").expect("spawn");
        let register = body.find("register_detach_execution").expect("register");
        let ack = body.find("\"detached\": true").expect("ack");
        assert!(spawn < register, "registro tras spawn");
        assert!(register < ack, "registro antes del ACK");
    }

    #[test]
    fn aut335_detach_upsert_fail_closed() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let invalid = register_detach_execution(
            repo,
            "pull-request-review",
            "../x",
            ".SddIA/workspaces/pull-request-review/x",
            None,
            &[],
            7,
        );
        assert!(invalid.is_err(), "id inválido fail-closed");
        assert!(lookup_active_execution(repo, "../x").unwrap().is_none());

        let path = repo.join(ACTIVE_EXECUTIONS_REL);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{\"version\":1,\"executions\":{}}").unwrap();
        let mut perms = std::fs::metadata(&path).unwrap().permissions();
        perms.set_mode(0o000);
        std::fs::set_permissions(&path, perms).unwrap();
        let io_err = register_detach_execution(
            repo,
            "pull-request-review",
            "aut335-detach-io",
            ".SddIA/workspaces/pull-request-review/aut335-detach-io",
            None,
            &[],
            9,
        );
        let mut restore = std::fs::metadata(&path).unwrap().permissions();
        restore.set_mode(0o644);
        std::fs::set_permissions(&path, restore).unwrap();
        assert!(io_err.is_err(), "store ilegible fail-closed");

        let src = include_str!("cli_detach.rs");
        let body = maybe_detach_fn_body(src);
        let register = body.find("register_detach_execution").expect("register");
        let terminate = body.find("terminate_process_group").expect("terminate");
        let err_ret = body.find("return Err(e)").expect("err");
        let ack = body.find("success: true").expect("ack success");
        assert!(register < terminate);
        assert!(terminate < err_ret);
        assert!(err_ret < ack, "sin ACK success si el store falla");
        assert!(
            body.contains("validate_execution_id"),
            "validate antes de ACK"
        );
    }

    #[test]
    fn aut345_detach_propagates_correlation_id() {
        let args = vec![
            "--process".into(),
            "pull-request-review".into(),
            "--inputs".into(),
            r#"{"pr_branch":"fix/x"}"#.into(),
        ];
        let rewritten = rewrite_child_args_with_identity(&args, "exec-345", "corr-345").unwrap();
        let idx = rewritten.iter().position(|a| a == "--inputs").expect("inputs");
        let body: Value = serde_json::from_str(&rewritten[idx + 1]).unwrap();
        assert_eq!(body["execution_id"], "exec-345");
        assert_eq!(body["correlation_id"], "corr-345");
        let overlay = vec![
            "--inputs".into(),
            r#"{"correlation_id":"keep-me","execution_id":"keep-eid"}"#.into(),
        ];
        let kept = rewrite_child_args_with_identity(&overlay, "other", "other-c").unwrap();
        let idx = kept.iter().position(|a| a == "--inputs").unwrap();
        let body: Value = serde_json::from_str(&kept[idx + 1]).unwrap();
        assert_eq!(body["correlation_id"], "keep-me");
        assert_eq!(body["execution_id"], "keep-eid");
        let src = include_str!("cli_detach.rs");
        let body = maybe_detach_fn_body(src);
        assert!(body.contains("SDDIA_DETACHED_CORRELATION_ID"));
        assert!(body.contains("rewrite_child_args_with_identity"));
        let ws = include_str!("workspace.rs");
        assert!(ws.contains("SDDIA_DETACHED_CORRELATION_ID"));
    }

    #[test]
    fn aut345_detach_child_marks_failed_pre_phase() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut345-prephase";
        let ws = ".SddIA/workspaces/pull-request-review/aut345-prephase";
        std::fs::create_dir_all(repo.join(ws)).unwrap();
        register_detach_execution(
            repo,
            "pull-request-review",
            eid,
            ws,
            None,
            &[],
            4242,
        )
        .expect("register");
        mark_detached_child_failed_pre_phase(repo, eid, "parse failed /tmp/secret");
        let got = lookup_active_execution(repo, eid).unwrap().expect("hit");
        assert_eq!(got["status"], "failed");
        let reason = got["death_reason"].as_str().unwrap_or("");
        assert!(!reason.is_empty());
        assert!(!reason.contains("/tmp/secret") || reason.contains("parse"));
        assert!(reason.len() <= 512);
        // cancelled no se pisa
        crate::engine::execution_registry::upsert_active_execution(
            repo,
            "aut345-cancel",
            crate::engine::execution_registry::active_execution_entry(
                "pull-request-review",
                ws,
                None,
                "cancelled",
                &[],
            ),
        )
        .unwrap();
        mark_detached_child_failed_pre_phase(repo, "aut345-cancel", "boom");
        let cancelled = lookup_active_execution(repo, "aut345-cancel").unwrap().unwrap();
        assert_eq!(cancelled["status"], "cancelled");
        let main_src = include_str!("../main.rs");
        assert!(main_src.contains("maybe_mark_detached_pre_phase_failure"));
    }
}
