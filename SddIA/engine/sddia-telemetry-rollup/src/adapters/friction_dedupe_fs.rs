//! FsFrictionClusterDedupe — estado bajo telemetryRoot/clusters/ (+ overlap).

use crate::adapters::ledger_fs::telemetry_root_from_cumulo;
use crate::engine::window::parse_utc_ord;
use crate::ports::friction_cluster_dedupe::{FrictionClusterDedupePort, FrictionClusterError};
use crate::types::friction_cluster::FrictionClusterHitDto;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct FsFrictionClusterDedupe {
    clusters_dir: PathBuf,
}

impl FsFrictionClusterDedupe {
    pub fn new(clusters_dir: impl Into<PathBuf>) -> Self {
        Self {
            clusters_dir: clusters_dir.into(),
        }
    }

    pub fn from_repo_cumulo(repo: &Path) -> Result<Self, FrictionClusterError> {
        let root = telemetry_root_from_cumulo(repo).ok_or_else(|| {
            FrictionClusterError::Message("paths.telemetryRoot ausente".into())
        })?;
        let rel = clusters_rel_from_cumulo(repo).unwrap_or_else(|| "clusters/".into());
        Ok(Self::new(root.join(rel.trim_end_matches('/'))))
    }

    fn path_for_key(&self, dedupe_key: &str) -> PathBuf {
        let safe: String = dedupe_key
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.clusters_dir.join(format!("{safe}.json"))
    }

    fn load_all(&self) -> Result<Vec<FrictionClusterHitDto>, FrictionClusterError> {
        let mut out = Vec::new();
        if !self.clusters_dir.is_dir() {
            return Ok(out);
        }
        let rd = fs::read_dir(&self.clusters_dir)
            .map_err(|e| FrictionClusterError::Message(e.to_string()))?;
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            if p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with('.'))
                .unwrap_or(false)
            {
                continue;
            }
            let text = match fs::read_to_string(&p) {
                Ok(t) => t,
                Err(_) => continue,
            };
            if let Ok(hit) = serde_json::from_str::<FrictionClusterHitDto>(&text) {
                out.push(hit);
            }
        }
        Ok(out)
    }
}

fn clusters_rel_from_cumulo(repo: &Path) -> Option<String> {
    let raw = fs::read_to_string(repo.join("SddIA/core/cumulo.paths.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    v.get("paths")
        .and_then(|p| p.get("telemetryClustersRel"))
        .and_then(|t| t.as_str())
        .map(|s| s.to_string())
}

fn windows_overlap(a_start: &str, a_end: &str, b_start: &str, b_end: &str) -> bool {
    let (Some(as_), Some(ae), Some(bs), Some(be)) = (
        parse_utc_ord(a_start),
        parse_utc_ord(a_end),
        parse_utc_ord(b_start),
        parse_utc_ord(b_end),
    ) else {
        return false;
    };
    as_ < be && bs < ae
}

impl FrictionClusterDedupePort for FsFrictionClusterDedupe {
    fn already_emitted(&self, dedupe_key: &str) -> Result<bool, FrictionClusterError> {
        if self.path_for_key(dedupe_key).is_file() {
            return Ok(true);
        }
        // Key: code|raw|start|end
        let parts: Vec<&str> = dedupe_key.split('|').collect();
        if parts.len() < 4 {
            return Ok(false);
        }
        let code = parts[0];
        let raw = parts[1];
        let start = parts[2];
        let end = parts[3];
        for h in self.load_all()? {
            let h_raw = h.raw_code.as_deref().unwrap_or("");
            if h.friction_code == code
                && h_raw == raw
                && windows_overlap(
                    start,
                    end,
                    &h.window_started_at_utc,
                    &h.window_ended_at_utc,
                )
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn mark_emitted(
        &self,
        dedupe_key: &str,
        hit: &FrictionClusterHitDto,
    ) -> Result<(), FrictionClusterError> {
        fs::create_dir_all(&self.clusters_dir)
            .map_err(|e| FrictionClusterError::Message(e.to_string()))?;
        let path = self.path_for_key(dedupe_key);
        let body = serde_json::to_vec_pretty(hit)
            .map_err(|e| FrictionClusterError::Message(e.to_string()))?;
        let tmp = path.with_extension("json.tmp");
        {
            let mut f =
                fs::File::create(&tmp).map_err(|e| FrictionClusterError::Message(e.to_string()))?;
            f.write_all(&body)
                .map_err(|e| FrictionClusterError::Message(e.to_string()))?;
            f.sync_all()
                .map_err(|e| FrictionClusterError::Message(e.to_string()))?;
        }
        fs::rename(&tmp, &path).map_err(|e| FrictionClusterError::Message(e.to_string()))?;
        Ok(())
    }
}
