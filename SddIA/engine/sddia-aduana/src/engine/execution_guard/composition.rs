use super::adapters::clock::SystemClock;
use super::adapters::event_sink::EdaGuardEventSink;
use super::adapters::heartbeat_store::FsHeartbeatStore;
#[cfg(not(unix))]
use super::adapters::proc_tree::EmptyProcessTreeProbe;
#[cfg(unix)]
use super::adapters::proc_tree::LinuxProcTreeProbe;
use super::child_registry::shared_active_child_registry;
use super::adapters::workspace_digest::WorkspaceHashDigestAdapter;
use sddia_process_guard::config::GuardConfig;
use sddia_process_guard::guard::engine::ExecutionGuardEngine;
use sddia_process_guard::ports::execution_guard::ExecutionGuardPort;
use std::path::{Path, PathBuf};

pub fn guard_config_from_env() -> GuardConfig {
    let mut cfg = GuardConfig::default();
    if let Ok(v) = std::env::var("SDDIA_SILENCE_THRESHOLD_SECS") {
        if let Ok(n) = v.trim().parse::<u64>() {
            if n > 0 {
                cfg.silence_threshold_secs = n;
            }
        }
    }
    if let Ok(v) = std::env::var("SDDIA_HARD_CAP_SECS") {
        if let Ok(n) = v.trim().parse::<u64>() {
            if n > 0 {
                cfg.hard_cap_secs = n;
            }
        }
    }
    if let Ok(v) = std::env::var("SDDIA_LOOP_REPEAT_THRESHOLD") {
        if let Ok(n) = v.trim().parse::<u32>() {
            if n > 0 {
                cfg.loop_repeat_threshold = n;
            }
        }
    }
    if let Ok(v) = std::env::var("SDDIA_MAX_ITERS_WITHOUT_PHASE") {
        if let Ok(n) = v.trim().parse::<u32>() {
            if n > 0 {
                cfg.max_iters_without_phase_transition = n;
            }
        }
    }
    if let Ok(v) = std::env::var("SDDIA_HEARTBEAT_INTERVAL_SECS") {
        if let Ok(n) = v.trim().parse::<u64>() {
            if n > 0 {
                cfg.heartbeat_interval_secs = n;
            }
        }
    }
    cfg
}

pub fn workspace_under_sddia(repo: &Path, workspace_path: &Path) -> Result<PathBuf, String> {
    let canon_ws = workspace_path
        .canonicalize()
        .unwrap_or_else(|_| workspace_path.to_path_buf());
    let root = repo
        .join(".SddIA")
        .join("workspaces")
        .canonicalize()
        .unwrap_or_else(|_| repo.join(".SddIA").join("workspaces"));
    if !canon_ws.starts_with(&root) {
        return Err(format!(
            "heartbeat solo bajo .SddIA/workspaces: {}",
            canon_ws.display()
        ));
    }
    Ok(canon_ws)
}

pub fn build_productive_guard(
    repo: &Path,
    workspace_path: &Path,
    execution_id: &str,
    process_name: &str,
) -> Result<Box<dyn ExecutionGuardPort>, String> {
    let ws = workspace_under_sddia(repo, workspace_path)?;
    let checkpoint_ref = ws
        .strip_prefix(repo)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ws.to_string_lossy().into_owned());
    let store = FsHeartbeatStore::new(ws.clone());
    let sink = EdaGuardEventSink::new(repo.to_path_buf());
    let digest = WorkspaceHashDigestAdapter::new(ws);
    let cfg = guard_config_from_env();
    #[cfg(unix)]
    let tree_probe = LinuxProcTreeProbe::new(shared_active_child_registry());
    #[cfg(not(unix))]
    let tree_probe = EmptyProcessTreeProbe;
    let engine = ExecutionGuardEngine::new(
        SystemClock::new(),
        tree_probe,
        store,
        sink,
        digest,
        cfg,
        execution_id.to_string(),
        process_name.to_string(),
        checkpoint_ref,
        "init".to_string(),
    );
    Ok(Box::new(engine))
}
