//! Subcomando `telemetry-rollup` — AUT-164 composition root.

use execute_process::core::repo::find_repo_root;
use sddia_telemetry_rollup::adapters::daily_rollup_fs::DailyRollupFsOutput;
use sddia_telemetry_rollup::adapters::ledger_fs::LedgerFsTelemetrySource;
use sddia_telemetry_rollup::adapters::system_clock::SystemClock;
use sddia_telemetry_rollup::testing::fake_kaizen_signal_sink::FakeKaizenSignalSink;
use sddia_telemetry_rollup::testing::fake_rollup_output::FakeRollupOutput;
use sddia_telemetry_rollup::{RollupQuery, RollupReportDto, TelemetryRollupEngine};
use serde_json::json;
use std::fs;

fn usage_line() -> &'static str {
    "telemetry-rollup --tracker-ref <ID> --json | telemetry-rollup --date YYYY-MM-DD --json | telemetry-rollup --since <ISO8601> --until <ISO8601> --json"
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

fn emit_envelope(report: &RollupReportDto) -> i32 {
    let out = json!({
        "exitCode": 0,
        "report": report,
        "success": true,
    });
    // Claves ordenadas vía mapa BTree interno de serde_json::json! no garantiza orden;
    // forzar orden canónico con Value object sorted.
    let sorted = sort_value(out);
    println!("{}", serde_json::to_string(&sorted).unwrap_or_default());
    0
}

fn sort_value(v: serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            let mut out = serde_json::Map::new();
            for k in keys {
                if let Some(val) = map.get(&k) {
                    out.insert(k, sort_value(val.clone()));
                }
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(sort_value).collect())
        }
        other => other,
    }
}

pub fn run(args: &[String]) -> i32 {
    if !has_flag(args, "--json") {
        eprintln!("telemetry-rollup requiere --json\n{}", usage_line());
        return 1;
    }

    let tracker = flag_value(args, "--tracker-ref");
    let date = flag_value(args, "--date");
    let since = flag_value(args, "--since");
    let until = flag_value(args, "--until");

    let mode_count = [tracker.is_some(), date.is_some(), since.is_some() || until.is_some()]
        .into_iter()
        .filter(|b| *b)
        .count();
    if mode_count != 1 {
        eprintln!(
            "telemetry-rollup: elija exactamente uno: --tracker-ref | --date | (--since y --until)\n{}",
            usage_line()
        );
        return 1;
    }
    if since.is_some() ^ until.is_some() {
        eprintln!(
            "telemetry-rollup: --since y --until deben usarse juntos\n{}",
            usage_line()
        );
        return 1;
    }

    let repo = match find_repo_root() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };

    if let Some(d) = date {
        if let Err(e) = crate::telemetry_session_close::validate_calendar_date(d) {
            eprintln!("{e}");
            return 1;
        }
        let daily = match DailyRollupFsOutput::from_repo_cumulo(&repo) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        let path = daily.path_for_calendar_date(d);
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("rollup diario ausente: {e}");
                return 1;
            }
        };
        let envelope: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("rollup JSON inválido: {e}");
                return 1;
            }
        };
        let rollup_path = match sddia_qa::rollup_path::rollup_path_for_json(&repo, &path) {
            Some(rel) => rel,
            None => {
                eprintln!("rollup_path no relativizable respecto al repo (DA-2)");
                return 1;
            }
        };
        let mut payload = json!({
            "exitCode": 0,
            "mode": "daily_rollup",
            "date": d,
            "rollup_path": rollup_path,
            "envelope": envelope,
            "success": true,
        });
        sddia_qa::rollup_path::relativize_rollup_path_fields(&repo, &mut payload);
        let sorted = sort_value(payload);
        println!("{}", serde_json::to_string(&sorted).unwrap_or_default());
        return 0;
    }

    let query = match (tracker, since, until) {
        (Some(id), None, None) => RollupQuery::ByTrackerRef {
            tracker_ref: id.to_string(),
        },
        (None, Some(s), Some(u)) => RollupQuery::ByWindow {
            since_utc: s.to_string(),
            until_utc: u.to_string(),
        },
        _ => {
            eprintln!("telemetry-rollup: modo de consulta inválido\n{}", usage_line());
            return 1;
        }
    };

    let source = match LedgerFsTelemetrySource::from_repo_cumulo(&repo) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let output = FakeRollupOutput::new();
    let clock = SystemClock;
    let kaizen = FakeKaizenSignalSink::new();
    let engine = TelemetryRollupEngine::new(source, output, clock, kaizen);

    match engine.run(query) {
        Ok(report) => emit_envelope(&report),
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use sddia_io::{
        LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto, ProcessExecutionTelemetryDto,
    };
    use sddia_telemetry_rollup::engine::window::build_window_report;
    use sddia_telemetry_rollup::RollupReportDto;

    #[test]
    fn aut209_daily_rollup_report_shape_serializes_enrichment() {
        let run = ProcessExecutionTelemetryDto {
            event_id: "e-1".into(),
            execution_id: "x".into(),
            correlation_id: None,
            tracker_ref: Some("AUT-209".into()),
            process_name: "feature".into(),
            started_at_utc: "2026-01-01T00:00:00Z".into(),
            finished_at_utc: "2026-01-01T00:01:00Z".into(),
            duration_ms: 10,
            exit_code: 0,
            status: ProcessExecutionStatusDto::Completed,
            phases: vec![],
            friction_codes: vec![],
            llm_usage: LlmUsageDto {
                source: LlmUsageSourceDto::Unavailable,
                input_tokens: None,
                output_tokens: None,
                total_tokens: None,
                cached_tokens: None,
                cost_usd: None,
                model: None,
                provider: None,
                by_phase: Vec::new(),
            },
        };
        let window = build_window_report(
            vec![run],
            "2026-01-01T00:00:00Z",
            "2026-01-01T23:59:59Z",
            "2026-01-02T00:00:00Z".into(),
        );
        let report = RollupReportDto::Window(window);
        let v = serde_json::to_value(&report).expect("serialize");
        let w = v.get("runs_total").or_else(|| v.get("duration_ms_total"));
        assert!(w.is_some() || v.get("query_kind").is_some());
        let text = serde_json::to_string(&v).expect("string");
        assert!(text.contains("duration_ms_total"));
        assert!(text.contains("by_tracker_ref"));
    }
}
