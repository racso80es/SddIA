//! Canal lateral memory-queries/ bajo telemetryRoot (AUT-308).
//! Layout: telemetryRoot/memory-queries/<YYYY-MM-DD>/<sample_id>.json

use crate::adapters::ledger_fs::telemetry_root_from_cumulo;
use crate::engine::window::utc_date_yyyy_mm_dd;
use crate::types::memory_usage::MemoryQuerySampleDto;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const MEMORY_QUERIES_REL: &str = "memory-queries";
pub const MAX_SAMPLE_BASENAME_BYTES: usize = 128;

#[derive(Debug, thiserror::Error)]
pub enum MemoryQueriesFsError {
    #[error("memory-queries fs: {0}")]
    Message(String),
}

pub fn memory_queries_dir(telemetry_root: &Path) -> PathBuf {
    telemetry_root.join(MEMORY_QUERIES_REL)
}

pub fn memory_queries_dir_from_repo(repo: &Path) -> Result<PathBuf, MemoryQueriesFsError> {
    let root = telemetry_root_from_cumulo(repo).ok_or_else(|| {
        MemoryQueriesFsError::Message("paths.telemetryRoot ausente en cumulo.paths.json".into())
    })?;
    Ok(memory_queries_dir(&root))
}

fn sanitize_sample_id(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
            out.push(c);
        } else {
            out.push('_');
        }
        if out.len() >= 100 {
            break;
        }
    }
    if out.is_empty() {
        out.push_str("sample");
    }
    out
}

fn basename_for_sample(sample_id: &str) -> String {
    let stem = sanitize_sample_id(sample_id);
    let mut name = format!("{stem}.json");
    if name.len() > MAX_SAMPLE_BASENAME_BYTES {
        let keep = MAX_SAMPLE_BASENAME_BYTES.saturating_sub(5);
        name = format!("{}.json", &stem[..stem.len().min(keep)]);
    }
    name
}

pub fn write_memory_query_sample(
    telemetry_root: &Path,
    sample_id: &str,
    sample: &MemoryQuerySampleDto,
) -> Result<PathBuf, MemoryQueriesFsError> {
    let date = utc_date_yyyy_mm_dd(&sample.observed_at_utc).ok_or_else(|| {
        MemoryQueriesFsError::Message(format!(
            "observed_at_utc inválido: {}",
            sample.observed_at_utc
        ))
    })?;
    let dir = memory_queries_dir(telemetry_root).join(&date);
    fs::create_dir_all(&dir).map_err(|e| MemoryQueriesFsError::Message(e.to_string()))?;
    let name = basename_for_sample(sample_id);
    if name.len() > MAX_SAMPLE_BASENAME_BYTES {
        return Err(MemoryQueriesFsError::Message(format!(
            "basename supera {MAX_SAMPLE_BASENAME_BYTES} B"
        )));
    }
    let path = dir.join(&name);
    let body = serde_json::to_vec_pretty(sample)
        .map_err(|e| MemoryQueriesFsError::Message(e.to_string()))?;
    atomic_write(&path, &body)?;
    Ok(path)
}

pub fn write_memory_query_sample_from_repo(
    repo: &Path,
    sample_id: &str,
    sample: &MemoryQuerySampleDto,
) -> Result<PathBuf, MemoryQueriesFsError> {
    let root = telemetry_root_from_cumulo(repo).ok_or_else(|| {
        MemoryQueriesFsError::Message("paths.telemetryRoot ausente en cumulo.paths.json".into())
    })?;
    write_memory_query_sample(&root, sample_id, sample)
}

