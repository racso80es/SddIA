//! Invocación de cápsulas skill/tool vía wasmtime o binario nativo (P5).

use super::actions;
use super::capsule_paths;
use sddia_io::outbound_lab::lab_mock_outbound_enabled;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub use capsule_paths::{
    anchor_enabled, compute_capsule_source_digest, resolve_capsule_native,
    resolve_capsule_native_checked, resolve_capsule_wasm, write_capsule_witness,
    CapsuleResolveError,
};

const WASM_NATIVE_FALLBACK_MARKERS: &[&str] = &[
    "function not implemented",
    "operation not supported",
    "failed to get current exe",
    "read-only",
    "no se pudo marcar read-only",
    "wasi environment cannot establish outbound",
    "outbound http connections",
    "linear_auth_missing",
    "linear_auth_rejected",
    "linear_api_token",
];

/// Texto agregado de fallo de cápsula tool/skill (incluye `error.code` objeto v2).
fn capsule_failure_blob(body: &Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(msg) = body.get("message").and_then(|v| v.as_str()) {
        parts.push(msg.to_string());
    }
    match body.get("error") {
        Some(Value::String(s)) => parts.push(s.clone()),
        Some(obj) => {
            if let Some(code) = obj.get("code").and_then(|v| v.as_str()) {
                parts.push(code.to_string());
            }
            if let Some(msg) = obj.get("message").and_then(|v| v.as_str()) {
                parts.push(msg.to_string());
            }
        }
        None => {}
    }
    parts.join(" ")
}

/// Mensaje canónico para `invoke_tool_for_process` (prefiere código Linear u otro `error.code`).
pub fn tool_invoke_error_message(body: &Value) -> String {
    if let Some(obj) = body.get("error").and_then(|v| v.as_object()) {
        let code = obj
            .get("code")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty());
        let msg = obj
            .get("message")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty());
        if code == Some("LINEAR_AUTH_MISSING") {
            return code.unwrap().to_string();
        }
        match (code, msg) {
            (Some(c), Some(m)) => return format!("{c}: {m}"),
            (Some(c), None) => return c.to_string(),
            (None, Some(m)) => return m.to_string(),
            (None, None) => {}
        }
    }
    if let Some(s) = body.get("error").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        return s.to_string();
    }
    if let Some(msg) = body.get("message").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        return msg.to_string();
    }
    "tool failed".to_string()
}

const GIT_MANAGER_NATIVE_FALLBACK_MARKERS: &[&str] = &[
    "failed to execute git",
    "operation not supported",
];

const SHELL_EXECUTOR_NATIVE_FALLBACK_MARKERS: &[&str] = &[
    "working_directory invalid",
    "executable not found on path",
    "failed to execute",
    "no such file or directory (os error 44)",
];

const SHELL_EXECUTOR_WASM_FALLBACK_MARKER: &str = "shell-executor wasm fallback marker";

enum ShellWasmFollowup {
    UseNative,
    Fail(String),
}

fn shell_executor_native_missing_msg() -> String {
    "cápsula skill 'shell-executor' no encontrada bajo SddIA/target (fallback nativo requerido por WASI)"
        .into()
}

fn is_shell_executor_fallback_err(err: &str) -> bool {
    err == SHELL_EXECUTOR_WASM_FALLBACK_MARKER
        || blob_contains_markers(err, SHELL_EXECUTOR_NATIVE_FALLBACK_MARKERS)
}

fn shell_wasm_followup(wasm_err: &str, native_available: bool) -> ShellWasmFollowup {
    if native_available {
        ShellWasmFollowup::UseNative
    } else if is_shell_executor_fallback_err(wasm_err) {
        ShellWasmFollowup::Fail(shell_executor_native_missing_msg())
    } else {
        ShellWasmFollowup::Fail(wasm_err.to_string())
    }
}

pub struct CapsuleInvokeResult {
    pub exit_code: i32,
    pub body: Value,
}

fn wasmtime_candidate_paths() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("WASMTIME") {
        candidates.push(PathBuf::from(p));
    }
    candidates.push(PathBuf::from("wasmtime"));
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(PathBuf::from(format!("{home}/.wasmtime/bin/wasmtime")));
        candidates.push(PathBuf::from(format!("{home}/.cargo/bin/wasmtime")));
        candidates.push(PathBuf::from(format!("{home}/.local/bin/wasmtime")));
    }
    candidates.push(PathBuf::from("/usr/local/bin/wasmtime"));
    candidates
}

