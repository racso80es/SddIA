use crate::config::GuardConfig;
use crate::ports::process_tree::ProcessTreeProbePort;

/// Silencio ≥ umbral con árbol inerte (o sin hijos vivos con actividad).
pub fn should_stall(
    last_activity_mono: u64,
    now_mono: u64,
    tree: &dyn ProcessTreeProbePort,
    config: &GuardConfig,
) -> StallVerdict {
    let silence = now_mono.saturating_sub(last_activity_mono);
    if silence < config.silence_threshold_secs {
        return StallVerdict::Ok;
    }
    let pids = tree.list_active_children();
    let alive = tree.tree_is_alive(&pids);
    let inert = tree.tree_is_inert(&pids);
    if alive && !inert {
        StallVerdict::RenewObservation
    } else {
        StallVerdict::Stall
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StallVerdict {
    Ok,
    RenewObservation,
    Stall,
}