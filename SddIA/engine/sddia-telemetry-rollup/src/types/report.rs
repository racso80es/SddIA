use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RollupError {
    #[error(transparent)]
    Source(#[from] crate::ports::telemetry_source::TelemetrySourceError),
    #[error(transparent)]
    Output(#[from] crate::ports::rollup_output::RollupOutputError),
    #[error("rollup: {0}")]
    Message(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LlmProviderModelBucketDto {
    pub provider: String,
    pub model: String,
    pub provider_reported_count: u64,
    pub tokens_prompt_total: Option<u64>,
    pub tokens_completion_total: Option<u64>,
    pub tokens_cached_total: Option<u64>,
    pub cost_usd_total: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LlmUsageRollupDto {
    pub provider_reported_count: u64,
    pub unavailable_count: u64,
    pub coverage: f64,
    pub tokens_prompt_total: Option<u64>,
    pub tokens_completion_total: Option<u64>,
    pub tokens_cached_total: Option<u64>,
    pub cost_usd_total: Option<f64>,
    /// Aditivo AUT-346. Default [] para rollups históricos.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_provider_model: Vec<LlmProviderModelBucketDto>,
}

impl LlmUsageRollupDto {
    pub fn empty() -> Self {
        Self {
            provider_reported_count: 0,
            unavailable_count: 0,
            coverage: 0.0,
            tokens_prompt_total: None,
            tokens_completion_total: None,
            tokens_cached_total: None,
            cost_usd_total: None,
            by_provider_model: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockedPhaseCountDto {
    pub process_name: String,
    pub phase_name: String,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrictionCodeCountDto {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_code: Option<String>,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ItemRollupReportDto {
    pub query_kind: String,
    pub tracker_ref: String,
    pub runs_total: u64,
    pub total_duration_ms: i64,
    pub rework_duration_ms: i64,
    pub rework_ratio: f64,
    pub blocked_phases: Vec<BlockedPhaseCountDto>,
    pub friction_codes: Vec<FrictionCodeCountDto>,
    pub llm_usage: LlmUsageRollupDto,
    pub generated_at_utc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PercentileGroupDto {
    pub n: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p50_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p90_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrictionParetoEntryDto {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_code: Option<String>,
    pub frequency: u64,
    pub duration_ms_impacted: i64,
    pub score: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowDurationPercentilesDto {
    pub by_process_name: BTreeMap<String, PercentileGroupDto>,
    pub by_phase_name: BTreeMap<String, PercentileGroupDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrackerRefWindowSummaryDto {
    pub runs_total: u64,
    pub duration_ms_total: i64,
    pub rework_duration_ms: i64,
    pub rework_ratio: f64,
    pub blocked_phases: Vec<BlockedPhaseCountDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowRollupReportDto {
    pub query_kind: String,
    pub since_utc: String,
    pub until_utc: String,
    pub runs_total: u64,
    pub duration_ms_total: i64,
    pub rework_duration_ms: i64,
    pub rework_ratio: f64,
    pub blocked_phases: Vec<BlockedPhaseCountDto>,
    pub by_tracker_ref: BTreeMap<String, TrackerRefWindowSummaryDto>,
    pub duration_percentiles: WindowDurationPercentilesDto,
    pub friction_pareto: Vec<FrictionParetoEntryDto>,
    pub llm_usage: LlmUsageRollupDto,
    pub generated_at_utc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum RollupReportDto {
    Item(ItemRollupReportDto),
    Window(WindowRollupReportDto),
}
