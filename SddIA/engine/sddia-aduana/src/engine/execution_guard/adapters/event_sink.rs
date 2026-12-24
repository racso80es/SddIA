use chrono::Utc;
use sddia_io::ProcessFracturedDto;
use sddia_io::ProcessHeartbeatDto;
use sddia_process_guard::ports::event_sink::{GuardEventSinkPort, GuardSinkError};
use serde_json::json;
use std::path::PathBuf;
use std::sync::Mutex;
use uuid::Uuid;

/// Snapshot en RAM para inspección/tests (heartbeats / fracturas).
#[derive(Default)]
struct RamSnapshot {
    last_heartbeat: Option<ProcessHeartbeatDto>,
    last_fractured: Option<ProcessFracturedDto>,
}

/// Sink productivo: RAM + publicación real de `Process_Fractured` en EDA pending.
pub struct EdaGuardEventSink {
    repo: PathBuf,
    ram: Mutex<RamSnapshot>,
}

impl EdaGuardEventSink {
    pub fn new(repo: PathBuf) -> Self {
        Self {
            repo,
            ram: Mutex::new(RamSnapshot::default()),
        }
    }

    pub fn last_fractured(&self) -> Option<ProcessFracturedDto> {
        self.ram
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .last_fractured
            .clone()
    }
}

impl GuardEventSinkPort for EdaGuardEventSink {
    fn emit_heartbeat(&self, event: &ProcessHeartbeatDto) -> Result<(), GuardSinkError> {
        let mut g = self.ram.lock().unwrap_or_else(|e| e.into_inner());
        g.last_heartbeat = Some(event.clone());
        Ok(())
    }

    fn emit_fractured(&self, event: &ProcessFracturedDto) -> Result<(), GuardSinkError> {
        {
            let mut g = self.ram.lock().unwrap_or_else(|e| e.into_inner());
            g.last_fractured = Some(event.clone());
        }
        let payload = serde_json::to_value(event)
            .map_err(|e| GuardSinkError::Emit(format!("fractured serde: {e}")))?;
        let event_id = Uuid::new_v4().to_string();
        let correlation_id = event.execution_id.clone();
        let mut stamped = json!({
            "event_id": event_id,
            "event_type": "Process_Fractured",
            "timestamp": Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            "emitter_agent": "execute-process",
            "correlation_id": correlation_id,
            "payload": payload,
            "delivery_state": {},
        });
        crate::engine::ports::ports()
            .stamp_published_event(&self.repo, &mut stamped)
            .map_err(|e| GuardSinkError::Emit(format!("stamp Process_Fractured: {e}")))?;
        crate::engine::ports::ports()
            .publish_ecst(&self.repo, "pending", &stamped)
            .map_err(|e| GuardSinkError::Emit(format!("publish Process_Fractured: {e}")))?;
        Ok(())
    }
}

/// Sink RAM únicamente (harness locales).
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