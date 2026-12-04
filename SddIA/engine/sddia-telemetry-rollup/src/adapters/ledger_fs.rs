//! TelemetrySourcePort ← telemetryRoot/executions/**/*.json

use crate::ports::telemetry_source::{TelemetrySourceError, TelemetrySourcePort};
use sddia_io::ProcessExecutionTelemetryDto;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct LedgerFsTelemetrySource {
    executions_root: PathBuf,
    /// Si true, escribe skips a stderr (composition root).
    log_skips: bool,
}

impl LedgerFsTelemetrySource {
    pub fn new(executions_root: impl Into<PathBuf>) -> Self {
        Self {
            executions_root: executions_root.into(),
            log_skips: true,
        }
    }

    pub fn quiet(mut self) -> Self {
        self.log_skips = false;
        self
    }

    pub fn from_repo_cumulo(repo: &Path) -> Result<Self, TelemetrySourceError> {
        let root = telemetry_root_from_cumulo(repo).ok_or_else(|| {
            TelemetrySourceError::Message("paths.telemetryRoot ausente en cumulo.paths.json".into())
        })?;
        Ok(Self::new(root.join("executions")))
    }
}

pub fn telemetry_root_from_cumulo(repo: &Path) -> Option<PathBuf> {
    let raw = fs::read_to_string(repo.join("SddIA/core/cumulo.paths.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let rel = v
        .get("paths")
        .and_then(|p| p.get("telemetryRoot"))
        .and_then(|t| t.as_str())?;
    Some(repo.join(rel.trim_start_matches("./")))
}

fn collect_json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_json_files(&p, out);
        } else if p.extension().and_then(|x| x.to_str()) == Some("json") {
            // skip temp files
            if p
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with('.'))
                .unwrap_or(false)
            {
                continue;
            }
            out.push(p);
        }
    }
}

impl TelemetrySourcePort for LedgerFsTelemetrySource {
    fn load_executions(&self) -> Result<Vec<ProcessExecutionTelemetryDto>, TelemetrySourceError> {
        let mut files = Vec::new();
        if self.executions_root.is_dir() {
            collect_json_files(&self.executions_root, &mut files);
        }
        files.sort();
        let mut rows = Vec::new();
        for path in files {
            let text = match fs::read_to_string(&path) {
                Ok(t) => t,
                Err(e) => {
                    if self.log_skips {
                        let _ = writeln!(
                            std::io::stderr(),
                            "telemetry-rollup skip read {}: {e}",
                            path.display()
                        );
                    }
                    continue;
                }
            };
            match serde_json::from_str::<ProcessExecutionTelemetryDto>(&text) {
                Ok(dto) => rows.push(dto),
                Err(e) => {
                    if self.log_skips {
                        let _ = writeln!(
                            std::io::stderr(),
                            "telemetry-rollup skip parse {}: {e}",
                            path.display()
                        );
                    }
                }
            }
        }
        rows.sort_by(|a, b| {
            a.finished_at_utc
                .cmp(&b.finished_at_utc)
                .then_with(|| a.execution_id.cmp(&b.execution_id))
        });
        Ok(rows)
    }
}
