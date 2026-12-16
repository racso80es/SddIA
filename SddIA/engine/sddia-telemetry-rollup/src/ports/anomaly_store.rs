//! Puerto de almacén de anomalías. Sin `std::fs` ni reloj de sistema.

use sddia_io::{AnomalyRecord, FrictionCodeDto, FrictionOrigin, FrictionSeverity};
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

#[derive(Debug, Clone, PartialEq)]
pub struct ListedAnomaly {
    pub file_name: String,
    pub record: AnomalyRecord,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleanWindowReport {
    pub scanned: u64,
    pub written: u64,
    pub transitioned: u64,
    pub incremented: u64,
    pub unchanged: u64,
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

    fn list_anomalies(&self) -> Result<Vec<ListedAnomaly>, AnomalyStoreError>;

    fn persist_anomaly_update(
        &self,
        file_name: &str,
        record: &AnomalyRecord,
    ) -> Result<(), AnomalyStoreError>;

    fn apply_clean_window(
        &self,
        seen_fingerprints: &[String],
        evaluated_at_utc: &str,
        clean_windows_threshold: u64,
    ) -> Result<CleanWindowReport, AnomalyStoreError>;
}
