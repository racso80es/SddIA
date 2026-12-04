use crate::ports::telemetry_source::{TelemetrySourceError, TelemetrySourcePort};
use sddia_io::ProcessExecutionTelemetryDto;
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct FakeTelemetrySource {
    rows: Arc<Vec<ProcessExecutionTelemetryDto>>,
}

impl FakeTelemetrySource {
    pub fn new(rows: Vec<ProcessExecutionTelemetryDto>) -> Self {
        Self {
            rows: Arc::new(rows),
        }
    }
}

impl TelemetrySourcePort for FakeTelemetrySource {
    fn load_executions(&self) -> Result<Vec<ProcessExecutionTelemetryDto>, TelemetrySourceError> {
        Ok((*self.rows).clone())
    }
}
