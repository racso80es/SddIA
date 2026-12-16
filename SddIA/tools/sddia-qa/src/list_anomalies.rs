//! Canal 1: `sddia-qa list-anomalies` (AUT-265).

use crate::repo_baseline_status::json_has_absolute_host_paths;
use serde_json::{json, Value};
use sddia_io::AnomalyStatus;
use sddia_telemetry_rollup::{anomalies_rel_path_from_cumulo, AnomalyStorePort, FsAnomalyStore, ListedAnomaly};
use std::cmp::Ordering;
use std::path::Path;

const SCHEMA_VERSION: &str = "1.0.0";

struct ListFlags {
    state: Option<AnomalyStatus>,
    fingerprint: Option<String>,
    sort_pareto: bool,
}

pub fn output_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "sddia.qa.list-anomalies.output/1.0.0",
        "title": "list-anomalies output",
        "type": "object",
        "additionalProperties": false,
        "required": ["schema_version", "success", "filter", "count", "anomalies", "output_schema"],
        "properties": {
            "schema_version": {"type": "string", "const": "1.0.0"},
            "success": {"type": "boolean"},
            "filter": {"type": "object"},
            "count": {"type": "integer", "minimum": 0},
            "anomalies": {"type": "array"},
            "error_code": {
                "type": "string",
                "enum": ["INVALID_INPUT", "NOT_FOUND", "DA2_HOST_PATH_VIOLATION", "STORE_ERROR"]
            },
            "message": {"type": "string"},
            "output_schema": {"type": "object"}
        }
    })
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    let (code, body) = execute(repo, args);
    println!("{}", canal1_stdout(&body));
    code
}

pub fn execute(repo: &Path, args: &[String]) -> (i32, Value) {
    let flags = match parse_flags(args) {
        Ok(flags) => flags,
        Err(message) => return fail("INVALID_INPUT", message),
    };
    let store = match FsAnomalyStore::from_repo_cumulo(repo) {
        Ok(store) => store,
        Err(_) => return fail("STORE_ERROR", "almacen de anomalias no disponible"),
    };
    let rel = anomalies_rel_path_from_cumulo(repo).unwrap_or_default();
    let mut rows = match store.list_anomalies() {
        Ok(rows) => rows,
        Err(_) => return fail("STORE_ERROR", "lectura de anomalias rechazada"),
    };
    if let Some(state) = flags.state {
        rows.retain(|row| row.record.status == state);
    }
    if let Some(fp) = flags.fingerprint.as_deref() {
        rows.retain(|row| row.record.fingerprint == fp);
        if rows.is_empty() {
            return fail("NOT_FOUND", "fingerprint ausente");
        }
    }
    if flags.sort_pareto {
        rows.sort_by(pareto_order);
    }
    let anomalies: Vec<Value> = rows.iter().map(|row| anomaly_view(&rel, row)).collect();
    let body = json!({
        "schema_version": SCHEMA_VERSION,
        "success": true,
        "filter": {
            "state": flags.state.map(|s| enum_token(&s)),
            "fingerprint": flags.fingerprint,
            "sort": if flags.sort_pareto { Some("pareto") } else { None::<&str> },
        },
        "count": anomalies.len(),
        "anomalies": anomalies,
        "output_schema": output_schema(),
    });
    let raw = serde_json::to_string(&body).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        return fail("DA2_HOST_PATH_VIOLATION", "DA-2: ruta absoluta de host en la salida");
    }
    (0, body)
}

pub(crate) fn canal1_stdout(body: &Value) -> String {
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

fn anomaly_view(rel_dir: &str, row: &ListedAnomaly) -> Value {
    let rec = &row.record;
    let record_rel = if rel_dir.is_empty() {
        row.file_name.clone()
    } else {
        format!("{rel_dir}/{}", row.file_name)
    };
    json!({
        "file_name": row.file_name,
        "record_rel": record_rel,
        "fingerprint": rec.fingerprint,
        "code": rec.code,
        "severity": rec.severity,
        "origin": rec.origin,
        "status": rec.status,
        "occurrences": rec.occurrences,
        "duration_ms_impacted": rec.duration_ms_impacted,
        "pareto_score": rec.pareto_score,
        "tracker_ref": rec.tracker_ref,
        "tracker_refs": rec.tracker_refs,
        "dismiss_reason": rec.dismiss_reason,
        "first_seen_at_utc": rec.first_seen_at_utc,
        "last_seen_at_utc": rec.last_seen_at_utc,
        "recovered_at_utc": rec.recovered_at_utc,
        "clean_windows_count": rec.clean_windows_count,
    })
}

fn pareto_order(a: &ListedAnomaly, b: &ListedAnomaly) -> Ordering {
    b.record
        .pareto_score
        .partial_cmp(&a.record.pareto_score)
        .unwrap_or(Ordering::Equal)
        .then_with(|| a.record.fingerprint.cmp(&b.record.fingerprint))
}

fn parse_flags(args: &[String]) -> Result<ListFlags, &'static str> {
    let mut json = false;
    let mut state: Option<AnomalyStatus> = None;
    let mut fingerprint = None;
    let mut sort_pareto = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--state" => {
                i += 1;
                let raw = args.get(i).ok_or("state sin valor")?;
                state = Some(parse_state(raw)?);
            }
            "--fingerprint" => {
                i += 1;
                let raw = args
                    .get(i)
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .ok_or("fingerprint sin valor")?;
                fingerprint = Some(raw.to_string());
            }
            "--sort" => {
                i += 1;
                let raw = args.get(i).ok_or("sort sin valor")?;
                if raw != "pareto" {
                    return Err("sort admite solo pareto");
                }
                sort_pareto = true;
            }
            other if other.starts_with('-') => return Err("flag no admitida"),
            _ => return Err("argumento posicional no admitido"),
        }
        i += 1;
    }
    if !json {
        return Err("list-anomalies requiere --json");
    }
    Ok(ListFlags {
        state,
        fingerprint,
        sort_pareto,
    })
}

