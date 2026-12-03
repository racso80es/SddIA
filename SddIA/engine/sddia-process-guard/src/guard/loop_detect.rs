//! Ventana de repetición de `LoopFingerprint` y presupuesto de fase (AUT-159).
//! Sin I/O, reloj de pared ni EDA.

use crate::config::GuardConfig;
use crate::types::LoopFingerprintDto;

#[derive(Debug, Clone, Default)]
pub struct LoopWindow {
    fingerprints: Vec<LoopFingerprintDto>,
    streak: u32,
    iters_without_phase_transition: u32,
    last_phase: Option<String>,
    pending: bool,
}

impl LoopWindow {
    pub fn streak(&self) -> u32 {
        self.streak
    }

    pub fn pending(&self) -> bool {
        self.pending
    }

    pub fn fingerprints(&self) -> &[LoopFingerprintDto] {
        &self.fingerprints
    }

    /// Registra huella. Latidos no invocan esto.
    pub fn record(&mut self, fp: LoopFingerprintDto, config: &GuardConfig) {
        let phase_changed = self
            .last_phase
            .as_ref()
            .map(|p| p != &fp.phase)
            .unwrap_or(true);
        if phase_changed {
            self.iters_without_phase_transition = 1;
            self.last_phase = Some(fp.phase.clone());
        } else {
            self.iters_without_phase_transition =
                self.iters_without_phase_transition.saturating_add(1);
        }

        if self
            .fingerprints
            .last()
            .map(|prev| prev == &fp)
            .unwrap_or(false)
        {
            self.streak = self.streak.saturating_add(1);
            self.fingerprints.push(fp);
        } else {
            self.streak = 1;
            self.fingerprints.clear();
            self.fingerprints.push(fp);
        }

        if self.streak >= config.loop_repeat_threshold {
            self.pending = true;
        }
        if self.iters_without_phase_transition >= config.max_iters_without_phase_transition {
            self.pending = true;
        }
    }

    pub fn window_for_emit(&self, config: &GuardConfig) -> Vec<LoopFingerprintDto> {
        let n = config.loop_repeat_threshold as usize;
        if self.fingerprints.len() >= n {
            self.fingerprints[self.fingerprints.len() - n..].to_vec()
        } else {
            self.fingerprints.clone()
        }
    }
}
