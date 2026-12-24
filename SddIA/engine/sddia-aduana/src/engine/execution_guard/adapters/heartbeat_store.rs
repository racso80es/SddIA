use sddia_io::ProcessHeartbeatDto;
use sddia_process_guard::ports::heartbeat_store::{GuardStoreError, HeartbeatStorePort};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

pub struct FsHeartbeatStore {
    heartbeat_path: PathBuf,
}

impl FsHeartbeatStore {
    pub fn new(workspace_dir: PathBuf) -> Self {
        Self {
            heartbeat_path: workspace_dir.join("heartbeat.json"),
        }
    }
}

impl HeartbeatStorePort for FsHeartbeatStore {
    fn write_atomic(&self, heartbeat: &ProcessHeartbeatDto) -> Result<(), GuardStoreError> {
        let parent = self
            .heartbeat_path
            .parent()
            .ok_or_else(|| GuardStoreError::Io("sin parent".into()))?;
        fs::create_dir_all(parent).map_err(|e| GuardStoreError::Io(e.to_string()))?;
        let tmp = self.heartbeat_path.with_extension("json.tmp");
        let body = serde_json::to_string_pretty(heartbeat)
            .map_err(|e| GuardStoreError::Io(e.to_string()))?;
        let mut f = fs::File::create(&tmp).map_err(|e| GuardStoreError::Io(e.to_string()))?;
        f.write_all(body.as_bytes())
            .map_err(|e| GuardStoreError::Io(e.to_string()))?;
        f.sync_all().map_err(|e| GuardStoreError::Io(e.to_string()))?;
        fs::rename(&tmp, &self.heartbeat_path).map_err(|e| GuardStoreError::Io(e.to_string()))?;
        Ok(())
    }

    fn read(&self) -> Result<Option<ProcessHeartbeatDto>, GuardStoreError> {
        if !self.heartbeat_path.is_file() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&self.heartbeat_path)
            .map_err(|e| GuardStoreError::Io(e.to_string()))?;
        let hb: ProcessHeartbeatDto =
            serde_json::from_str(&raw).map_err(|e| GuardStoreError::Io(e.to_string()))?;
        Ok(Some(hb))
    }
}