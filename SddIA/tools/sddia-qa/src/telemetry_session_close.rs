//! Subcomando `telemetry-session-close` — AUT-170 composition root.
//!
//! Emite `Session_Closed`, enruta suscriptores (rollup diario) y evalúa clústeres de fricción.

use execute_process::core::repo::find_repo_root;
use execute_process::engine::capsules::invoke_action;
use execute_process::engine::route_domain_core::route_domain_event;
use sddia_telemetry_rollup::adapters::daily_rollup_fs::DailyRollupFsOutput;
use serde_json::{json, Value};

fn usage_line() -> &'static str {
    "telemetry-session-close --date YYYY-MM-DD --json"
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

/// RFC3339 día calendario UTC `YYYY-MM-DD`.
pub fn validate_calendar_date(date: &str) -> Result<(), String> {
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

pub fn session_window_for_date(date: &str) -> Result<(String, String, String), String> {
    validate_calendar_date(date)?;
    let session_id = format!("session-{date}");
    let since_utc = format!("{date}T00:00:00Z");
    let closed_at_utc = format!("{date}T23:59:59Z");
    Ok((session_id, since_utc, closed_at_utc))
}

fn sort_value(v: Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            let mut out = serde_json::Map::new();
            for k in keys {
                if let Some(val) = map.get(&k) {
                    out.insert(k, sort_value(val.clone()));
                }
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(sort_value).collect()),
        other => other,
    }
}

fn emit_and_route_session_closed(
    repo: &std::path::Path,
    session_id: &str,
    since_utc: &str,
    closed_at_utc: &str,
) -> Result<Value, String> {
    let emit_in = json!({
        "session_id": session_id,
        "since_utc": since_utc,
        "closed_at_utc": closed_at_utc,
        "emitter_channel": "sddia-qa-telemetry-session-close",
    });
    let emit_out = invoke_action(repo, "emit-session-closed-event", &emit_in)?;
    let event_uri = emit_out
        .get("event_uri")
        .and_then(|v| v.as_str())
        .ok_or("emit-session-closed-event sin event_uri")?;
    let route_out = route_domain_event(repo, event_uri, false);
    if route_out.get("success") == Some(&json!(false)) {
        return Err(format!(
            "route-domain-event falló: {}",
            route_out.get("error").unwrap_or(&json!("unknown"))
        ));
    }
    let friction = invoke_action(
        repo,
        "evaluate-telemetry-friction-cluster",
        &json!({ "finished_at_utc": closed_at_utc }),
    )
    .unwrap_or_else(|e| json!({ "skipped": true, "reason": e }));
    Ok(json!({
        "emit": emit_out,
        "friction_eval": friction,
        "route": route_out,
    }))
}

pub fn run(args: &[String]) -> i32 {
    if !has_flag(args, "--json") {
        eprintln!("telemetry-session-close requiere --json\n{}", usage_line());
        return 1;
    }
    let date = match flag_value(args, "--date") {
        Some(d) => d,
        None => {
            eprintln!("telemetry-session-close requiere --date YYYY-MM-DD\n{}", usage_line());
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

    let (session_id, since_utc, closed_at_utc) = match session_window_for_date(date) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };

    let pipeline = match emit_and_route_session_closed(&repo, &session_id, &since_utc, &closed_at_utc)
    {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };

    let rollup_abs = match DailyRollupFsOutput::from_repo_cumulo(&repo) {
        Ok(daily) => daily.path_for_calendar_date(date),
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let rollup_path = match sddia_qa::rollup_path::rollup_path_for_json(&repo, &rollup_abs) {
        Some(rel) => rel,
        None => {
            eprintln!("rollup_path no relativizable respecto al repo (DA-2)");
            return 1;
        }
    };

    let mut out = json!({
        "exitCode": 0,
        "closed_at_utc": closed_at_utc,
        "date": date,
        "pipeline": pipeline,
        "rollup_path": rollup_path,
        "session_id": session_id,
        "since_utc": since_utc,
        "success": true,
    });
    sddia_qa::rollup_path::relativize_rollup_path_fields(&repo, &mut out);
    println!(
        "{}",
        serde_json::to_string(&sort_value(out)).unwrap_or_default()
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_window_is_deterministic() {
        let (sid, since, closed) = session_window_for_date("2026-12-07").unwrap();
        assert_eq!(sid, "session-2026-12-07");
        assert_eq!(since, "2026-12-07T00:00:00Z");
        assert_eq!(closed, "2026-12-07T23:59:59Z");
    }

    #[test]
    fn rejects_bad_calendar_date() {
        assert!(validate_calendar_date("2026-13-01").is_err());
        assert!(validate_calendar_date("bad").is_err());
    }
}