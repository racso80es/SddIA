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

fn resolve_ledger_path(
    dir: &Path,
    execution_id: &str,
    dto: &ProcessExecutionTelemetryDto,
) -> PathBuf {
    let default = dir.join(format!("{execution_id}.json"));
    if !default.is_file() {
        return default;
    }
    let Ok(text) = fs::read_to_string(&default) else {
        return default;
    };
    let Ok(existing) = serde_json::from_str::<serde_json::Value>(&text) else {
        return default;
    };
    let prev = existing
        .get("process_name")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if prev.is_empty() || prev == dto.process_name {
        return default;
    }
    dir.join(format!("{execution_id}-{}.json", dto.process_name))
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
    let path = resolve_ledger_path(&dir, execution_id, dto);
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

    #[test]
    fn collision_writes_suffixed_file_for_different_process_name() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry/"}}"#,
        )
        .unwrap();
        let day_dir = repo.join(".SddIA/telemetry/executions/2026-12-04");
        fs::create_dir_all(&day_dir).unwrap();
        fs::write(
            day_dir.join("shared-id.json"),
            r#"{"process_name":"bug-fix","execution_id":"shared-id"}"#,
        )
        .unwrap();
        let dto = build_process_execution_telemetry(BuildProcessExecutionTelemetryArgs {
            event_id: "e2",
            execution_id: "shared-id",
            correlation_id: Some("parent-id".to_string()),
            tracker_ref: None,
            process_name: "delivery-close-cycle",
            started_at_utc: "2026-12-04T08:00:00Z".into(),
            finished_at_utc: "2026-12-04T08:01:00Z".into(),
            duration_ms: 60_000,
            exit_code: 0,
            phase_reports: &[],
            state: &json!({}),
            llm_usage: build_llm_usage_from_provider(None, None),
        });
        assert!(persist_execution_telemetry(repo, "shared-id", &dto).is_none());
        let primary = day_dir.join("shared-id.json");
        let suffix = day_dir.join("shared-id-delivery-close-cycle.json");
        assert!(primary.is_file());
        assert!(suffix.is_file());
        let parent: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&primary).unwrap()).unwrap();
        assert_eq!(parent["process_name"], "bug-fix");
        let child: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&suffix).unwrap()).unwrap();
        assert_eq!(child["process_name"], "delivery-close-cycle");
    }
}