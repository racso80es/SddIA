//! Ledger efímero ProcessExecutionTelemetry (AUT-163).

use sddia_io::ProcessExecutionTelemetryDto;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn telemetry_root_from_cumulo(repo: &Path) -> Option<PathBuf> {
    let raw = fs::read_to_string(repo.join("SddIA/core/cumulo.paths.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let rel = v
        .get("paths")
        .and_then(|p| p.get("telemetryRoot"))
        .and_then(|t| t.as_str())?;
    Some(repo.join(rel.trim_start_matches("./")))
}

/// Escritura atómica fail-soft; error devuelto como string, no altera exit del proceso.
pub fn persist_execution_telemetry(
    repo: &Path,
    execution_id: &str,
    dto: &ProcessExecutionTelemetryDto,
) -> Option<String> {
    let root = telemetry_root_from_cumulo(repo)?;
    let finished = dto.finished_at_utc.chars().take(10).collect::<String>();
    let day = if finished.len() == 10 {
        finished
    } else {
        chrono::Utc::now().format("%Y-%m-%d").to_string()
    };
    let dir = root.join("executions").join(&day);
    if fs::create_dir_all(&dir).is_err() {
        return Some(format!("ledger mkdir {}", dir.display()));
    }
    let path = dir.join(format!("{execution_id}.json"));
    let body = match serde_json::to_vec_pretty(dto) {
        Ok(b) => b,
        Err(e) => return Some(format!("ledger serialize: {e}")),
    };
    let tmp = dir.join(format!(".{execution_id}.tmp"));
    let mut f = match fs::File::create(&tmp) {
        Ok(file) => file,
        Err(e) => return Some(format!("ledger tmp create: {e}")),
    };
    if f.write_all(&body).is_err() || f.sync_all().is_err() {
        let _ = fs::remove_file(&tmp);
        return Some("ledger tmp write".into());
    }
    drop(f);
    if fs::rename(&tmp, &path).is_err() {
        let _ = fs::remove_file(&tmp);
        return Some(format!("ledger rename {}", path.display()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_io::{
        build_llm_usage_from_provider, build_process_execution_telemetry,
        BuildProcessExecutionTelemetryArgs, ProcessExecutionStatusDto,
    };
    use serde_json::json;
    use std::fs;

    #[test]
    fn atomic_write_creates_daily_file() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry/"}}"#,
        )
        .unwrap();
        let dto = build_process_execution_telemetry(BuildProcessExecutionTelemetryArgs {
            event_id: "e1",
            execution_id: "ex-ledger",
            correlation_id: None,
            tracker_ref: None,
            process_name: "feature",
            started_at_utc: "2026-12-04T07:00:00Z".into(),
            finished_at_utc: "2026-12-04T07:01:00Z".into(),
            duration_ms: 60_000,
            exit_code: 0,
            phase_reports: &[json!({"phase_name":"A","status":"executed"})],
            state: &json!({}),
            llm_usage: build_llm_usage_from_provider(None, None),
        });
        assert!(persist_execution_telemetry(repo, "ex-ledger", &dto).is_none());
        let path = repo.join(".SddIA/telemetry/executions/2026-12-04/ex-ledger.json");
        assert!(path.is_file());
        let disk: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(disk["status"], json!("completed"));
        assert_eq!(disk["execution_id"], "ex-ledger");
        assert_eq!(dto.status, ProcessExecutionStatusDto::Completed);
    }
}