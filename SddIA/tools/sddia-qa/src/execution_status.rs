//! Fail-closed `execution-status --json --execution-id <ID>` (AUT-290).
//! AUT-336: proyeccion aditiva `verdict` / `blocked_phase` / `blocking_findings`.

use crate::repo_baseline_status::json_has_absolute_host_paths;
use crate::runtime_concurrency_status::sanitize_value;
use execute_process::engine::execution_registry::{
    lookup_active_execution, validate_execution_id,
};
use serde_json::{json, Value};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process;

const SCHEMA_ID: &str = "sddia.qa.execution-status.output/1.0.0";
const REVIEW_VERDICT_SCHEMA: &str = "sddia.agent.review-verdict";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ExecutionStatusError {
    InvalidInput(String),
    StoreError(String),
    NotFound,
    Da2Violation,
}

#[cfg(unix)]
fn process_group_alive(pgid: u32, pid: u32) -> bool {
    let group_arg = format!("-{0}", pgid);
    if !std::process::Command::new("kill")
        .args(["-0", group_arg.as_str()])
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

fn diagnostic_not_applicable() -> (Value, Value, Value) {
    (Value::Null, Value::Null, json!([]))
}

fn path_has_escape(path: &Path) -> bool {
    path.components().any(|c| matches!(c, Component::ParentDir))
}

/// D-WS: relativo -> `repo.join`; absoluto con `strip_prefix(repo)` -> esa ruta.
/// `..`, vacio o escape del repo -> None (centinelas; la consulta sigue success).
fn resolve_workspace_dir(repo: &Path, entry: &Value) -> Option<PathBuf> {
    let ws = entry.get("workspace_path")?.as_str()?.trim();
    if ws.is_empty() {
        return None;
    }
    let raw = Path::new(ws);
    if path_has_escape(raw) || ws.split(['/', '\\']).any(|seg| seg == "..") {
        return None;
    }
    let resolved = if raw.is_absolute() {
        raw.strip_prefix(repo).ok()?;
        raw.to_path_buf()
    } else {
        repo.join(raw)
    };
    if path_has_escape(&resolved) {
        return None;
    }
    Some(resolved)
}

fn read_json_file(path: &Path) -> Option<Value> {
    if !path.is_file() {
        return None;
    }
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn load_execution_report_phases(ws_dir: &Path) -> Option<Vec<Value>> {
    let doc = read_json_file(&ws_dir.join("execution_report.json"))?;
    doc.get("phases").and_then(|v| v.as_array()).cloned()
}

fn load_phase_reports_array(ws_dir: &Path) -> Option<Vec<Value>> {
    let doc = read_json_file(&ws_dir.join("phase_reports.json"))?;
    doc.as_array().cloned()
}

/// D-REPORT: (1) `execution_report.json` objeto con `phases` array; (2) `phase_reports.json` array.
fn load_phases(ws_dir: &Path) -> Option<Vec<Value>> {
    load_execution_report_phases(ws_dir).or_else(|| load_phase_reports_array(ws_dir))
}

fn phase_status(phase: &Value) -> Option<&str> {
    phase.get("status").and_then(|v| v.as_str())
}

/// D-PHASE: primera fase cuyo status coincide con `entry.status`; si ninguna, primera blocked/failed.
fn select_phase<'a>(phases: &'a [Value], entry_status: &str) -> Option<&'a Value> {
    phases
        .iter()
        .find(|p| phase_status(p) == Some(entry_status))
        .or_else(|| {
            phases.iter().find(|p| {
                matches!(phase_status(p), Some("blocked") | Some("failed"))
            })
        })
}

