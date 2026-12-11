//! Planificador de higiene TTL (`sweep_expired` → `maintain`) — invocador único AUT-220.

use std::time::{Duration, Instant};

use sddia_core::ports::event_manager::{
    EventManagerPort, MaintainResult, SweepExpiredResult, SweepPolicy,
};
use sddia_event_manager_host::is_store_lock_contention_message;

pub const HYGIENE_TICK_SECONDS: u64 = 30;
pub const HYGIENE_MAINTAIN_PURGE_THRESHOLD: u32 = 500;
pub const HYGIENE_MAINTAIN_INTERVAL_SECONDS: u64 = 3600;
pub const HYGIENE_PROCESSED_GRACE_TTL_S: u64 = 300;
pub const HYGIENE_BATCH_LIMIT: u32 = 500;
pub const HYGIENE_UNSUBSCRIBED_TTL_S: u64 = 300;

const BACKOFF_INITIAL_SECS: u64 = 5;
const BACKOFF_MAX_SECS: u64 = 60;

fn env_u64(key: &str, default: u64, min: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map(|n: u64| n.max(min))
        .unwrap_or(default)
}

fn env_u32(key: &str, default: u32, min: u32) -> u32 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.trim().parse::<u32>().ok())
        .map(|n: u32| n.max(min))
        .unwrap_or(default)
}

pub fn hygiene_tick_seconds() -> u64 {
    env_u64("SDDIA_EVENT_HYGIENE_SECONDS", HYGIENE_TICK_SECONDS, 5)
}

pub fn hygiene_maintain_purge_threshold() -> u32 {
    env_u32(
        "SDDIA_EVENT_HYGIENE_MAINTAIN_PURGE_THRESHOLD",
        HYGIENE_MAINTAIN_PURGE_THRESHOLD,
        1,
    )
}

pub fn hygiene_maintain_interval_seconds() -> u64 {
    env_u64(
        "SDDIA_EVENT_HYGIENE_MAINTAIN_INTERVAL_SECONDS",
        HYGIENE_MAINTAIN_INTERVAL_SECONDS,
        60,
    )
}

pub fn default_sweep_policy() -> SweepPolicy {
    SweepPolicy {
        processed_grace_ttl_s: env_u64(
            "SDDIA_EVENT_HYGIENE_PROCESSED_GRACE_TTL_S",
            HYGIENE_PROCESSED_GRACE_TTL_S,
            1,
        ),
        telemetry_max_ttl_s: 3600,
        dlq_ttl_s: 1_209_600,
        unsubscribed_ttl_s: env_u64(
            "SDDIA_EVENT_HYGIENE_UNSUBSCRIBED_TTL_S",
            HYGIENE_UNSUBSCRIBED_TTL_S,
            1,
        ),
        dlt_seal_ttl_s: 2_592_000,
        batch_limit: env_u32(
            "SDDIA_EVENT_HYGIENE_BATCH_LIMIT",
            HYGIENE_BATCH_LIMIT,
            1,
        ),
        purge_orphan_deliveries: true,
    }
}

pub fn batch_purged_count(sweep: &SweepExpiredResult) -> u32 {
    sweep
        .processed_purged
        .saturating_add(sweep.telemetry_purged)
        .saturating_add(sweep.dlq_purged)
        .saturating_add(sweep.unsubscribed_purged)
        .saturating_add(sweep.dlt_seals_purged)
        .saturating_add(sweep.orphan_deliveries_purged)
}

#[derive(Debug, Clone)]
pub struct HygieneClock {
    tick_secs: u64,
    maintain_purge_threshold: u32,
    maintain_interval_secs: u64,
    last_tick: Instant,
    last_maintain: Instant,
    purges_since_maintain: u32,
}

impl HygieneClock {
    pub fn new(now: Instant) -> Self {
        Self {
            tick_secs: hygiene_tick_seconds(),
            maintain_purge_threshold: hygiene_maintain_purge_threshold(),
            maintain_interval_secs: hygiene_maintain_interval_seconds(),
            last_tick: now
                .checked_sub(Duration::from_secs(hygiene_tick_seconds()))
                .unwrap_or(now),
            last_maintain: now,
            purges_since_maintain: 0,
        }
    }

    pub fn tick_due(&self, now: Instant) -> bool {
        now.duration_since(self.last_tick) >= Duration::from_secs(self.tick_secs)
    }

    pub fn mark_tick_ran(&mut self, now: Instant) {
        self.last_tick = now;
    }

    pub fn should_maintain(&self, now: Instant) -> bool {
        self.purges_since_maintain >= self.maintain_purge_threshold
            || now.duration_since(self.last_maintain)
                >= Duration::from_secs(self.maintain_interval_secs)
    }

    pub fn record_sweep(&mut self, sweep: &SweepExpiredResult) {
        self.purges_since_maintain = self
            .purges_since_maintain
            .saturating_add(batch_purged_count(sweep));
    }

    pub fn record_maintain(&mut self, now: Instant) {
        self.purges_since_maintain = 0;
        self.last_maintain = now;
    }

