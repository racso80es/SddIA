//! DTOs clúster de fricción (AUT-165 Ola 3).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrictionClusterConfig {
    pub threshold: u64,
    pub window_hours: u64,
}

impl Default for FrictionClusterConfig {
    fn default() -> Self {
        Self {
            threshold: 3,
            window_hours: 24,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FrictionClusterHitDto {
    pub friction_code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_code: Option<String>,
    pub occurrences: u64,
    pub threshold: u64,
    pub window_hours: u64,
    pub execution_ids: Vec<String>,
    pub tracker_refs: Vec<String>,
    pub window_started_at_utc: String,
    pub window_ended_at_utc: String,
    pub dedupe_key: String,
}
