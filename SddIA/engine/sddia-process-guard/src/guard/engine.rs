use crate::config::GuardConfig;
use crate::guard::hard_cap;
use crate::guard::loop_detect::LoopWindow;
use crate::guard::stall::{should_stall, StallVerdict};
use crate::ports::clock::ClockPort;
use crate::ports::event_sink::{GuardEventSinkPort, GuardSinkError};
use crate::ports::execution_guard::{
    ActivitySignal, ExecutionGuardPort, GuardError, PulseInput, PulseOutcome, StepInput,
    StepOutcome,
};
use crate::ports::heartbeat_store::{GuardStoreError, HeartbeatStorePort};
use crate::ports::process_tree::ProcessTreeProbePort;
use crate::ports::state_digest::{DigestContext, DigestError, StateDigestPort};
use crate::types::{
    FractureKindDto, LoopFingerprintDto, ProcessFracturedDto, ProcessHeartbeatDto,
    ProcessHeartbeatStatusDto,
};

pub struct ExecutionGuardEngine<C, T, H, E, D>
where
    C: ClockPort,
    T: ProcessTreeProbePort,
    H: HeartbeatStorePort,
    E: GuardEventSinkPort,
    D: StateDigestPort,
{
    clock: C,
    tree: T,
    store: H,
    sink: E,
    digest: D,
    config: GuardConfig,
    execution_id: String,
    process_name: String,
    phase: String,
    substep: Option<String>,
    checkpoint_ref: String,
    execution_start_mono: u64,
    last_activity_mono: u64,
    last_periodic_emit_mono: u64,
    last_io_total: u64,
    last_heartbeat_at_utc: String,
    tail_output: String,
    fractured: bool,
    loop_window: LoopWindow,
}

impl<C, T, H, E, D> ExecutionGuardEngine<C, T, H, E, D>
where
    C: ClockPort,
    T: ProcessTreeProbePort,
    H: HeartbeatStorePort,
    E: GuardEventSinkPort,
    D: StateDigestPort,
{
    pub fn new(
        clock: C,
        tree: T,
        store: H,
        sink: E,
        digest: D,
        config: GuardConfig,
        execution_id: String,
        process_name: String,
        checkpoint_ref: String,
        initial_phase: String,
    ) -> Self {
        let now_mono = clock.monotonic_secs();
        let now_utc = clock.now_utc();
        Self {
            clock,
            tree,
            store,
            sink,
            digest,
            config,
            execution_id,
            process_name,
            phase: initial_phase,
            substep: None,
            checkpoint_ref,
            execution_start_mono: now_mono,
            last_activity_mono: now_mono,
            last_periodic_emit_mono: now_mono,
            last_io_total: 0,
            last_heartbeat_at_utc: now_utc,
            tail_output: String::new(),
            fractured: false,
            loop_window: LoopWindow::default(),
        }
    }

    fn truncate_tail(s: &str, max: usize) -> String {
        if s.len() <= max {
            return s.to_string();
        }
        let start = s.len().saturating_sub(max);
        s[start..].to_string()
    }

    fn map_store(e: GuardStoreError) -> GuardError {
        GuardError::Store(e.to_string())
    }

    fn map_sink(e: GuardSinkError) -> GuardError {
        GuardError::Sink(e.to_string())
    }

    fn map_digest(e: DigestError) -> GuardError {
        GuardError::Digest(e.to_string())
    }

    fn build_heartbeat(&self, status: ProcessHeartbeatStatusDto, io_delta: u64) -> ProcessHeartbeatDto {
        let pids = self.tree.list_active_children();
        ProcessHeartbeatDto {
            execution_id: self.execution_id.clone(),
            process_name: self.process_name.clone(),
            phase: self.phase.clone(),
            substep: self.substep.clone(),
            status,
            last_activity_at: self.last_heartbeat_at_utc.clone(),
            active_children_pids: pids,
            io_bytes_delta: io_delta,
        }
    }

    fn emit_and_store(&self, hb: &ProcessHeartbeatDto) -> Result<(), GuardError> {
        self.store.write_atomic(hb).map_err(Self::map_store)?;
        self.sink.emit_heartbeat(hb).map_err(Self::map_sink)?;
        Ok(())
    }

    fn refresh_io_delta(&mut self) -> u64 {
        let pids = self.tree.list_active_children();
        let total = self.tree.io_bytes_total(&pids);
        let delta = total.saturating_sub(self.last_io_total);
        if total >= self.last_io_total {
            self.last_io_total = total;
        }
        delta
    }

    fn resolve_digest(&self, input: &StepInput) -> Result<String, GuardError> {
        if let Some(injected) = input.injected_workspace_digest.as_ref() {
            return Ok(injected.clone());
        }
        let ctx = DigestContext {
            execution_id: self.execution_id.clone(),
            process_name: self.process_name.clone(),
            workspace_ref: self.checkpoint_ref.clone(),
            phase: input.phase.clone(),
        };
        self.digest
            .workspace_state_digest(&ctx)
            .map_err(Self::map_digest)
    }

    fn emit_fracture(
        &self,
        kind: FractureKindDto,
        repeated: Option<Vec<LoopFingerprintDto>>,
    ) -> Result<ProcessFracturedDto, GuardError> {
        let event = ProcessFracturedDto {
            fracture_kind: kind,
            execution_id: self.execution_id.clone(),
            process_name: self.process_name.clone(),
            phase: self.phase.clone(),
            last_heartbeat_at: self.last_heartbeat_at_utc.clone(),
            resumable: true,
            checkpoint_ref: self.checkpoint_ref.clone(),
            tail_output: self.tail_output.clone(),
            repeated_fingerprints: repeated,
        };
        self.sink.emit_fractured(&event).map_err(Self::map_sink)?;
        Ok(event)
    }
}

