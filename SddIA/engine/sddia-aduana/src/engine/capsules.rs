//! Primitivas spawn/parse/wasmtime y reexports KA-TOR (D-SPLIT núcleo).

use super::capsule_paths;
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub use capsule_paths::{
    anchor_enabled, compute_capsule_source_digest, resolve_capsule_native,
    resolve_capsule_native_checked, resolve_capsule_wasm, write_capsule_witness,
    CapsuleResolveError,
};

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

pub fn has_wasmtime() -> bool {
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

pub struct CapsuleInvokeResult {
    pub exit_code: i32,
    pub body: Value,
}

pub fn parse_capsule_stdout(stdout: &str) -> Result<Value, String> {
    let line = stdout.lines().last().unwrap_or("").trim();
    if line.is_empty() {
        return Err("cápsula sin salida".into());
    }
    serde_json::from_str(line).map_err(|e| format!("JSON cápsula inválido: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
    fn parse_capsule_last_line_json() {
        let stdout = "log line\n{\"success\":true,\"data\":{}}\n";
        let v = parse_capsule_stdout(stdout).unwrap();
        assert_eq!(v.get("success"), Some(&json!(true)));
    }
}
