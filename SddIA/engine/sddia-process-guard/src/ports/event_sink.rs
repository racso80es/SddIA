use crate::types::{ProcessFracturedDto, ProcessHeartbeatDto};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GuardSinkError {
    #[error("sink: {0}")]
    Emit(String),
}

pub trait GuardEventSinkPort: Send + Sync {
    fn emit_heartbeat(&self, event: &ProcessHeartbeatDto) -> Result<(), GuardSinkError>;
    fn emit_fractured(&self, event: &ProcessFracturedDto) -> Result<(), GuardSinkError>;
}