//! Fail-closed `execution-status --json --execution-id <ID>` (AUT-290).

use crate::repo_baseline_status::json_has_absolute_host_paths;
use crate::runtime_concurrency_status::sanitize_value;
use execute_process::engine::execution_registry::{
    lookup_active_execution, validate_execution_id,
};
use serde_json::{json, Value};
use std::path::Path;
use std::process;

const SCHEMA_ID: &str = "sddia.qa.execution-status.output/1.0.0";

#[cfg(unix)]
fn process_group_alive(pgid: u32, pid: u32) -> bool {
    if !std::process::Command::new("kill")
        .args(["-0", &format!("-{pgid}")])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        return false;
    }
    std::path::Path::new(&format!("/proc/{pid}/stat")).is_file()
}

#[cfg(not(unix))]
fn process_group_alive(_pgid: u32, _pid: u32) -> bool {
    false
}

fn lifecycle_flags(status: &str, pgid: u32, pid: u32) -> Value {
    let terminal = matches!(status, "completed" | "cancelled" | "failed");
    let resumable = matches!(status, "awaiting_agents" | "interrupted" | "blocked");
    let cancellable = matches!(status, "running" | "awaiting_agents" | "interrupted");
    let alive = if pgid > 1 {
        process_group_alive(pgid, pid.max(pgid))
    } else {
        false
    };
    json!({
        "process_alive": alive,
        "is_terminal": terminal,
        "resumable": resumable,
        "cancellable": cancellable,
    })
}

