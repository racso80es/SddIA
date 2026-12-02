use crate::ports::event_sink::{GuardEventSinkPort, GuardSinkError};
use crate::types::{ProcessFracturedDto, ProcessHeartbeatDto};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone, Default)]
pub struct FakeEventSink {
    heartbeats: Arc<Mutex<Vec<ProcessHeartbeatDto>>>,
    fractured: Arc<Mutex<Vec<ProcessFracturedDto>>>,
}

impl FakeEventSink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn heartbeats(&self) -> Vec<ProcessHeartbeatDto> {
        self.lock_hb().clone()
    }

    pub fn fractured(&self) -> Vec<ProcessFracturedDto> {
        self.lock_frac().clone()
    }

    fn lock_hb(&self) -> MutexGuard<'_, Vec<ProcessHeartbeatDto>> {
        self.heartbeats.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock_frac(&self) -> MutexGuard<'_, Vec<ProcessFracturedDto>> {
        self.fractured.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl GuardEventSinkPort for FakeEventSink {
    fn emit_heartbeat(&self, event: &ProcessHeartbeatDto) -> Result<(), GuardSinkError> {
        self.lock_hb().push(event.clone());
        Ok(())
    }

    fn emit_fractured(&self, event: &ProcessFracturedDto) -> Result<(), GuardSinkError> {
        self.lock_frac().push(event.clone());
        Ok(())
    }
}