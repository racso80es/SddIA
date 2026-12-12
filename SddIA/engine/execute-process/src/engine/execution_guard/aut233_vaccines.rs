//! Vacunas AUT-233 (`aut233_*`).

use super::adapters::clock::SystemClock;
use super::adapters::event_sink::EdaGuardEventSink;
#[cfg(unix)]
use super::adapters::proc_tree::LinuxProcTreeProbe;
#[cfg(unix)]
use super::child_registry::ActiveChildRegistry;
use super::hooks::{
    check_fracture, pulse_phase_changed, renew_after_phase_success, record_step,
    run_with_live_watchdog, ExecutionGuardSession,
};
use crate::engine::eda_port::EventManagerTestHarness;
use crate::engine::process_signals;
use sddia_core::ports::EventManagerPort;
use sddia_core::ports::event_manager::ListPendingRequest;
#[cfg(unix)]
use sddia_process_guard::ports::process_tree::ProcessTreeProbePort;
use sddia_io::{FractureKindDto, ProcessFracturedDto};
use sddia_process_guard::config::GuardConfig;
use sddia_process_guard::guard::engine::ExecutionGuardEngine;
use sddia_process_guard::ports::event_sink::GuardEventSinkPort;
use sddia_process_guard::ports::execution_guard::StepInput;
use sddia_process_guard::testing::fake_clock::FakeClock;
use sddia_process_guard::testing::fake_event_sink::FakeEventSink;
use sddia_process_guard::testing::fake_heartbeat_store::FakeHeartbeatStore;
use sddia_process_guard::testing::fake_state_digest::FakeStateDigest;
use sddia_process_guard::testing::fake_tree_probe::FakeTreeProbe;
#[cfg(unix)]
use std::process::Command;
#[cfg(unix)]
use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;

fn step_ok(phase: &str) -> StepInput {
    StepInput {
        phase: phase.into(),
        action_id: "phase-step".into(),
        exit_code: 0,
        error_fingerprint: String::new(),
        tail_hint: None,
        injected_workspace_digest: None,
    }
}

