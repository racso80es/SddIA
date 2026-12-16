//! Puerto de almacén de anomalías. Sin `std::fs` ni reloj de sistema.

use sddia_io::{FrictionCodeDto, FrictionOrigin, FrictionSeverity, AnomalyRecord};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AnomalyStoreError {
    #[error("{0}")]
    Config(String),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Io(String),
    #[error("{0}")]
    CorruptRecord(String),
}

#[derive(Debug, Clone)]
pub struct RecordAnomalyObservation {
    pub code: FrictionCodeDto,
    pub raw_code: Option<String>,
    pub severity: FrictionSeverity,
    pub origin: FrictionOrigin,
    pub context: String,
    pub duration_ms_impacted: i64,
    pub execution_id: Option<String>,
    pub tracker_ref: Option<String>,
    pub observed_at_utc: String,
}

#[derive(Debug, Clone)]
pub struct PersistedAnomalyResult {
    pub record: AnomalyRecord,
    pub file_name: String,
    pub created: bool,
}

#[derive(Debug, Clone)]
pub struct PromoteAnomalyInput {
    pub observation: RecordAnomalyObservation,
    pub occurrences: u64,
    pub extra_execution_ids: Vec<String>,
    pub extra_tracker_refs: Vec<String>,
}

pub trait AnomalyStorePort {
    fn record_observation(
        &self,
        obs: &RecordAnomalyObservation,
    ) -> Result<PersistedAnomalyResult, AnomalyStoreError>;

    fn load_by_fingerprint(
        &self,
        fingerprint: &str,
    ) -> Result<Option<AnomalyRecord>, AnomalyStoreError>;

    fn record_pending_triage(
        &self,
        input: &PromoteAnomalyInput,
    ) -> Result<PersistedAnomalyResult, AnomalyStoreError>;

    fn mark_telegram_notified(
        &self,
        fingerprint: &str,
        notified_at_utc: &str,
    ) -> Result<bool, AnomalyStoreError>;
}
