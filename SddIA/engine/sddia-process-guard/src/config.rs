//! Umbrales configurables (sin lectura de entorno en el núcleo).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardConfig {
    pub silence_threshold_secs: u64,
    pub heartbeat_interval_secs: u64,
    pub hard_cap_secs: u64,
    pub tail_output_max_bytes: usize,
    /// N repeticiones idénticas consecutivas → `loop_detected` (default 3).
    pub loop_repeat_threshold: u32,
    /// Iteraciones consecutivas sin transición de `phase` → corte inmediato.
    pub max_iters_without_phase_transition: u32,
}

impl Default for GuardConfig {
    fn default() -> Self {
        Self {
            silence_threshold_secs: 300,
            heartbeat_interval_secs: 30,
            hard_cap_secs: 14_400,
            tail_output_max_bytes: 4096,
            loop_repeat_threshold: 3,
            max_iters_without_phase_transition: 50,
        }
    }
}

impl GuardConfig {
    pub fn fast_stall_for_tests(silence_secs: u64) -> Self {
        Self {
            silence_threshold_secs: silence_secs,
            heartbeat_interval_secs: 5,
            hard_cap_secs: 86_400,
            tail_output_max_bytes: 4096,
            loop_repeat_threshold: 3,
            max_iters_without_phase_transition: 50,
        }
    }

    pub fn with_loop_n(mut self, n: u32) -> Self {
        self.loop_repeat_threshold = n.max(1);
        self
    }
}
