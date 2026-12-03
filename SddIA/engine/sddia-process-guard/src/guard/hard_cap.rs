use crate::config::GuardConfig;

pub fn hard_cap_exceeded(
    execution_start_mono: u64,
    now_mono: u64,
    config: &GuardConfig,
) -> bool {
    now_mono.saturating_sub(execution_start_mono) >= config.hard_cap_secs
}