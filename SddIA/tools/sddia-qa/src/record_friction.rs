//! Canal 1: `sddia-qa record-friction`.

use crate::repo_baseline_status::json_has_absolute_host_paths;
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sddia_io::{FrictionCodeDto, FrictionOrigin, FrictionSeverity};
use sddia_telemetry_rollup::{
    AnomalyStoreError, AnomalyStorePort, FsAnomalyStore, RecordAnomalyObservation,
};
use std::path::Path;

const SCHEMA_VERSION: &str = "1.0.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordFrictionRequestDto {
    pub code: FrictionCodeDto,
    #[serde(default)]
    pub raw_code: Option<String>,
    pub severity: FrictionSeverity,
    pub origin: FrictionOrigin,
    pub context: String,
    #[serde(default)]
    pub duration_ms_impacted: i64,
    #[serde(default)]
    pub execution_id: Option<String>,
    #[serde(default)]
    pub tracker_ref: Option<String>,
    #[serde(default)]
    pub observed_at_utc: Option<String>,
}

pub fn output_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "sddia.qa.record-friction.output/1.0.0",
        "title": "record-friction output",
        "type": "object",
        "required": [
            "schema_version",
            "success",
            "fingerprint",
            "status",
            "occurrences",
            "output_schema"
        ],
        "properties": {
            "schema_version": {"type": "string", "const": "1.0.0"},
            "success": {"type": "boolean"},
            "fingerprint": {"type": "string"},
            "code": {"type": "string"},
            "severity": {"type": "string", "enum": ["friction", "fracture"]},
            "origin": {"type": "string", "enum": ["boundary_backend", "agent"]},
            "status": {"type": "string"},
            "occurrences": {"type": "integer", "minimum": 0},
            "duration_ms_impacted": {"type": "integer", "minimum": 0},
            "pareto_score": {"type": "number"},
            "created": {"type": "boolean"},
            "record_rel": {"type": "string"},
            "error_code": {
                "type": "string",
                "enum": [
                    "INVALID_INPUT",
                    "ORIGIN_NOT_ALLOWED",
                    "DA2_HOST_PATH_VIOLATION",
                    "STORE_ERROR",
                    "TTY_STDIN_REJECTED"
                ]
            },
            "message": {"type": "string"},
            "output_schema": {"type": "object"}
        }
    })
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    let (code, body) = evaluate_parsed(
        repo,
        args,
        sddia_io::read_capsule_json_from_args(args, false),
    );
    println!("{}", guarded_json(&body));
    code
}

