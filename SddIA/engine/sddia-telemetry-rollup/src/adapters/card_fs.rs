//! CardFsRollupOutput — telemetryRoot/cards/<ITEM>.json (composition root / I/O).

use crate::adapters::ledger_fs::telemetry_root_from_cumulo;
use crate::ports::rollup_output::{RollupOutputError, RollupOutputPort};
use crate::types::report::{ItemRollupReportDto, RollupReportDto};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum CardFsError {
    #[error("card fs: {0}")]
    Message(String),
}

pub struct CardFsRollupOutput {
    cards_dir: PathBuf,
}

impl CardFsRollupOutput {
    pub fn new(cards_dir: impl Into<PathBuf>) -> Self {
        Self {
            cards_dir: cards_dir.into(),
        }
    }

    pub fn from_repo_cumulo(repo: &Path) -> Result<Self, CardFsError> {
        let root = telemetry_root_from_cumulo(repo).ok_or_else(|| {
            CardFsError::Message("paths.telemetryRoot ausente en cumulo.paths.json".into())
        })?;
        let rel = cards_rel_from_cumulo(repo).unwrap_or_else(|| "cards/".into());
        Ok(Self::new(root.join(rel.trim_end_matches('/'))))
    }

    /// Sanitiza tracker_ref → nombre de fichero; None si vacío o path traversal.
    pub fn sanitize_item(tracker_ref: &str) -> Option<String> {
        let t = tracker_ref.trim();
        if t.is_empty() || t.contains("..") || t.contains('/') || t.contains('\\') {
            return None;
        }
        if !t
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return None;
        }
        Some(t.to_string())
    }

    pub fn write_item(
        &self,
        tracker_ref: &str,
        report: &ItemRollupReportDto,
    ) -> Result<PathBuf, CardFsError> {
        let item = Self::sanitize_item(tracker_ref).ok_or_else(|| {
            CardFsError::Message(format!("tracker_ref inválido para card: {tracker_ref}"))
        })?;
        fs::create_dir_all(&self.cards_dir)
            .map_err(|e| CardFsError::Message(e.to_string()))?;
        let path = self.cards_dir.join(format!("{item}.json"));
        let body = serde_json::to_vec_pretty(report)
            .map_err(|e| CardFsError::Message(e.to_string()))?;
        atomic_write(&path, &body)?;
        Ok(path)
    }
}

fn cards_rel_from_cumulo(repo: &Path) -> Option<String> {
    let raw = fs::read_to_string(repo.join("SddIA/core/cumulo.paths.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    v.get("paths")
        .and_then(|p| p.get("telemetryCardsRel"))
        .and_then(|t| t.as_str())
        .map(|s| s.to_string())
}

/// RollupOutputPort fino: materializa solo informes ítem en `cards/<tracker_ref>.json`.
pub struct TrackerCardRollupOutput {
    card: CardFsRollupOutput,
    tracker_ref: String,
}

impl TrackerCardRollupOutput {
    pub fn new(card: CardFsRollupOutput, tracker_ref: impl Into<String>) -> Self {
        Self {
            card,
            tracker_ref: tracker_ref.into(),
        }
    }
}

impl RollupOutputPort for TrackerCardRollupOutput {
    fn emit(&self, report: &RollupReportDto) -> Result<(), RollupOutputError> {
        let RollupReportDto::Item(item) = report else {
            return Err(RollupOutputError::Message(
                "tracker card output espera RollupReportDto::Item".into(),
            ));
        };
        self.card
            .write_item(&self.tracker_ref, item)
            .map_err(|e| RollupOutputError::Message(e.to_string()))?;
        Ok(())
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), CardFsError> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| CardFsError::Message(e.to_string()))?;
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = fs::File::create(&tmp).map_err(|e| CardFsError::Message(e.to_string()))?;
        f.write_all(bytes)
            .map_err(|e| CardFsError::Message(e.to_string()))?;
        f.sync_all()
            .map_err(|e| CardFsError::Message(e.to_string()))?;
    }
    fs::rename(&tmp, path).map_err(|e| CardFsError::Message(e.to_string()))?;
    Ok(())
}