fn wasmtime_executable() -> Option<PathBuf> {
    for c in wasmtime_candidate_paths() {
        let looks_ok = if c.as_os_str() == "wasmtime" {
            Command::new("wasmtime")
                .arg("--version")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        } else {
            c.is_file()
                && Command::new(&c)
                    .arg("--version")
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false)
        };
        if looks_ok {
            return Some(if c.as_os_str() == "wasmtime" {
                PathBuf::from("wasmtime")
            } else {
                c
            });
        }
    }
    None
}

fn has_wasmtime() -> bool {
    wasmtime_executable().is_some()
}

/// wasmtime no hereda el entorno del host; reenvía `SDDIA_*` (lab mock, repo root, etc.).
fn inject_wasmtime_sddia_env(cmd: &mut Command) {
    for key in std::env::vars()
        .map(|(k, _)| k)
        .filter(|k| k.starts_with("SDDIA_"))
    {
        cmd.arg("--env").arg(key);
    }
}

fn index_contains_capsule(index_path: &Path, name: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(index_path) else {
        return false;
    };
    let needle_backtick = format!("`{name}`");
    let needle_md = format!("`{name}.md`");
    let needle_cell = format!("| {name} |");
    text.lines().any(|line| {
        let t = line.trim();
        t.starts_with('|')
            && (t.contains(&needle_backtick)
                || t.contains(&needle_md)
                || t.contains(&needle_cell))
    })
}

fn validate_capsule_kind_against_ssot(
    repo: &Path,
    name: &str,
    entity_label: &str,
) -> Result<(), String> {
    if entity_label != "skill" && entity_label != "tool" {
        return Ok(());
    }
    let in_skills = index_contains_capsule(&repo.join("SddIA/skills/index.md"), name);
    let in_tools = index_contains_capsule(&repo.join("SddIA/tools/index.md"), name);
    let mismatch = match entity_label {
        "skill" if in_tools && !in_skills => Some("tool"),
        "tool" if in_skills && !in_tools => Some("skill"),
        _ => None,
    };
    if let Some(actual_kind) = mismatch {
        super::cerbero_di_rbac::record_capsule_kind_mismatch(repo, name, entity_label, actual_kind);
        return Err(format!(
            "CapsuleKindMismatch: '{name}' está catalogado como '{actual_kind}' en SddIA/{actual_kind}s/index.md pero se invocó como '{entity_label}'"
        ));
    }
    Ok(())
}

fn resolve_capsule(
    repo: &Path,
    name: &str,
    prefer_wasm: bool,
    entity_label: &str,
) -> Result<(String, PathBuf), String> {
    validate_capsule_kind_against_ssot(repo, name, entity_label)?;
    let wasm = capsule_paths::resolve_capsule_wasm(repo, name);
    let native = match capsule_paths::resolve_capsule_native_checked(repo, name) {
        Ok(p) => Some(p),
        Err(capsule_paths::CapsuleResolveError::NotFound) => None,
        Err(capsule_paths::CapsuleResolveError::StaleHash { message }) => return Err(message),
    };
    if prefer_wasm {
        if let Some(w) = wasm.as_ref() {
            if has_wasmtime() {
                return Ok(("wasm".into(), w.clone()));
            }
        }
    }
    if let Some(n) = native {
        return Ok(("native".into(), n));
    }
    if let Some(w) = wasm {
        return Ok(("wasm".into(), w));
    }
    Err(format!(
        "cápsula {entity_label} '{name}' no encontrada bajo SddIA/target"
    ))
}

fn blob_contains_markers(blob: &str, markers: &[&str]) -> bool {
    let lower = blob.to_lowercase();
    markers.iter().any(|m| lower.contains(m))
}

fn shell_wasm_marker_err(kind: &str, blob: &str) -> Option<String> {
    if kind == "wasm" && blob_contains_markers(blob, SHELL_EXECUTOR_NATIVE_FALLBACK_MARKERS) {
        Some(blob.to_string())
    } else {
        None
    }
}

