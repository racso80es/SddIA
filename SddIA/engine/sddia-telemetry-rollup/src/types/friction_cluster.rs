//! DTOs clúster de fricción (AUT-165 Ola 3, AUT-263).

use serde::{Deserialize, Serialize};

pub const DEFAULT_FRICTION_CLUSTER_THRESHOLD: u64 = 3;
pub const DEFAULT_FRICTION_CLUSTER_WINDOW_HOURS: u64 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FrictionClusterConfig {
    pub threshold: u64,
    pub window_hours: u64,
}

impl Default for FrictionClusterConfig {
    fn default() -> Self {
        Self {
            threshold: DEFAULT_FRICTION_CLUSTER_THRESHOLD,
            window_hours: DEFAULT_FRICTION_CLUSTER_WINDOW_HOURS,
        }
    }
}

impl FrictionClusterConfig {
    pub fn normalized(self) -> Self {
        Self {
            threshold: if self.threshold == 0 {
                DEFAULT_FRICTION_CLUSTER_THRESHOLD
            } else {
                self.threshold
            },
            window_hours: if self.window_hours == 0 {
                DEFAULT_FRICTION_CLUSTER_WINDOW_HOURS
            } else {
                self.window_hours
            },
        }
    }

    pub fn from_optional(threshold: Option<u64>, window_hours: Option<u64>) -> Self {
        Self {
            threshold: threshold
                .filter(|&v| v > 0)
                .unwrap_or(DEFAULT_FRICTION_CLUSTER_THRESHOLD),
            window_hours: window_hours
                .filter(|&v| v > 0)
                .unwrap_or(DEFAULT_FRICTION_CLUSTER_WINDOW_HOURS),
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
    #[serde(default)]
    pub duration_ms_impacted: i64,
}
