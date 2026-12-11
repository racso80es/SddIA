use std::path::PathBuf;
use std::sync::Arc;

use sddia_core::ports::event_manager::{
    run_event_manager_contract_suite_ephemeral, DeliveryStatus, ManualClock,
};
use sddia_infrastructure_external_capsule_event::ExternalCapsuleEventAdapter;
use tempfile::tempdir;

#[test]
fn e2e_suite_on_dummy_capsule() {
    let exe = std::env::var_os("CARGO_BIN_EXE_eda-event-manager-capsule-dummy")
        .map(PathBuf::from)
        .expect("CARGO_BIN_EXE_eda-event-manager-capsule-dummy");
    let dir = tempdir().expect("tempdir");
    let clock_path = dir.path().join("em_clock");
    let clock = Arc::new(ManualClock::new(1_700_000_000));
    let adapter = ExternalCapsuleEventAdapter::with_file_clock(exe, clock.clone(), &clock_path)
        .expect("open with file clock");
    run_event_manager_contract_suite_ephemeral(
        &adapter,
        clock.as_ref(),
        &|eid, did| {
            adapter
                .seed_legacy_delivery(eid, did, DeliveryStatus::Ack)
                .expect("seed");
        },
        &|eid| adapter.count_legacy_for_event(eid).unwrap_or(0),
    );
}
