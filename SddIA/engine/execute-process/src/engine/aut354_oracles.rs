//! Oráculos mecánicos AUT-354 (AC-1, AC-3).

use std::fs;
use std::path::{Path, PathBuf};

const P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0: usize = 109_000;

fn engine_root_from_manifest() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().expect("engine parent").to_path_buf()
}

fn scan_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn aut354_ac1_retired_shortcuts() {
    let engine = engine_root_from_manifest();
    let needle_git = "invoke_git_manager";
    let needle_tg = "resolve_capsule_native";
    let tg_file = engine.join("execute-process/src/engine/handlers/telegram_fallback.rs");
    let mut violations = Vec::new();
    let mut files = Vec::new();
    scan_rs_files(&engine, &mut files);
    for path in files {
        if path.file_name().and_then(|n| n.to_str()) == Some("aut354_oracles.rs") {
            continue;
        }
        let content = fs::read_to_string(&path).expect("read");
        if content.contains(needle_git) {
            violations.push(format!("{needle_git} en {}", path.display()));
        }
        if path == tg_file && content.contains(needle_tg) {
            violations.push(format!("{needle_tg} en telegram_fallback.rs"));
        }
    }
    assert!(
        violations.is_empty(),
        "AC-1: atajos retirados — {:?}",
        violations
    );
}

#[test]
fn aut354_ac3_p7_line_budget() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut total = 0usize;
    for entry in walkdir_rs(manifest) {
        total += fs::read_to_string(&entry)
            .map(|s| s.lines().count())
            .unwrap_or(0);
    }
    assert!(
        total <= P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0,
        "P7: {total} líneas > presupuesto Ola 0 {P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0}"
    );
}

fn walkdir_rs(crate_root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![crate_root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if dir.file_name().and_then(|n| n.to_str()) == Some("tests") {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().and_then(|n| n.to_str()) == Some("Cargo.toml")
                || path.extension().and_then(|e| e.to_str()) == Some("rs")
            {
                out.push(path);
            }
        }
    }
    out
}

#[test]
fn aut354_ac2_oos_telegram_invoke_tool_capsule_json_intact() {
    let engine = engine_root_from_manifest();
    let paths = [
        engine.join("execute-process/src/engine/route_domain_core.rs"),
        engine.join("execute-process/src/engine/notify_humanized_pr_merged.rs"),
        engine.join("execute-process/src/engine/handlers/email_noise_digest.rs"),
    ];
    for path in paths {
        let content = fs::read_to_string(&path).expect("read");
        assert!(
            content.contains("invoke_tool_capsule_json")
                && content.contains("send-telegram-notification"),
            "OOS call site missing in {}",
            path.file_name().unwrap().to_string_lossy()
        );
    }
}

#[test]
fn aut354_unwrap_git_manager_preserves_offline_and_errors() {
    use super::capsules::unwrap_git_manager_body;
    use serde_json::json;
    let ok = json!({"success": true, "result": {"success": true, "data": {"x": 1}}});
    assert_eq!(
        unwrap_git_manager_body(&ok).unwrap()["x"],
        1
    );
    let offline = json!({"result": {"success": false, "data": {"offline": true}}});
    assert!(unwrap_git_manager_body(&offline).is_ok());
    let fail = json!({"success": false, "error": "cápsula sin salida"});
    assert_eq!(
        unwrap_git_manager_body(&fail).unwrap_err(),
        "git-manager sin salida"
    );
}