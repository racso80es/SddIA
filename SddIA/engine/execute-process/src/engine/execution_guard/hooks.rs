use super::composition::build_productive_guard;
use sddia_process_guard::ports::execution_guard::{
    ActivitySignal, ExecutionGuardPort, PulseInput,
};
use sddia_io::ProcessFracturedDto;
use std::path::Path;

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

pub fn check_fracture(
    session: &mut ExecutionGuardSession,
) -> Result<Option<FractureHookResult>, String> {
    let fractured = session
        .guard
        .check_fracture()
        .map_err(|e| e.to_string())?;
    Ok(fractured.map(|f| FractureHookResult { fractured: f }))
}