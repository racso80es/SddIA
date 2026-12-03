use crate::ports::clock::ClockPort;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub struct FakeClock {
    mono: Arc<AtomicU64>,
    utc_base: Arc<String>,
}

impl FakeClock {
    pub fn new(utc_base: impl Into<String>) -> Self {
        Self {
            mono: Arc::new(AtomicU64::new(0)),
            utc_base: Arc::new(utc_base.into()),
        }
    }

    pub fn advance_secs(&self, n: u64) {
        self.mono.fetch_add(n, Ordering::SeqCst);
    }
}

impl ClockPort for FakeClock {
    fn now_utc(&self) -> String {
        let secs = self.mono.load(Ordering::SeqCst);
        format!("{}+{secs}s", self.utc_base.trim_end_matches('Z'))
    }

    fn monotonic_secs(&self) -> u64 {
        self.mono.load(Ordering::SeqCst)
    }
}