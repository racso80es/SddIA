use crate::ports::process_tree::ProcessTreeProbePort;
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone, Default)]
pub struct FakeTreeProbe {
    inner: Arc<Mutex<FakeTreeState>>,
}

#[derive(Default, Clone)]
pub struct FakeTreeState {
    pub children: Vec<u32>,
    pub alive: bool,
    pub inert: bool,
    pub io_bytes: u64,
}

impl FakeTreeProbe {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_state(&self, f: impl FnOnce(&mut FakeTreeState)) {
        let mut g = self.lock_inner();
        f(&mut g);
    }

    fn lock_inner(&self) -> MutexGuard<'_, FakeTreeState> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl ProcessTreeProbePort for FakeTreeProbe {
    fn list_active_children(&self) -> Vec<u32> {
        self.lock_inner().children.clone()
    }

    fn tree_is_alive(&self, pids: &[u32]) -> bool {
        let g = self.lock_inner();
        g.alive && !pids.is_empty()
    }

    fn tree_is_inert(&self, pids: &[u32]) -> bool {
        let g = self.lock_inner();
        g.inert || pids.is_empty()
    }

    fn io_bytes_total(&self, _pids: &[u32]) -> u64 {
        self.lock_inner().io_bytes
    }
}