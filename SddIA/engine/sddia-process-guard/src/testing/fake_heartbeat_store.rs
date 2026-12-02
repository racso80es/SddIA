use crate::ports::heartbeat_store::{GuardStoreError, HeartbeatStorePort};
use crate::types::ProcessHeartbeatDto;
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone, Default)]
pub struct FakeHeartbeatStore {
    last: Arc<Mutex<Option<ProcessHeartbeatDto>>>,
}

impl FakeHeartbeatStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock_last(&self) -> MutexGuard<'_, Option<ProcessHeartbeatDto>> {
        self.last.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl HeartbeatStorePort for FakeHeartbeatStore {
    fn write_atomic(&self, heartbeat: &ProcessHeartbeatDto) -> Result<(), GuardStoreError> {
        *self.lock_last() = Some(heartbeat.clone());
        Ok(())
    }

    fn read(&self) -> Result<Option<ProcessHeartbeatDto>, GuardStoreError> {
        Ok(self.lock_last().clone())
    }
}