//! DailyRollupFsOutput — telemetryRoot/rollups/<YYYY-MM-DD>.json

use crate::adapters::ledger_fs::telemetry_root_from_cumulo;
use crate::engine::window::utc_date_yyyy_mm_dd;
use crate::types::report::WindowRollupReportDto;
use crate::types::memory_usage::SessionMemoryUsageDto;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum DailyRollupFsError {
    #[error("daily rollup fs: {0}")]
    Message(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionRollupEnvelopeDto {
    pub session_id: String,
    pub since_utc: String,
    pub closed_at_utc: String,
    pub report: WindowRollupReportDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_usage: Option<SessionMemoryUsageDto>,
}

pub struct DailyRollupFsOutput {
    rollups_dir: PathBuf,
}

impl DailyRollupFsOutput {
    pub fn new(rollups_dir: impl Into<PathBuf>) -> Self {
        Self {
            rollups_dir: rollups_dir.into(),
        }
    }

    pub fn from_repo_cumulo(repo: &Path) -> Result<Self, DailyRollupFsError> {
        let root = telemetry_root_from_cumulo(repo).ok_or_else(|| {
            DailyRollupFsError::Message("paths.telemetryRoot ausente en cumulo.paths.json".into())
        })?;
        let rel = rollups_rel_from_cumulo(repo).unwrap_or_else(|| "rollups/".into());
        Ok(Self::new(root.join(rel.trim_end_matches('/'))))
    }

    /// Ruta esperada del rollup diario para una fecha calendario `YYYY-MM-DD` (UTC).
    pub fn path_for_calendar_date(&self, date: &str) -> PathBuf {
        self.rollups_dir.join(format!("{date}.json"))
    }

    pub fn write_session(
        &self,
        envelope: &SessionRollupEnvelopeDto,
    ) -> Result<PathBuf, DailyRollupFsError> {
        let date = utc_date_yyyy_mm_dd(&envelope.closed_at_utc).ok_or_else(|| {
            DailyRollupFsError::Message(format!(
                "closed_at_utc inválido: {}",
                envelope.closed_at_utc
            ))
        })?;
        fs::create_dir_all(&self.rollups_dir)
            .map_err(|e| DailyRollupFsError::Message(e.to_string()))?;
        let path = self.rollups_dir.join(format!("{date}.json"));
        if path.is_file() {
            if let Ok(bytes) = fs::read(&path) {
                if json_envelopes_logically_equal(&bytes, envelope) {
                    return Ok(path);
                }
            }
        }
        // Claves ordenadas vía BTreeMap-like: serde_json::to_value + sort? Serialize struct field order is stable.
        let body = serde_json::to_vec_pretty(envelope)
            .map_err(|e| DailyRollupFsError::Message(e.to_string()))?;
        atomic_write(&path, &body)?;
        Ok(path)
    }
}

/// Equivalencia lógica: JSON canónico en `Value` sin `report.generated_at_utc` (paridad con disco poblado).
fn json_envelopes_logically_equal(bytes_on_disk: &[u8], incoming: &SessionRollupEnvelopeDto) -> bool {
    let Ok(existing) = serde_json::from_slice::<serde_json::Value>(bytes_on_disk) else {
        return false;
    };
    let Some(incoming_v) = envelope_canonical_json_value(incoming) else {
        return false;
    };
    json_values_logically_equal(
        &strip_envelope_report_generated_at(existing),
        &strip_envelope_report_generated_at(incoming_v),
    )
}

fn json_values_logically_equal(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    normalize_json_for_logical_compare(a.clone()) == normalize_json_for_logical_compare(b.clone())
}

fn normalize_json_for_logical_compare(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, v) in map {
                if v.is_null() {
                    continue;
                }
                out.insert(k, normalize_json_for_logical_compare(v));
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(items) => serde_json::Value::Array(
            items
                .into_iter()
                .map(normalize_json_for_logical_compare)
                .collect(),
        ),
        other => other,
    }
}

/// Misma forma que la escritura atómica (`serde_json::to_vec_pretty` + parse).
fn envelope_canonical_json_value(envelope: &SessionRollupEnvelopeDto) -> Option<serde_json::Value> {
    let bytes = serde_json::to_vec_pretty(envelope).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn strip_envelope_report_generated_at(mut envelope: serde_json::Value) -> serde_json::Value {
    if let Some(report) = envelope
        .as_object_mut()
        .and_then(|o| o.get_mut("report"))
        .and_then(|r| r.as_object_mut())
    {
        report.remove("generated_at_utc");
    }
    envelope
}

fn rollups_rel_from_cumulo(repo: &Path) -> Option<String> {
    let raw = fs::read_to_string(repo.join("SddIA/core/cumulo.paths.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    v.get("paths")
        .and_then(|p| p.get("telemetryRollupsRel"))
        .and_then(|t| t.as_str())
        .map(|s| s.to_string())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), DailyRollupFsError> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| DailyRollupFsError::Message(e.to_string()))?;
    let tmp = path.with_extension("json.tmp");
    {
        let mut f =
            fs::File::create(&tmp).map_err(|e| DailyRollupFsError::Message(e.to_string()))?;
        f.write_all(bytes)
            .map_err(|e| DailyRollupFsError::Message(e.to_string()))?;
        f.sync_all()
            .map_err(|e| DailyRollupFsError::Message(e.to_string()))?;
    }
    fs::rename(&tmp, path).map_err(|e| DailyRollupFsError::Message(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod aut248_tests {
    use super::*;
    use crate::types::report::{LlmUsageRollupDto, WindowDurationPercentilesDto, WindowRollupReportDto};
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;
    use tempfile::TempDir;

    fn file_sha256(path: &Path) -> String {
        let bytes = fs::read(path).unwrap();
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        format!("{:x}", hasher.finalize())
    }

    fn generated_at_from_file(path: &Path) -> String {
        let bytes = fs::read(path).unwrap();
        let env: SessionRollupEnvelopeDto = serde_json::from_slice(&bytes).unwrap();
        env.report.generated_at_utc
    }

    fn populated_window_on_disk_json(generated_at_utc: &str) -> String {
        format!(
            r#"{{
  "session_id": "session-2026-12-13",
  "since_utc": "2026-12-13T00:00:00Z",
  "closed_at_utc": "2026-12-13T23:59:59Z",
  "report": {{
    "query_kind": "window",
    "since_utc": "2026-12-13T00:00:00Z",
    "until_utc": "2026-12-13T23:59:59Z",
    "runs_total": 4,
    "duration_ms_total": 1000,
    "rework_duration_ms": 500,
    "rework_ratio": 0.5425534842898341,
    "blocked_phases": [{{"process_name": "bug-fix", "phase_name": "Ejecución", "count": 1}}],
    "by_tracker_ref": {{
      "AUT-227": {{
        "runs_total": 2,
        "duration_ms_total": 1000,
        "rework_duration_ms": 500,
        "rework_ratio": 0.5425534842898341,
        "blocked_phases": []
      }}
    }},
    "duration_percentiles": {{
      "by_process_name": {{"bug-fix": {{"n": 2, "p50_ms": 100, "p90_ms": 200}}}},
      "by_phase_name": {{}}
    }},
    "friction_pareto": [
      {{"code": "UNCLASSIFIED", "frequency": 1, "duration_ms_impacted": 10, "score": 10}}
    ],
    "llm_usage": {{
      "provider_reported_count": 1,
      "unavailable_count": 0,
      "coverage": 0.5,
      "tokens_prompt_total": 10,
      "tokens_completion_total": 5
    }},
    "generated_at_utc": "{generated_at_utc}"
  }}
}}"#
        )
    }

    fn sample_window(generated_at_utc: &str, runs_total: u64) -> WindowRollupReportDto {
        WindowRollupReportDto {
            query_kind: "by_window".into(),
            since_utc: "2026-12-13T00:00:00Z".into(),
            until_utc: "2026-12-13T23:59:59Z".into(),
            runs_total,
            duration_ms_total: 100,
            rework_duration_ms: 0,
            rework_ratio: 0.0,
            blocked_phases: vec![],
            by_tracker_ref: BTreeMap::new(),
            duration_percentiles: WindowDurationPercentilesDto {
                by_process_name: BTreeMap::new(),
                by_phase_name: BTreeMap::new(),
            },
            friction_pareto: vec![],
            llm_usage: LlmUsageRollupDto::empty(),
            generated_at_utc: generated_at_utc.into(),
        }
    }

    fn sample_envelope(generated_at_utc: &str, runs_total: u64) -> SessionRollupEnvelopeDto {
        SessionRollupEnvelopeDto {
            session_id: "sess-1".into(),
            since_utc: "2026-12-13T00:00:00Z".into(),
            closed_at_utc: "2026-12-13T23:59:59Z".into(),
            report: sample_window(generated_at_utc, runs_total),
            memory_usage: None,
        }
    }

    #[test]
    fn aut248_first_write_creates_file() {
        let td = TempDir::new().unwrap();
        let out = DailyRollupFsOutput::new(td.path());
        let env = sample_envelope("2026-12-14T10:00:00Z", 3);
        let path = out.write_session(&env).unwrap();
        assert!(path.is_file());
        let sha = file_sha256(&path);
        assert!(!sha.is_empty());
        assert_eq!(generated_at_from_file(&path), "2026-12-14T10:00:00Z");
    }

    #[test]
    fn aut248_double_write_no_logical_delta_preserves_sha256_and_generated_at() {
        let td = TempDir::new().unwrap();
        let out = DailyRollupFsOutput::new(td.path());
        let first = sample_envelope("2026-12-14T10:00:00Z", 5);
        let path = out.write_session(&first).unwrap();
        let sha1 = file_sha256(&path);
        let gen1 = generated_at_from_file(&path);

        let second = sample_envelope("2026-12-14T10:00:01Z", 5);
        let path2 = out.write_session(&second).unwrap();
        assert_eq!(path, path2);
        assert_eq!(file_sha256(&path2), sha1);
        assert_eq!(generated_at_from_file(&path2), gen1);
    }

    #[test]
    fn aut248_logical_delta_updates_file_and_generated_at() {
        let td = TempDir::new().unwrap();
        let out = DailyRollupFsOutput::new(td.path());
        let first = sample_envelope("2026-12-14T10:00:00Z", 2);
        let path = out.write_session(&first).unwrap();
        let sha1 = file_sha256(&path);

        let second = sample_envelope("2026-12-14T10:00:05Z", 3);
        out.write_session(&second).unwrap();
        let sha2 = file_sha256(&path);
        assert_ne!(sha1, sha2);
        assert_eq!(generated_at_from_file(&path), "2026-12-14T10:00:05Z");
    }

    #[test]
    fn aut249_populated_on_disk_json_preserves_sha256_without_typed_roundtrip() {
        let td = TempDir::new().unwrap();
        let out = DailyRollupFsOutput::new(td.path());
        let path = td.path().join("2026-12-13.json");
        let on_disk = populated_window_on_disk_json("2026-12-14T10:45:21Z");
        fs::write(&path, &on_disk).unwrap();
        let sha1 = file_sha256(&path);

        let incoming: SessionRollupEnvelopeDto =
            serde_json::from_str(&populated_window_on_disk_json("2026-12-14T11:00:00Z")).unwrap();
        let path2 = out.write_session(&incoming).unwrap();
        assert_eq!(path, path2);
        assert_eq!(file_sha256(&path2), sha1);
        assert_eq!(
            generated_at_from_file(&path2),
            "2026-12-14T10:45:21Z"
        );
    }

    #[test]
    fn aut249_populated_logical_delta_rewrites_file() {
        let td = TempDir::new().unwrap();
        let out = DailyRollupFsOutput::new(td.path());
        let path = td.path().join("2026-12-13.json");
        fs::write(
            &path,
            populated_window_on_disk_json("2026-12-14T10:00:00Z"),
        )
        .unwrap();
        let mut incoming: SessionRollupEnvelopeDto = serde_json::from_str(
            &populated_window_on_disk_json("2026-12-14T10:00:05Z"),
        )
        .unwrap();
        incoming.report.runs_total = 99;
        out.write_session(&incoming).unwrap();
        assert_eq!(generated_at_from_file(&path), "2026-12-14T10:00:05Z");
        let bytes = fs::read(&path).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["report"]["runs_total"], 99);
    }

    #[test]
    fn aut248_corrupt_existing_file_is_overwritten() {
        let td = TempDir::new().unwrap();
        let out = DailyRollupFsOutput::new(td.path());
        let path = td.path().join("2026-12-13.json");
        fs::write(&path, b"not-json").unwrap();
        let env = sample_envelope("2026-12-14T11:00:00Z", 1);
        out.write_session(&env).unwrap();
        assert_eq!(generated_at_from_file(&path), "2026-12-14T11:00:00Z");
    }
}
