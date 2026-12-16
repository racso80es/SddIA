//! FsFrictionClusterDedupe — estado bajo telemetryRoot/clusters/ (+ overlap).

use crate::adapters::ledger_fs::telemetry_root_from_cumulo;
use crate::engine::window::parse_utc_ord;
use crate::ports::friction_cluster_dedupe::{FrictionClusterDedupePort, FrictionClusterError};
use crate::types::friction_cluster::FrictionClusterHitDto;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Basename máximo en bytes (incl. `.json.tmp`) — holgura bajo ecryptfs (`f_namemax` ≈ 143).
pub const MAX_CLUSTER_FILENAME_BYTES: usize = 128;
const MAX_FILENAME_BYTES: usize = MAX_CLUSTER_FILENAME_BYTES;
const HASH_HEX_LEN: usize = 64;
const JSON_TMP_SUFFIX_LEN: usize = 9; // ".json.tmp"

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
        let stem = stem_for_dedupe_key(dedupe_key);
        self.clusters_dir.join(format!("{stem}.json"))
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

fn sanitize_dedupe_key(dedupe_key: &str) -> String {
    dedupe_key
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn sha256_hex(data: &str) -> String {
    let digest = Sha256::digest(data.as_bytes());
    format!("{:x}", digest)
}

fn truncate_utf8_prefix(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn stem_fits_filename(stem: &str) -> bool {
    stem.len() + JSON_TMP_SUFFIX_LEN <= MAX_FILENAME_BYTES
}

/// Stem de fichero (sin `.json`) determinista y acotado (`{stem}.json.tmp` ≤ [`MAX_CLUSTER_FILENAME_BYTES`]).
pub fn stem_for_dedupe_key(dedupe_key: &str) -> String {
    let safe = sanitize_dedupe_key(dedupe_key);
    if stem_fits_filename(&safe) {
        return safe;
    }
    let hash = sha256_hex(dedupe_key);
    let max_stem_bytes = MAX_FILENAME_BYTES.saturating_sub(JSON_TMP_SUFFIX_LEN);
    let prefix_budget = max_stem_bytes.saturating_sub(1 + HASH_HEX_LEN);
    let prefix = truncate_utf8_prefix(&safe, prefix_budget);
    format!("{prefix}_{hash}")
}

/// Nombre de fichero de atestación (`{stem}.json`) con `file_name.len() <= MAX_CLUSTER_FILENAME_BYTES`.
pub fn cluster_attestation_json_filename(dedupe_key: &str) -> String {
    format!("{}.json", stem_for_dedupe_key(dedupe_key))
}

/// Formato: `{friction_code}|{raw}|{window_started}|{window_ended}` (`raw` puede contener `|`).
fn parse_dedupe_key_segments(dedupe_key: &str) -> Option<(&str, &str, &str, &str)> {
    let (prefix, end) = dedupe_key.rsplit_once('|')?;
    let (mid, start) = prefix.rsplit_once('|')?;
    let (code, raw) = mid.split_once('|')?;
    Some((code, raw, start, end))
}

impl FrictionClusterDedupePort for FsFrictionClusterDedupe {
    fn already_emitted(&self, dedupe_key: &str) -> Result<bool, FrictionClusterError> {
        if self.path_for_key(dedupe_key).is_file() {
            return Ok(true);
        }
        let Some((code, raw, start, end)) = parse_dedupe_key_segments(dedupe_key) else {
            return Ok(false);
        };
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
        let tmp_name = tmp
            .file_name()
            .and_then(|n| n.to_os_string().into_string().ok())
            .unwrap_or_default();
        if tmp_name.len() > MAX_FILENAME_BYTES {
            return Err(FrictionClusterError::Message(format!(
                "nombre temporal demasiado largo: {} bytes",
                tmp_name.len()
            )));
        }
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

#[cfg(test)]
mod aut242_tests {
    use super::*;
    use crate::types::friction_cluster::FrictionClusterHitDto;
    use tempfile::TempDir;

    fn sample_hit(dedupe_key: &str) -> FrictionClusterHitDto {
        FrictionClusterHitDto {
            friction_code: "UNCLASSIFIED".into(),
            raw_code: Some("x".into()),
            occurrences: 3,
            threshold: 2,
            window_hours: 24,
            execution_ids: vec!["e1".into()],
            tracker_refs: vec![],
            window_started_at_utc: "2026-01-01T00:00:00Z".into(),
            window_ended_at_utc: "2026-01-02T00:00:00Z".into(),
            dedupe_key: dedupe_key.into(),
            duration_ms_impacted: 0,
        }
    }

    fn long_raw(len: usize, suffix: &str) -> String {
        let mut s = "R".repeat(len.saturating_sub(suffix.len()));
        s.push_str(suffix);
        s
    }

    #[test]
    fn aut242_mark_emitted_long_raw_no_enametoolong() {
        let raw = long_raw(320, "tail");
        let key = format!(
            "UNCLASSIFIED|{raw}|2026-01-01T00:00:00Z|2026-01-02T00:00:00Z"
        );
        let td = TempDir::new().unwrap();
        let dedupe = FsFrictionClusterDedupe::new(td.path());
        let hit = sample_hit(&key);
        dedupe.mark_emitted(&key, &hit).expect("mark_emitted disk");
        assert!(dedupe.already_emitted(&key).unwrap());
    }

    #[test]
    fn aut242_same_long_key_deterministic_path() {
        let raw = long_raw(350, "same");
        let key = format!(
            "UNCLASSIFIED|{raw}|2026-01-01T00:00:00Z|2026-01-02T00:00:00Z"
        );
        let td = TempDir::new().unwrap();
        let dedupe = FsFrictionClusterDedupe::new(td.path());
        let p1 = dedupe.path_for_key(&key);
        dedupe
            .mark_emitted(&key, &sample_hit(&key))
            .expect("first write");
        let p2 = dedupe.path_for_key(&key);
        assert_eq!(p1, p2);
        assert!(dedupe.already_emitted(&key).unwrap());
    }

    #[test]
    fn aut242_long_keys_shared_prefix_distinct_paths() {
        let shared = "P".repeat(220);
        let key_a = format!(
            "UNCLASSIFIED|{shared}END_A|2026-01-01T00:00:00Z|2026-01-02T00:00:00Z"
        );
        let key_b = format!(
            "UNCLASSIFIED|{shared}END_B|2026-01-01T00:00:00Z|2026-01-02T00:00:00Z"
        );
        let td = TempDir::new().unwrap();
        let dedupe = FsFrictionClusterDedupe::new(td.path());
        let path_a = dedupe.path_for_key(&key_a);
        let path_b = dedupe.path_for_key(&key_b);
        assert_ne!(path_a, path_b);
        dedupe
            .mark_emitted(&key_a, &sample_hit(&key_a))
            .expect("a");
        dedupe
            .mark_emitted(&key_b, &sample_hit(&key_b))
            .expect("b");
        assert!(dedupe.already_emitted(&key_a).unwrap());
        assert!(dedupe.already_emitted(&key_b).unwrap());
    }

    #[test]
    fn aut242_truncation_utf8_boundary_no_panic() {
        let mut dedupe_key =
            String::from("UNCLASSIFIED|");
        dedupe_key.push('é');
        dedupe_key.push_str(&"x".repeat(280));
        dedupe_key.push_str("|2026-01-01T00:00:00Z|2026-01-02T00:00:00Z");
        let stem = stem_for_dedupe_key(&dedupe_key);
        let tmp_len = format!("{stem}.json.tmp").len();
        assert!(tmp_len <= MAX_FILENAME_BYTES);
        let _ = stem_for_dedupe_key(&dedupe_key);
    }

    #[test]
    fn aut247_cluster_filenames_bounded_128_bytes() {
        let raw = long_raw(400, "AUT247");
        let key = format!(
            "UNCLASSIFIED|{raw}|2026-01-01T00:00:00Z|2026-01-02T00:00:00Z"
        );
        let json_name = cluster_attestation_json_filename(&key);
        let stem = stem_for_dedupe_key(&key);
        assert!(json_name.len() <= MAX_CLUSTER_FILENAME_BYTES);
        assert!(format!("{stem}.json.tmp").len() <= MAX_CLUSTER_FILENAME_BYTES);
        let td = TempDir::new().unwrap();
        let dedupe = FsFrictionClusterDedupe::new(td.path());
        dedupe
            .mark_emitted(&key, &sample_hit(&key))
            .expect("mark_emitted acotado");
        let entry = fs::read_dir(td.path())
            .unwrap()
            .flatten()
            .find(|e| e.path().extension().and_then(|x| x.to_str()) == Some("json"))
            .expect("json escrito");
        let fname = entry.file_name();
        let fname_str = fname.to_string_lossy();
        assert!(fname_str.len() <= MAX_CLUSTER_FILENAME_BYTES);
    }

    #[test]
    fn aut242_raw_code_with_pipe_overlap_detection() {
        let key = "UNCLASSIFIED|line1|line2|2026-01-01T00:00:00Z|2026-01-02T00:00:00Z";
        let (code, raw, start, end) = parse_dedupe_key_segments(key).expect("parse");
        assert_eq!(code, "UNCLASSIFIED");
        assert_eq!(raw, "line1|line2");
        assert_eq!(start, "2026-01-01T00:00:00Z");
        assert_eq!(end, "2026-01-02T00:00:00Z");

        let td = TempDir::new().unwrap();
        let dedupe = FsFrictionClusterDedupe::new(td.path());
        let mut hit = sample_hit(key);
        hit.raw_code = Some(raw.to_string());
        hit.friction_code = code.to_string();
        dedupe.mark_emitted(key, &hit).expect("mark");
        assert!(dedupe.already_emitted(key).unwrap());
    }
}