pub fn invoke_capsule_subprocess(
    repo: &Path,
    kind: &str,
    path: &Path,
    stdin_payload: &str,
) -> Result<(String, String, i32), String> {
    let wt = wasmtime_executable();
    let (kind, bin): (&str, PathBuf) = if kind == "wasm" {
        if wt.is_some() {
            ("wasm", path.to_path_buf())
        } else if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
            match capsule_paths::resolve_capsule_native(repo, name) {
                Some(n) => ("native", n),
                None => {
                    return Err(
                        "wasmtime not in PATH; install wasmtime to run WASI capsules".into(),
                    );
                }
            }
        } else {
            return Err("wasmtime not in PATH; install wasmtime to run WASI capsules".into());
        }
    } else {
        (kind, path.to_path_buf())
    };
    let mut cmd = if kind == "wasm" {
        let wt = wt.expect("wasm kind implies wasmtime_executable");
        let mut c = Command::new(wt);
        c.arg("run");
        inject_wasmtime_sddia_env(&mut c);
        c.args(["--dir=.", &bin.to_string_lossy()]);
        c
    } else {
        Command::new(&bin)
    };
    cmd.current_dir(repo)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("spawn capsule: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(stdin_payload.as_bytes())
            .map_err(|e| format!("stdin capsule: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("wait capsule: {e}"))?;
    Ok((
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.code().unwrap_or(1),
    ))
}

pub fn parse_capsule_stdout(stdout: &str) -> Result<Value, String> {
    let line = stdout.lines().last().unwrap_or("").trim();
    if line.is_empty() {
        return Err("cápsula sin salida".into());
    }
    serde_json::from_str(line).map_err(|e| format!("JSON cápsula inválido: {e}"))
}

fn unwrap_git_manager_body(body: &Value) -> Result<Value, String> {
    let inner = body.get("result").unwrap_or(body);
    if inner.get("success").and_then(|v| v.as_bool()) == Some(true) {
        return Ok(inner.get("data").cloned().unwrap_or(json!({})));
    }
    if inner
        .get("data")
        .and_then(|d| d.get("offline"))
        .and_then(|v| v.as_bool())
        == Some(true)
    {
        return Ok(inner.get("data").cloned().unwrap_or(json!({})));
    }
    Err(inner
        .get("error")
        .and_then(|v| v.as_str())
        .unwrap_or("git-manager failed")
        .to_string())
}

fn unwrap_shell_executor_body(body: &Value) -> Result<Value, String> {
    let inner = body.get("result").unwrap_or(body);
    let data = inner.get("data").cloned().unwrap_or(json!({}));
    if inner.get("success").and_then(|v| v.as_bool()) == Some(true) {
        return Ok(if data.is_object() {
            data
        } else {
            json!({})
        });
    }
    let err = inner
        .get("error")
        .and_then(|v| v.as_str())
        .unwrap_or("shell-executor failed");
    if data.is_object() && !data.as_object().unwrap().is_empty() {
        let mut enriched = data;
        if let Some(obj) = enriched.as_object_mut() {
            obj.insert("_shell_error".into(), json!(err));
            if let Some(code) = inner.get("exitCode") {
                obj.insert("_shell_exit_code".into(), code.clone());
            }
        }
        return Ok(enriched);
    }
    Err(err.to_string())
}

pub fn unwrap_tool_body(body: &Value) -> Value {
    if let Some(result) = body.get("result") {
        return result.clone();
    }
    body.clone()
}

fn finalize_capsule_body(mut body: Value, rc: i32) -> CapsuleInvokeResult {
    if let Some(exit_code) = body.get("exitCode").and_then(|v| v.as_i64()) {
        let code = exit_code as i32;
        if body.get("success").is_none() {
            body["success"] = json!(code == 0);
        }
        return CapsuleInvokeResult {
            exit_code: code,
            body,
        };
    }
    if body.get("success").is_none() {
        body["success"] = json!(rc == 0);
    } else if body.get("success") == Some(&json!(false)) && rc == 0 {
        return CapsuleInvokeResult {
            exit_code: 1,
            body,
        };
    }
    CapsuleInvokeResult {
        exit_code: if body.get("success") == Some(&json!(true)) {
            0
        } else {
            rc.max(1)
        },
        body,
    }
}

pub fn invoke_capsule_json(
    repo: &Path,
    name: &str,
    payload: &Value,
    prefer_wasm: bool,
) -> Result<CapsuleInvokeResult, String> {
    invoke_capsule_json_labeled(repo, name, payload, prefer_wasm, "skill")
}

pub fn invoke_tool_capsule_json(
    repo: &Path,
    name: &str,
    payload: &Value,
    prefer_wasm: bool,
) -> Result<CapsuleInvokeResult, String> {
    invoke_capsule_json_labeled(repo, name, payload, prefer_wasm, "tool")
}

fn invoke_capsule_json_labeled(
    repo: &Path,
    name: &str,
    payload: &Value,
    prefer_wasm: bool,
    entity_label: &str,
) -> Result<CapsuleInvokeResult, String> {
    let stdin_payload = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let (kind, path) = resolve_capsule(repo, name, prefer_wasm, entity_label)?;
    let (stdout, stderr, rc) = invoke_capsule_subprocess(repo, &kind, &path, &stdin_payload)?;
    let mut body = if stdout.is_empty() {
        json!({
            "success": false,
            "error": if stderr.is_empty() { "cápsula sin salida".to_string() } else { stderr.clone() },
        })
    } else {
        parse_capsule_stdout(&stdout).unwrap_or_else(|e| {
            json!({"success": false, "error": e, "parse_error": stdout.chars().take(200).collect::<String>()})
        })
    };
    body = unwrap_tool_envelope(body);
    let result = finalize_capsule_body(body, rc);

    if prefer_wasm
        && kind.as_str() == "wasm"
        && capsule_paths::resolve_capsule_native(repo, name).is_some()
        && (result.body.get("success") != Some(&json!(true)) || result.exit_code != 0)
    {
        let err_blob = capsule_failure_blob(&result.body);
        if blob_contains_markers(&err_blob, WASM_NATIVE_FALLBACK_MARKERS) {
            return invoke_capsule_json_labeled(repo, name, payload, false, entity_label);
        }
    }
    Ok(result)
}

fn unwrap_tool_envelope(body: Value) -> Value {
    let Some(inner) = body.get("result").cloned() else {
        return body;
    };
    let Some(inner_obj) = inner.as_object() else {
        return body;
    };
    if !inner_obj.keys().any(|k| {
        matches!(
            k.as_str(),
            "emitted" | "telemetry_receipt" | "event" | "message" | "error"
        )
    }) {
        return body;
    }
    let mut merged = inner;
    if let Some(nested) = body.get("result").and_then(|r| r.get("result")).cloned() {
        if let Some(obj) = merged.as_object_mut() {
            obj.insert("result".into(), nested);
        }
    }
    merged
}

pub fn invoke_tool(repo: &Path, tool_name: &str, payload: &Value) -> Result<Value, String> {
    invoke_tool_for_process(repo, tool_name, payload, None)
}

pub fn invoke_tool_for_process(
    repo: &Path,
    tool_name: &str,
    payload: &Value,
    process_name: Option<&str>,
) -> Result<Value, String> {
    if tool_name == "file-tracker-adapter" {
        return file_tracker_adapter::dispatch(repo, payload);
    }
    if tool_name == "sw-cycle-persist" {
        if let Err(e) =
            super::cerbero_di_rbac::authorize_persist_invoke(repo, payload, process_name)
        {
            super::cerbero_di_rbac::write_cerbero_di_dead_letter(
                repo,
                &e,
                "invoke",
                process_name.unwrap_or(""),
            );
            return Err(format!("{}: {}", e.code.as_str(), e.message));
        }
    }
    let lifecycle = super::handlers::tracker_stamp::lifecycle_tool_name(repo).ok();
    if lifecycle.as_deref() == Some(tool_name) {
        let op = payload
            .get("request")
            .and_then(|r| r.get("operation"))
            .and_then(|v| v.as_str());
        if let Some(operation) = op {
            super::tracker_operations_gate::gate_linear_done_state_transition(
                process_name,
                operation,
                payload,
            )?;
            super::tracker_operations_gate::gate_linear_tracker_operation(
                repo,
                process_name,
                operation,
            )?;
        }
    }
    // Lab inline mock persiste en `.SddIA/lab-linear-store.json`. Bajo mock, WASM
    // desfasado cae al fixture sin `description`/`children` y rompe el scan por
    // forge_key (AUT-29). Exigir nativo: sin fallback silencioso a WASM.
    let lab_linear = lab_mock_outbound_enabled() && tool_name == "linear-tracker-adapter";
    if lab_linear {
        match capsule_paths::resolve_capsule_native_checked(repo, tool_name) {
            Ok(_) => {}
            Err(capsule_paths::CapsuleResolveError::NotFound) => {
                return Err(
                    "lab mock: cápsula nativa linear-tracker-adapter requerida (AUT-29); sin fallback WASM"
                        .into(),
                );
            }
            Err(capsule_paths::CapsuleResolveError::StaleHash { message }) => {
                return Err(message);
            }
        }
    }
    let prefer_wasm = !lab_linear;
    let result = invoke_tool_capsule_json(repo, tool_name, payload, prefer_wasm)?;
    if result.exit_code != 0 || result.body.get("success") == Some(&json!(false)) {
        return Err(tool_invoke_error_message(&result.body));
    }
    let body = unwrap_tool_body(&result.body);
    if super::tracker_outbound::should_record_linear_tool(repo, tool_name, payload) {
        super::tracker_outbound::record_linear_outbound_after_success(
            repo,
            process_name,
            payload,
            &body,
        );
    }
    Ok(body)
}

pub fn invoke_git_manager(
    capsule_repo: &Path,
    operation_type: &str,
    payload: &Value,
) -> Result<Value, String> {
    invoke_git_manager_for(capsule_repo, capsule_repo, operation_type, payload)
}

/// `capsule_repo`: resolución de ELF/WASM bajo la instancia Core. `git_repo`: workspace Git objetivo.
pub fn invoke_git_manager_for(
    capsule_repo: &Path,
    git_repo: &Path,
    operation_type: &str,
    payload: &Value,
) -> Result<Value, String> {
    let req = json!({
        "operation_type": operation_type,
        "repository_path": git_repo.canonicalize().unwrap_or_else(|_| git_repo.to_path_buf()).to_string_lossy(),
        "operation_payload_json": payload,
    });
    let stdin_payload = serde_json::to_string(&req).map_err(|e| e.to_string())?;

    fn run_git(
        capsule_repo: &Path,
        kind: &str,
        path: &Path,
        stdin_payload: &str,
    ) -> Result<Value, String> {
        let (stdout, stderr, _) =
            invoke_capsule_subprocess(capsule_repo, kind, path, stdin_payload)?;
        if stdout.is_empty() {
            return Err(if stderr.is_empty() {
                "git-manager sin salida".into()
            } else {
                stderr
            });
        }
        unwrap_git_manager_body(&parse_capsule_stdout(&stdout)?)
    }

    let (kind, path) = resolve_capsule(capsule_repo, "git-manager", true, "skill")?;
    if kind.as_str() == "wasm" {
        let (stdout, stderr, _) =
            invoke_capsule_subprocess(capsule_repo, "wasm", &path, &stdin_payload)?;
        if blob_contains_markers(&format!("{stderr}\n{stdout}"), GIT_MANAGER_NATIVE_FALLBACK_MARKERS)
        {
            if let Some(native) = capsule_paths::resolve_capsule_native(capsule_repo, "git-manager") {
                return run_git(capsule_repo, "native", &native, &stdin_payload);
            }
        }
        if stdout.is_empty() {
            if blob_contains_markers(&stderr, GIT_MANAGER_NATIVE_FALLBACK_MARKERS) {
                if let Some(native) =
                    capsule_paths::resolve_capsule_native(capsule_repo, "git-manager")
                {
                    return run_git(capsule_repo, "native", &native, &stdin_payload);
                }
            }
            return Err(if stderr.is_empty() {
                "git-manager sin salida".into()
            } else {
                stderr
            });
        }
        return unwrap_git_manager_body(&parse_capsule_stdout(&stdout)?);
    }
    run_git(capsule_repo, "native", &path, &stdin_payload)
}

pub fn invoke_shell_executor(
    repo: &Path,
    executable: &str,
    arguments: &[String],
) -> Result<Value, String> {
    let req = json!({
        "executable": executable,
        "arguments": arguments,
        "working_directory": repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf()).to_string_lossy(),
        "environment_vars": {},
    });
    let stdin_payload = serde_json::to_string(&req).map_err(|e| e.to_string())?;

    fn run_shell(
        repo: &Path,
        kind: &str,
        path: &Path,
        stdin_payload: &str,
    ) -> Result<Value, String> {
        let (stdout, stderr, _) = invoke_capsule_subprocess(repo, kind, path, stdin_payload)?;
        if stdout.is_empty() {
            return Err(if stderr.is_empty() {
                "shell-executor sin salida".into()
            } else {
                stderr
            });
        }
        let body = parse_capsule_stdout(&stdout)?;
        if body.get("success") != Some(&json!(true)) {
            let err = body
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("shell-executor failed");
            let blob = format!("{stderr}\n{stdout}\n{err}");
            if let Some(e) = shell_wasm_marker_err(kind, &blob) {
                return Err(e);
            }
        }
        unwrap_shell_executor_body(&body)
    }

    let (kind, path) = resolve_capsule(repo, "shell-executor", true, "skill")?;
    if kind.as_str() == "wasm" {
        match run_shell(repo, "wasm", &path, &stdin_payload) {
            Ok(v) => return Ok(v),
            Err(e) => {
                let native = capsule_paths::resolve_capsule_native(repo, "shell-executor");
                match shell_wasm_followup(&e, native.is_some()) {
                    ShellWasmFollowup::UseNative => {
                        let native = native.expect("followup UseNative implica native Some");
                        return run_shell(repo, "native", &native, &stdin_payload);
                    }
                    ShellWasmFollowup::Fail(msg) => return Err(msg),
                }
            }
        }
    }
    run_shell(repo, &kind, &path, &stdin_payload)
}

pub fn invoke_action(repo: &Path, action_name: &str, action_inputs: &Value) -> Result<Value, String> {
    if let Some(data) = actions::try_run_native(repo, action_name, action_inputs)? {
        return Ok(data);
    }
    if let Ok(result) = invoke_capsule_json(repo, action_name, action_inputs, true) {
        if result.exit_code == 0 && result.body.get("success") != Some(&json!(false)) {
            let inner = result.body.get("data").cloned().unwrap_or(result.body);
            return Ok(inner);
        }
    }
    Err(format!(
        "acción '{action_name}' sin handler nativo ni cápsula resuelta"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasmtime_candidates_include_home_dot_wasmtime() {
        let Ok(home) = std::env::var("HOME") else {
            return;
        };
        let want = PathBuf::from(format!("{home}/.wasmtime/bin/wasmtime"));
        assert!(
            wasmtime_candidate_paths().contains(&want),
            "GitHub Desktop PATH no incluye ~/.wasmtime/bin"
        );
    }

    #[test]
    fn tool_invoke_error_message_surfaces_linear_auth_code() {
        let body = json!({
            "success": false,
            "message": "LINEAR_API_TOKEN ausente",
            "error": { "code": "LINEAR_AUTH_MISSING", "message": "LINEAR_API_TOKEN ausente" }
        });
        assert_eq!(tool_invoke_error_message(&body), "LINEAR_AUTH_MISSING");
        let blob = capsule_failure_blob(&body);
        assert!(blob_contains_markers(&blob, WASM_NATIVE_FALLBACK_MARKERS));
    }

    #[test]
    fn aut52_tool_invoke_error_message_includes_linear_transport_detail() {
        let body = json!({
            "success": false,
            "error": {
                "code": "LINEAR_TRANSPORT",
                "message": "http-status-503: upstream unavailable"
            }
        });
        assert_eq!(
            tool_invoke_error_message(&body),
            "LINEAR_TRANSPORT: http-status-503: upstream unavailable"
        );
    }

    #[test]
    fn parse_capsule_last_line_json() {
        let stdout = "log line\n{\"success\":true,\"data\":{}}\n";
        let v = parse_capsule_stdout(stdout).unwrap();
        assert_eq!(v.get("success"), Some(&json!(true)));
    }

    #[test]
    fn finalize_capsule_respects_exit_code_field() {
        let body = json!({"success": true, "exitCode": 0});
        let r = finalize_capsule_body(body, 1);
        assert_eq!(r.exit_code, 0);
    }

    #[test]
    fn shell_wasm_followup_native_missing_canonical_not_retry() {
        match shell_wasm_followup(SHELL_EXECUTOR_WASM_FALLBACK_MARKER, false) {
            ShellWasmFollowup::Fail(msg) => {
                assert!(msg.contains("cápsula skill 'shell-executor'"));
                assert!(msg.to_lowercase().contains("no encontrada bajo sddia/target"));
                assert_ne!(msg, SHELL_EXECUTOR_WASM_FALLBACK_MARKER);
            }
            ShellWasmFollowup::UseNative => panic!("nativo ausente no debe UseNative"),
        }
        match shell_wasm_followup("No such file or directory (os error 44)", false) {
            ShellWasmFollowup::Fail(msg) => {
                assert!(msg.to_lowercase().contains("no encontrada bajo sddia/target"));
            }
            ShellWasmFollowup::UseNative => panic!("marcador WASI sin nativo no debe UseNative"),
        }
        match shell_wasm_followup("gh auth failed: HTTP 401", false) {
            ShellWasmFollowup::Fail(msg) => assert_eq!(msg, "gh auth failed: HTTP 401"),
            ShellWasmFollowup::UseNative => panic!("error no-fallback no debe UseNative"),
        }
    }

    #[test]
    fn shell_wasm_followup_prefers_native_without_rewriting() {
        match shell_wasm_followup("executable not found on path", true) {
            ShellWasmFollowup::UseNative => {}
            ShellWasmFollowup::Fail(msg) => panic!("nativo disponible no debe Fail: {msg}"),
        }
        match shell_wasm_followup(SHELL_EXECUTOR_WASM_FALLBACK_MARKER, true) {
            ShellWasmFollowup::UseNative => {}
            ShellWasmFollowup::Fail(msg) => panic!("nativo disponible no debe Fail: {msg}"),
        }
    }

    #[test]
    fn native_shell_markers_are_not_rewritten_to_sentinel() {
        let blob = "executable not found on path";
        assert!(shell_wasm_marker_err("native", blob).is_none());
        let wasm_err = shell_wasm_marker_err("wasm", blob).expect("wasm sí reescribe blob");
        assert_ne!(wasm_err, SHELL_EXECUTOR_WASM_FALLBACK_MARKER);
        assert!(wasm_err.contains("executable not found on path"));
    }

    #[test]
    fn aut118_resolve_capsule_rejects_kind_mismatch() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::create_dir_all(repo.join("SddIA/skills")).unwrap();
        std::fs::create_dir_all(repo.join("SddIA/tools")).unwrap();
        std::fs::create_dir_all(repo.join("SddIA/target/wasm32-wasip1/release")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"compiled_capsules":{"wasm_root":"SddIA/target/wasm32-wasip1","native_root":"SddIA/target","profiles":["release"]}}"#,
        )
        .unwrap();
        std::fs::write(
            repo.join("SddIA/skills/index.md"),
            "| `git-manager` | uuid | 1.0.0 | cat | desc |\n",
        )
        .unwrap();
        std::fs::write(
            repo.join("SddIA/tools/index.md"),
            "| `send-telegram-notification` | uuid | 1.0.0 | cat | desc |\n",
        )
        .unwrap();
        std::fs::write(
            repo.join("SddIA/target/wasm32-wasip1/release/send-telegram-notification.wasm"),
            b"wasm",
        )
        .unwrap();
        std::fs::write(
            repo.join("SddIA/target/wasm32-wasip1/release/git-manager.wasm"),
            b"wasm",
        )
        .unwrap();

        let err_tool_as_skill = resolve_capsule(repo, "send-telegram-notification", false, "skill")
            .expect_err("tool invocada como skill debe fallar con CapsuleKindMismatch");
        assert!(
            err_tool_as_skill.contains("CapsuleKindMismatch"),
            "error inesperado: {err_tool_as_skill}"
        );

        let err_skill_as_tool = resolve_capsule(repo, "git-manager", false, "tool")
            .expect_err("skill invocada como tool debe fallar con CapsuleKindMismatch");
        assert!(
            err_skill_as_tool.contains("CapsuleKindMismatch"),
            "error inesperado: {err_skill_as_tool}"
        );

        assert!(resolve_capsule(repo, "send-telegram-notification", false, "tool").is_ok());
        assert!(resolve_capsule(repo, "git-manager", false, "skill").is_ok());
    }

    #[test]
    fn ac_aut328_invoke_denies_seal_before_spawn() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let err = invoke_tool_for_process(
            &repo,
            "sw-cycle-persist",
            &json!({
                "meta": {"schemaVersion": "2.0", "entityKind": "tool", "entityId": "sw-cycle-persist"},
                "request": {"op": "seal"}
            }),
            Some("feature"),
        )
        .unwrap_err();
        assert!(err.contains("CERBERO_RBAC_DENIED"), "{err}");
    }
}