pub fn execute_with_json(repo: &Path, input: &Value) -> (i32, Value) {
    let dto: RecordFrictionRequestDto = match serde_json::from_value(input.clone()) {
        Ok(dto) => dto,
        Err(err) => {
            return fail(
                "INVALID_INPUT",
                &format!("JSON de entrada rechazado: {}", redact(&err.to_string())),
            );
        }
    };
    if !matches!(
        dto.origin,
        FrictionOrigin::BoundaryBackend | FrictionOrigin::Agent
    ) {
        return fail(
            "ORIGIN_NOT_ALLOWED",
            "origin admite solo boundary_backend o agent",
        );
    }
    let context = dto.context.trim();
    if context.is_empty() {
        return fail("INVALID_INPUT", "context vacio");
    }
    if context.len() > 512 {
        return fail("INVALID_INPUT", "context supera 512 bytes");
    }
    if dto.duration_ms_impacted < 0 {
        return fail("INVALID_INPUT", "duration_ms_impacted debe ser >= 0");
    }
    if field_has_host_path(context)
        || opt_has_host_path(dto.raw_code.as_deref())
        || opt_has_host_path(dto.execution_id.as_deref())
        || opt_has_host_path(dto.tracker_ref.as_deref())
    {
        return fail(
            "DA2_HOST_PATH_VIOLATION",
            "DA-2: ruta absoluta de host en la entrada",
        );
    }
    if dto.code == FrictionCodeDto::Unclassified
        && dto
            .raw_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_none()
    {
        return fail("INVALID_INPUT", "raw_code obligatorio para UNCLASSIFIED");
    }
    let observed_at_utc = match dto.observed_at_utc.as_deref() {
        None => Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
        Some(raw) => match parse_utc(raw) {
            Some(value) => value,
            None => return fail("INVALID_INPUT", "observed_at_utc no es ISO-8601 UTC"),
        },
    };
    let optional = |value: &Option<String>| -> Result<Option<String>, (i32, Value)> {
        match value {
            None => Ok(None),
            Some(raw) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    Err(fail("INVALID_INPUT", "identificador vacio"))
                } else {
                    Ok(Some(trimmed.to_string()))
                }
            }
        }
    };
    let execution_id = match optional(&dto.execution_id) {
        Ok(v) => v,
        Err(err) => return err,
    };
    let tracker_ref = match optional(&dto.tracker_ref) {
        Ok(v) => v,
        Err(err) => return err,
    };
    let raw_code = match dto.raw_code.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => Some(raw.to_string()),
        None => None,
    };
    let store = match FsAnomalyStore::from_repo_cumulo(repo) {
        Ok(store) => store,
        Err(err) => return map_store_error(&err),
    };
    let obs = RecordAnomalyObservation {
        code: dto.code,
        raw_code,
        severity: dto.severity,
        origin: dto.origin,
        context: context.to_string(),
        duration_ms_impacted: dto.duration_ms_impacted,
        execution_id,
        tracker_ref,
        observed_at_utc,
    };
    match store.record_observation(&obs) {
        Ok(saved) => {
            let record_rel = store.record_rel(&saved.file_name);
            seal(json!({
                "schema_version": SCHEMA_VERSION,
                "success": true,
                "fingerprint": saved.record.fingerprint,
                "code": saved.record.code,
                "severity": saved.record.severity,
                "origin": saved.record.origin,
                "status": saved.record.status,
                "occurrences": saved.record.occurrences,
                "duration_ms_impacted": saved.record.duration_ms_impacted,
                "pareto_score": saved.record.pareto_score,
                "created": saved.created,
                "record_rel": record_rel,
            }))
        }
        Err(err) => map_store_error(&err),
    }
}

pub fn evaluate_parsed(
    repo: &Path,
    args: &[String],
    parsed: Result<Value, String>,
) -> (i32, Value) {
    match parsed {
        Err(err) if err.contains("TTY") => fail(
            "TTY_STDIN_REJECTED",
            "stdin es TTY; use --request-file o pipe",
        ),
        Err(err) => fail(
            "INVALID_INPUT",
            &format!("entrada rechazada: {}", redact(&err)),
        ),
        Ok(_) if !args.iter().any(|arg| arg == "--json") => {
            fail("INVALID_INPUT", "falta --json")
        }
        Ok(value) => execute_with_json(repo, &value),
    }
}

fn map_store_error(err: &AnomalyStoreError) -> (i32, Value) {
    let raw = err.to_string();
    if raw.contains("DA-2") {
        return fail(
            "DA2_HOST_PATH_VIOLATION",
            "DA-2: ruta absoluta detectada en AnomalyRecord",
        );
    }
    let code = match err {
        AnomalyStoreError::Validation(_) => "INVALID_INPUT",
        AnomalyStoreError::Config(_) | AnomalyStoreError::Io(_) | AnomalyStoreError::CorruptRecord(_) => {
            "STORE_ERROR"
        }
    };
    fail(code, &redact(&raw))
}

fn fail(error_code: &str, message: &str) -> (i32, Value) {
    seal(json!({
        "schema_version": SCHEMA_VERSION,
        "success": false,
        "error_code": error_code,
        "message": redact(message),
    }))
}

