//! Escritura atómica síncrona con temporal hermano RAII.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use thiserror::Error;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Error)]
pub enum AtomicWriteError {
    #[error("io: {0}")]
    Io(String),
}

struct TempFileGuard {
    path: PathBuf,
    armed: bool,
}

impl TempFileGuard {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn random_tmp_name() -> String {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("w{:08x}.tmp", n ^ seq.rotate_left(17))
}

pub fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<(), AtomicWriteError> {
    let parent = path.parent().ok_or_else(|| AtomicWriteError::Io("sin parent".into()))?;
    fs::create_dir_all(parent).map_err(|e| AtomicWriteError::Io(e.to_string()))?;

    let tmp_name = random_tmp_name();
    assert!(
        tmp_name.len() <= 128,
        "temporal debe ser <= 128 B (ecryptfs)"
    );
    let tmp_path = parent.join(&tmp_name);

    let mut guard = TempFileGuard::new(tmp_path.clone());
    {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)
            .map_err(|e| AtomicWriteError::Io(e.to_string()))?;
        file.write_all(bytes)
            .map_err(|e| AtomicWriteError::Io(e.to_string()))?;
        file.sync_all()
            .map_err(|e| AtomicWriteError::Io(e.to_string()))?;
    }
    fs::rename(&tmp_path, path).map_err(|e| AtomicWriteError::Io(e.to_string()))?;
    guard.disarm();
    Ok(())
}

pub fn write_json_atomic(path: &Path, value: &serde_json::Value) -> Result<(), AtomicWriteError> {
    let mut body = serde_json::to_string_pretty(value)
        .map_err(|e| AtomicWriteError::Io(e.to_string()))?;
    body.push('\n');
    write_bytes_atomic(path, body.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use tempfile::TempDir;

    #[test]
    fn temp_name_within_128_bytes() {
        let name = random_tmp_name();
        assert!(name.len() <= 128);
        assert!(name.ends_with(".tmp"));
    }

    #[test]
    fn roundtrip_atomic_json() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("state.json");
        let v = serde_json::json!({"k": 1});
        write_json_atomic(&path, &v).unwrap();
        let read = fs::read_to_string(&path).unwrap();
        assert!(read.contains("\"k\""));
    }

    #[test]
    fn drop_cleans_temp_on_rename_failure() {
        let dir = TempDir::new().unwrap();
        let target = dir.path().join("final.json");
        let parent = dir.path();
        let tmp_path = parent.join(random_tmp_name());
        fs::write(&tmp_path, b"x").unwrap();
        let guard = TempFileGuard::new(tmp_path.clone());
        // no rename — drop debe borrar tmp
        drop(guard);
        assert!(!tmp_path.exists());
        let _unused: PathBuf = target;
    }
}