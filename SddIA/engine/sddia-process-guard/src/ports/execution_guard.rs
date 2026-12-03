use crate::types::{LoopFingerprintDto, ProcessFracturedDto};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GuardError {
    #[error("store: {0}")]
    Store(String),
    #[error("sink: {0}")]
    Sink(String),
    #[error("digest: {0}")]
    Digest(String),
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepInput {
    pub phase: String,
    pub action_id: String,
    pub exit_code: i32,
    pub error_fingerprint: String,
    pub tail_hint: Option<String>,
    /// Si `Some`, el motor lo usa como `workspace_state_digest` sin llamar al puerto base.
    pub injected_workspace_digest: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepOutcome {
    pub fingerprint: LoopFingerprintDto,
    pub streak: u32,
    pub loop_fracture_pending: bool,
}

pub trait ExecutionGuardPort: Send {
    fn pulse(&mut self, input: PulseInput) -> Result<PulseOutcome, GuardError>;
    fn record_step(&mut self, input: StepInput) -> Result<StepOutcome, GuardError>;
    fn check_fracture(&mut self) -> Result<Option<ProcessFracturedDto>, GuardError>;
}
