//! Emisión schemars de DTOs process guard (paridad AUT-158 / AUT-159).

use crate::process_guard_contracts::{
    LoopFingerprintDto, ProcessFracturedDto, ProcessHeartbeatDto,
};
use schemars::schema_for;
use serde_json::Value;

pub fn emit_process_heartbeat_schema() -> Value {
    serde_json::to_value(schema_for!(ProcessHeartbeatDto)).unwrap_or(Value::Null)
}

pub fn emit_process_fractured_schema() -> Value {
    serde_json::to_value(schema_for!(ProcessFracturedDto)).unwrap_or(Value::Null)
}

pub fn emit_process_loop_fingerprint_schema() -> Value {
    serde_json::to_value(schema_for!(LoopFingerprintDto)).unwrap_or(Value::Null)
}