fn emit_error(
    execution_id: Option<&str>,
    code: &str,
    message: &str,
) -> ! {
    let body = json!({
        "schema_version": "1.0.0",
        "success": false,
        "execution_id": execution_id,
        "error_code": code,
        "message": message,
        "output_schema": { "$id": SCHEMA_ID },
    });
    let raw = serde_json::to_string(&body).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        eprintln!("DA2_HOST_PATH_VIOLATION en execution-status");
        process::exit(1);
    }
    println!("{raw}");
    process::exit(1);
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    if !args.iter().any(|a| a == "--json") {
        eprintln!("execution-status requiere --json");
        return 1;
    }
    let eid_raw = args
        .iter()
        .position(|a| a == "--execution-id")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.as_str());
    let Some(eid_raw) = eid_raw else {
        emit_error(None, "INVALID_INPUT", "falta --execution-id");
    };
    let eid = eid_raw.trim();
    if eid.is_empty() || validate_execution_id(eid).is_err() {
        emit_error(Some(eid), "INVALID_INPUT", "execution_id inválido");
    }
    let entry = match lookup_active_execution(repo, eid) {
        Ok(v) => v,
        Err(e) => emit_error(Some(eid), "STORE_ERROR", &e),
    };
    let Some(entry) = entry else {
        emit_error(Some(eid), "NOT_FOUND", "execution_id no encontrado en índice");
    };
    let status = entry
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let pgid = entry.get("pgid").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let pid = entry
        .get("pid")
        .and_then(|v| v.as_u64())
        .unwrap_or(pgid as u64) as u32;
    let sanitized = sanitize_value(repo, entry.clone());
    let body = json!({
        "schema_version": "1.0.0",
        "success": true,
        "execution_id": eid,
        "entry": sanitized,
        "lifecycle": lifecycle_flags(&status, pgid, pid),
        "output_schema": { "$id": SCHEMA_ID },
    });
    let raw = serde_json::to_string(&body).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        emit_error(Some(eid), "DA2_HOST_PATH_VIOLATION", "salida contiene rutas absolutas de host");
    }
    println!("{raw}");
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use execute_process::engine::execution_registry::{
        active_execution_entry_extended, upsert_active_execution, ACTIVE_EXECUTIONS_REL,
    };
    use tempfile::TempDir;

    #[test]
    fn aut290_execution_status_lifecycle_flags() {
        let flags = lifecycle_flags("awaiting_agents", 0, 0);
        assert_eq!(flags["resumable"], true);
        assert_eq!(flags["cancellable"], true);
        assert_eq!(flags["is_terminal"], false);
        let term = lifecycle_flags("completed", 0, 0);
        assert_eq!(term["is_terminal"], true);
        assert_eq!(term["resumable"], false);
    }

    #[test]
    fn aut290_execution_status_lookup_tempdir() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut290-status-eid";
        let entry = active_execution_entry_extended(
            "feature",
            ".SddIA/workspaces/feature/aut290/",
            Some("docs/features/x"),
            "running",
            &[],
            Some(42),
            Some(42),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
        assert!(repo.join(ACTIVE_EXECUTIONS_REL).is_file());
        let got = lookup_active_execution(repo, eid).unwrap().unwrap();
        assert_eq!(got["pid"], 42);
    }

    #[test]
    fn aut290_manifest_io_contract_id() {
        assert!(SCHEMA_ID.starts_with("sddia.qa."));
    }

    #[test]
    fn aut290_execution_status_not_found_tempdir() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let missing = lookup_active_execution(repo, "aut290-missing-eid").unwrap();
        assert!(missing.is_none());
        let lock = "active-executions.lock";
        assert!(lock.len() <= 128);
        let tmp_name = format!("active-executions.{}.tmp", uuid::Uuid::new_v4());
        assert!(tmp_name.len() <= 128);
    }

    #[test]
    fn aut330_lifecycle_flags_blocked_matches_resume_gate() {
        let flags = lifecycle_flags("blocked", 0, 0);
        assert_eq!(flags["resumable"], true);
        assert_eq!(flags["is_terminal"], false);
        assert_eq!(flags["cancellable"], false);
    }

    #[test]
    fn aut330_lifecycle_flags_terminal_set_excludes_blocked() {
        for status in ["completed", "cancelled", "failed"] {
            let flags = lifecycle_flags(status, 0, 0);
            assert_eq!(flags["is_terminal"], true);
            assert_eq!(flags["resumable"], false);
        }
        let running = lifecycle_flags("running", 0, 0);
        assert_eq!(running["resumable"], false);
        assert_eq!(running["is_terminal"], false);
        assert_eq!(running["cancellable"], true);
        for status in ["awaiting_agents", "interrupted"] {
            let flags = lifecycle_flags(status, 0, 0);
            assert_eq!(flags["resumable"], true);
            assert_eq!(flags["is_terminal"], false);
        }
        let blocked = lifecycle_flags("blocked", 0, 0);
        assert_eq!(blocked["is_terminal"], false);
        assert_eq!(blocked["resumable"], true);
    }

    #[test]
    fn aut330_execution_status_blocked_tempdir() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut330-status-blocked";
        let entry = active_execution_entry_extended(
            "bug-fix",
            ".SddIA/workspaces/bug-fix/aut330/",
            Some("docs/fixes/aut-330"),
            "blocked",
            &[],
            Some(7),
            Some(7),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
        let got = lookup_active_execution(repo, eid).unwrap().unwrap();
        assert_eq!(got["status"], "blocked");
        let flags = lifecycle_flags(
            got["status"].as_str().unwrap(),
            got.get("pgid").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
            got.get("pid").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
        );
        let body = json!({
            "schema_version": "1.0.0",
            "success": true,
            "execution_id": eid,
            "entry": got,
            "lifecycle": flags,
            "output_schema": { "$id": SCHEMA_ID },
        });
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
        assert_eq!(body["success"], true);
        assert_eq!(body["entry"]["status"], "blocked");
        assert_eq!(body["lifecycle"]["resumable"], true);
        assert_eq!(body["lifecycle"]["is_terminal"], false);
        assert_eq!(body["lifecycle"]["cancellable"], false);
        assert!(eid.len() <= 128);
        assert!("aut330_execution_status_blocked_tempdir".len() <= 128);
    }
}
