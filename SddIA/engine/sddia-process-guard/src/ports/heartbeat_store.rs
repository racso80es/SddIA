use crate::types::ProcessHeartbeatDto;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GuardStoreError {
    #[error("store: {0}")]
    Io(String),
}

pub trait HeartbeatStorePort: Send + Sync {
    fn write_atomic(&self, heartbeat: &ProcessHeartbeatDto) -> Result<(), GuardStoreError>;
    fn read(&self) -> Result<Option<ProcessHeartbeatDto>, GuardStoreError>;
}