#[cfg(unix)]
fn spawn_sleep_pgid(seconds: u64) -> (std::process::Child, u32) {
    use std::os::unix::process::CommandExt;
    let mut cmd = Command::new("/bin/sleep");
    cmd.arg(seconds.to_string());
    unsafe {
        cmd.pre_exec(|| {
            if libc::setpgid(0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = cmd.spawn().expect("spawn sleep");
    let pid = child.id();
    (child, pid)
}

#[test]
#[cfg(unix)]
fn aut233_proc_1_sleep_child_registry_lists_pgid() {
    let registry = Arc::new(ActiveChildRegistry::default());
    let probe = LinuxProcTreeProbe::new(registry.clone());
    let (mut child, pid) = spawn_sleep_pgid(30);
    registry.set_active_pgid(pid);
    let listed = probe.list_active_children();
    assert!(listed.contains(&pid), "listed={listed:?}");
    assert!(probe.tree_is_alive(&listed));
    let _ = child.kill();
    let _ = child.wait();
    registry.clear();
}

#[test]
#[cfg(unix)]
fn aut233_proc_2_io_bytes_grow_on_writer() {
    let registry = Arc::new(ActiveChildRegistry::default());
    let probe = LinuxProcTreeProbe::new(registry.clone());
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("writer.out");
    let out_s = out.to_string_lossy().into_owned();
    use std::os::unix::process::CommandExt;
    let mut cmd = Command::new("/bin/sh");
    cmd.arg("-c").arg(format!(
        "while true; do dd if=/dev/zero of={out_s} bs=4096 count=8 conv=notrunc 2>/dev/null; sleep 0.05; done"
    ));
    unsafe {
        cmd.pre_exec(|| {
            if libc::setpgid(0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn().expect("spawn writer");
    let pid = child.id();
    registry.set_active_pgid(pid);
    std::thread::sleep(Duration::from_millis(250));
    let pids = probe.list_active_children();
    let a = probe.io_bytes_total(&pids);
    std::thread::sleep(Duration::from_millis(400));
    let b = probe.io_bytes_total(&pids);
    let inert = probe.tree_is_inert(&pids);
    let _ = child.kill();
    let _ = child.wait();
    registry.clear();
    assert!(
        b > a || !inert,
        "expected IO/CPU progress: a={a} b={b} inert={inert}"
    );
}

#[test]
fn aut233_wd_1_watchdog_emits_during_slow_work() {
    let tree = FakeTreeProbe::new();
    tree.with_state(|s| {
        s.children = vec![9];
        s.alive = true;
        s.inert = false;
    });
    let sink = FakeEventSink::new();
    let guard = ExecutionGuardEngine::new(
        SystemClock::new(),
        tree,
        FakeHeartbeatStore::new(),
        sink.clone(),
        FakeStateDigest::new("d"),
        GuardConfig {
            heartbeat_interval_secs: 1,
            silence_threshold_secs: 600,
            ..GuardConfig::default()
        },
        "e-wd".into(),
        "bug-fix".into(),
        "cp".into(),
        "Ejecución".into(),
    );
    let mut session = ExecutionGuardSession {
        guard: Box::new(guard),
        execution_id: "e-wd".into(),
        process_name: "bug-fix".into(),
    };
    let out = run_with_live_watchdog(&mut session, "Ejecución", 1, || {
        std::thread::sleep(Duration::from_millis(2500));
        99u8
    });
    assert_eq!(out, 99);
    assert!(
        sink.heartbeats().len() >= 1,
        "expected periodic heartbeats during wait"
    );
}

#[test]
fn aut233_nofire_1_executed_with_live_tree_no_stall() {
    let tree = FakeTreeProbe::new();
    tree.with_state(|s| {
        s.children = vec![3];
        s.alive = true;
        s.inert = false;
    });
    let clock = FakeClock::new("2026-12-12T12:00:00Z");
    let mut session = ExecutionGuardSession {
        guard: Box::new(ExecutionGuardEngine::new(
            clock.clone(),
            tree,
            FakeHeartbeatStore::new(),
            FakeEventSink::new(),
            FakeStateDigest::new("d"),
            GuardConfig::fast_stall_for_tests(5),
            "e-nf1".into(),
            "bug-fix".into(),
            "cp".into(),
            "Ejecución".into(),
        )),
        execution_id: "e-nf1".into(),
        process_name: "bug-fix".into(),
    };
    pulse_phase_changed(&mut session, "Ejecución", None);
    clock.advance_secs(6);
    let _ = record_step(&mut session, step_ok("Ejecución")).unwrap();
    renew_after_phase_success(&mut session, "Ejecución");
    assert!(check_fracture(&mut session).unwrap().is_none());
}

#[test]
fn aut233_nofire_2_inert_probe_still_stalls() {
    let tree = FakeTreeProbe::new();
    tree.with_state(|s| {
        s.inert = true;
        s.alive = false;
        s.children = vec![7];
    });
    let clock = FakeClock::new("2026-12-12T12:00:00Z");
    let mut session = ExecutionGuardSession {
        guard: Box::new(ExecutionGuardEngine::new(
            clock.clone(),
            tree,
            FakeHeartbeatStore::new(),
            FakeEventSink::new(),
            FakeStateDigest::new("d"),
            GuardConfig::fast_stall_for_tests(5),
            "e-nf2".into(),
            "bug-fix".into(),
            "cp".into(),
            "Ejecución".into(),
        )),
        execution_id: "e-nf2".into(),
        process_name: "bug-fix".into(),
    };
    pulse_phase_changed(&mut session, "Ejecución", None);
    clock.advance_secs(6);
    let frac = check_fracture(&mut session)
        .unwrap()
        .expect("stall expected");
    assert_eq!(frac.fractured.fracture_kind, FractureKindDto::ProcessStalled);
}

#[test]
fn aut233_cancel_1_watchdog_fracture_sets_interrupt() {
    process_signals::test_reset_interrupt();
    let tree = FakeTreeProbe::new();
    tree.with_state(|s| {
        s.inert = true;
        s.alive = false;
        s.children.clear();
    });
    let mut session = ExecutionGuardSession {
        guard: Box::new(ExecutionGuardEngine::new(
            SystemClock::new(),
            tree,
            FakeHeartbeatStore::new(),
            FakeEventSink::new(),
            FakeStateDigest::new("d"),
            GuardConfig {
                heartbeat_interval_secs: 1,
                silence_threshold_secs: 2,
                ..GuardConfig::default()
            },
            "e-can".into(),
            "bug-fix".into(),
            "cp".into(),
            "Ejecución".into(),
        )),
        execution_id: "e-can".into(),
        process_name: "bug-fix".into(),
    };
    pulse_phase_changed(&mut session, "Ejecución", None);
    let _ = run_with_live_watchdog(&mut session, "Ejecución", 1, || {
        std::thread::sleep(Duration::from_millis(4500));
    });
    assert!(process_signals::process_interrupted());
    process_signals::test_reset_interrupt();
}

#[test]
fn aut233_event_1_eda_sink_publishes_process_fractured() {
    let dir = TempDir::new().unwrap();
    let repo = dir.path();
    let h = EventManagerTestHarness::new();
    let sink = EdaGuardEventSink::new(repo.to_path_buf());
    let dto = ProcessFracturedDto {
        fracture_kind: FractureKindDto::ProcessStalled,
        execution_id: "e-ev".into(),
        process_name: "bug-fix".into(),
        phase: "Ejecución".into(),
        last_heartbeat_at: "2026-12-12T12:00:00Z".into(),
        resumable: true,
        checkpoint_ref: ".SddIA/workspaces/bug-fix/e-ev/".into(),
        tail_output: String::new(),
        repeated_fingerprints: None,
    };
    GuardEventSinkPort::emit_fractured(&sink, &dto).expect("emit");
    let pending = h
        .mock()
        .list_pending(ListPendingRequest { limit: Some(32) })
        .expect("list_pending");
    let ecst = pending
        .events
        .iter()
        .map(|e| &e.ecst)
        .find(|e| e.get("event_type").and_then(|v| v.as_str()) == Some("Process_Fractured"))
        .expect("pending Process_Fractured");
    assert_eq!(
        ecst.get("payload")
            .and_then(|p| p.get("execution_id"))
            .and_then(|v| v.as_str()),
        Some("e-ev")
    );
    assert_eq!(
        ecst.get("payload")
            .and_then(|p| p.get("resumable"))
            .and_then(|v| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        ecst.get("payload")
            .and_then(|p| p.get("fracture_kind"))
            .and_then(|v| v.as_str()),
        Some("process_stalled")
    );
}