fn seal(mut body: Value) -> (i32, Value) {
    if let Some(obj) = body.as_object_mut() {
        obj.insert("output_schema".into(), output_schema());
    }
    let raw = serde_json::to_string(&body).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        let mut safe = json!({
            "schema_version": SCHEMA_VERSION,
            "success": false,
            "error_code": "DA2_HOST_PATH_VIOLATION",
            "message": "DA-2: ruta absoluta de host en la salida",
        });
        safe["output_schema"] = output_schema();
        return (1, safe);
    }
    let code = if body.get("success").and_then(|v| v.as_bool()) == Some(true) {
        0
    } else {
        1
    };
    (code, body)
}

fn guarded_json(body: &Value) -> String {
    let raw = serde_json::to_string(body).unwrap_or_else(|_| {
        "{\"schema_version\":\"1.0.0\",\"success\":false,\"error_code\":\"STORE_ERROR\",\"message\":\"serialize\"}"
            .to_string()
    });
    if json_has_absolute_host_paths(&raw) {
        "{\"schema_version\":\"1.0.0\",\"success\":false,\"error_code\":\"DA2_HOST_PATH_VIOLATION\",\"message\":\"DA-2: ruta absoluta de host en la salida\"}"
            .to_string()
    } else {
        raw
    }
}

fn parse_utc(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed = DateTime::parse_from_rfc3339(trimmed).ok()?;
    if parsed.offset().local_minus_utc() != 0 {
        return None;
    }
    Some(trimmed.to_string())
}

fn token_is_absolute(token: &str) -> bool {
    let t = token.trim_matches(|c: char| {
        matches!(c, '"' | '\'' | '`' | ',' | ';' | '(' | ')' | '[' | ']' | ':' )
    });
    if t.starts_with('/') || t.starts_with("~/") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && (b[2] == b'\\' || b[2] == b'/')
}

fn field_has_host_path(raw: &str) -> bool {
    token_is_absolute(raw.trim()) || raw.split_whitespace().any(token_is_absolute)
}

fn opt_has_host_path(raw: Option<&str>) -> bool {
    raw.map(field_has_host_path).unwrap_or(false)
}

fn redact(message: &str) -> String {
    let mut out = String::new();
    for token in message.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        if token_is_absolute(token) || json_has_absolute_host_paths(&format!("\"{token}\"")) {
            out.push_str("PATH");
        } else {
            out.push_str(token);
        }
    }
    if out.is_empty() {
        "entrada rechazada".into()
    } else {
        out
    }
}

