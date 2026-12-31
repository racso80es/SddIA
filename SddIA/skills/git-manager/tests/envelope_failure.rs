use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn git(repo: &Path, args: &[&str]) {
    let st = Command::new("git")
        .args(args)
        .current_dir(repo)
        .status()
        .expect("git");
    assert!(st.success(), "git {args:?} failed");
}

fn init_repo() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "gm-env-fail-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-b", "main"]);
    git(&dir, &["config", "user.email", "test@example.com"]);
    git(&dir, &["config", "user.name", "test"]);
    git(&dir, &["commit", "--allow-empty", "-m", "init"]);
    dir
}

fn gm(payload: Value) -> (i32, Value) {
    let exe = env!("CARGO_BIN_EXE_git-manager");
    let mut child = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn git-manager");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(serde_json::to_string(&payload).unwrap().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout.lines().last().unwrap_or("").trim();
    let v: Value = serde_json::from_str(line).unwrap_or_else(|_| json!({"raw": line}));
    (out.status.code().unwrap_or(1), v)
}

#[test]
fn status_success_exterior_zero() {
    let repo = init_repo();
    let (code, body) = gm(json!({
        "operation_type": "status",
        "repository_path": repo.to_string_lossy(),
        "operation_payload_json": {}
    }));
    assert_eq!(code, 0, "{body}");
    assert_eq!(body.get("success").and_then(|v| v.as_bool()), Some(true), "{body}");
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn get_last_commit_unknown_ref_fails_exterior() {
    let repo = init_repo();
    let (code, body) = gm(json!({
        "operation_type": "get_last_commit",
        "repository_path": repo.to_string_lossy(),
        "operation_payload_json": { "ref": "no-such-ref-aut195" }
    }));
    assert_ne!(code, 0, "{body}");
    assert_eq!(body.get("success").and_then(|v| v.as_bool()), Some(false), "{body}");
    assert_eq!(
        body.pointer("/result/success").and_then(|v| v.as_bool()),
        Some(false),
        "{body}"
    );
    assert!(body.pointer("/result/data/gitStderr").is_some(), "{body}");
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn commit_rejected_by_pre_commit_hook() {
    let repo = init_repo();
    let hooks = repo.join(".git").join("hooks");
    fs::create_dir_all(&hooks).unwrap();
    fs::write(hooks.join("pre-commit"), "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(hooks.join("pre-commit")).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(hooks.join("pre-commit"), perms).unwrap();
    }
    fs::write(repo.join("tracked.txt"), "x").unwrap();
    let (code, body) = gm(json!({
        "operation_type": "commit",
        "repository_path": repo.to_string_lossy(),
        "operation_payload_json": {
            "message": "hook should block",
            "files": ["tracked.txt"]
        }
    }));
    assert_ne!(code, 0, "{body}");
    assert_eq!(body.get("success").and_then(|v| v.as_bool()), Some(false), "{body}");
    assert_eq!(
        body.pointer("/result/success").and_then(|v| v.as_bool()),
        Some(false),
        "{body}"
    );
    assert!(body.pointer("/result/data/gitStderr").is_some(), "{body}");
    let _ = fs::remove_dir_all(&repo);
}