//! Emisión schemars ProcessExecutionTelemetry (AUT-163).

use crate::execution_telemetry_contracts::ProcessExecutionTelemetryDto;
use schemars::schema_for;
use serde_json::Value;

pub fn emit_process_execution_telemetry_schema() -> Value {
    serde_json::to_value(schema_for!(ProcessExecutionTelemetryDto)).unwrap_or(Value::Null)
}

#[cfg(test)]
mod emit_disk_tests {
    use super::*;

    #[test]
    fn dump_schema_when_env_set() {
        if std::env::var("SDDIA_DUMP_EXECUTION_TELEMETRY_SCHEMA").is_ok() {
            println!(
                "{}",
                serde_json::to_string_pretty(&emit_process_execution_telemetry_schema()).unwrap()
            );
        }
    }
}