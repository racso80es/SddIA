//! Subcomando RO `telemetry-execution` — consulta puntual de ledger por `execution_id` (AUT-360).

use crate::repo_baseline_status::json_has_absolute_host_paths;
use crate::runtime_concurrency_status::sanitize_value;
use execute_process::engine::execution_registry::validate_execution_id;
use sddia_io::{LlmUsageDto, ProcessExecutionTelemetryDto};
use sddia_telemetry_rollup::adapters::ledger_fs::telemetry_root_from_cumulo;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

const SCHEMA_ID: &str = "sddia.qa.telemetry-execution.output/1.0.0";

fn validate_calendar_date(date: &str) -> Result<(), String> {
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return Err(format!("fecha inválida (esperado YYYY-MM-DD): {date}"));
    }
    let (y, m, d) = (parts[0], parts[1], parts[2]);
    if y.len() != 4 || !y.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("año inválido: {date}"));
    }
    if m.len() != 2 || d.len() != 2 {
        return Err(format!("mes/día inválido: {date}"));
    }
    let ym = m.parse::<u32>().map_err(|_| format!("mes inválido: {date}"))?;
    let dd = d.parse::<u32>().map_err(|_| format!("día inválido: {date}"))?;
    if !(1..=12).contains(&ym) || !(1..=31).contains(&dd) {
        return Err(format!("fecha fuera de rango: {date}"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TelemetryExecutionError {
    InvalidInput(String),
    NotFound,
    Ambiguous(usize),
    LedgerRead(String),
    Da2Violation,
}

fn executions_root(repo: &Path) -> Result<PathBuf, TelemetryExecutionError> {
    telemetry_root_from_cumulo(repo)
        .map(|r| r.join("executions"))
        .ok_or_else(|| {
            TelemetryExecutionError::InvalidInput(
                "paths.telemetryRoot ausente en cumulo.paths.json".into(),
            )
        })
}

fn is_ledger_json(path: &Path) -> bool {
    path.extension().and_then(|x| x.to_str()) == Some("json")
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| !n.starts_with('.'))
            .unwrap_or(false)
}

fn ledger_execution_id(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    v.get("execution_id")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn sorted_day_dirs(executions_root: &Path) -> Vec<PathBuf> {
    let Ok(rd) = fs::read_dir(executions_root) else {
        return Vec::new();
    };
    let mut days: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    days.sort_by(|a, b| {
        let an = a.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let bn = b.file_name().and_then(|n| n.to_str()).unwrap_or("");
        an.cmp(bn)
    });
    days
}

fn matches_in_day(day_dir: &Path, execution_id: &str) -> Vec<PathBuf> {
    let Ok(rd) = fs::read_dir(day_dir) else {
        return Vec::new();
    };
    let mut hits = Vec::new();
    for ent in rd.flatten() {
        let path = ent.path();
        if !path.is_file() || !is_ledger_json(&path) {
            continue;
        }
        if ledger_execution_id(&path).as_deref() == Some(execution_id) {
            hits.push(path);
        }
    }
    hits.sort();
    hits
}

fn resolve_ledger_paths(
    executions_root: &Path,
    execution_id: &str,
    date: Option<&str>,
) -> Result<PathBuf, TelemetryExecutionError> {
    let hits: Vec<PathBuf> = if let Some(d) = date {
        let day_dir = executions_root.join(d);
        if !day_dir.is_dir() {
            return Err(TelemetryExecutionError::NotFound);
        }
        matches_in_day(&day_dir, execution_id)
    } else {
        let mut all = Vec::new();
        for day in sorted_day_dirs(executions_root) {
            all.extend(matches_in_day(&day, execution_id));
        }
        all.sort();
        all
    };

    match hits.len() {
        0 => Err(TelemetryExecutionError::NotFound),
        1 => Ok(hits[0].clone()),
        n => Err(TelemetryExecutionError::Ambiguous(n)),
    }
}

fn load_ledger_dto(path: &Path) -> Result<ProcessExecutionTelemetryDto, TelemetryExecutionError> {
    let text = fs::read_to_string(path).map_err(|e| {
        TelemetryExecutionError::LedgerRead(format!("lectura ledger: {e}"))
    })?;
    serde_json::from_str(&text).map_err(|e| {
        TelemetryExecutionError::LedgerRead(format!("parse ledger: {e}"))
    })
}

fn llm_usage_value(usage: &LlmUsageDto) -> Value {
    serde_json::to_value(usage).unwrap_or(json!({}))
}

fn status_wire(dto: &ProcessExecutionTelemetryDto) -> String {
    serde_json::to_value(&dto.status)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| "unknown".into())
}

pub(crate) fn success_payload(repo: &Path, dto: &ProcessExecutionTelemetryDto) -> Result<Value, TelemetryExecutionError> {
    let body = json!({
        "schema_version": "1.0.0",
        "success": true,
        "execution_id": dto.execution_id,
        "event_id": dto.event_id,
        "correlation_id": dto.correlation_id,
        "process_name": dto.process_name,
        "tracker_ref": dto.tracker_ref,
        "status": status_wire(dto),
        "exit_code": dto.exit_code,
        "started_at_utc": dto.started_at_utc,
        "finished_at_utc": dto.finished_at_utc,
        "duration_ms": dto.duration_ms,
        "friction_codes": dto.friction_codes,
        "phases": dto.phases,
        "llm_usage": llm_usage_value(&dto.llm_usage),
        "output_schema": { "$id": SCHEMA_ID },
    });
    let sanitized = sanitize_value(repo, body);
    let raw = serde_json::to_string(&sanitized).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        return Err(TelemetryExecutionError::Da2Violation);
    }
    Ok(sanitized)
}

pub(crate) fn collect_telemetry_execution(
    repo: &Path,
    execution_id: &str,
    date: Option<&str>,
) -> Result<Value, TelemetryExecutionError> {
    let eid = execution_id.trim();
    if eid.is_empty() || validate_execution_id(eid).is_err() {
        return Err(TelemetryExecutionError::InvalidInput(
            "execution_id invalido".into(),
        ));
    }
    if let Some(d) = date {
        validate_calendar_date(d).map_err(|msg| TelemetryExecutionError::InvalidInput(msg))?;
    }
    let root = executions_root(repo)?;
    let path = resolve_ledger_paths(&root, eid, date)?;
    let dto = load_ledger_dto(&path)?;
    if dto.execution_id.trim() != eid {
        return Err(TelemetryExecutionError::LedgerRead(
            "execution_id del ledger no coincide".into(),
        ));
    }
    success_payload(repo, &dto)
}

fn emit_error(execution_id: Option<&str>, code: &str, message: &str) -> ! {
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
        eprintln!("DA2_HOST_PATH_VIOLATION en telemetry-execution");
        process::exit(1);
    }
    println!("{raw}");
    process::exit(1);
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(|s| s.as_str())
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    if !has_flag(args, "--json") {
        eprintln!(
            "telemetry-execution requiere --json\n  \
             telemetry-execution --json --execution-id <ID> [--date YYYY-MM-DD]"
        );
        return 1;
    }
    let eid_raw = match flag_value(args, "--execution-id") {
        Some(v) => v,
        None => {
            emit_error(None, "INVALID_INPUT", "falta --execution-id");
        }
    };
    let date = flag_value(args, "--date");
    match collect_telemetry_execution(repo, eid_raw, date) {
        Ok(body) => {
            println!("{}", serde_json::to_string(&body).unwrap_or_default());
            0
        }
        Err(TelemetryExecutionError::InvalidInput(msg)) => {
            emit_error(Some(eid_raw.trim()), "INVALID_INPUT", &msg);
        }
        Err(TelemetryExecutionError::NotFound) => {
            emit_error(
                Some(eid_raw.trim()),
                "NOT_FOUND",
                "execution_id no encontrado en ledger",
            );
        }
        Err(TelemetryExecutionError::Ambiguous(n)) => {
            emit_error(
                Some(eid_raw.trim()),
                "AMBIGUOUS",
                &format!("resolucion no unívoca: {n} coincidencias"),
            );
        }
        Err(TelemetryExecutionError::LedgerRead(msg)) => {
            emit_error(Some(eid_raw.trim()), "LEDGER_READ", &msg);
        }
        Err(TelemetryExecutionError::Da2Violation) => {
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
    use sddia_io::{
        FrictionCodeDto, FrictionCodeEntryDto, LlmUsageSourceDto, PhaseTelemetryDto,
        ProcessExecutionStatusDto,
    };
    use std::fs;

    const FILENAME_BUDGET: usize = 128;

    fn seed_cumulo(repo: &Path) {
        fs::create_dir_all(repo.join("SddIA/core")).expect("core dir");
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry/"}}"#,
        )
        .expect("cumulo");
    }

    fn write_dto(path: &Path, dto: &ProcessExecutionTelemetryDto) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("basename");
        assert!(name.len() <= FILENAME_BUDGET, "{name} excede {FILENAME_BUDGET} B");
        let body = serde_json::to_vec_pretty(dto).expect("serialize");
        fs::write(path, body).expect("write");
    }

    fn sample_dto(execution_id: &str, process_name: &str) -> ProcessExecutionTelemetryDto {
        ProcessExecutionTelemetryDto {
            event_id: "evt-1".into(),
            execution_id: execution_id.into(),
            correlation_id: Some("corr-1".into()),
            tracker_ref: Some("AUT-360".into()),
            process_name: process_name.into(),
            started_at_utc: "2026-12-04T08:00:00Z".into(),
            finished_at_utc: "2026-12-04T08:01:00Z".into(),
            duration_ms: 60_000,
            exit_code: 0,
            status: ProcessExecutionStatusDto::Completed,
            phases: vec![PhaseTelemetryDto {
                phase_name: "execution".into(),
                status: ProcessExecutionStatusDto::Completed,
                started_at_utc: None,
                finished_at_utc: None,
                duration_ms: Some(1),
                reason: None,
                friction_code: None,
            }],
            friction_codes: vec![FrictionCodeEntryDto {
                code: FrictionCodeDto::Unclassified,
                raw_code: "noise".into(),
            }],
            llm_usage: LlmUsageDto {
                source: LlmUsageSourceDto::ProviderReported,
                input_tokens: Some(3),
                output_tokens: Some(1),
                total_tokens: Some(4),
                cached_tokens: None,
                cost_usd: None,
                model: Some("composer-2.5".into()),
                provider: Some("cursor".into()),
                by_phase: Vec::new(),
            },
        }
    }

    fn historical_minimal_ledger(path: &Path, execution_id: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        let body = format!(
            r#"{{
  "event_id": "e-hist",
  "execution_id": "{execution_id}",
  "correlation_id": null,
  "tracker_ref": null,
  "process_name": "feature",
  "started_at_utc": "2026-01-01T00:00:00Z",
  "finished_at_utc": "2026-01-01T00:00:01Z",
  "duration_ms": 1000,
  "exit_code": 0,
  "status": "completed",
  "phases": [],
  "friction_codes": [],
  "llm_usage": {{ "source": "unavailable" }}
}}"#
        );
        fs::write(path, body).expect("write");
    }

    #[test]
    fn aut360_resolve_with_date_found() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        seed_cumulo(repo);
        let eid = "a1b2c3d4-e5f6-7890-abcd-ef1234567890";
        let path = repo
            .join(".SddIA/telemetry/executions/2026-12-04")
            .join(format!("{eid}.json"));
        write_dto(&path, &sample_dto(eid, "feature"));
        let out =
            collect_telemetry_execution(repo, eid, Some("2026-12-04")).expect("ok");
        assert_eq!(out["success"], true);
        assert_eq!(out["execution_id"], eid);
        assert_eq!(out["llm_usage"]["provider"], "cursor");
        assert_eq!(out["llm_usage"]["model"], "composer-2.5");
        let raw = serde_json::to_string(&out).expect("json");
        assert!(!json_has_absolute_host_paths(&raw));
        assert!(!raw.contains("secret-token"));
    }

    #[test]
    fn aut360_resolve_without_date_scans_days() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        seed_cumulo(repo);
        let eid = "b2c3d4e5-f6a7-8901-bcde-f12345678901";
        let path = repo
            .join(".SddIA/telemetry/executions/2026-12-10")
            .join(format!("{eid}.json"));
        write_dto(&path, &sample_dto(eid, "bug-fix"));
        let out = collect_telemetry_execution(repo, eid, None).expect("ok");
        assert_eq!(out["process_name"], "bug-fix");
    }

    #[test]
    fn aut360_not_found_and_invalid_inputs() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        seed_cumulo(repo);
        let eid = "c3d4e5f6-a7b8-9012-cdef-123456789012";
        assert!(matches!(
            collect_telemetry_execution(repo, eid, Some("2026-12-04")),
            Err(TelemetryExecutionError::NotFound)
        ));
        assert!(matches!(
            collect_telemetry_execution(repo, "bad/id", None),
            Err(TelemetryExecutionError::InvalidInput(_))
        ));
        assert!(matches!(
            collect_telemetry_execution(repo, eid, Some("not-a-date")),
            Err(TelemetryExecutionError::InvalidInput(_))
        ));
    }

    #[test]
    fn aut360_ambiguous_same_day_collision() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        seed_cumulo(repo);
        let eid = "d4e5f6a7-b8c9-0123-def0-234567890123";
        let day = repo.join(".SddIA/telemetry/executions/2026-12-04");
        write_dto(&day.join(format!("{eid}.json")), &sample_dto(eid, "bug-fix"));
        write_dto(
            &day.join(format!("{eid}-feature.json")),
            &sample_dto(eid, "feature"),
        );
        assert!(matches!(
            collect_telemetry_execution(repo, eid, Some("2026-12-04")),
            Err(TelemetryExecutionError::Ambiguous(2))
        ));
    }

    #[test]
    fn aut360_historical_llm_usage_without_provider_model() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        seed_cumulo(repo);
        let eid = "e5f6a7b8-c9d0-1234-ef01-345678901234";
        let path = repo
            .join(".SddIA/telemetry/executions/2026-12-04")
            .join(format!("{eid}.json"));
        historical_minimal_ledger(&path, eid);
        let out =
            collect_telemetry_execution(repo, eid, Some("2026-12-04")).expect("historical");
        assert_eq!(out["llm_usage"]["source"], "unavailable");
        assert!(out["llm_usage"].get("provider").is_none());
        assert!(out["llm_usage"].get("model").is_none());
    }

    #[test]
    fn aut360_absolute_host_path_sanitized_da2() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        seed_cumulo(repo);
        let eid = "f6a7b8c9-d0e1-2345-f012-456789012345";
        let mut dto = sample_dto(eid, "feature");
        dto.tracker_ref = Some(format!("{}leak/marker", repo.display()));
        let path = repo
            .join(".SddIA/telemetry/executions/2026-12-04")
            .join(format!("{eid}.json"));
        write_dto(&path, &dto);
        let out = collect_telemetry_execution(repo, eid, Some("2026-12-04")).expect("ok");
        let raw = serde_json::to_string(&out).expect("json");
        assert!(!json_has_absolute_host_paths(&raw));
        assert!(!raw.contains(&repo.display().to_string()));
    }

    #[test]
    fn aut360_ecryptfs_filename_budget() {
        let eid = "a1b2c3d4-e5f6-7890-abcd-ef1234567890";
        let name = format!("{eid}.json");
        assert!(name.len() <= FILENAME_BUDGET);
        let suffix = format!("{eid}-delivery-close-cycle.json");
        assert!(suffix.len() <= FILENAME_BUDGET);
    }
}