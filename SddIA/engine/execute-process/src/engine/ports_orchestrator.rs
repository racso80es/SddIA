//! Instalación de `AduanaPorts` productivos (D-PORTS).

use sddia_aduana::engine::ports::{
    install_ports, AduanaPorts, FailedPhaseSnap, ProcessDef,
};
use sddia_io::ProcessExecutionTelemetryDto;
use serde_json::Value;
use std::path::Path;
use std::sync::{Arc, Once};

static BOOT: Once = Once::new();

pub fn boot_aduana_ports() {
    BOOT.call_once(|| {
        install_ports(Arc::new(OrchestratorAduanaPorts));
    });
}

struct OrchestratorAduanaPorts;

impl AduanaPorts for OrchestratorAduanaPorts {
    fn publish_dead_letter(&self, repo: &Path, event: &Value, reason: &str) -> Result<(), String> {
        super::eda_bus_topology::publish_dead_letter_via_port(repo, event, reason)
    }

    fn write_fractal_event(
        &self,
        repo: &Path,
        event: &Value,
        family_dir: &str,
    ) -> Result<Value, String> {
        super::fractal::write_fractal_event(repo, event, family_dir)
    }

    fn publish_ecst(&self, repo: &Path, bucket: &str, event: &Value) -> Result<(), String> {
        super::eda_port::publish_ecst(repo, bucket, event).map(|_| ())
    }

    fn stamp_published_event(&self, repo: &Path, event: &mut Value) -> Result<(), String> {
        sddia_eda_catalog::stamp_published_event(repo, event)
    }

    fn load_process_def(
        &self,
        repo: &Path,
        name: &str,
    ) -> Result<(String, ProcessDef, Vec<Value>), String> {
        let (c, def, phases) = crate::core::resolver::load_process_def(repo, name)?;
        Ok((c, def, phases))
    }

    fn attach_telemetry_receipt(&self, payload: &mut Value, state: &Value) {
        super::telemetry_receipt::attach_to_ref_payload(payload, state);
    }

    fn aggregate_failed_phase(
        &self,
        phase_reports: &[Value],
        state: &Value,
    ) -> Option<FailedPhaseSnap> {
        let verdict = super::phase_terminal::aggregate_execution_terminal(phase_reports, state);
        verdict.failed_phase.map(|fp| FailedPhaseSnap {
            phase_name: fp.phase_name,
            code: fp.code,
            error: fp.error,
        })
    }

    fn resolve_tracker_ref_peaje(&self, repo: &Path, inputs: &Value) -> Option<String> {
        super::llm_interaction_audit::resolve_tracker_ref(inputs).or_else(|| {
            super::tracker_pbi_meta::resolve_tracker_ref_for_lifecycle(repo, inputs)
        })
    }

    fn persist_execution_telemetry_ledger(
        &self,
        repo: &Path,
        execution_id: &str,
        dto: &ProcessExecutionTelemetryDto,
    ) -> Option<String> {
        super::telemetry_execution_ledger::persist_execution_telemetry(repo, execution_id, dto)
    }

    fn maybe_record_friction_on_failure(
        &self,
        repo: &Path,
        process_name: &str,
        inputs: &Value,
        state: &Value,
        success: bool,
        exit_code: i32,
    ) {
        super::llm_interaction_audit::maybe_record_friction_on_failure(
            repo, process_name, inputs, state, success, exit_code,
        );
    }

    fn maybe_record_process_peaje(
        &self,
        repo: &Path,
        process_name: &str,
        inputs: &Value,
        state: &Value,
        success: bool,
        exit_code: i32,
    ) -> Value {
        super::llm_interaction_audit::maybe_record_process_peaje(
            repo, process_name, inputs, state, success, exit_code,
        )
    }
}