    pub fn purges_since_maintain(&self) -> u32 {
        self.purges_since_maintain
    }
}

#[derive(Debug, Clone)]
pub struct HygieneBackoff {
    current_secs: u64,
    hold_until: Option<Instant>,
}

impl HygieneBackoff {
    pub fn new() -> Self {
        Self {
            current_secs: 0,
            hold_until: None,
        }
    }

    pub fn active(&self, now: Instant) -> bool {
        self.hold_until
            .map(|t| now < t)
            .unwrap_or(false)
    }

    pub fn on_lock_contention(&mut self, now: Instant) {
        let next = if self.current_secs == 0 {
            BACKOFF_INITIAL_SECS
        } else {
            (self.current_secs.saturating_mul(2)).min(BACKOFF_MAX_SECS)
        };
        self.current_secs = next;
        self.hold_until = Some(now + Duration::from_secs(next));
    }

    pub fn reset_on_success(&mut self) {
        self.current_secs = 0;
        self.hold_until = None;
    }

    pub fn current_secs(&self) -> u64 {
        self.current_secs
    }
}

impl Default for HygieneBackoff {
    fn default() -> Self {
        Self::new()
    }
}

pub struct HygienePassOutcome {
    pub sweep: SweepExpiredResult,
    pub maintain: Option<MaintainResult>,
}

pub fn run_hygiene_pass(
    port: &dyn EventManagerPort,
    policy: &SweepPolicy,
    clock: &mut HygieneClock,
    now: Instant,
) -> Result<HygienePassOutcome, String> {
    let sweep = port.sweep_expired(policy.clone()).map_err(|e| e.to_string())?;
    clock.record_sweep(&sweep);
    let mut maintain = None;
    if clock.should_maintain(now) {
        let m = port.maintain().map_err(|e| e.to_string())?;
        clock.record_maintain(now);
        maintain = Some(m);
    }
    Ok(HygienePassOutcome { sweep, maintain })
}

