use sddia_io::ProcessExecutionTelemetryDto;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TelemetrySourceError {
    #[error("telemetry source: {0}")]
    Message(String),
}

pub trait TelemetrySourcePort: Send + Sync {
    /// Lectura determinista. Orden recomendado: finished_at_utc asc, execution_id asc.
    fn load_executions(&self) -> Result<Vec<ProcessExecutionTelemetryDto>, TelemetrySourceError>;
}
