//! Test residual `aut233_event_1` (requiere `sddia_core` / harness EDA).

use crate::engine::eda_port::EventManagerTestHarness;
use crate::engine::execution_guard::adapters::event_sink::EdaGuardEventSink;
use sddia_core::ports::EventManagerPort;
use sddia_core::ports::event_manager::ListPendingRequest;
use sddia_io::{FractureKindDto, ProcessFracturedDto};
use sddia_process_guard::ports::event_sink::GuardEventSinkPort;
use tempfile::TempDir;

#[test]
fn aut233_event_1_eda_sink_publishes_process_fractured() {
    crate::engine::ports_orchestrator::boot_aduana_ports();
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
}
