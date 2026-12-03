use chrono::Utc;
use sddia_process_guard::ports::clock::ClockPort;
use std::time::Instant;

pub struct SystemClock {
    start: Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl ClockPort for SystemClock {
    fn now_utc(&self) -> String {
        Utc::now().to_rfc3339()
    }

    fn monotonic_secs(&self) -> u64 {
        self.start.elapsed().as_secs()
    }
}