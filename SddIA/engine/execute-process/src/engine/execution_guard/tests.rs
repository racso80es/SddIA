//! Tests integración MAN-30 — DI con fakes del crate guard.

use super::composition::{guard_config_from_env, workspace_under_sddia};
use sddia_process_guard::config::GuardConfig;
use sddia_process_guard::guard::engine::ExecutionGuardEngine;
use sddia_process_guard::ports::execution_guard::{
    ActivitySignal, ExecutionGuardPort, PulseInput,
};
use sddia_process_guard::testing::fake_clock::FakeClock;
use sddia_process_guard::testing::fake_event_sink::FakeEventSink;
use sddia_process_guard::testing::fake_heartbeat_store::FakeHeartbeatStore;
use sddia_process_guard::testing::fake_tree_probe::FakeTreeProbe;
use sddia_process_guard::ports::heartbeat_store::HeartbeatStorePort;
use sddia_io::FractureKindDto;
use tempfile::TempDir;

fn build_fake_guard(
    config: GuardConfig,
    tree: FakeTreeProbe,
) -> ExecutionGuardEngine<FakeClock, FakeTreeProbe, FakeHeartbeatStore, FakeEventSink> {
    let clock = FakeClock::new("2026-12-02T12:00:00Z");
    let sink = FakeEventSink::new();
    let store = FakeHeartbeatStore::new();
    ExecutionGuardEngine::new(
        clock,
        tree,
        store,
        sink,
        config,
        "e-int".into(),
        "feature".into(),
        ".SddIA/workspaces/feature/e-int/".into(),
        "init".into(),
    )
}

/// AC-RENEW — integración: pulsos de fase sin fractura con árbol activo.
#[test]
fn ac_renew_phase_pulses_no_fracture() {
    let tree = FakeTreeProbe::new();
    tree.with_state(|s| {
        s.children = vec![1];
        s.alive = true;
        s.inert = false;
    });
    let mut guard = build_fake_guard(GuardConfig::fast_stall_for_tests(120), tree);
    let _ = guard.pulse(PulseInput {
        execution_id: "e-int".into(),
        process_name: "feature".into(),
        phase: "Ejecución".into(),
        substep: None,
        signal: ActivitySignal::PhaseChanged,
        tail_hint: None,
    });
    assert!(guard.check_fracture().unwrap().is_none());
}

/// AC-STALL — integración con probe inerte simulado.
#[test]
fn ac_stall_integration_inert_probe() {
    let tree = FakeTreeProbe::new();
    tree.with_state(|s| {
        s.inert = true;
        s.alive = false;
        s.children = vec![7];
    });
    let clock = FakeClock::new("2026-12-02T12:00:00Z");
    let sink = FakeEventSink::new();
    let store = FakeHeartbeatStore::new();
    let config = GuardConfig::fast_stall_for_tests(30);
    let mut guard = ExecutionGuardEngine::new(
        clock.clone(),
        tree,
        store,
        sink,
        config,
        "e-stall".into(),
        "bug-fix".into(),
        "ws-ref".into(),
        "Ejecución".into(),
    );
    let _ = guard.pulse(PulseInput {
        execution_id: "e-stall".into(),
        process_name: "bug-fix".into(),
        phase: "Ejecución".into(),
        substep: None,
        signal: ActivitySignal::PhaseChanged,
        tail_hint: None,
    });
    clock.advance_secs(31);
    let frac = guard.check_fracture().unwrap().expect("fracture");
    assert_eq!(frac.fracture_kind, FractureKindDto::ProcessStalled);
    assert!(frac.resumable);
}

/// AC-RESUME — checkpoint_ref no vacío; store heartbeat legible.
#[test]
fn ac_resume_checkpoint_and_store() {
    let tree = FakeTreeProbe::new();
    tree.with_state(|s| s.inert = true);
    let store = FakeHeartbeatStore::new();
    let sink = FakeEventSink::new();
    let clock = FakeClock::new("2026-12-02T12:00:00Z");
    let mut guard = ExecutionGuardEngine::new(
        clock.clone(),
        tree,
        store.clone(),
        sink,
        GuardConfig::fast_stall_for_tests(5),
        "e-res".into(),
        "feature".into(),
        ".SddIA/workspaces/feature/e-res/".into(),
        "f".into(),
    );
    let _ = guard.pulse(PulseInput {
        execution_id: "e-res".into(),
        process_name: "feature".into(),
        phase: "f".into(),
        substep: None,
        signal: ActivitySignal::PhaseChanged,
        tail_hint: None,
    });
    clock.advance_secs(6);
    let frac = guard.check_fracture().unwrap().unwrap();
    assert!(frac.checkpoint_ref.contains("workspaces"));
    assert!(store.read().unwrap().is_some());
}

/// AC-DI — workspace gate: solo `.SddIA/workspaces`.
#[test]
fn ac_di_workspace_gate_rejects_outside() {
    let dir = TempDir::new().unwrap();
    let repo = dir.path();
    let ws = repo.join("tmp-outside");
    std::fs::create_dir_all(&ws).unwrap();
    assert!(workspace_under_sddia(repo, &ws).is_err());
    let ok = repo.join(".SddIA").join("workspaces").join("feature").join("e1");
    std::fs::create_dir_all(&ok).unwrap();
    assert!(workspace_under_sddia(repo, &ok).is_ok());
}

/// AC-EVENTS — config desde entorno (adapter) sin lógica de stall.
#[test]
fn ac_di_env_config_adapter_defaults() {
    let cfg = guard_config_from_env();
    assert_eq!(cfg.silence_threshold_secs, 300);
    assert_eq!(cfg.hard_cap_secs, 14_400);
}

/// AC-EVENTS — wiring mínimo vía fakes en execute-process.
#[test]
fn ac_events_fake_sink_in_integration_harness() {
    let sink = FakeEventSink::new();
    let tree = FakeTreeProbe::new();
    let store = FakeHeartbeatStore::new();
    let mut guard = ExecutionGuardEngine::new(
        FakeClock::new("2026-12-02T12:00:00Z"),
        tree,
        store,
        sink.clone(),
        GuardConfig::default(),
        "e".into(),
        "p".into(),
        "cp".into(),
        "init".into(),
    );
    let _ = guard.pulse(PulseInput {
        execution_id: "e".into(),
        process_name: "p".into(),
        phase: "init".into(),
        substep: None,
        signal: ActivitySignal::PhaseChanged,
        tail_hint: None,
    });
    assert_eq!(sink.heartbeats().len(), 1);
}