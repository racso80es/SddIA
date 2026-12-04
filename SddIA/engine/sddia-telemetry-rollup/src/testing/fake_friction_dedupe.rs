//! Fake in-memory FrictionClusterDedupePort — overlap por friction_code.

use crate::engine::window::parse_utc_ord;
use crate::ports::friction_cluster_dedupe::{FrictionClusterDedupePort, FrictionClusterError};
use crate::types::friction_cluster::FrictionClusterHitDto;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct FakeFrictionClusterDedupe {
    hits: Arc<Mutex<Vec<FrictionClusterHitDto>>>,
}

impl FakeFrictionClusterDedupe {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hits(&self) -> Vec<FrictionClusterHitDto> {
        self.hits.lock().expect("lock").clone()
    }
}

fn windows_overlap(a_start: &str, a_end: &str, b_start: &str, b_end: &str) -> bool {
    let (Some(as_), Some(ae), Some(bs), Some(be)) = (
        parse_utc_ord(a_start),
        parse_utc_ord(a_end),
        parse_utc_ord(b_start),
        parse_utc_ord(b_end),
    ) else {
        return false;
    };
    as_ < be && bs < ae
}

impl FrictionClusterDedupePort for FakeFrictionClusterDedupe {
    fn already_emitted(&self, dedupe_key: &str) -> Result<bool, FrictionClusterError> {
        let guard = self
            .hits
            .lock()
            .map_err(|e| FrictionClusterError::Message(e.to_string()))?;
        if guard.iter().any(|h| h.dedupe_key == dedupe_key) {
            return Ok(true);
        }
        // Misma (friction_code, raw) con ventana solapada → no reemitir (4.ª sliding).
        // Key: code|raw|start|end
        let parts: Vec<&str> = dedupe_key.split('|').collect();
        if parts.len() >= 4 {
            let code = parts[0];
            let raw = parts[1];
            let start = parts[2];
            let end = parts[3];
            for h in guard.iter() {
                let h_raw = h.raw_code.as_deref().unwrap_or("");
                if h.friction_code == code
                    && h_raw == raw
                    && windows_overlap(
                        start,
                        end,
                        &h.window_started_at_utc,
                        &h.window_ended_at_utc,
                    )
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn mark_emitted(
        &self,
        _dedupe_key: &str,
        hit: &FrictionClusterHitDto,
    ) -> Result<(), FrictionClusterError> {
        self.hits
            .lock()
            .map_err(|e| FrictionClusterError::Message(e.to_string()))?
            .push(hit.clone());
        Ok(())
    }
}