fn parse_state(raw: &str) -> Result<AnomalyStatus, &'static str> {
    match raw {
        "observed" => Ok(AnomalyStatus::Observed),
        "pending_triage" => Ok(AnomalyStatus::PendingTriage),
        "promoted" => Ok(AnomalyStatus::Promoted),
        "linked" => Ok(AnomalyStatus::Linked),
        "dismissed" => Ok(AnomalyStatus::Dismissed),
        "recovered" => Ok(AnomalyStatus::Recovered),
        _ => Err("state fuera de contrato"),
    }
}

fn enum_token<T: serde::Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(text)) => text,
        _ => String::new(),
    }
}

fn fail(code: &str, message: &str) -> (i32, Value) {
    (
        1,
        json!({
            "schema_version": SCHEMA_VERSION,
            "success": false,
            "error_code": code,
            "message": message,
            "output_schema": output_schema(),
        }),
    )
}

#[cfg(test)]
mod aut265_list_tests {
    use super::*;
    use crate::repo_baseline_status::json_has_absolute_host_paths;
    use sddia_io::{AnomalyRecord, FrictionCodeDto, FrictionOrigin, FrictionSeverity};
    use sddia_telemetry_rollup::{anomaly_json_filename, AnomalyStorePort, FsAnomalyStore};
    use std::fs;
    use std::path::Path;

    fn write_cumulo(repo: &Path) {
        let dir = repo.join("SddIA/core");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry/","telemetryAnomaliesRel":"anomalies/"}}"#,
        )
        .unwrap();
    }

    fn record(fp: &str, status: AnomalyStatus, score: f64) -> AnomalyRecord {
        AnomalyRecord {
            fingerprint: fp.into(),
            code: FrictionCodeDto::DocCoherence,
            raw_code: None,
            severity: FrictionSeverity::Friction,
            origin: FrictionOrigin::Agent,
            status,
            occurrences: 1,
            duration_ms_impacted: 1,
            pareto_score: score,
            execution_ids: Vec::new(),
            tracker_refs: Vec::new(),
            first_seen_at_utc: "2026-12-16T00:00:00Z".into(),
            last_seen_at_utc: "2026-12-16T00:00:00Z".into(),
            tracker_ref: None,
            dismiss_reason: None,
            telegram_notified_at_utc: None,
            recovered_at_utc: None,
            clean_windows_count: 0,
        }
    }

    fn seed(repo: &Path, fp: &str, status: AnomalyStatus, score: f64) {
        let store = FsAnomalyStore::from_repo_cumulo(repo).unwrap();
        let rec = record(fp, status, score);
        let name = anomaly_json_filename(fp);
        assert!(name.len() <= 128);
        store.persist_anomaly_update(&name, &rec).unwrap();
    }

    #[test]
    fn list_state_pareto_fingerprint_schema_and_zero_da2() {
        let tmp = tempfile::tempdir().unwrap();
        write_cumulo(tmp.path());
        seed(tmp.path(), "fp-b", AnomalyStatus::PendingTriage, 5.0);
        seed(tmp.path(), "fp-a", AnomalyStatus::PendingTriage, 5.0);
        seed(tmp.path(), "fp-z", AnomalyStatus::Observed, 9.0);

        let (code, body) = execute(
            tmp.path(),
            &["--json".into(), "--sort".into(), "pareto".into()],
        );
        assert_eq!(code, 0, "{body}");
        let fps: Vec<&str> = body["anomalies"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["fingerprint"].as_str().unwrap())
            .collect();
        assert_eq!(fps, vec!["fp-z", "fp-a", "fp-b"]);
        assert_eq!(
            body["output_schema"]["$id"],
            "sddia.qa.list-anomalies.output/1.0.0"
        );
        assert!(body["output_schema"]["properties"]["output_schema"].is_object());
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!json_has_absolute_host_paths(&raw), "{raw}");

        let (code, filtered) = execute(
            tmp.path(),
            &["--json".into(), "--state".into(), "pending_triage".into()],
        );
        assert_eq!(code, 0);
        assert_eq!(filtered["count"], 2);
        assert!(filtered["anomalies"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["status"] == "pending_triage"));

        let (code, one) = execute(
            tmp.path(),
            &["--json".into(), "--fingerprint".into(), "fp-z".into()],
        );
        assert_eq!(code, 0);
        assert_eq!(one["count"], 1);
        assert_eq!(one["anomalies"][0]["fingerprint"], "fp-z");
        assert_eq!(one["anomalies"][0]["status"], "observed");
        let rel = one["anomalies"][0]["record_rel"].as_str().unwrap();
        assert!(rel.starts_with(".SddIA/telemetry/anomalies/"));
        assert!(!rel.starts_with('/'));

        let (code, missing) = execute(
            tmp.path(),
            &["--json".into(), "--fingerprint".into(), "fp-missing".into()],
        );
        assert_eq!(code, 1);
        assert_eq!(missing["error_code"], "NOT_FOUND");
        assert!(!json_has_absolute_host_paths(&canal1_stdout(&one)));
    }

    #[test]
    fn filename_of_long_fingerprint_is_within_128_bytes() {
        let name = anomaly_json_filename(&"k".repeat(400));
        assert!(name.len() <= 128);
        assert!(name.ends_with(".json"));
    }
}
