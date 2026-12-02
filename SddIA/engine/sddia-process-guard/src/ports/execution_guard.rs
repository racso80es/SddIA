use crate::types::ProcessFracturedDto;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GuardError {
    #[error("store: {0}")]
    Store(String),
    #[error("sink: {0}")]
    Sink(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivitySignal {
    PhaseChanged,
    IoObserved,
    Periodic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PulseInput {
    pub execution_id: String,
    pub process_name: String,
    pub phase: String,
    pub substep: Option<String>,
    pub signal: ActivitySignal,
    pub tail_hint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PulseOutcome {
    pub heartbeat_emitted: bool,
    pub io_bytes_delta: u64,
}

pub trait ExecutionGuardPort: Send {
    fn pulse(&mut self, input: PulseInput) -> Result<PulseOutcome, GuardError>;
    fn check_fracture(&mut self) -> Result<Option<ProcessFracturedDto>, GuardError>;
}