impl<C, T, H, E, D> ExecutionGuardPort for ExecutionGuardEngine<C, T, H, E, D>
where
    C: ClockPort,
    T: ProcessTreeProbePort,
    H: HeartbeatStorePort,
    E: GuardEventSinkPort,
    D: StateDigestPort,
{
    fn pulse(&mut self, input: PulseInput) -> Result<PulseOutcome, GuardError> {
        if self.fractured {
            return Ok(PulseOutcome {
                heartbeat_emitted: false,
                io_bytes_delta: 0,
            });
        }

        self.phase = input.phase;
        self.substep = input.substep;
        if let Some(tail) = input.tail_hint.as_deref() {
            self.tail_output = Self::truncate_tail(tail, self.config.tail_output_max_bytes);
        }

        let now_mono = self.clock.monotonic_secs();
        let io_delta = self.refresh_io_delta();
        let mut renew_activity = false;

        match input.signal {
            ActivitySignal::PhaseChanged => {
                renew_activity = true;
            }
            ActivitySignal::IoObserved => {
                if io_delta > 0 {
                    renew_activity = true;
                }
            }
            ActivitySignal::Periodic => {}
        }

        if renew_activity {
            self.last_activity_mono = now_mono;
            self.last_heartbeat_at_utc = self.clock.now_utc();
        }

        let periodic_due = now_mono.saturating_sub(self.last_periodic_emit_mono)
            >= self.config.heartbeat_interval_secs;
        let should_emit = renew_activity
            || matches!(input.signal, ActivitySignal::Periodic) && periodic_due
            || periodic_due;

        if !should_emit {
            return Ok(PulseOutcome {
                heartbeat_emitted: false,
                io_bytes_delta: io_delta,
            });
        }

        self.last_periodic_emit_mono = now_mono;
        let status = if renew_activity {
            ProcessHeartbeatStatusDto::Running
        } else if io_delta > 0 {
            ProcessHeartbeatStatusDto::IdleIo
        } else {
            ProcessHeartbeatStatusDto::Pulsing
        };
        if renew_activity {
            self.last_heartbeat_at_utc = self.clock.now_utc();
        }
        let hb = self.build_heartbeat(status, io_delta);
        self.emit_and_store(&hb)?;

        Ok(PulseOutcome {
            heartbeat_emitted: true,
            io_bytes_delta: io_delta,
        })
    }

    fn record_step(&mut self, input: StepInput) -> Result<StepOutcome, GuardError> {
        if self.fractured {
            let digest = input
                .injected_workspace_digest
                .clone()
                .unwrap_or_else(|| "fractured".into());
            return Ok(StepOutcome {
                fingerprint: LoopFingerprintDto {
                    phase: input.phase,
                    action_id: input.action_id,
                    exit_code: input.exit_code,
                    error_fingerprint: input.error_fingerprint,
                    workspace_state_digest: digest,
                },
                streak: self.loop_window.streak(),
                loop_fracture_pending: true,
            });
        }

        self.phase = input.phase.clone();
        if let Some(tail) = input.tail_hint.as_deref() {
            self.tail_output = Self::truncate_tail(tail, self.config.tail_output_max_bytes);
        }

        let workspace_state_digest = self.resolve_digest(&input)?;
        let fingerprint = LoopFingerprintDto {
            phase: input.phase,
            action_id: input.action_id,
            exit_code: input.exit_code,
            error_fingerprint: input.error_fingerprint,
            workspace_state_digest,
        };
        self.loop_window.record(fingerprint.clone(), &self.config);

        Ok(StepOutcome {
            fingerprint,
            streak: self.loop_window.streak(),
            loop_fracture_pending: self.loop_window.pending(),
        })
    }

    fn check_fracture(&mut self) -> Result<Option<ProcessFracturedDto>, GuardError> {
        if self.fractured {
            return Ok(None);
        }
        let now_mono = self.clock.monotonic_secs();

        if hard_cap::hard_cap_exceeded(self.execution_start_mono, now_mono, &self.config) {
            let fractured = self.emit_fracture(FractureKindDto::HardCapExceeded, None)?;
            self.fractured = true;
            return Ok(Some(fractured));
        }

        match should_stall(self.last_activity_mono, now_mono, &self.tree, &self.config) {
            StallVerdict::Ok => {}
            StallVerdict::RenewObservation => {
                self.last_activity_mono = now_mono;
            }
            StallVerdict::Stall => {
                let fractured = self.emit_fracture(FractureKindDto::ProcessStalled, None)?;
                self.fractured = true;
                return Ok(Some(fractured));
            }
        }

        if self.loop_window.pending() {
            let repeated = Some(self.loop_window.window_for_emit(&self.config));
            let fractured = self.emit_fracture(FractureKindDto::LoopDetected, repeated)?;
            self.fractured = true;
            return Ok(Some(fractured));
        }

        Ok(None)
    }
}
