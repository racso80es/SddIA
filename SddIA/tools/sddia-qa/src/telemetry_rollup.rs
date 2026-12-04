//! Subcomando `telemetry-rollup` — AUT-164 composition root.

use execute_process::core::repo::find_repo_root;
use sddia_telemetry_rollup::adapters::ledger_fs::LedgerFsTelemetrySource;
use sddia_telemetry_rollup::adapters::system_clock::SystemClock;
use sddia_telemetry_rollup::testing::fake_kaizen_signal_sink::FakeKaizenSignalSink;
use sddia_telemetry_rollup::testing::fake_rollup_output::FakeRollupOutput;
use sddia_telemetry_rollup::{RollupQuery, RollupReportDto, TelemetryRollupEngine};
use serde_json::json;

fn usage_line() -> &'static str {
    "telemetry-rollup --tracker-ref <ID> --json | telemetry-rollup --since <ISO8601> --until <ISO8601> --json"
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
    let since = flag_value(args, "--since");
    let until = flag_value(args, "--until");

    let query = match (tracker, since, until) {
        (Some(id), None, None) => RollupQuery::ByTrackerRef {
            tracker_ref: id.to_string(),
        },
        (None, Some(s), Some(u)) => RollupQuery::ByWindow {
            since_utc: s.to_string(),
            until_utc: u.to_string(),
        },
        (Some(_), Some(_), _) | (Some(_), _, Some(_)) | (None, Some(_), None) | (None, None, Some(_)) =>
        {
            eprintln!(
                "telemetry-rollup: --tracker-ref xor (--since + --until)\n{}",
                usage_line()
            );
            return 1;
        }
        (None, None, None) => {
            eprintln!("telemetry-rollup: falta modo de consulta\n{}", usage_line());
            return 1;
        }
    };

    let repo = match find_repo_root() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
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
