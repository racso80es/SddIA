//! Tests integración MAN-30 / AUT-159 — DI con fakes del crate guard.

use super::composition::{guard_config_from_env, workspace_under_sddia};
use sddia_io::FractureKindDto;
use sddia_process_guard::config::GuardConfig;
use sddia_process_guard::guard::engine::ExecutionGuardEngine;
use sddia_process_guard::ports::execution_guard::{
    ActivitySignal, ExecutionGuardPort, PulseInput, StepInput,
};
use sddia_process_guard::ports::heartbeat_store::HeartbeatStorePort;
use sddia_process_guard::testing::fake_clock::FakeClock;
use sddia_process_guard::testing::fake_event_sink::FakeEventSink;
use sddia_process_guard::testing::fake_heartbeat_store::FakeHeartbeatStore;
use sddia_process_guard::testing::fake_state_digest::FakeStateDigest;
use sddia_process_guard::testing::fake_tree_probe::FakeTreeProbe;
use tempfile::TempDir;

fn build_fake_guard(
    config: GuardConfig,
    tree: FakeTreeProbe,
    digest: FakeStateDigest,
) -> ExecutionGuardEngine<FakeClock, FakeTreeProbe, FakeHeartbeatStore, FakeEventSink, FakeStateDigest>
{
    let clock = FakeClock::new("2026-12-02T12:00:00Z");
    let sink = FakeEventSink::new();
    let store = FakeHeartbeatStore::new();
    ExecutionGuardEngine::new(
        clock,
        tree,
        store,
        sink,
        digest,
        config,
        "e-int".into(),
        "feature".into(),
        ".SddIA/workspaces/feature/e-int/".into(),
        "init".into(),
    )
}

fn step(phase: &str) -> StepInput {
    StepInput {
        phase: phase.into(),
        action_id: "phase-step".into(),
        exit_code: 0,
        error_fingerprint: "".into(),
        tail_hint: None,
        injected_workspace_digest: None,
    }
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
    let mut guard = build_fake_guard(
        GuardConfig::fast_stall_for_tests(120),
        tree,
        FakeStateDigest::new("d"),
    );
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
    let digest = FakeStateDigest::new("d");
    let config = GuardConfig::fast_stall_for_tests(30);
    let mut guard = ExecutionGuardEngine::new(
        clock.clone(),
        tree,
        store,
        sink,
        digest,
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
    let digest = FakeStateDigest::new("d");
    let clock = FakeClock::new("2026-12-02T12:00:00Z");
    let mut guard = ExecutionGuardEngine::new(
        clock.clone(),
        tree,
        store.clone(),
        sink,
        digest,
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
    let ok = repo
        .join(".SddIA")
        .join("workspaces")
        .join("feature")
        .join("e1");
    std::fs::create_dir_all(&ok).unwrap();
    assert!(workspace_under_sddia(repo, &ok).is_ok());
}

/// AC-EVENTS — config desde entorno (adapter) sin lógica de stall.
#[test]
fn ac_di_env_config_adapter_defaults() {
    let cfg = guard_config_from_env();
    assert_eq!(cfg.silence_threshold_secs, 300);
    assert_eq!(cfg.hard_cap_secs, 14_400);
    assert_eq!(cfg.loop_repeat_threshold, 3);
    assert_eq!(cfg.max_iters_without_phase_transition, 50);
}

/// AC-EVENTS — wiring mínimo vía fakes en execute-process.
#[test]
fn ac_events_fake_sink_in_integration_harness() {
    let sink = FakeEventSink::new();
    let tree = FakeTreeProbe::new();
    let store = FakeHeartbeatStore::new();
    let digest = FakeStateDigest::new("d");
    let mut guard = ExecutionGuardEngine::new(
        FakeClock::new("2026-12-02T12:00:00Z"),
        tree,
        store,
        sink.clone(),
        digest,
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

/// AC-LOOP — N=3 en harness execute-process.
#[test]
fn ac_loop_n3_integration() {
    let tree = FakeTreeProbe::new();
    tree.with_state(|s| {
        s.alive = true;
        s.inert = false;
    });
    let sink = FakeEventSink::new();
    let store = FakeHeartbeatStore::new();
    let digest = FakeStateDigest::new("fixed");
    let mut guard = ExecutionGuardEngine::new(
        FakeClock::new("2026-12-03T09:00:00Z"),
        tree,
        store.clone(),
        sink.clone(),
        digest,
        GuardConfig::default().with_loop_n(3),
        "e-loop".into(),
        "feature".into(),
        ".SddIA/workspaces/feature/e-loop/".into(),
        "Ejecución".into(),
    );
    let _ = guard.pulse(PulseInput {
        execution_id: "e-loop".into(),
        process_name: "feature".into(),
        phase: "Ejecución".into(),
        substep: None,
        signal: ActivitySignal::PhaseChanged,
        tail_hint: None,
    });
    for _ in 0..3 {
        let _ = guard.record_step(step("Ejecución")).unwrap();
    }
    let frac = guard.check_fracture().unwrap().expect("loop");
    assert_eq!(frac.fracture_kind, FractureKindDto::LoopDetected);
    assert!(frac.resumable);
    assert!(!frac.checkpoint_ref.is_empty());
    assert!(frac
        .repeated_fingerprints
        .as_ref()
        .map(|v| v.len() >= 3)
        .unwrap_or(false));
    // AUT-154: heartbeat store intacto tras loop_detected.
    assert!(store.read().unwrap().is_some());
    assert_eq!(sink.fractured().len(), 1);
}

/// AC-NOFIRE — digest cambia → no loop.
#[test]
fn ac_nofire_digest_change_integration() {
    let tree = FakeTreeProbe::new();
    tree.with_state(|s| {
        s.alive = true;
        s.inert = false;
    });
    let digest = FakeStateDigest::new("a");
    let mut guard = build_fake_guard(GuardConfig::default().with_loop_n(3), tree, digest.clone());
    let _ = guard.record_step(step("Ejecución")).unwrap();
    digest.set("b");
    let _ = guard.record_step(step("Ejecución")).unwrap();
    digest.set("c");
    let out = guard.record_step(step("Ejecución")).unwrap();
    assert_eq!(out.streak, 1);
    assert!(guard.check_fracture().unwrap().is_none());
}
