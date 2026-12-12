use super::composition::{build_productive_guard, guard_config_from_env};
use sddia_io::FractureKindDto;
use sddia_io::ProcessFracturedDto;
use sddia_process_guard::ports::execution_guard::{
    ActivitySignal, ExecutionGuardPort, PulseInput, StepInput, StepOutcome,
};
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub struct ExecutionGuardSession {
    pub guard: Box<dyn ExecutionGuardPort>,
    pub execution_id: String,
    pub process_name: String,
}

pub struct FractureHookResult {
    pub fractured: ProcessFracturedDto,
}

pub fn maybe_start_session(
    repo: &Path,
    workspace_path: Option<&Path>,
    execution_id: Option<&str>,
    process_name: &str,
) -> Option<ExecutionGuardSession> {
    let ws = workspace_path?;
    let eid = execution_id.filter(|s| !s.is_empty())?;
    let guard = build_productive_guard(repo, ws, eid, process_name).ok()?;
    Some(ExecutionGuardSession {
        guard,
        execution_id: eid.to_string(),
        process_name: process_name.to_string(),
    })
}

pub fn pulse_phase_changed(session: &mut ExecutionGuardSession, phase: &str, substep: Option<&str>) {
    let _ = session.guard.pulse(PulseInput {
        execution_id: session.execution_id.clone(),
        process_name: session.process_name.clone(),
        phase: phase.to_string(),
        substep: substep.map(str::to_string),
        signal: ActivitySignal::PhaseChanged,
        tail_hint: None,
    });
}

pub fn pulse_periodic(session: &mut ExecutionGuardSession, phase: &str) {
    let _ = session.guard.pulse(PulseInput {
        execution_id: session.execution_id.clone(),
        process_name: session.process_name.clone(),
        phase: phase.to_string(),
        substep: None,
        signal: ActivitySignal::Periodic,
        tail_hint: None,
    });
}

/// Hook MAN-30: registra paso material; cero lógica de ventana aquí.
pub fn record_step(
    session: &mut ExecutionGuardSession,
    input: StepInput,
) -> Result<StepOutcome, String> {
    session.guard.record_step(input).map_err(|e| e.to_string())
}

pub fn check_fracture(
    session: &mut ExecutionGuardSession,
) -> Result<Option<FractureHookResult>, String> {
    let fractured = session
        .guard
        .check_fracture()
        .map_err(|e| e.to_string())?;
    Ok(fractured.map(|f| FractureHookResult { fractured: f }))
}

/// Ejecuta trabajo bloqueante con watchdog periódico (AUT-233).
pub fn run_with_live_watchdog<T, F>(
    session: &mut ExecutionGuardSession,
    phase_name: &str,
    heartbeat_interval_secs: u64,
    work: F,
) -> T
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let out = work();
        let _ = tx.send(out);
    });
    let interval = Duration::from_secs(heartbeat_interval_secs.max(1));
    loop {
        match rx.recv_timeout(interval) {
            Ok(v) => {
                let _ = handle.join();
                return v;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                pulse_periodic(session, phase_name);
                if let Ok(Some(hook)) = check_fracture(session) {
                    let kind = hook.fractured.fracture_kind.clone();
                    if matches!(
                        kind,
                        FractureKindDto::ProcessStalled | FractureKindDto::HardCapExceeded
                    ) {
                        crate::engine::process_signals::request_cooperative_cancel();
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let _ = handle.join();
                panic!("watchdog worker exited without result");
            }
        }
    }
}

pub fn heartbeat_interval_secs() -> u64 {
    guard_config_from_env().heartbeat_interval_secs
}

/// L-NOFIRE-SUCCESS: renueva actividad tras fase con status de éxito familiar.
pub fn renew_after_phase_success(session: &mut ExecutionGuardSession, phase_name: &str) {
    pulse_phase_changed(session, phase_name, None);
}