pub fn classify_hygiene_error(err: &str) -> &'static str {
    if is_store_lock_contention_message(err) {
        "locked"
    } else {
        "error"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_core::ports::event_manager::EventManagerError;
    use std::sync::{Arc, Mutex};

    struct RecordingPort {
        inner: Arc<dyn EventManagerPort>,
        sweep_calls: Arc<Mutex<u32>>,
        maintain_calls: Arc<Mutex<u32>>,
    }

    impl RecordingPort {
        fn new() -> Self {
            Self {
                inner: sddia_event_manager_host::resolve_test_port().expect("test port"),
                sweep_calls: Arc::new(Mutex::new(0)),
                maintain_calls: Arc::new(Mutex::new(0)),
            }
        }
    }

    impl EventManagerPort for RecordingPort {
        fn handshake_version(
            &self,
            req: sddia_core::ports::event_manager::HandshakeVersionRequest,
        ) -> Result<sddia_core::ports::event_manager::HandshakeVersionResult, EventManagerError>
        {
            self.inner.handshake_version(req)
        }

        fn publish_ecst(
            &self,
            req: sddia_core::ports::event_manager::PublishEcstRequest,
        ) -> Result<sddia_core::ports::event_manager::PublishEcstResult, EventManagerError> {
            self.inner.publish_ecst(req)
        }

        fn get_event(
            &self,
            req: sddia_core::ports::event_manager::GetEventRequest,
        ) -> Result<sddia_core::ports::event_manager::GetEventResult, EventManagerError> {
            self.inner.get_event(req)
        }

        fn list_pending(
            &self,
            req: sddia_core::ports::event_manager::ListPendingRequest,
        ) -> Result<sddia_core::ports::event_manager::ListPendingResult, EventManagerError> {
            self.inner.list_pending(req)
        }

        fn claim_pending(
            &self,
            req: sddia_core::ports::event_manager::ClaimPendingRequest,
        ) -> Result<sddia_core::ports::event_manager::ClaimPendingResult, EventManagerError> {
            self.inner.claim_pending(req)
        }

        fn record_delivery(
            &self,
            req: sddia_core::ports::event_manager::RecordDeliveryRequest,
        ) -> Result<(), EventManagerError> {
            self.inner.record_delivery(req)
        }

        fn list_deliveries(
            &self,
            req: sddia_core::ports::event_manager::ListDeliveriesRequest,
        ) -> Result<sddia_core::ports::event_manager::ListDeliveriesResult, EventManagerError>
        {
            self.inner.list_deliveries(req)
        }

        fn list_events(
            &self,
            req: sddia_core::ports::event_manager::ListEventsRequest,
        ) -> Result<sddia_core::ports::event_manager::ListEventsResult, EventManagerError> {
            self.inner.list_events(req)
        }

        fn list_terminal_events(
            &self,
            req: sddia_core::ports::event_manager::ListTerminalEventsRequest,
        ) -> Result<sddia_core::ports::event_manager::ListEventsResult, EventManagerError> {
            self.inner.list_terminal_events(req)
        }

        fn list_dlq(
            &self,
            req: sddia_core::ports::event_manager::ListDlqRequest,
        ) -> Result<sddia_core::ports::event_manager::ListDlqResult, EventManagerError> {
            self.inner.list_dlq(req)
        }

        fn move_to_dlq(
            &self,
            req: sddia_core::ports::event_manager::MoveToDlqRequest,
        ) -> Result<(), EventManagerError> {
            self.inner.move_to_dlq(req)
        }

        fn replay_dlq(
            &self,
            req: sddia_core::ports::event_manager::ReplayDlqRequest,
        ) -> Result<(), EventManagerError> {
            self.inner.replay_dlq(req)
        }

        fn purge_event(
            &self,
            req: sddia_core::ports::event_manager::PurgeEventRequest,
        ) -> Result<(), EventManagerError> {
            self.inner.purge_event(req)
        }

        fn append_trace(
            &self,
            req: sddia_core::ports::event_manager::AppendTraceRequest,
        ) -> Result<(), EventManagerError> {
            self.inner.append_trace(req)
        }

        fn list_traces(
            &self,
            req: sddia_core::ports::event_manager::ListTracesRequest,
        ) -> Result<sddia_core::ports::event_manager::ListTracesResult, EventManagerError> {
            self.inner.list_traces(req)
        }

        fn seal_dlt(
            &self,
            req: sddia_core::ports::event_manager::SealDltRequest,
        ) -> Result<(), EventManagerError> {
            self.inner.seal_dlt(req)
        }

        fn get_dlt_seal(
            &self,
            req: sddia_core::ports::event_manager::GetDltSealRequest,
        ) -> Result<sddia_core::ports::event_manager::GetDltSealResult, EventManagerError> {
            self.inner.get_dlt_seal(req)
        }

        fn sweep_expired(
            &self,
            policy: SweepPolicy,
        ) -> Result<SweepExpiredResult, EventManagerError> {
            *self.sweep_calls.lock().unwrap() += 1;
            assert_eq!(policy.batch_limit, HYGIENE_BATCH_LIMIT);
            assert_eq!(policy.unsubscribed_ttl_s, HYGIENE_UNSUBSCRIBED_TTL_S);
            Ok(SweepExpiredResult {
                processed_purged: 0,
                telemetry_purged: 0,
                dlq_purged: 0,
                unsubscribed_purged: 0,
                dlt_seals_purged: 0,
                orphan_deliveries_purged: 0,
                has_more: false,
            })
        }

        fn maintain(&self) -> Result<MaintainResult, EventManagerError> {
            *self.maintain_calls.lock().unwrap() += 1;
            Ok(MaintainResult {
                supported: true,
                compacted: Some(false),
                parts_removed: None,
                shrink_to_fit: None,
            })
        }
    }

    #[test]
    fn maintain_not_called_under_purge_threshold_without_interval() {
        let now = Instant::now();
        let port = RecordingPort::new();
        let sweep_calls = Arc::clone(&port.sweep_calls);
        let maintain_calls = Arc::clone(&port.maintain_calls);
        let policy = default_sweep_policy();
        let mut clock = HygieneClock::new(now);
        clock.purges_since_maintain = 0;
        clock.last_maintain = now;
        let out = run_hygiene_pass(&port, &policy, &mut clock, now).expect("pass");
        assert_eq!(*sweep_calls.lock().unwrap(), 1);
        assert_eq!(*maintain_calls.lock().unwrap(), 0);
        assert!(out.maintain.is_none());
    }

    #[test]
    fn maintain_called_after_purge_threshold_in_order() {
        let now = Instant::now();
        let port = RecordingPort::new();
        let maintain_calls = Arc::clone(&port.maintain_calls);
        let policy = default_sweep_policy();
        let mut clock = HygieneClock::new(now);
        clock.purges_since_maintain = hygiene_maintain_purge_threshold();
        let out = run_hygiene_pass(&port, &policy, &mut clock, now).expect("pass");
        assert_eq!(*maintain_calls.lock().unwrap(), 1);
        assert!(out.maintain.is_some());
        assert_eq!(clock.purges_since_maintain(), 0);
    }

    #[test]
    fn backoff_exponential_and_reset() {
        let start = Instant::now();
        let mut b = HygieneBackoff::new();
        b.on_lock_contention(start);
        assert_eq!(b.current_secs(), 5);
        b.reset_on_success();
        assert_eq!(b.current_secs(), 0);
        b.on_lock_contention(start);
        assert_eq!(b.current_secs(), 5);
        b.on_lock_contention(start);
        assert_eq!(b.current_secs(), 10);
        b.on_lock_contention(start);
        assert_eq!(b.current_secs(), 20);
        b.on_lock_contention(start);
        assert_eq!(b.current_secs(), 40);
        b.on_lock_contention(start);
        assert_eq!(b.current_secs(), 60);
        b.on_lock_contention(start);
        assert_eq!(b.current_secs(), 60);
    }

    #[test]
    fn lock_message_classified() {
        assert_eq!(
            classify_hygiene_error("Database already open"),
            "locked"
        );
        assert_eq!(classify_hygiene_error("other"), "error");
    }
}