fn phase_display_name(phase: &Value) -> Option<String> {
    phase
        .get("phase_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            phase
                .get("phase_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
}

fn sanitize_owned(repo: &Path, raw: &str) -> String {
    match sanitize_value(repo, Value::String(raw.to_string())) {
        Value::String(s) => s,
        other => other.to_string(),
    }
}

/// D-FINDINGS sin DTO: `friction_id:{v}`, `reason:{v}`, `message:{v}` en ese orden.
fn keyed_findings_from_phase(repo: &Path, phase: &Value) -> Vec<String> {
    ["friction_id", "reason", "message"]
        .iter()
        .filter_map(|key| {
            let raw = phase
                .get(*key)
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())?;
            let sanitized = sanitize_owned(repo, raw);
            if sanitized.trim().is_empty() {
                None
            } else {
                Some(format!("{key}:{sanitized}"))
            }
        })
        .collect()
}

struct ReviewVerdictView {
    verdict: String,
    blocking_findings: Vec<String>,
}

/// D-DTO: objeto con schema, `verdict` string no vacio y `blocking_findings` array.
fn load_review_verdict(ws_dir: &Path) -> Option<ReviewVerdictView> {
    let v = read_json_file(&ws_dir.join("verdict.json"))?;
    let obj = v.as_object()?;
    let schema = obj.get("schema")?.as_str()?.trim();
    if schema != REVIEW_VERDICT_SCHEMA {
        return None;
    }
    let verdict = obj.get("verdict")?.as_str()?.trim();
    if verdict.is_empty() {
        return None;
    }
    let arr = obj.get("blocking_findings")?.as_array()?;
    let blocking_findings = arr
        .iter()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect();
    Some(ReviewVerdictView {
        verdict: verdict.to_string(),
        blocking_findings,
    })
}

struct RefineVerdictView {
    verdict: String,
    open_questions: Vec<String>,
}

fn is_refine_item(entry: &Value) -> bool {
    entry.get("process_name").and_then(|v| v.as_str()) == Some("refine-item")
}

fn load_refine_verdict(ws_dir: &Path) -> Option<RefineVerdictView> {
    let v = read_json_file(&ws_dir.join("verdict.json"))?;
    let obj = v.as_object()?;
    let verdict = obj.get("verdict")?.as_str()?.trim();
    if verdict.is_empty() {
        return None;
    }
    let arr = obj.get("open_questions")?.as_array()?;
    let open_questions = arr
        .iter()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect();
    Some(RefineVerdictView {
        verdict: verdict.to_string(),
        open_questions,
    })
}

fn load_refine_brief(repo: &Path, ws_dir: &Path) -> Value {
    let Some(v) = read_json_file(&ws_dir.join("brief.json")) else {
        return Value::Null;
    };
    let Some(obj) = v.as_object() else {
        return Value::Null;
    };
    let mut out = serde_json::Map::new();
    for key in ["item_ref", "item_type", "tracker_ref"] {
        if let Some(s) = obj
            .get(key)
            .and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            out.insert(key.to_string(), sanitize_str_field(repo, s));
        }
    }
    if out.is_empty() {
        Value::Null
    } else {
        Value::Object(out)
    }
}


fn sanitize_str_field(repo: &Path, raw: &str) -> Value {
    Value::String(sanitize_owned(repo, raw))
}

fn sanitize_str_list(repo: &Path, items: &[String]) -> Value {
    let arr: Vec<Value> = items
        .iter()
        .map(|s| sanitize_str_field(repo, s))
        .collect();
    sanitize_value(repo, Value::Array(arr))
}

/// Proyeccion aditiva AUT-336: `verdict`, `blocked_phase`, `blocking_findings`.
fn project_execution_diagnostics(repo: &Path, entry: &Value, status: &str) -> (Value, Value, Value) {
    if status != "blocked" && status != "failed" {
        return diagnostic_not_applicable();
    }
    let Some(ws_dir) = resolve_workspace_dir(repo, entry) else {
        return diagnostic_not_applicable();
    };
    let phases = load_phases(&ws_dir);
    let dto = load_review_verdict(&ws_dir);
    if phases.is_none() && dto.is_none() {
        return diagnostic_not_applicable();
    }

    let selected = phases.as_ref().and_then(|ps| select_phase(ps, status));
    let blocked_phase = selected
        .and_then(phase_display_name)
        .as_deref()
        .map(|s| sanitize_str_field(repo, s))
        .unwrap_or(Value::Null);

    if let Some(dto) = dto {
        let verdict = sanitize_str_field(repo, &dto.verdict);
        let findings = sanitize_str_list(repo, &dto.blocking_findings);
        return (verdict, blocked_phase, findings);
    }

    let findings = selected
        .map(|phase| keyed_findings_from_phase(repo, phase))
        .unwrap_or_default();
    (
        Value::Null,
        blocked_phase,
        sanitize_str_list(repo, &findings),
    )
}


