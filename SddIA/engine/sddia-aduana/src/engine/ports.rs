//! Puertos de orquestación (D-PORTS) — EDA, ProcessDef y telemetría viven en execute-process.

use sddia_io::ProcessExecutionTelemetryDto;
use serde_json::Value;
use std::path::Path;
use std::sync::{Arc, OnceLock};

#[cfg(test)]
use std::cell::RefCell;

pub type ProcessDef = std::collections::HashMap<String, serde_yaml::Value>;

#[derive(Debug, Clone)]
pub struct FailedPhaseSnap {
    pub phase_name: String,
    pub code: Option<String>,
    pub error: Option<String>,
}

pub trait AduanaPorts: Send + Sync {
    fn publish_dead_letter(&self, repo: &Path, event: &Value, reason: &str) -> Result<(), String>;
    fn write_fractal_event(
        &self,
        repo: &Path,
        event: &Value,
        family_dir: &str,
    ) -> Result<Value, String>;
    fn publish_ecst(&self, repo: &Path, bucket: &str, event: &Value) -> Result<(), String>;
    fn stamp_published_event(&self, repo: &Path, event: &mut Value) -> Result<(), String>;
    fn load_process_def(
        &self,
        repo: &Path,
        name: &str,
    ) -> Result<(String, ProcessDef, Vec<Value>), String>;
    fn attach_telemetry_receipt(&self, payload: &mut Value, state: &Value);
    fn aggregate_failed_phase(
        &self,
        phase_reports: &[Value],
        state: &Value,
    ) -> Option<FailedPhaseSnap>;
    fn resolve_tracker_ref_peaje(&self, repo: &Path, inputs: &Value) -> Option<String>;
    fn persist_execution_telemetry_ledger(
        &self,
        repo: &Path,
        execution_id: &str,
        dto: &ProcessExecutionTelemetryDto,
    ) -> Option<String>;
    fn maybe_record_friction_on_failure(
        &self,
        repo: &Path,
        process_name: &str,
        inputs: &Value,
        state: &Value,
        success: bool,
        exit_code: i32,
    );
    fn maybe_record_process_peaje(
        &self,
        repo: &Path,
        process_name: &str,
        inputs: &Value,
        state: &Value,
        success: bool,
        exit_code: i32,
    ) -> Value;
}

struct NoopPorts;

impl AduanaPorts for NoopPorts {
    fn publish_dead_letter(&self, _repo: &Path, _event: &Value, _reason: &str) -> Result<(), String> {
        Ok(())
    }
    fn write_fractal_event(
        &self,
        _repo: &Path,
        _event: &Value,
        _family_dir: &str,
    ) -> Result<Value, String> {
        Err("aduana ports not installed".into())
    }
    fn publish_ecst(&self, _repo: &Path, _bucket: &str, _event: &Value) -> Result<(), String> {
        Ok(())
    }
    fn stamp_published_event(&self, _repo: &Path, _event: &mut Value) -> Result<(), String> {
        Ok(())
    }
    fn load_process_def(
        &self,
        _repo: &Path,
        _name: &str,
    ) -> Result<(String, ProcessDef, Vec<Value>), String> {
        Err("aduana ports not installed".into())
    }
    fn attach_telemetry_receipt(&self, _payload: &mut Value, _state: &Value) {}
    fn aggregate_failed_phase(
        &self,
        _phase_reports: &[Value],
        _state: &Value,
    ) -> Option<FailedPhaseSnap> {
        None
    }
    fn resolve_tracker_ref_peaje(&self, _repo: &Path, _inputs: &Value) -> Option<String> {
        None
    }
    fn persist_execution_telemetry_ledger(
        &self,
        _repo: &Path,
        _execution_id: &str,
        _dto: &ProcessExecutionTelemetryDto,
    ) -> Option<String> {
        Some("aduana ports not installed".into())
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

static PORTS: OnceLock<Arc<dyn AduanaPorts>> = OnceLock::new();

#[cfg(test)]
thread_local! {
    static TEST_PORTS: RefCell<Option<Arc<dyn AduanaPorts>>> = const { RefCell::new(None) };
}

pub fn install_ports(ports: Arc<dyn AduanaPorts>) {
    let _ = PORTS.set(ports);
}

#[cfg(test)]
pub fn install_ports_for_test(ports: Arc<dyn AduanaPorts>) {
    TEST_PORTS.with(|slot| *slot.borrow_mut() = Some(ports));
}

pub fn ports() -> Arc<dyn AduanaPorts> {
    #[cfg(test)]
    if let Some(p) = TEST_PORTS.with(|slot| slot.borrow().clone()) {
        return p;
    }
    PORTS
        .get()
        .cloned()
        .unwrap_or_else(|| Arc::new(NoopPorts))
}

#[cfg(test)]
pub mod test_ports {
    use super::*;
    use std::sync::Mutex;

    pub struct TestAduanaPorts {
        pub dlq: Mutex<Vec<(String, Value)>>,
        pub fractal_events: Mutex<Vec<Value>>,
        pub tracker_ref: Option<String>,
    }

    impl Default for TestAduanaPorts {
        fn default() -> Self {
            Self {
                dlq: Mutex::new(Vec::new()),
                fractal_events: Mutex::new(Vec::new()),
                tracker_ref: None,
            }
        }
    }

    impl TestAduanaPorts {
        pub fn event_by_id(&self, event_id: &str) -> Option<Value> {
            self.fractal_events
                .lock()
                .unwrap()
                .iter()
                .find(|ev| ev.get("event_id").and_then(|v| v.as_str()) == Some(event_id))
                .cloned()
        }
    }

    impl AduanaPorts for TestAduanaPorts {
        fn publish_dead_letter(
            &self,
            _repo: &Path,
            event: &Value,
            reason: &str,
        ) -> Result<(), String> {
            self.dlq
                .lock()
                .unwrap()
                .push((reason.to_string(), event.clone()));
            Ok(())
        }
        fn write_fractal_event(
            &self,
            _repo: &Path,
            event: &Value,
            family_dir: &str,
        ) -> Result<Value, String> {
            self.fractal_events.lock().unwrap().push(event.clone());
            let event_id = event
                .get("event_id")
                .and_then(|v| v.as_str())
                .ok_or("event_id required")?;
            Ok(serde_json::json!({
                "event_id": event_id,
                "event_uri": format!("{family_dir}/{event_id}"),
                "family": family_dir.split('/').next_back().unwrap_or("telemetry"),
            }))
        }
        fn publish_ecst(&self, _repo: &Path, _bucket: &str, _event: &Value) -> Result<(), String> {
            Ok(())
        }
        fn stamp_published_event(&self, _repo: &Path, _event: &mut Value) -> Result<(), String> {
            Ok(())
        }
        fn load_process_def(
            &self,
            _repo: &Path,
            _name: &str,
        ) -> Result<(String, ProcessDef, Vec<Value>), String> {
            Ok((_name.to_string(), ProcessDef::new(), vec![]))
        }
        fn attach_telemetry_receipt(&self, payload: &mut Value, state: &Value) {
            if let Some(arr) = state.get("telemetry_receipts").and_then(|v| v.as_array()) {
                if let Some(last) = arr.last() {
                    payload["telemetry_receipt"] = last.clone();
                    if let Some(cid) = last.get("capsule_id") {
                        payload["capsule_id"] = cid.clone();
                    }
                }
            }
        }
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
                .or_else(|| self.tracker_ref.clone())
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
}