/// Carga muestras con `observed_at_utc ∈ [since_utc, until_utc]` (ISO UTC lexicográfico).
pub fn load_memory_query_samples_in_window(
    telemetry_root: &Path,
    since_utc: &str,
    until_utc: &str,
) -> Result<Vec<MemoryQuerySampleDto>, MemoryQueriesFsError> {
    let root = memory_queries_dir(telemetry_root);
    let mut out = Vec::new();
    if !root.is_dir() {
        return Ok(out);
    }
    let since_date = utc_date_yyyy_mm_dd(since_utc).unwrap_or_else(|| since_utc[..since_utc.len().min(10)].to_string());
    let until_date = utc_date_yyyy_mm_dd(until_utc).unwrap_or_else(|| until_utc[..until_utc.len().min(10)].to_string());

    let mut day_dirs = Vec::new();
    for ent in fs::read_dir(&root).map_err(|e| MemoryQueriesFsError::Message(e.to_string()))? {
        let ent = ent.map_err(|e| MemoryQueriesFsError::Message(e.to_string()))?;
        let name = ent.file_name().to_string_lossy().to_string();
        if !ent.path().is_dir() {
            continue;
        }
        if name.len() == 10 && name.as_str() >= since_date.as_str() && name.as_str() <= until_date.as_str()
        {
            day_dirs.push(ent.path());
        }
    }
    day_dirs.sort();

    for day in day_dirs {
        let mut files = Vec::new();
        for ent in fs::read_dir(&day).map_err(|e| MemoryQueriesFsError::Message(e.to_string()))? {
            let ent = ent.map_err(|e| MemoryQueriesFsError::Message(e.to_string()))?;
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                files.push(path);
            }
        }
        files.sort();
        for path in files {
            let text = match fs::read_to_string(&path) {
                Ok(t) => t,
                Err(_) => continue,
            };
            let Ok(sample) = serde_json::from_str::<MemoryQuerySampleDto>(&text) else {
                continue;
            };
            if sample.observed_at_utc.as_str() >= since_utc
                && sample.observed_at_utc.as_str() <= until_utc
            {
                out.push(sample);
            }
        }
    }
    out.sort_by(|a, b| {
        a.observed_at_utc
            .cmp(&b.observed_at_utc)
            .then_with(|| a.execution_id.cmp(&b.execution_id))
    });
    Ok(out)
}

pub fn load_memory_query_samples_from_repo(
    repo: &Path,
    since_utc: &str,
    until_utc: &str,
) -> Result<Vec<MemoryQuerySampleDto>, MemoryQueriesFsError> {
    let root = telemetry_root_from_cumulo(repo).ok_or_else(|| {
        MemoryQueriesFsError::Message("paths.telemetryRoot ausente en cumulo.paths.json".into())
    })?;
    load_memory_query_samples_in_window(&root, since_utc, until_utc)
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), MemoryQueriesFsError> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| MemoryQueriesFsError::Message(e.to_string()))?;
    let tmp = path.with_extension("json.tmp");
    {
        let mut f =
            fs::File::create(&tmp).map_err(|e| MemoryQueriesFsError::Message(e.to_string()))?;
        f.write_all(bytes)
            .map_err(|e| MemoryQueriesFsError::Message(e.to_string()))?;
        f.sync_all()
            .map_err(|e| MemoryQueriesFsError::Message(e.to_string()))?;
    }
    fs::rename(&tmp, path).map_err(|e| MemoryQueriesFsError::Message(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn sample(at: &str) -> MemoryQuerySampleDto {
        MemoryQuerySampleDto {
            observed_at_utc: at.into(),
            execution_id: Some("e1".into()),
            process_name: Some("feature".into()),
            phase_name: Some("design".into()),
            agent: None,
            outcome: "inject".into(),
            memory_query_error: false,
            fragments_injected: 1,
            memory_tokens_injected: 8,
            duration_ms: 12,
            contract_id: None,
            contract_version: None,
            handshake_compatible: None,
            injected_anchors: vec![],
        }
    }

    #[test]
    fn write_and_load_window_filters() {
        let td = TempDir::new().unwrap();
        let root = td.path();
        write_memory_query_sample(root, "s-in", &sample("2026-12-20T10:00:00Z")).unwrap();
        write_memory_query_sample(root, "s-out", &sample("2026-12-19T10:00:00Z")).unwrap();
        let loaded = load_memory_query_samples_in_window(
            root,
            "2026-12-20T00:00:00Z",
            "2026-12-20T23:59:59Z",
        )
        .unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].memory_tokens_injected, 8);
        let path = root.join("memory-queries/2026-12-20/s-in.json");
        assert!(path.is_file());
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains("/home/"));
        assert!(!text.contains("C:\\"));
    }

    #[test]
    fn basename_respects_ecryptfs_cap() {
        let long = "x".repeat(200);
        let name = basename_for_sample(&long);
        assert!(name.len() <= MAX_SAMPLE_BASENAME_BYTES);
        assert!(name.ends_with(".json"));
    }
}
