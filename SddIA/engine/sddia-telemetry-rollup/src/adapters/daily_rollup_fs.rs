//! DailyRollupFsOutput — telemetryRoot/rollups/<YYYY-MM-DD>.json

use crate::adapters::ledger_fs::telemetry_root_from_cumulo;
use crate::engine::window::utc_date_yyyy_mm_dd;
use crate::types::report::WindowRollupReportDto;
use serde::Serialize;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum DailyRollupFsError {
    #[error("daily rollup fs: {0}")]
    Message(String),
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SessionRollupEnvelopeDto {
    pub session_id: String,
    pub since_utc: String,
    pub closed_at_utc: String,
    pub report: WindowRollupReportDto,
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
        // Claves ordenadas vía BTreeMap-like: serde_json::to_value + sort? Serialize struct field order is stable.
        let body = serde_json::to_vec_pretty(envelope)
            .map_err(|e| DailyRollupFsError::Message(e.to_string()))?;
        atomic_write(&path, &body)?;
        Ok(path)
    }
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
