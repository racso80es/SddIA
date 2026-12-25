//! Instalación productiva de `AduanaPorts` para CLI standalone (D-PORTS invoke).

use sddia_aduana::engine::ports::{
    install_ports, AduanaPorts, FailedPhaseSnap, ProcessDef,
};
use sddia_core::ports::event_manager::{
    record_ecst as record_ecst_on_port, EventFamily, EventUri,
};
use sddia_event_manager_host::with_productive_port;
use sddia_io::ProcessExecutionTelemetryDto;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Once};

static BOOT: Once = Once::new();

pub fn boot_aduana_ports() {
    BOOT.call_once(|| {
        install_ports(Arc::new(InvokeAduanaPorts));
    });
}

struct InvokeAduanaPorts;

fn write_fractal_event_productive(
    repo: &Path,
    event: &Value,
    family_dir: &str,
) -> Result<Value, String> {
    let event_id = event
        .get("event_id")
        .and_then(|v| v.as_str())
        .ok_or("event_id required")?;
    let family = family_dir.split('/').next_back().unwrap_or("telemetry");
    let mut stamped = event.clone();
    if family == "domain" {
        sddia_eda_catalog::stamp_published_event(repo, &mut stamped)?;
    }
    with_productive_port(repo, "invoke_record_ecst", |port| {
        record_ecst_on_port(port, repo, family, &stamped)
    })?;
    let uri = EventUri::new(EventFamily::parse(family)?, event_id)?;
    Ok(json!({
        "event_id": event_id,
        "event_uri": uri.as_canonical(),
        "family": family,
    }))
}

impl AduanaPorts for InvokeAduanaPorts {
    fn publish_dead_letter(&self, _repo: &Path, _event: &Value, _reason: &str) -> Result<(), String> {
        Ok(())
    }

    fn write_fractal_event(
        &self,
        repo: &Path,
        event: &Value,
        family_dir: &str,
    ) -> Result<Value, String> {
        write_fractal_event_productive(repo, event, family_dir)
    }

    fn publish_ecst(&self, repo: &Path, bucket: &str, event: &Value) -> Result<(), String> {
        with_productive_port(repo, "invoke_publish_ecst", |port| {
            sddia_core::ports::event_manager::publish_ecst(port, repo, bucket, event)
                .map(|_| ())
                .map_err(|e| e.to_string())
        })
    }

    fn stamp_published_event(&self, repo: &Path, event: &mut Value) -> Result<(), String> {
        sddia_eda_catalog::stamp_published_event(repo, event)
    }

    fn load_process_def(
        &self,
        _repo: &Path,
        name: &str,
    ) -> Result<(String, ProcessDef, Vec<Value>), String> {
        Ok((name.to_string(), ProcessDef::new(), vec![]))
    }

    fn attach_telemetry_receipt(&self, _payload: &mut Value, _state: &Value) {}

    fn aggregate_failed_phase(
        &self,
        _phase_reports: &[Value],
        _state: &Value,
    ) -> Option<FailedPhaseSnap> {
        None
    }

    fn resolve_tracker_ref_peaje(&self, _repo: &Path, inputs: &Value) -> Option<String> {
        inputs
            .get("tracker_ref")
            .and_then(|v| v.as_str())
            .map(str::to_string)
    }

    fn persist_execution_telemetry_ledger(
        &self,
        _repo: &Path,
        _execution_id: &str,
        _dto: &ProcessExecutionTelemetryDto,
    ) -> Option<String> {
        None
    }

    fn maybe_record_friction_on_failure(
        &self,
        _repo: &Path,
        _process_name: &str,
        _inputs: &Value,
        _state: &Value,
        _success: bool,
        _exit_code: i32,
    ) {
    }

    fn maybe_record_process_peaje(
        &self,
        _repo: &Path,
        _process_name: &str,
        _inputs: &Value,
        _state: &Value,
        _success: bool,
        _exit_code: i32,
    ) -> Value {
        Value::Null
    }
}