fn execution_report_error(ws_dir: &Path) -> Option<String> {
    let doc = read_json_file(&ws_dir.join("execution_report.json"))?;
    doc.get("error")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            doc.get("phases")
                .and_then(|v| v.as_array())
                .and_then(|phases| {
                    phases.iter().rev().find_map(|p| {
                        if phase_status(p) == Some("failed") {
                            p.get("message")
                                .or_else(|| p.get("error"))
                                .and_then(|v| v.as_str())
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(str::to_string)
                        } else {
                            None
                        }
                    })
                })
        })
}

/// D12: death_reason solo si running && !process_alive; si no, null.
fn project_death_reason(repo: &Path, entry: &Value, status: &str, process_alive: bool) -> Value {
    if status != "running" || process_alive {
        return Value::Null;
    }
    let from_index = entry
        .get("death_reason")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let from_report = resolve_workspace_dir(repo, entry).and_then(|ws| execution_report_error(&ws));
    let raw = from_index
        .or(from_report)
        .unwrap_or_else(|| "process_not_alive".to_string());
    let sanitized = sanitize_owned(repo, &raw);
    let clipped = if sanitized.len() > 512 {
        let mut end = 512;
        while end > 0 && !sanitized.is_char_boundary(end) {
            end -= 1;
        }
        sanitized[..end].to_string()
    } else {
        sanitized
    };
    Value::String(clipped)
}

fn success_payload(repo: &Path, eid: &str, entry: &Value) -> Result<Value, ExecutionStatusError> {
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
    let (mut verdict, blocked_phase, blocking_findings) =
        project_execution_diagnostics(repo, entry, &status);
    let mut open_questions = Value::Null;
    let mut brief = Value::Null;
    if is_refine_item(entry) {
        if let Some(ws_dir) = resolve_workspace_dir(repo, entry) {
            if let Some(rv) = load_refine_verdict(&ws_dir) {
                verdict = sanitize_str_field(repo, &rv.verdict);
                open_questions = sanitize_str_list(repo, &rv.open_questions);
                brief = load_refine_brief(repo, &ws_dir);
            } else {
                verdict = Value::Null;
            }
        } else {
            verdict = Value::Null;
        }
    }
    let lifecycle = lifecycle_flags(&status, pgid, pid);
    let process_alive = lifecycle
        .get("process_alive")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let death_reason = project_death_reason(repo, entry, &status, process_alive);
    let body = json!({
        "schema_version": "1.0.0",
        "success": true,
        "execution_id": eid,
        "entry": sanitized,
        "lifecycle": lifecycle,
        "verdict": verdict,
        "blocked_phase": blocked_phase,
        "blocking_findings": blocking_findings,
        "open_questions": open_questions,
        "brief": brief,
        "death_reason": death_reason,
        "output_schema": { "$id": SCHEMA_ID },
    });
    let raw = serde_json::to_string(&body).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        return Err(ExecutionStatusError::Da2Violation);
    }
    Ok(body)
}

