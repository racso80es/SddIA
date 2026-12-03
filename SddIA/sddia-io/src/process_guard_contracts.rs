//! DTOs ProcessHeartbeat / ProcessFractured (AUT-158 / AC-EVENTS).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProcessHeartbeatStatusDto {
    Running,
    Pulsing,
    IdleIo,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProcessHeartbeatDto {
    pub execution_id: String,
    pub process_name: String,
    pub phase: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub substep: Option<String>,
    pub status: ProcessHeartbeatStatusDto,
    pub last_activity_at: String,
    pub active_children_pids: Vec<u32>,
    pub io_bytes_delta: u64,
}

impl ProcessHeartbeatDto {
    pub const SCHEMA_ID: &'static str = "sddia.process.heartbeat";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FractureKindDto {
    ProcessStalled,
    LoopDetected,
    HardCapExceeded,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProcessFracturedDto {
    pub fracture_kind: FractureKindDto,
    pub execution_id: String,
    pub process_name: String,
    pub phase: String,
    pub last_heartbeat_at: String,
    pub resumable: bool,
    pub checkpoint_ref: String,
    pub tail_output: String,
}

impl ProcessFracturedDto {
    pub const SCHEMA_ID: &'static str = "sddia.process.fractured";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";
}

/// Catálogo schemas process guard: (schema_id, semver, stem).
pub fn process_schema_catalog() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        (
            ProcessHeartbeatDto::SCHEMA_ID,
            ProcessHeartbeatDto::SCHEMA_VERSION,
            "sddia.process.heartbeat",
        ),
        (
            ProcessFracturedDto::SCHEMA_ID,
            ProcessFracturedDto::SCHEMA_VERSION,
            "sddia.process.fractured",
        ),
    ]
}