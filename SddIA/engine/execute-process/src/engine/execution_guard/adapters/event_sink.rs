use sddia_io::ProcessFracturedDto;
use sddia_io::ProcessHeartbeatDto;
use sddia_process_guard::ports::event_sink::{GuardEventSinkPort, GuardSinkError};

/// Sink productivo mínimo — registra en memoria de sesión; fan-out EDA opt-in posterior.
#[derive(Default)]
pub struct SessionEventSink {
    pub last_heartbeat: std::sync::Mutex<Option<ProcessHeartbeatDto>>,
    pub last_fractured: std::sync::Mutex<Option<ProcessFracturedDto>>,
}

impl SessionEventSink {
    pub fn new() -> Self {
        Self::default()
    }
}

impl GuardEventSinkPort for SessionEventSink {
    fn emit_heartbeat(&self, event: &ProcessHeartbeatDto) -> Result<(), GuardSinkError> {
        let mut g = self
            .last_heartbeat
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *g = Some(event.clone());
        Ok(())
    }

    fn emit_fractured(&self, event: &ProcessFracturedDto) -> Result<(), GuardSinkError> {
        let mut g = self
            .last_fractured
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *g = Some(event.clone());
        Ok(())
    }
}