/// D-TEST: payload de exito sin `process::exit`.
pub(crate) fn collect_execution_status(
    repo: &Path,
    eid_raw: &str,
) -> Result<Value, ExecutionStatusError> {
    let eid = eid_raw.trim();
    if eid.is_empty() || validate_execution_id(eid).is_err() {
        return Err(ExecutionStatusError::InvalidInput(
            "execution_id invalido".into(),
        ));
    }
    let entry = match lookup_active_execution(repo, eid) {
        Ok(v) => v,
        Err(e) => return Err(ExecutionStatusError::StoreError(e)),
    };
    let Some(entry) = entry else {
        return Err(ExecutionStatusError::NotFound);
    };
    success_payload(repo, eid, &entry)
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
    match collect_execution_status(repo, eid_raw) {
        Ok(body) => {
            let raw = serde_json::to_string(&body).unwrap_or_default();
            println!("{raw}");
            0
        }
        Err(ExecutionStatusError::InvalidInput(msg)) => {
            emit_error(Some(eid_raw.trim()), "INVALID_INPUT", &msg);
        }
        Err(ExecutionStatusError::StoreError(e)) => {
            emit_error(Some(eid_raw.trim()), "STORE_ERROR", &e);
        }
        Err(ExecutionStatusError::NotFound) => {
            emit_error(
                Some(eid_raw.trim()),
                "NOT_FOUND",
                "execution_id no encontrado en indice",
            );
        }
        Err(ExecutionStatusError::Da2Violation) => {
            emit_error(
                Some(eid_raw.trim()),
                "DA2_HOST_PATH_VIOLATION",
                "salida contiene rutas absolutas de host",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use execute_process::engine::execution_registry::{
        active_execution_entry_extended, upsert_active_execution, ACTIVE_EXECUTIONS_REL,
    };
    use tempfile::TempDir;

    fn assert_name_budget(name: &str) {
        assert!(name.len() <= 128, "{name} excede 128 B");
    }

    fn write_ws_file(ws_dir: &Path, name: &str, body: &[u8]) {
        assert_name_budget(name);
        fs::write(ws_dir.join(name), body).unwrap();
    }

    fn seed_indexed(
        repo: &Path,
        eid: &str,
        process_name: &str,
        ws: &str,
        persist_ref: &str,
        status: &str,
    ) {
        assert_name_budget(eid);
        let entry = active_execution_entry_extended(
            process_name,
            ws,
            Some(persist_ref),
            status,
            &[],
            Some(11),
            Some(11),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
    }

    fn collect_ok(repo: &Path, eid: &str) -> Value {
        collect_execution_status(repo, eid).expect("payload de exito")
    }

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
        assert_eq!(
            collect_execution_status(repo, "aut290-missing-eid"),
            Err(ExecutionStatusError::NotFound)
        );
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
        let payload = collect_ok(repo, eid);
        assert_eq!(payload["lifecycle"]["resumable"], true);
        assert_eq!(payload["lifecycle"]["cancellable"], false);
        assert_eq!(payload["lifecycle"]["is_terminal"], false);
    }

    #[test]
    fn aut336_ppr_blocked_without_dto() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-ppr-no-dto";
        let ws = ".SddIA/workspaces/pull-request-review/aut336-no-dto/";
        assert_name_budget("aut336-no-dto");
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        let report = json!({
            "phases": [
                {
                    "phase_name": "Pre-check CI remoto",
                    "status": "blocked",
                    "friction_id": "remote_ci_checks_pending"
                },
                {
                    "phase_name": "Triaje documental",
                    "status": "skipped",
                    "reason": "remote_ci_precheck_blocked"
                },
            ],
        });
        write_ws_file(
            &ws_dir,
            "execution_report.json",
            &serde_json::to_vec_pretty(&report).unwrap(),
        );
        seed_indexed(
            repo,
            eid,
            "pull-request-review",
            ws,
            "docs/fixes/aut-335",
            "blocked",
        );
        let body = collect_ok(repo, eid);
        assert_eq!(body["success"], true);
        assert!(body.get("entry").is_some());
        assert!(body.get("lifecycle").is_some());
        assert_eq!(body["verdict"], Value::Null);
        assert_eq!(body["blocked_phase"], "Pre-check CI remoto");
        assert_eq!(
            body["blocking_findings"],
            json!(["friction_id:remote_ci_checks_pending"])
        );
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
        assert!(!raw.contains("body_markdown"));
        assert!(!raw.contains("remote_ci_checks:"));
    }

    #[test]
    fn aut336_ppr_blocked_with_dto() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-ppr-dto";
        let ws = ".SddIA/workspaces/pull-request-review/aut336-dto/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        write_ws_file(
            &ws_dir,
            "execution_report.json",
            br##"{"phases":[{"phase_name":"Veredicto","status":"blocked"}]}"##,
        );
        let dto = json!({
            "schema": "sddia.agent.review-verdict",
            "version": "1.0.0",
            "global": "NO_APTO",
            "checks": {"F5": "NO_APTO"},
            "verdict": "requiere_cambios",
            "blocking_findings": ["AC-1: NO_APTO"],
            "non_blocking_findings": [],
            "body_markdown": "# secreto-dto\n",
        });
        write_ws_file(
            &ws_dir,
            "verdict.json",
            &serde_json::to_vec_pretty(&dto).unwrap(),
        );
        seed_indexed(
            repo,
            eid,
            "pull-request-review",
            ws,
            "docs/fixes/aut-335",
            "blocked",
        );
        let body = collect_ok(repo, eid);
        assert_eq!(body["verdict"], "requiere_cambios");
        assert_eq!(body["blocked_phase"], "Veredicto");
        assert_eq!(body["blocking_findings"], json!(["AC-1: NO_APTO"]));
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!raw.contains("body_markdown"));
        assert!(!raw.contains("secreto-dto"));
        assert!(!json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut336_failed_projects_phase_findings() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-failed-msg";
        let ws = ".SddIA/workspaces/feature/aut336-failed/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        let report = json!({
            "phases": [
                {
                    "phase_name": "Ejecucion",
                    "status": "failed",
                    "message": "oraculo-rojo"
                }
            ],
        });
        write_ws_file(
            &ws_dir,
            "execution_report.json",
            &serde_json::to_vec(&report).unwrap(),
        );
        seed_indexed(repo, eid, "feature", ws, "docs/features/x", "failed");
        let body = collect_ok(repo, eid);
        assert_eq!(body["verdict"], Value::Null);
        assert_eq!(body["blocked_phase"], "Ejecucion");
        assert_eq!(body["blocking_findings"], json!(["message:oraculo-rojo"]));
    }

    #[test]
    fn aut336_phase_reports_array_shape() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-phase-arr";
        let ws = ".SddIA/workspaces/feature/aut336-arr/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        let reports = json!([
            {
                "phase_name": "Ejecucion",
                "status": "blocked",
                "friction_id": "forge_blocked"
            }
        ]);
        write_ws_file(
            &ws_dir,
            "phase_reports.json",
            &serde_json::to_vec(&reports).unwrap(),
        );
        seed_indexed(repo, eid, "feature", ws, "docs/features/x", "blocked");
        let body = collect_ok(repo, eid);
        assert_eq!(body["blocked_phase"], "Ejecucion");
        assert_eq!(
            body["blocking_findings"],
            json!(["friction_id:forge_blocked"])
        );
        assert_eq!(body["verdict"], Value::Null);
    }

    #[test]
    fn aut336_missing_report_sentinels() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-missing-rpt";
        let ws = ".SddIA/workspaces/pull-request-review/aut336-empty/";
        fs::create_dir_all(repo.join(ws)).unwrap();
        seed_indexed(
            repo,
            eid,
            "pull-request-review",
            ws,
            "docs/fixes/aut-335",
            "blocked",
        );
        let body = collect_ok(repo, eid);
        assert_eq!(body["success"], true);
        assert_eq!(body["verdict"], Value::Null);
        assert_eq!(body["blocked_phase"], Value::Null);
        assert_eq!(body["blocking_findings"], json!([]));
    }

    #[test]
    fn aut336_running_status_sentinels() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-running";
        let ws = ".SddIA/workspaces/feature/aut336-run/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        write_ws_file(
            &ws_dir,
            "execution_report.json",
            br##"{"phases":[{"phase_name":"Ejecucion","status":"blocked","friction_id":"x"}]}"##,
        );
        seed_indexed(repo, eid, "feature", ws, "docs/features/x", "running");
        let body = collect_ok(repo, eid);
        assert_eq!(body["verdict"], Value::Null);
        assert_eq!(body["blocked_phase"], Value::Null);
        assert_eq!(body["blocking_findings"], json!([]));
    }

    #[test]
    fn aut336_success_always_has_three_keys() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let ws_done = ".SddIA/workspaces/feature/aut336-done/";
        fs::create_dir_all(repo.join(ws_done)).unwrap();
        seed_indexed(
            repo,
            "aut336-completed",
            "feature",
            ws_done,
            "docs/features/x",
            "completed",
        );
        let done = collect_ok(repo, "aut336-completed");
        assert!(done.get("verdict").is_some());
        assert!(done.get("blocked_phase").is_some());
        assert!(done.get("blocking_findings").is_some());
        assert_eq!(done["verdict"], Value::Null);
        assert_eq!(done["blocked_phase"], Value::Null);
        assert_eq!(done["blocking_findings"], json!([]));

        let ws_block = ".SddIA/workspaces/feature/aut336-blk/";
        fs::create_dir_all(repo.join(ws_block)).unwrap();
        seed_indexed(
            repo,
            "aut336-blocked-keys",
            "feature",
            ws_block,
            "docs/features/x",
            "blocked",
        );
        let blocked = collect_ok(repo, "aut336-blocked-keys");
        assert!(blocked.get("verdict").is_some());
        assert!(blocked.get("blocked_phase").is_some());
        assert!(blocked.get("blocking_findings").is_some());
        assert!(blocked.get("entry").is_some());
        assert!(blocked.get("lifecycle").is_some());
    }

    #[test]
    fn aut336_da2_sanitizes_projected_findings() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-da2";
        let ws = ".SddIA/workspaces/feature/aut336-da2/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        let abs = repo.join("secret/host-path").to_string_lossy().to_string();
        let report = json!({
            "phases": [
                {
                    "phase_name": "Ejecucion",
                    "status": "failed",
                    "message": abs
                }
            ],
        });
        write_ws_file(
            &ws_dir,
            "execution_report.json",
            &serde_json::to_vec(&report).unwrap(),
        );
        seed_indexed(repo, eid, "feature", ws, "docs/features/x", "failed");
        let body = collect_ok(repo, eid);
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!json_has_absolute_host_paths(&raw), "{raw}");
        assert!(!raw.contains(&abs), "{raw}");
    }

    #[test]
    fn aut336_detached_log_ignored() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-nolog";
        let ws = ".SddIA/workspaces/pull-request-review/aut336-nolog/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        write_ws_file(
            &ws_dir,
            "execution_report.json",
            br##"{"phases":[{"phase_name":"Pre-check CI remoto","status":"blocked","friction_id":"remote_ci_checks_pending"}]}"##,
        );
        let trap = format!(
            "TRAP_DETACHED_TOKEN_336 {}",
            repo.join("trap/abs").display()
        );
        write_ws_file(&ws_dir, "detached.log", trap.as_bytes());
        seed_indexed(
            repo,
            eid,
            "pull-request-review",
            ws,
            "docs/fixes/aut-335",
            "blocked",
        );
        let body = collect_ok(repo, eid);
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!raw.contains("TRAP_DETACHED_TOKEN_336"), "{raw}");
        assert_eq!(
            body["blocking_findings"],
            json!(["friction_id:remote_ci_checks_pending"])
        );
    }

    #[test]
    fn aut336_skipped_reason_not_projected() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-skipped";
        let ws = ".SddIA/workspaces/pull-request-review/aut336-skip/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        let report = json!({
            "phases": [
                {
                    "phase_name": "Pre-check CI remoto",
                    "status": "blocked",
                    "friction_id": "remote_ci_checks_pending"
                },
                {
                    "phase_name": "Triaje documental",
                    "status": "skipped",
                    "reason": "remote_ci_precheck_blocked"
                },
            ],
        });
        write_ws_file(
            &ws_dir,
            "execution_report.json",
            &serde_json::to_vec(&report).unwrap(),
        );
        seed_indexed(
            repo,
            eid,
            "pull-request-review",
            ws,
            "docs/fixes/aut-335",
            "blocked",
        );
        let body = collect_ok(repo, eid);
        let findings = body["blocking_findings"].as_array().unwrap();
        let joined = serde_json::to_string(findings).unwrap();
        assert!(!joined.contains("remote_ci_precheck_blocked"));
        assert_eq!(
            body["blocking_findings"],
            json!(["friction_id:remote_ci_checks_pending"])
        );
    }

    #[test]
    fn aut366_refine_completed_projects_verdict_oq_brief() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let ws = ".SddIA/workspaces/refine-item/aut366-completed/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        write_ws_file(
            &ws_dir,
            "verdict.json",
            br#"{"verdict":"refined","open_questions":[]}"#,
        );
        write_ws_file(
            &ws_dir,
            "brief.json",
            br#"{"item_ref":"AUT-366","item_type":"kaizen","tracker_ref":"AUT-366","labels":["x"],"updated_at":"t"}"#,
        );
        seed_indexed(repo, "aut366-completed", "refine-item", ws, "docs/features/aut-366", "completed");
        let body = collect_ok(repo, "aut366-completed");
        assert_eq!(body["verdict"], "refined");
        assert_eq!(body["open_questions"], json!([]));
        let brief = body.get("brief").expect("brief");
        assert_eq!(brief["item_ref"], "AUT-366");
        assert_eq!(brief["item_type"], "kaizen");
        assert_eq!(brief["tracker_ref"], "AUT-366");
        assert!(brief.get("labels").is_none());
        assert!(brief.get("updated_at").is_none());
    }

    #[test]
    fn aut366_refine_running_projects_open_questions() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let ws = ".SddIA/workspaces/refine-item/aut366-running/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        write_ws_file(
            &ws_dir,
            "verdict.json",
            br#"{"verdict":"needs_clarification","open_questions":["q1"]}"#,
        );
        seed_indexed(repo, "aut366-running", "refine-item", ws, "docs/features/x", "running");
        let body = collect_ok(repo, "aut366-running");
        assert_eq!(body["verdict"], "needs_clarification");
        assert_eq!(body["open_questions"], json!(["q1"]));
        assert_eq!(body["blocked_phase"], Value::Null);
        assert_eq!(body["blocking_findings"], json!([]));
    }

    #[test]
    fn aut366_refine_blocked_keeps_aut336_findings() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let ws = ".SddIA/workspaces/refine-item/aut366-blocked/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        write_ws_file(
            &ws_dir,
            "verdict.json",
            br#"{"verdict":"refined","open_questions":[]}"#,
        );
        let report = json!({
            "phases": [{
                "phase_name": "Validación DoR",
                "status": "blocked",
                "friction_id": "x",
            }],
        });
        write_ws_file(
            &ws_dir,
            "execution_report.json",
            &serde_json::to_vec(&report).unwrap(),
        );
        seed_indexed(repo, "aut366-blocked", "refine-item", ws, "docs/features/x", "blocked");
        let body = collect_ok(repo, "aut366-blocked");
        assert_eq!(body["verdict"], "refined");
        assert_eq!(body["blocked_phase"], "Validación DoR");
    }

    #[test]
    fn aut366_refine_missing_ws_sentinels() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let ws = ".SddIA/workspaces/refine-item/aut366-missing/";
        seed_indexed(repo, "aut366-missing", "refine-item", ws, "docs/features/x", "completed");
        let body = collect_ok(repo, "aut366-missing");
        assert_eq!(body["verdict"], Value::Null);
        assert_eq!(body["open_questions"], Value::Null);
        assert_eq!(body["brief"], Value::Null);
    }

    #[test]
    fn aut366_refine_invalid_verdict_sentinels() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let ws = ".SddIA/workspaces/refine-item/aut366-bad-verdict/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        write_ws_file(&ws_dir, "verdict.json", br#"{"verdict":""}"#);
        write_ws_file(
            &ws_dir,
            "brief.json",
            br#"{"item_ref":"AUT-366","item_type":"kaizen","tracker_ref":"AUT-366"}"#,
        );
        seed_indexed(
            repo,
            "aut366-bad-verdict",
            "refine-item",
            ws,
            "docs/features/x",
            "completed",
        );
        let body = collect_ok(repo, "aut366-bad-verdict");
        assert_eq!(body["verdict"], Value::Null);
        assert_eq!(body["open_questions"], Value::Null);
        assert_eq!(body["brief"], Value::Null);
    }

    #[test]
    fn aut366_non_refine_unchanged() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let ws = ".SddIA/workspaces/feature/aut366-feature/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        write_ws_file(
            &ws_dir,
            "verdict.json",
            br#"{"verdict":"refined","open_questions":["q"]}"#,
        );
        seed_indexed(repo, "aut366-feature", "feature", ws, "docs/features/x", "completed");
        let body = collect_ok(repo, "aut366-feature");
        assert_eq!(body["verdict"], Value::Null);
        assert_eq!(body["open_questions"], Value::Null);
        assert_eq!(body["brief"], Value::Null);
    }

    #[test]
    fn aut366_refine_da2_sanitizes_projection() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let ws = ".SddIA/workspaces/refine-item/aut366-da2/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        let abs = repo.join("secret-abs").to_string_lossy().to_string();
        write_ws_file(
            &ws_dir,
            "verdict.json",
            &format!(r#"{{"verdict":"refined","open_questions":["{abs}"]}}"#).into_bytes(),
        );
        write_ws_file(
            &ws_dir,
            "brief.json",
            &format!(r#"{{"item_ref":"{abs}","item_type":"kaizen","tracker_ref":"AUT-366"}}"#)
                .into_bytes(),
        );
        seed_indexed(repo, "aut366-da2", "refine-item", ws, "docs/features/x", "completed");
        let body = collect_ok(repo, "aut366-da2");
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut336_path_escape_sentinels() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut336-escape";
        seed_indexed(
            repo,
            eid,
            "feature",
            ".SddIA/workspaces/feature/../../etc",
            "docs/features/x",
            "blocked",
        );
        let body = collect_ok(repo, eid);
        assert_eq!(body["success"], true);
        assert_eq!(body["verdict"], Value::Null);
        assert_eq!(body["blocked_phase"], Value::Null);
        assert_eq!(body["blocking_findings"], json!([]));
    }

    fn seed_indexed_pid(
        repo: &Path,
        eid: &str,
        process_name: &str,
        ws: &str,
        persist_ref: &str,
        status: &str,
        pid: u32,
    ) {
        assert_name_budget(eid);
        let entry = active_execution_entry_extended(
            process_name,
            ws,
            Some(persist_ref),
            status,
            &[],
            Some(pid),
            Some(pid),
            true,
            None,
        );
        upsert_active_execution(repo, eid, entry).unwrap();
    }

    #[test]
    fn aut345_execution_status_death_reason_when_running_dead() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aut345-dead-run";
        let ws = ".SddIA/workspaces/bug-fix/aut345-dead/";
        let ws_dir = repo.join(ws);
        fs::create_dir_all(&ws_dir).unwrap();
        let abs = repo.join("secret/host-path").to_string_lossy().to_string();
        write_ws_file(
            &ws_dir,
            "execution_report.json",
            &serde_json::to_vec(&json!({"error": abs, "phases": []})).unwrap(),
        );
        let trap = format!("TRAP_DETACHED_TOKEN_345 {}", repo.join("trap/abs").display());
        write_ws_file(&ws_dir, "detached.log", trap.as_bytes());
        seed_indexed(repo, eid, "bug-fix", ws, "docs/fixes/aut-345", "running");
        let body = collect_ok(repo, eid);
        assert_eq!(body["lifecycle"]["process_alive"], false);
        let reason = body["death_reason"].as_str().expect("death_reason");
        assert!(!reason.is_empty());
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!json_has_absolute_host_paths(&raw), "{raw}");
        assert!(!raw.contains(&abs), "{raw}");
        assert!(!raw.contains("TRAP_DETACHED_TOKEN_345"), "{raw}");
        assert_eq!(body["verdict"], Value::Null);
        assert_eq!(body["blocked_phase"], Value::Null);
        assert_eq!(body["blocking_findings"], json!([]));
        let src = include_str!("execution_status.rs");
        assert!(!src.contains("detached.log") || src.contains("aut336_detached_log_ignored"));
        // product path must not read detached.log
        let prod = src.split("#[cfg(test)]").next().unwrap();
        assert!(!prod.contains("detached.log"));
    }

    #[test]
    fn aut345_execution_status_death_reason_null_when_alive_or_terminal() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let ws_done = ".SddIA/workspaces/feature/aut345-done/";
        fs::create_dir_all(repo.join(ws_done)).unwrap();
        seed_indexed(
            repo,
            "aut345-completed",
            "feature",
            ws_done,
            "docs/features/x",
            "completed",
        );
        let done = collect_ok(repo, "aut345-completed");
        assert_eq!(done["death_reason"], Value::Null);

        let ws_run = ".SddIA/workspaces/feature/aut345-alive/";
        fs::create_dir_all(repo.join(ws_run)).unwrap();
        let pid = std::process::id();
        seed_indexed_pid(
            repo,
            "aut345-alive",
            "feature",
            ws_run,
            "docs/features/x",
            "running",
            pid,
        );
        let alive = collect_ok(repo, "aut345-alive");
        if alive["lifecycle"]["process_alive"] == true {
            assert_eq!(alive["death_reason"], Value::Null);
        }
        assert!(alive.get("death_reason").is_some());
        assert_eq!(alive["verdict"], Value::Null);
        assert_eq!(alive["blocking_findings"], json!([]));
    }
}
