//! DTOs ProcessHeartbeat / ProcessFractured / LoopFingerprint (AUT-158 / AUT-159).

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

/// Huella de progreso por paso (AUT-159 / L-FINGERPRINT).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LoopFingerprintDto {
    pub phase: String,
    pub action_id: String,
    pub exit_code: i32,
    pub error_fingerprint: String,
    pub workspace_state_digest: String,
}

impl LoopFingerprintDto {
    pub const SCHEMA_ID: &'static str = "sddia.process.loop-fingerprint";
    pub const SCHEMA_VERSION: &'static str = "1.0.0";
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
    /// Obligatorio en runtime cuando `fracture_kind == loop_detected` (SemVer 1.1.0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeated_fingerprints: Option<Vec<LoopFingerprintDto>>,
}

impl ProcessFracturedDto {
    pub const SCHEMA_ID: &'static str = "sddia.process.fractured";
    pub const SCHEMA_VERSION: &'static str = "1.1.0";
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
        (
            LoopFingerprintDto::SCHEMA_ID,
            LoopFingerprintDto::SCHEMA_VERSION,
            "sddia.process.loop-fingerprint",
        ),
    ]
}
