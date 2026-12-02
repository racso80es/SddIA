//! Núcleo de decisión `ExecutionGuardPort` — sin std::fs/process/SystemTime/Instant en decisión.

pub mod config;
pub mod guard;
pub mod ports;
pub mod testing;
pub mod types;

pub use config::GuardConfig;
pub use guard::engine::ExecutionGuardEngine;
pub use ports::execution_guard::{ActivitySignal, ExecutionGuardPort, PulseInput, PulseOutcome};
pub use sddia_io::{ProcessFracturedDto, ProcessHeartbeatDto};

#[cfg(test)]
mod acceptance_tests {
    use super::*;
    use crate::testing::fake_clock::FakeClock;
    use crate::testing::fake_event_sink::FakeEventSink;
    use crate::testing::fake_heartbeat_store::FakeHeartbeatStore;
    use crate::testing::fake_tree_probe::FakeTreeProbe;
    use crate::ports::heartbeat_store::HeartbeatStorePort;
    use sddia_io::FractureKindDto;

    fn sample_engine(
        clock: FakeClock,
        tree: FakeTreeProbe,
        store: FakeHeartbeatStore,
        sink: FakeEventSink,
        config: GuardConfig,
    ) -> ExecutionGuardEngine<FakeClock, FakeTreeProbe, FakeHeartbeatStore, FakeEventSink> {
        ExecutionGuardEngine::new(
            clock,
            tree,
            store,
            sink,
            config,
            "exec-1".into(),
            "feature".into(),
            ".SddIA/workspaces/feature/exec-1/".into(),
            "bootstrap".into(),
        )
    }

    fn pulse_phase(engine: &mut impl ExecutionGuardPort, phase: &str) {
        let _ = engine.pulse(PulseInput {
            execution_id: "exec-1".into(),
            process_name: "feature".into(),
            phase: phase.into(),
            substep: None,
            signal: ActivitySignal::PhaseChanged,
            tail_hint: None,
        });
    }

    fn pulse_io(engine: &mut impl ExecutionGuardPort, phase: &str) {
        let _ = engine.pulse(PulseInput {
            execution_id: "exec-1".into(),
            process_name: "feature".into(),
            phase: phase.into(),
            substep: None,
            signal: ActivitySignal::IoObserved,
            tail_hint: None,
        });
    }

    /// AC-RENEW — actividad IO evita fractura tras umbral.
    #[test]
    fn ac_renew_io_pulses_prevent_stall() {
        let clock = FakeClock::new("2026-12-02T12:00:00Z");
        let tree = FakeTreeProbe::new();
        tree.with_state(|s| {
            s.children = vec![42];
            s.alive = true;
            s.inert = false;
            s.io_bytes = 0;
        });
        let store = FakeHeartbeatStore::new();
        let sink = FakeEventSink::new();
        let config = GuardConfig::fast_stall_for_tests(60);
        let mut engine = sample_engine(clock.clone(), tree.clone(), store, sink, config);

        pulse_phase(&mut engine, "Ejecución");
        for step in 1..=4 {
            clock.advance_secs(20);
            tree.with_state(|s| s.io_bytes = step * 100);
            pulse_io(&mut engine, "Ejecución");
        }
        clock.advance_secs(20);
        let frac = engine.check_fracture().expect("check");
        assert!(frac.is_none(), "renovación por IO: {:?}", frac);
    }

    /// AC-STALL — silencio + árbol inerte → process_stalled.
    #[test]
    fn ac_stall_inert_tree_fractures() {
        let clock = FakeClock::new("2026-12-02T12:00:00Z");
        let tree = FakeTreeProbe::new();
        tree.with_state(|s| {
            s.children = vec![99];
            s.alive = false;
            s.inert = true;
        });
        let store = FakeHeartbeatStore::new();
        let sink = FakeEventSink::new();
        let config = GuardConfig::fast_stall_for_tests(60);
        let mut engine = sample_engine(clock.clone(), tree, store.clone(), sink.clone(), config);

        pulse_phase(&mut engine, "Ejecución");
        clock.advance_secs(61);
        let frac = engine.check_fracture().expect("check").expect("stall");
        assert_eq!(frac.fracture_kind, FractureKindDto::ProcessStalled);
        assert!(frac.resumable);
        assert!(!frac.checkpoint_ref.is_empty());
        assert_eq!(sink.fractured().len(), 1);
        assert!(store.read().unwrap().is_some());
    }

    /// AC-EVENTS — sink captura heartbeat y fractured.
    #[test]
    fn ac_events_sink_captures_payloads() {
        let clock = FakeClock::new("2026-12-02T12:00:00Z");
        let tree = FakeTreeProbe::new();
        let store = FakeHeartbeatStore::new();
        let sink = FakeEventSink::new();
        let config = GuardConfig::default();
        let mut engine = sample_engine(clock, tree, store, sink.clone(), config);
        let out = engine
            .pulse(PulseInput {
                execution_id: "exec-1".into(),
                process_name: "feature".into(),
                phase: "Ejecución".into(),
                substep: None,
                signal: ActivitySignal::PhaseChanged,
                tail_hint: None,
            })
            .expect("pulse");
        assert!(out.heartbeat_emitted);
        assert_eq!(sink.heartbeats().len(), 1);
        assert_eq!(sink.heartbeats()[0].execution_id, "exec-1");
    }

    /// AC-RESUME — fractura no borra heartbeat almacenado; resumable + checkpoint.
    #[test]
    fn ac_resume_store_intact_after_fracture() {
        let clock = FakeClock::new("2026-12-02T12:00:00Z");
        let tree = FakeTreeProbe::new();
        tree.with_state(|s| {
            s.inert = true;
            s.alive = false;
        });
        let store = FakeHeartbeatStore::new();
        let sink = FakeEventSink::new();
        let config = GuardConfig::fast_stall_for_tests(10);
        let mut engine = sample_engine(clock.clone(), tree, store.clone(), sink, config);
        pulse_phase(&mut engine, "Ejecución");
        clock.advance_secs(11);
        let frac = engine.check_fracture().unwrap().unwrap();
        assert!(frac.resumable);
        assert!(frac.checkpoint_ref.contains("workspaces"));
        assert!(store.read().unwrap().is_some());
    }

    /// AC-DI — decisión sin OS embebido (FakeClock determinista < 1ms).
    #[test]
    fn ac_di_deterministic_fake_clock() {
        let clock = FakeClock::new("2026-12-02T12:00:00Z");
        let tree = FakeTreeProbe::new();
        let store = FakeHeartbeatStore::new();
        let sink = FakeEventSink::new();
        let config = GuardConfig::fast_stall_for_tests(5);
        let mut engine = sample_engine(clock.clone(), tree, store, sink, config);
        for _ in 0..20 {
            clock.advance_secs(1);
            pulse_phase(&mut engine, "f");
        }
        assert!(engine.check_fracture().unwrap().is_none());
    }
}