#[cfg(test)]
mod aut262_tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use tempfile::TempDir;

    fn write_cumulo(repo: &Path) {
        let dir = repo.join("SddIA/core");
        fs::create_dir_all(&dir).unwrap();
        let body = json!({
            "paths": {
                "telemetryRoot": ".SddIA/telemetry/",
                "telemetryAnomaliesRel": "anomalies/"
            }
        });
        fs::write(
            dir.join("cumulo.paths.json"),
            serde_json::to_string_pretty(&body).unwrap(),
        )
        .unwrap();
    }

    fn payload(origin: &str) -> Value {
        json!({
            "code": "CONTRABANDO_SUSTRATO",
            "raw_code": "CONTRABANDO_SUSTRATO",
            "severity": "friction",
            "origin": origin,
            "context": "canal-1",
            "duration_ms_impacted": 10,
            "execution_id": "exec-1",
            "tracker_ref": "AUT-262",
            "observed_at_utc": "2026-12-16T12:00:00Z"
        })
    }

    fn args_json() -> Vec<String> {
        vec!["record-friction".into(), "--json".into()]
    }

    #[test]
    fn aut262_record_friction_request_file_persists_and_accumulates_to_occurrences_2() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path());
        let req = tmp.path().join("req.json");
        fs::write(&req, serde_json::to_string(&payload("agent")).unwrap()).unwrap();
        let args = vec![
            "record-friction".into(),
            "--request-file".into(),
            req.to_string_lossy().into_owned(),
            "--json".into(),
        ];
        let first = evaluate_parsed(
            tmp.path(),
            &args,
            sddia_io::resolve_capsule_json_with(&args, None, false, true, false, || {
                panic!("request-file no lee stdin");
            }),
        );
        assert_eq!(first.0, 0, "{:?}", first.1);
        assert_eq!(first.1["occurrences"], 1);
        assert_eq!(first.1["created"], true);
        let second = evaluate_parsed(
            tmp.path(),
            &args,
            sddia_io::resolve_capsule_json_with(&args, None, false, true, false, || {
                panic!("request-file no lee stdin");
            }),
        );
        assert_eq!(second.0, 0, "{:?}", second.1);
        assert_eq!(second.1["occurrences"], 2);
        assert_eq!(second.1["created"], false);
        assert_eq!(second.1["pareto_score"], 40.0);
        let rel_out = second.1["record_rel"].as_str().unwrap();
        assert!(rel_out.starts_with(".SddIA/telemetry/anomalies/"));
        assert!(!rel_out.starts_with('/'));
    }

    #[test]
    fn aut262_record_friction_non_tty_stdin_and_fail_closed_on_tty_or_malformed_json() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path());
        let args = args_json();
        let body = serde_json::to_string(&payload("boundary_backend")).unwrap();
        let ok = evaluate_parsed(
            tmp.path(),
            &args,
            sddia_io::resolve_capsule_json_with(&args, None, false, false, false, || Ok(body)),
        );
        assert_eq!(ok.0, 0, "{:?}", ok.1);
        assert_eq!(ok.1["origin"], "boundary_backend");
        let tty = evaluate_parsed(
            tmp.path(),
            &args,
            sddia_io::resolve_capsule_json_with(&args, None, false, true, false, || {
                panic!("tty no lee stdin");
            }),
        );
        assert_eq!(tty.0, 1);
        assert_eq!(tty.1["error_code"], "TTY_STDIN_REJECTED");
        let bad = evaluate_parsed(
            tmp.path(),
            &args,
            sddia_io::resolve_capsule_json_with(&args, None, false, false, false, || {
                Ok("{".into())
            }),
        );
        assert_eq!(bad.0, 1);
        assert_eq!(bad.1["error_code"], "INVALID_INPUT");
        let mut unknown = payload("agent");
        unknown["extra"] = json!(true);
        let denied = execute_with_json(tmp.path(), &unknown);
        assert_eq!(denied.0, 1);
        assert_eq!(denied.1["error_code"], "INVALID_INPUT");
    }

    #[test]
    fn aut262_record_friction_rejects_engine_and_gate_origins_fail_closed() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path());
        for origin in ["engine", "gate"] {
            let (code, body) = execute_with_json(tmp.path(), &payload(origin));
            assert_eq!(code, 1, "{origin}");
            assert_eq!(body["error_code"], "ORIGIN_NOT_ALLOWED");
            assert_eq!(body["success"], false);
        }
        let dir = tmp.path().join(".SddIA/telemetry/anomalies");
        assert!(!dir.exists());
    }

    #[test]
    fn aut262_record_friction_stdout_pure_json_with_output_schema_and_zero_da2_leaks() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path());
        let (code, body) = execute_with_json(tmp.path(), &payload("agent"));
        assert_eq!(code, 0);
        let raw = serde_json::to_string(&body).unwrap();
        let parsed: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed["schema_version"], "1.0.0");
        assert_eq!(parsed["success"], true);
        assert_eq!(
            parsed["output_schema"]["$id"],
            "sddia.qa.record-friction.output/1.0.0"
        );
        let required = parsed["output_schema"]["required"].as_array().unwrap();
        assert!(required.iter().any(|v| v == "fingerprint"));
        assert!(required.iter().any(|v| v == "output_schema"));
        assert!(!json_has_absolute_host_paths(&raw), "{raw}");
        let rel = parsed["record_rel"].as_str().unwrap();
        let disk = fs::read_to_string(tmp.path().join(rel)).unwrap();
        assert!(!json_has_absolute_host_paths(&disk), "{disk}");
        let guarded = guarded_json(&body);
        assert!(guarded.starts_with('{'));
        assert!(!json_has_absolute_host_paths(&guarded));
    }
}
