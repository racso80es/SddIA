//! FsAnomalyStore — anomalías bajo telemetryRoot/anomalies/. Sin backfill.

use crate::adapters::friction_dedupe_fs::{stem_for_dedupe_key, MAX_CLUSTER_FILENAME_BYTES};
use crate::engine::hysteresis::{self, ReobservationPath};
use crate::ports::anomaly_store::{
    AnomalyStoreError, AnomalyStorePort, CleanWindowReport, ListedAnomaly, PersistedAnomalyResult,
    PromoteAnomalyInput, RecordAnomalyObservation,
};
use sddia_io::{
    anomaly_fingerprint, map_friction_code, AnomalyRecord, AnomalyStatus, FrictionCodeDto,
};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const MAX_ANOMALY_FILENAME_BYTES: usize = MAX_CLUSTER_FILENAME_BYTES;

pub struct FsAnomalyStore {
    anomalies_dir: PathBuf,
    rel_dir: String,
}

impl FsAnomalyStore {
    pub fn new(anomalies_dir: impl Into<PathBuf>, rel_dir: impl Into<String>) -> Self {
        Self {
            anomalies_dir: anomalies_dir.into(),
            rel_dir: rel_dir.into(),
        }
    }

    pub fn from_repo_cumulo(repo: &Path) -> Result<Self, AnomalyStoreError> {
        let rel_path = anomalies_rel_path_from_cumulo(repo)?;
        Ok(Self::new(repo.join(&rel_path), rel_path))
    }

    pub fn record_rel(&self, file_name: &str) -> String {
        format!("{}/{}", self.rel_dir, file_name)
    }
}

pub fn anomalies_rel_from_cumulo(repo: &Path) -> Option<String> {
    let raw = read_cumulo(repo).ok()?;
    let rel = paths_str(&raw, "telemetryAnomaliesRel")?;
    if rel_token_ok(&rel) {
        Some(rel)
    } else {
        None
    }
}

pub fn anomalies_rel_path_from_cumulo(repo: &Path) -> Result<String, AnomalyStoreError> {
    let raw = read_cumulo(repo)?;
    let root = paths_str(&raw, "telemetryRoot")
        .ok_or_else(|| AnomalyStoreError::Config("paths.telemetryRoot ausente".into()))?;
    let rel = paths_str(&raw, "telemetryAnomaliesRel")
        .ok_or_else(|| AnomalyStoreError::Config("paths.telemetryAnomaliesRel ausente".into()))?;
    if !rel_token_ok(&root) || !rel_token_ok(&rel) {
        return Err(AnomalyStoreError::Config(
            "DA-2: ruta de cumulo rechazada".into(),
        ));
    }
    Ok(join_rel(&root, &rel))
}

pub fn anomaly_json_filename(fingerprint: &str) -> String {
    format!("{}.json", stem_for_dedupe_key(fingerprint))
}

fn compute_pareto_score(occurrences: u64, duration_ms_impacted: i64) -> f64 {
    let score = (occurrences as f64) * (duration_ms_impacted.max(0) as f64);
    if score.is_finite() {
        score
    } else {
        f64::MAX
    }
}

fn read_cumulo(repo: &Path) -> Result<serde_json::Value, AnomalyStoreError> {
    let text = fs::read_to_string(repo.join("SddIA/core/cumulo.paths.json"))
        .map_err(|_| AnomalyStoreError::Config("cumulo.paths.json ausente o ilegible".into()))?;
    serde_json::from_str(&text)
        .map_err(|_| AnomalyStoreError::Config("cumulo.paths.json invalido".into()))
}

fn paths_str(root: &serde_json::Value, key: &str) -> Option<String> {
    root.get("paths")
        .and_then(|p| p.get(key))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn rel_token_ok(raw: &str) -> bool {
    let t = raw.trim();
    if t.is_empty() || token_is_absolute(t) {
        return false;
    }
    t.split(['/', '\\']).all(|part| part != "..")
}

fn token_is_absolute(token: &str) -> bool {
    let t = token
        .trim()
        .trim_matches(|c: char| matches!(c, '"' | '\'' | '`' | ',' | ';' | '(' | ')' | '[' | ']'));
    if t.starts_with('/') || t.starts_with("~/") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

fn text_has_absolute_path(raw: &str) -> bool {
    if token_is_absolute(raw.trim()) {
        return true;
    }
    raw.split_whitespace().any(token_is_absolute)
}

fn json_body_has_absolute_path(serialized: &str) -> bool {
    let mut chars = serialized.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut buf = String::new();
        while let Some(n) = chars.next() {
            if n == '\\' {
                if let Some(esc) = chars.next() {
                    buf.push(esc);
                }
                continue;
            }
            if n == '"' {
                break;
            }
            buf.push(n);
        }
        if text_has_absolute_path(&buf) {
            return true;
        }
    }
    false
}

fn join_rel(root: &str, rel: &str) -> String {
    let clean = |s: &str| {
        s.trim()
            .trim_start_matches("./")
            .trim_matches('/')
            .to_string()
    };
    let root = clean(root);
    let rel = clean(rel);
    if root.is_empty() {
        rel
    } else if rel.is_empty() {
        root
    } else {
        format!("{root}/{rel}")
    }
}

fn enum_token<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn optional_clean(value: &Option<String>) -> Result<Option<String>, AnomalyStoreError> {
    match value {
        None => Ok(None),
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(AnomalyStoreError::Validation("identificador vacio".into()));
            }
            if text_has_absolute_path(trimmed) {
                return Err(AnomalyStoreError::Validation(
                    "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
                ));
            }
            Ok(Some(trimmed.to_string()))
        }
    }
}

fn raw_input_for_fingerprint(obs: &RecordAnomalyObservation) -> Result<String, AnomalyStoreError> {
    let context = obs.context.trim();
    if context.is_empty() {
        return Err(AnomalyStoreError::Validation("context vacio".into()));
    }
    if text_has_absolute_path(context) {
        return Err(AnomalyStoreError::Validation(
            "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
        ));
    }
    if obs.observed_at_utc.trim().is_empty() {
        return Err(AnomalyStoreError::Validation(
            "observed_at_utc vacio".into(),
        ));
    }
    let _ = optional_clean(&obs.execution_id)?;
    let _ = optional_clean(&obs.tracker_ref)?;
    if obs.code == FrictionCodeDto::Unclassified {
        let raw = obs
            .raw_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                AnomalyStoreError::Validation("raw_code obligatorio para UNCLASSIFIED".into())
            })?;
        if text_has_absolute_path(raw) {
            return Err(AnomalyStoreError::Validation(
                "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
            ));
        }
        return Ok(raw.to_string());
    }
    match obs
        .raw_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => {
            if text_has_absolute_path(raw) {
                return Err(AnomalyStoreError::Validation(
                    "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
                ));
            }
            let mapped = map_friction_code(raw);
            if mapped.code != obs.code {
                return Err(AnomalyStoreError::Validation(
                    "raw_code no coincide con code".into(),
                ));
            }
            Ok(raw.to_string())
        }
        None => Ok(enum_token(&obs.code)),
    }
}

fn push_unique(list: &mut Vec<String>, item: Option<&str>) {
    let Some(value) = item.map(str::trim).filter(|s| !s.is_empty()) else {
        return;
    };
    if !list.iter().any(|existing| existing == value) {
        list.push(value.to_string());
    }
}

fn stored_raw(obs: &RecordAnomalyObservation) -> Option<String> {
    obs.raw_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn build_new(obs: &RecordAnomalyObservation, fingerprint: &str) -> AnomalyRecord {
    let duration = obs.duration_ms_impacted.max(0);
    let mut execution_ids = Vec::new();
    let mut tracker_refs = Vec::new();
    push_unique(&mut execution_ids, obs.execution_id.as_deref());
    push_unique(&mut tracker_refs, obs.tracker_ref.as_deref());
    AnomalyRecord {
        fingerprint: fingerprint.to_string(),
        code: obs.code,
        raw_code: stored_raw(obs),
        severity: obs.severity,
        origin: obs.origin,
        status: AnomalyStatus::Observed,
        occurrences: 1,
        duration_ms_impacted: duration,
        pareto_score: compute_pareto_score(1, duration),
        execution_ids,
        tracker_refs,
        first_seen_at_utc: obs.observed_at_utc.clone(),
        last_seen_at_utc: obs.observed_at_utc.clone(),
        tracker_ref: None,
        dismiss_reason: None,
        telegram_notified_at_utc: None,
        recovered_at_utc: None,
        clean_windows_count: 0,
    }
}

fn accumulate(
    existing: AnomalyRecord,
    obs: &RecordAnomalyObservation,
    fingerprint: &str,
) -> Result<AnomalyRecord, AnomalyStoreError> {
    if existing.fingerprint != fingerprint {
        return Err(AnomalyStoreError::CorruptRecord(
            "fingerprint de fichero no coincide".into(),
        ));
    }
    let added = obs.duration_ms_impacted.max(0);
    let duration = existing.duration_ms_impacted.saturating_add(added);
    let occurrences = existing.occurrences.saturating_add(1);
    let mut execution_ids = existing.execution_ids;
    let mut tracker_refs = existing.tracker_refs;
    push_unique(&mut execution_ids, obs.execution_id.as_deref());
    push_unique(&mut tracker_refs, obs.tracker_ref.as_deref());
    let raw_code = match existing.raw_code {
        Some(raw) => Some(raw),
        None => stored_raw(obs),
    };
    Ok(hysteresis::reobserve(
        AnomalyRecord {
            fingerprint: existing.fingerprint,
            code: existing.code,
            raw_code,
            severity: existing.severity,
            origin: existing.origin,
            status: existing.status,
            occurrences,
            duration_ms_impacted: duration,
            pareto_score: compute_pareto_score(occurrences, duration),
            execution_ids,
            tracker_refs,
            first_seen_at_utc: existing.first_seen_at_utc,
            last_seen_at_utc: obs.observed_at_utc.clone(),
            tracker_ref: existing.tracker_ref,
            dismiss_reason: existing.dismiss_reason,
            telegram_notified_at_utc: existing.telegram_notified_at_utc,
            recovered_at_utc: existing.recovered_at_utc,
            clean_windows_count: existing.clean_windows_count,
        },
        ReobservationPath::Accumulate,
    ))
}

fn write_atomic(dir: &Path, file_name: &str, body: &str) -> Result<(), AnomalyStoreError> {
    let stem = file_name.trim_end_matches(".json");
    let tmp_name = format!("{stem}.json.tmp");
    if file_name.len() > MAX_ANOMALY_FILENAME_BYTES || tmp_name.len() > MAX_ANOMALY_FILENAME_BYTES {
        return Err(AnomalyStoreError::Validation(
            "nombre de fichero supera 128 bytes".into(),
        ));
    }
    fs::create_dir_all(dir).map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
    let tmp_path = dir.join(&tmp_name);
    let final_path = dir.join(file_name);
    {
        let mut file = File::create(&tmp_path).map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
        file.write_all(body.as_bytes())
            .map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
        file.sync_all()
            .map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
    }
    fs::rename(&tmp_path, &final_path).map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
    Ok(())
}

impl AnomalyStorePort for FsAnomalyStore {
    fn record_observation(
        &self,
        obs: &RecordAnomalyObservation,
    ) -> Result<PersistedAnomalyResult, AnomalyStoreError> {
        let raw_input = raw_input_for_fingerprint(obs)?;
        let fingerprint = anomaly_fingerprint(obs.severity, &raw_input, obs.context.trim());
        let file_name = anomaly_json_filename(&fingerprint);
        let tmp_name = format!("{}.tmp", file_name);
        if file_name.len() > MAX_ANOMALY_FILENAME_BYTES
            || tmp_name.len() > MAX_ANOMALY_FILENAME_BYTES
        {
            return Err(AnomalyStoreError::Validation(
                "nombre de fichero supera 128 bytes".into(),
            ));
        }
        let final_path = self.anomalies_dir.join(&file_name);
        let created = !final_path.is_file();
        let record = if created {
            build_new(obs, &fingerprint)
        } else {
            let text = fs::read_to_string(&final_path)
                .map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
            let existing: AnomalyRecord = serde_json::from_str(&text)
                .map_err(|_| AnomalyStoreError::CorruptRecord("AnomalyRecord ilegible".into()))?;
            accumulate(existing, obs, &fingerprint)?
        };
        let body = format!(
            "{}\n",
            serde_json::to_string_pretty(&record)
                .map_err(|e| AnomalyStoreError::Io(e.to_string()))?
        );
        if json_body_has_absolute_path(&body) {
            return Err(AnomalyStoreError::Validation(
                "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
            ));
        }
        write_atomic(&self.anomalies_dir, &file_name, &body)?;
        Ok(PersistedAnomalyResult {
            record,
            file_name,
            created,
        })
    }

    fn load_by_fingerprint(
        &self,
        fingerprint: &str,
    ) -> Result<Option<AnomalyRecord>, AnomalyStoreError> {
        let file_name = anomaly_json_filename(fingerprint);
        let path = self.anomalies_dir.join(&file_name);
        if !path.is_file() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path).map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
        let record: AnomalyRecord = serde_json::from_str(&text)
            .map_err(|_| AnomalyStoreError::CorruptRecord("AnomalyRecord ilegible".into()))?;
        if record.fingerprint != fingerprint {
            return Err(AnomalyStoreError::CorruptRecord(
                "fingerprint de fichero no coincide".into(),
            ));
        }
        Ok(Some(record))
    }

    fn record_pending_triage(
        &self,
        input: &PromoteAnomalyInput,
    ) -> Result<PersistedAnomalyResult, AnomalyStoreError> {
        let obs = &input.observation;
        let raw_input = raw_input_for_fingerprint(obs)?;
        validate_id_list(&input.extra_execution_ids)?;
        validate_id_list(&input.extra_tracker_refs)?;
        let fingerprint = anomaly_fingerprint(obs.severity, &raw_input, obs.context.trim());
        let file_name = anomaly_json_filename(&fingerprint);
        ensure_filename_budget(&file_name)?;
        let final_path = self.anomalies_dir.join(&file_name);
        let created = !final_path.is_file();
        let occurrences = input.occurrences.max(1);
        let added_duration = obs.duration_ms_impacted.max(0);
        let record = if created {
            let mut execution_ids = Vec::new();
            let mut tracker_refs = Vec::new();
            push_unique(&mut execution_ids, obs.execution_id.as_deref());
            for item in &input.extra_execution_ids {
                push_unique(&mut execution_ids, Some(item));
            }
            push_unique(&mut tracker_refs, obs.tracker_ref.as_deref());
            for item in &input.extra_tracker_refs {
                push_unique(&mut tracker_refs, Some(item));
            }
            AnomalyRecord {
                fingerprint: fingerprint.clone(),
                code: obs.code,
                raw_code: stored_raw(obs),
                severity: obs.severity,
                origin: obs.origin,
                status: AnomalyStatus::PendingTriage,
                occurrences,
                duration_ms_impacted: added_duration,
                pareto_score: compute_pareto_score(occurrences, added_duration),
                execution_ids,
                tracker_refs,
                first_seen_at_utc: obs.observed_at_utc.clone(),
                last_seen_at_utc: obs.observed_at_utc.clone(),
                tracker_ref: None,
                dismiss_reason: None,
                telegram_notified_at_utc: None,
                recovered_at_utc: None,
                clean_windows_count: 0,
            }
        } else {
            let text = fs::read_to_string(&final_path)
                .map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
            let existing: AnomalyRecord = serde_json::from_str(&text)
                .map_err(|_| AnomalyStoreError::CorruptRecord("AnomalyRecord ilegible".into()))?;
            if existing.fingerprint != fingerprint {
                return Err(AnomalyStoreError::CorruptRecord(
                    "fingerprint de fichero no coincide".into(),
                ));
            }
            let duration = existing.duration_ms_impacted.saturating_add(added_duration);
            let occurrences = existing.occurrences.saturating_add(occurrences);
            let mut execution_ids = existing.execution_ids;
            let mut tracker_refs = existing.tracker_refs;
            push_unique(&mut execution_ids, obs.execution_id.as_deref());
            for item in &input.extra_execution_ids {
                push_unique(&mut execution_ids, Some(item));
            }
            push_unique(&mut tracker_refs, obs.tracker_ref.as_deref());
            for item in &input.extra_tracker_refs {
                push_unique(&mut tracker_refs, Some(item));
            }
            hysteresis::reobserve(
                AnomalyRecord {
                    fingerprint: existing.fingerprint,
                    code: existing.code,
                    raw_code: existing.raw_code.or_else(|| stored_raw(obs)),
                    severity: existing.severity,
                    origin: existing.origin,
                    status: existing.status,
                    occurrences,
                    duration_ms_impacted: duration,
                    pareto_score: compute_pareto_score(occurrences, duration),
                    execution_ids,
                    tracker_refs,
                    first_seen_at_utc: existing.first_seen_at_utc,
                    last_seen_at_utc: obs.observed_at_utc.clone(),
                    tracker_ref: existing.tracker_ref,
                    dismiss_reason: existing.dismiss_reason,
                    telegram_notified_at_utc: existing.telegram_notified_at_utc,
                    recovered_at_utc: existing.recovered_at_utc,
                    clean_windows_count: existing.clean_windows_count,
                },
                ReobservationPath::PendingTriage,
            )
        };
        self.persist_record(&file_name, &record)?;
        Ok(PersistedAnomalyResult {
            record,
            file_name,
            created,
        })
    }

    fn mark_telegram_notified(
        &self,
        fingerprint: &str,
        notified_at_utc: &str,
    ) -> Result<bool, AnomalyStoreError> {
        let stamped = notified_at_utc.trim();
        if stamped.is_empty() {
            return Err(AnomalyStoreError::Validation(
                "telegram_notified_at_utc vacio".into(),
            ));
        }
        if text_has_absolute_path(stamped) {
            return Err(AnomalyStoreError::Validation(
                "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
            ));
        }
        let file_name = anomaly_json_filename(fingerprint);
        ensure_filename_budget(&file_name)?;
        let path = self.anomalies_dir.join(&file_name);
        if !path.is_file() {
            return Err(AnomalyStoreError::Validation(
                "anomalía inexistente para sello Telegram".into(),
            ));
        }
        let text = fs::read_to_string(&path).map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
        let mut record: AnomalyRecord = serde_json::from_str(&text)
            .map_err(|_| AnomalyStoreError::CorruptRecord("AnomalyRecord ilegible".into()))?;
        if record.fingerprint != fingerprint {
            return Err(AnomalyStoreError::CorruptRecord(
                "fingerprint de fichero no coincide".into(),
            ));
        }
        if record.telegram_notified_at_utc.is_some() {
            return Ok(false);
        }
        record.telegram_notified_at_utc = Some(stamped.to_string());
        self.persist_record(&file_name, &record)?;
        Ok(true)
    }

    fn list_anomalies(&self) -> Result<Vec<ListedAnomaly>, AnomalyStoreError> {
        if !self.anomalies_dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        let entries =
            fs::read_dir(&self.anomalies_dir).map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
        for entry in entries {
            let entry = entry.map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
            if !entry
                .file_type()
                .map_err(|e| AnomalyStoreError::Io(e.to_string()))?
                .is_file()
            {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".json") || name.ends_with(".json.tmp") {
                continue;
            }
            ensure_filename_budget(&name)?;
            names.push(name);
        }
        names.sort();
        let mut listed = Vec::with_capacity(names.len());
        for name in names {
            let text = fs::read_to_string(self.anomalies_dir.join(&name))
                .map_err(|e| AnomalyStoreError::Io(e.to_string()))?;
            let record: AnomalyRecord = serde_json::from_str(&text)
                .map_err(|_| AnomalyStoreError::CorruptRecord("AnomalyRecord ilegible".into()))?;
            listed.push(ListedAnomaly {
                file_name: name,
                record,
            });
        }
        Ok(listed)
    }

    fn persist_anomaly_update(
        &self,
        file_name: &str,
        record: &AnomalyRecord,
    ) -> Result<(), AnomalyStoreError> {
        ensure_filename_budget(file_name)?;
        if text_has_absolute_path(file_name) {
            return Err(AnomalyStoreError::Validation(
                "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
            ));
        }
        self.persist_record(file_name, record)
    }

    fn apply_clean_window(
        &self,
        seen_fingerprints: &[String],
        evaluated_at_utc: &str,
        clean_windows_threshold: u64,
    ) -> Result<CleanWindowReport, AnomalyStoreError> {
        let stamped = evaluated_at_utc.trim();
        if stamped.is_empty() {
            return Err(AnomalyStoreError::Validation(
                "evaluated_at_utc vacio".into(),
            ));
        }
        if text_has_absolute_path(stamped) {
            return Err(AnomalyStoreError::Validation(
                "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
            ));
        }
        let seen: BTreeSet<&str> = seen_fingerprints.iter().map(String::as_str).collect();
        let listed = self.list_anomalies()?;
        let mut report = CleanWindowReport {
            scanned: listed.len() as u64,
            written: 0,
            transitioned: 0,
            incremented: 0,
            unchanged: 0,
        };
        for item in listed {
            if seen.contains(item.record.fingerprint.as_str()) {
                report.unchanged = report.unchanged.saturating_add(1);
                continue;
            }
            let decision =
                hysteresis::decide_absence(item.record, stamped, clean_windows_threshold);
            if !decision.write {
                report.unchanged = report.unchanged.saturating_add(1);
                continue;
            }
            self.persist_anomaly_update(&item.file_name, &decision.record)?;
            report.written = report.written.saturating_add(1);
            if decision.transitioned {
                report.transitioned = report.transitioned.saturating_add(1);
            } else {
                report.incremented = report.incremented.saturating_add(1);
            }
        }
        Ok(report)
    }
}

impl FsAnomalyStore {
    fn persist_record(
        &self,
        file_name: &str,
        record: &AnomalyRecord,
    ) -> Result<(), AnomalyStoreError> {
        let body = format!(
            "{}\n",
            serde_json::to_string_pretty(record)
                .map_err(|e| AnomalyStoreError::Io(e.to_string()))?
        );
        if json_body_has_absolute_path(&body) {
            return Err(AnomalyStoreError::Validation(
                "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
            ));
        }
        write_atomic(&self.anomalies_dir, file_name, &body)
    }
}

fn ensure_filename_budget(file_name: &str) -> Result<(), AnomalyStoreError> {
    let tmp_name = format!("{file_name}.tmp");
    if file_name.len() > MAX_ANOMALY_FILENAME_BYTES || tmp_name.len() > MAX_ANOMALY_FILENAME_BYTES {
        return Err(AnomalyStoreError::Validation(
            "nombre de fichero supera 128 bytes".into(),
        ));
    }
    Ok(())
}

fn validate_id_list(items: &[String]) -> Result<(), AnomalyStoreError> {
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        if text_has_absolute_path(trimmed) {
            return Err(AnomalyStoreError::Validation(
                "DA-2: ruta absoluta detectada en AnomalyRecord".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod aut262_tests {
    use super::*;
    use crate::ports::anomaly_store::AnomalyStorePort;
    use sddia_io::{FrictionCodeDto, FrictionOrigin, FrictionSeverity};
    use std::fs;
    use tempfile::TempDir;

    fn write_cumulo(repo: &Path, anomalies_rel: &str) {
        let dir = repo.join("SddIA/core");
        fs::create_dir_all(&dir).unwrap();
        let body = serde_json::json!({
            "paths": {
                "telemetryRoot": ".SddIA/telemetry/",
                "telemetryAnomaliesRel": anomalies_rel
            }
        });
        fs::write(
            dir.join("cumulo.paths.json"),
            serde_json::to_string_pretty(&body).unwrap(),
        )
        .unwrap();
    }

    fn obs(
        code: FrictionCodeDto,
        raw: Option<&str>,
        context: &str,
        duration: i64,
        exec: Option<&str>,
        tracker: Option<&str>,
        at: &str,
    ) -> RecordAnomalyObservation {
        RecordAnomalyObservation {
            code,
            raw_code: raw.map(str::to_string),
            severity: FrictionSeverity::Friction,
            origin: FrictionOrigin::Agent,
            context: context.into(),
            duration_ms_impacted: duration,
            execution_id: exec.map(str::to_string),
            tracker_ref: tracker.map(str::to_string),
            observed_at_utc: at.into(),
        }
    }

    #[test]
    fn aut262_cumulo_resolves_telemetry_anomalies_rel_without_host_paths() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path(), "anomalies/");
        assert_eq!(
            anomalies_rel_from_cumulo(tmp.path()).as_deref(),
            Some("anomalies/")
        );
        let rel = anomalies_rel_path_from_cumulo(tmp.path()).unwrap();
        assert_eq!(rel, ".SddIA/telemetry/anomalies");
        assert!(!rel.starts_with('/'));
        assert!(!rel.contains(".."));
        let bad = format!("/{}bs/anomalies", "a");
        write_cumulo(tmp.path(), &bad);
        assert!(anomalies_rel_from_cumulo(tmp.path()).is_none());
        assert!(anomalies_rel_path_from_cumulo(tmp.path()).is_err());
    }

    #[test]
    fn aut262_atomic_write_creates_single_file_without_tmp_leftover() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path(), "anomalies/");
        let store = FsAnomalyStore::from_repo_cumulo(tmp.path()).unwrap();
        let saved = store
            .record_observation(&obs(
                FrictionCodeDto::ContrabandoSustrato,
                Some("CONTRABANDO_SUSTRATO"),
                "canal-1",
                4,
                Some("exec-1"),
                Some("AUT-262"),
                "2026-12-16T12:00:00Z",
            ))
            .unwrap();
        assert!(saved.created);
        let dir = tmp.path().join(".SddIA/telemetry/anomalies");
        let names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 1);
        assert!(names[0].ends_with(".json"));
        assert!(!names.iter().any(|n| n.ends_with(".tmp")));
        let text = fs::read_to_string(dir.join(&names[0])).unwrap();
        assert!(text.ends_with('\n'));
        let _parsed: AnomalyRecord = serde_json::from_str(&text).unwrap();
    }

    #[test]
    fn aut262_idempotent_accumulation_increments_occurrences_duration_pareto_and_dedups_refs() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path(), "anomalies/");
        let store = FsAnomalyStore::from_repo_cumulo(tmp.path()).unwrap();
        let first = store
            .record_observation(&obs(
                FrictionCodeDto::PegamentoCognitivo,
                Some("PEGAMENTO_COGNITIVO"),
                "mismo-contexto",
                10,
                Some("exec-1"),
                Some("AUT-262"),
                "2026-12-16T12:00:00Z",
            ))
            .unwrap();
        let second = store
            .record_observation(&obs(
                FrictionCodeDto::PegamentoCognitivo,
                Some("PEGAMENTO_COGNITIVO"),
                "mismo-contexto",
                15,
                Some("exec-1"),
                Some("AUT-262"),
                "2026-12-16T12:05:00Z",
            ))
            .unwrap();
        assert!(!second.created);
        assert_eq!(second.record.occurrences, 2);
        assert_eq!(second.record.duration_ms_impacted, 25);
        assert_eq!(second.record.pareto_score, 50.0);
        assert_eq!(second.record.execution_ids, vec!["exec-1".to_string()]);
        assert_eq!(second.record.tracker_refs, vec!["AUT-262".to_string()]);
        assert_eq!(
            second.record.first_seen_at_utc,
            first.record.first_seen_at_utc
        );
        assert_eq!(second.record.last_seen_at_utc, "2026-12-16T12:05:00Z");
        assert_eq!(second.record.status, AnomalyStatus::Observed);
        assert!(second.record.tracker_ref.is_none());
        let third = store
            .record_observation(&obs(
                FrictionCodeDto::PegamentoCognitivo,
                None,
                "mismo-contexto",
                0,
                Some("exec-2"),
                Some("AUT-999"),
                "2026-12-16T12:06:00Z",
            ))
            .unwrap();
        assert_eq!(third.record.occurrences, 3);
        assert_eq!(
            third.record.execution_ids,
            vec!["exec-1".to_string(), "exec-2".to_string()]
        );
        assert_eq!(
            third.record.tracker_refs,
            vec!["AUT-262".to_string(), "AUT-999".to_string()]
        );
    }

    #[test]
    fn aut262_zero_backfill_from_seeded_executions_and_clusters() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path(), "anomalies/");
        let exec_dir = tmp.path().join(".SddIA/telemetry/executions");
        let cluster_dir = tmp.path().join(".SddIA/telemetry/clusters");
        fs::create_dir_all(&exec_dir).unwrap();
        fs::create_dir_all(&cluster_dir).unwrap();
        let exec_body = "{\"keep\":\"exec\"}\n";
        let cluster_body = "{\"keep\":\"cluster\"}\n";
        fs::write(exec_dir.join("old.json"), exec_body).unwrap();
        fs::write(cluster_dir.join("old.json"), cluster_body).unwrap();
        let store = FsAnomalyStore::from_repo_cumulo(tmp.path()).unwrap();
        store
            .record_observation(&obs(
                FrictionCodeDto::EsperaSincronaOSondeo,
                Some("ESPERA_SINCRONA_O_SONDEO"),
                "sin-backfill",
                1,
                None,
                None,
                "2026-12-16T12:00:00Z",
            ))
            .unwrap();
        assert_eq!(
            fs::read_to_string(exec_dir.join("old.json")).unwrap(),
            exec_body
        );
        assert_eq!(
            fs::read_to_string(cluster_dir.join("old.json")).unwrap(),
            cluster_body
        );
        let anomalies = tmp.path().join(".SddIA/telemetry/anomalies");
        let count = fs::read_dir(&anomalies).unwrap().count();
        assert_eq!(count, 1);
        assert_eq!(fs::read_dir(&exec_dir).unwrap().count(), 1);
        assert_eq!(fs::read_dir(&cluster_dir).unwrap().count(), 1);
    }

    #[test]
    fn aut262_long_fingerprint_and_raw_code_respect_128_byte_ecryptfs_limit() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path(), "anomalies/");
        let store = FsAnomalyStore::from_repo_cumulo(tmp.path()).unwrap();
        let raw = "n".repeat(360);
        let context = "c".repeat(360);
        let saved = store
            .record_observation(&obs(
                FrictionCodeDto::Unclassified,
                Some(&raw),
                &context,
                3,
                Some("exec-long"),
                Some("AUT-262"),
                "2026-12-16T12:00:00Z",
            ))
            .unwrap();
        assert!(saved.file_name.len() <= 128);
        assert!(format!("{}.tmp", saved.file_name).len() <= 128);
        assert!(saved.file_name.ends_with(".json"));
        let dir = tmp.path().join(".SddIA/telemetry/anomalies");
        for entry in fs::read_dir(&dir).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            assert!(name.len() <= 128, "{name}");
        }
    }

    #[test]
    fn aut262_rejects_absolute_host_paths_da2_before_disk_write() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path(), "anomalies/");
        let store = FsAnomalyStore::from_repo_cumulo(tmp.path()).unwrap();
        let leaked = format!("token /{}pt/leak", "o");
        let err = store
            .record_observation(&obs(
                FrictionCodeDto::ContrabandoSustrato,
                Some("CONTRABANDO_SUSTRATO"),
                &leaked,
                1,
                None,
                None,
                "2026-12-16T12:00:00Z",
            ))
            .unwrap_err();
        assert!(matches!(err, AnomalyStoreError::Validation(_)));
        let dir = tmp.path().join(".SddIA/telemetry/anomalies");
        assert!(!dir.exists());
    }

    fn promote(obs: RecordAnomalyObservation, occurrences: u64) -> PromoteAnomalyInput {
        PromoteAnomalyInput {
            extra_execution_ids: obs.execution_id.clone().into_iter().collect(),
            extra_tracker_refs: obs.tracker_ref.clone().into_iter().collect(),
            occurrences,
            observation: obs,
        }
    }

    #[test]
    fn aut263_record_pending_triage_creates_promotes_and_preserves_triaged_status() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path(), "anomalies/");
        let store = FsAnomalyStore::from_repo_cumulo(tmp.path()).unwrap();
        let created = store
            .record_pending_triage(&promote(
                obs(
                    FrictionCodeDto::PegamentoCognitivo,
                    Some("PEGAMENTO_COGNITIVO"),
                    "cluster-ctx",
                    10,
                    Some("exec-1"),
                    Some("AUT-263"),
                    "2026-12-16T12:00:00Z",
                ),
                3,
            ))
            .unwrap();
        assert!(created.created);
        assert_eq!(created.record.status, AnomalyStatus::PendingTriage);
        assert_eq!(created.record.occurrences, 3);
        assert_eq!(created.record.duration_ms_impacted, 10);
        assert_eq!(created.record.pareto_score, 30.0);
        assert!(created.file_name.len() <= 128);
        assert!(format!("{}.tmp", created.file_name).len() <= 128);
        assert!(created.record.telegram_notified_at_utc.is_none());

        let again = store
            .record_pending_triage(&promote(
                obs(
                    FrictionCodeDto::PegamentoCognitivo,
                    Some("PEGAMENTO_COGNITIVO"),
                    "cluster-ctx",
                    5,
                    Some("exec-2"),
                    Some("AUT-264"),
                    "2026-12-16T13:00:00Z",
                ),
                2,
            ))
            .unwrap();
        assert!(!again.created);
        assert_eq!(again.record.status, AnomalyStatus::PendingTriage);
        assert_eq!(again.record.occurrences, 5);
        assert_eq!(again.record.duration_ms_impacted, 15);
        assert_eq!(
            again.record.execution_ids,
            vec!["exec-1".to_string(), "exec-2".to_string()]
        );

        let path = tmp
            .path()
            .join(".SddIA/telemetry/anomalies")
            .join(&created.file_name);
        let mut raw: AnomalyRecord =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        raw.status = AnomalyStatus::Observed;
        fs::write(
            &path,
            format!("{}\n", serde_json::to_string_pretty(&raw).unwrap()),
        )
        .unwrap();
        let promoted = store
            .record_pending_triage(&promote(
                obs(
                    FrictionCodeDto::PegamentoCognitivo,
                    Some("PEGAMENTO_COGNITIVO"),
                    "cluster-ctx",
                    1,
                    None,
                    None,
                    "2026-12-16T14:00:00Z",
                ),
                1,
            ))
            .unwrap();
        assert_eq!(promoted.record.status, AnomalyStatus::PendingTriage);

        let mut kept = promoted.record.clone();
        kept.status = AnomalyStatus::Dismissed;
        fs::write(
            &path,
            format!("{}\n", serde_json::to_string_pretty(&kept).unwrap()),
        )
        .unwrap();
        let dismissed = store
            .record_pending_triage(&promote(
                obs(
                    FrictionCodeDto::PegamentoCognitivo,
                    Some("PEGAMENTO_COGNITIVO"),
                    "cluster-ctx",
                    1,
                    None,
                    None,
                    "2026-12-16T15:00:00Z",
                ),
                1,
            ))
            .unwrap();
        assert_eq!(dismissed.record.status, AnomalyStatus::Dismissed);

        let mut promoted_status = dismissed.record.clone();
        promoted_status.status = AnomalyStatus::Promoted;
        fs::write(
            &path,
            format!(
                "{}\n",
                serde_json::to_string_pretty(&promoted_status).unwrap()
            ),
        )
        .unwrap();
        let stays = store
            .record_pending_triage(&promote(
                obs(
                    FrictionCodeDto::PegamentoCognitivo,
                    Some("PEGAMENTO_COGNITIVO"),
                    "cluster-ctx",
                    0,
                    None,
                    None,
                    "2026-12-16T16:00:00Z",
                ),
                0,
            ))
            .unwrap();
        assert_eq!(stays.record.status, AnomalyStatus::Promoted);
    }

    #[test]
    fn aut263_mark_telegram_notified_is_idempotent_and_rejects_da2() {
        let tmp = TempDir::new().unwrap();
        write_cumulo(tmp.path(), "anomalies/");
        let store = FsAnomalyStore::from_repo_cumulo(tmp.path()).unwrap();
        let saved = store
            .record_pending_triage(&promote(
                obs(
                    FrictionCodeDto::ContrabandoSustrato,
                    Some("CONTRABANDO_SUSTRATO"),
                    "sello",
                    1,
                    None,
                    None,
                    "2026-12-16T12:00:00Z",
                ),
                1,
            ))
            .unwrap();
        assert!(saved.file_name.len() <= 128);
        let first = store
            .mark_telegram_notified(&saved.record.fingerprint, "2026-12-16T18:00:00Z")
            .unwrap();
        assert!(first);
        let loaded = store
            .load_by_fingerprint(&saved.record.fingerprint)
            .unwrap()
            .unwrap();
        assert_eq!(
            loaded.telegram_notified_at_utc.as_deref(),
            Some("2026-12-16T18:00:00Z")
        );
        let second = store
            .mark_telegram_notified(&saved.record.fingerprint, "2026-12-16T19:00:00Z")
            .unwrap();
        assert!(!second);
        let loaded_again = store
            .load_by_fingerprint(&saved.record.fingerprint)
            .unwrap()
            .unwrap();
        assert_eq!(
            loaded_again.telegram_notified_at_utc.as_deref(),
            Some("2026-12-16T18:00:00Z")
        );
        let missing = store.mark_telegram_notified("no-such-fingerprint", "2026-12-16T18:00:00Z");
        assert!(matches!(missing, Err(AnomalyStoreError::Validation(_))));
        let leaked = format!("2026-12-16T18:00:00Z /{}pt/leak", "o");
        let rejected = store.mark_telegram_notified(&saved.record.fingerprint, &leaked);
        assert!(matches!(rejected, Err(AnomalyStoreError::Validation(_))));
        let rel = store.record_rel(&saved.file_name);
        assert!(!rel.starts_with('/'));
        assert!(!rel.contains(".."));
    }
}

#[cfg(test)]
mod aut264_tests {
    use super::*;
    use crate::ports::anomaly_store::AnomalyStorePort;
    use sddia_io::{FrictionCodeDto, FrictionOrigin, FrictionSeverity};

    fn lab_store(tmp: &tempfile::TempDir) -> FsAnomalyStore {
        let dir = tmp.path().join("lab-anomalies");
        FsAnomalyStore::new(&dir, "lab-anomalies")
    }

    fn obs(context: &str, at: &str) -> RecordAnomalyObservation {
        RecordAnomalyObservation {
            code: FrictionCodeDto::PegamentoCognitivo,
            raw_code: Some("PEGAMENTO_COGNITIVO".into()),
            severity: FrictionSeverity::Friction,
            origin: FrictionOrigin::Engine,
            context: context.into(),
            duration_ms_impacted: 1,
            execution_id: None,
            tracker_ref: None,
            observed_at_utc: at.into(),
        }
    }

    fn seed(store: &FsAnomalyStore, context: &str) -> PersistedAnomalyResult {
        store
            .record_observation(&obs(context, "2026-12-16T00:00:00Z"))
            .unwrap()
    }

    fn file_bytes(store: &FsAnomalyStore, file_name: &str) -> Vec<u8> {
        fs::read(store.anomalies_dir.join(file_name)).unwrap()
    }

    fn assert_no_tmp(store: &FsAnomalyStore) {
        let names: Vec<_> = fs::read_dir(&store.anomalies_dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.iter().all(|n| n.len() <= 128));
        assert!(!names.iter().any(|n| n.contains(".tmp")));
    }

    #[test]
    fn aut264_legacy_json_without_hysteresis_fields_loads() {
        let tmp = tempfile::TempDir::new().unwrap();
        let store = lab_store(&tmp);
        fs::create_dir_all(&store.anomalies_dir).unwrap();
        let fingerprint = "friction|PEGAMENTO_COGNITIVO|legado";
        let file_name = anomaly_json_filename(fingerprint);
        let legacy = serde_json::json!({
            "fingerprint": fingerprint,
            "code": "PEGAMENTO_COGNITIVO",
            "severity": "friction",
            "origin": "engine",
            "status": "observed",
            "occurrences": 1,
            "duration_ms_impacted": 1,
            "pareto_score": 1.0,
            "execution_ids": [],
            "tracker_refs": [],
            "first_seen_at_utc": "2026-12-16T00:00:00Z",
            "last_seen_at_utc": "2026-12-16T00:00:00Z"
        });
        fs::write(
            store.anomalies_dir.join(&file_name),
            format!("{}\n", serde_json::to_string_pretty(&legacy).unwrap()),
        )
        .unwrap();
        let loaded = store.load_by_fingerprint(fingerprint).unwrap().unwrap();
        assert_eq!(loaded.clean_windows_count, 0);
        assert!(loaded.recovered_at_utc.is_none());
        assert!(file_name.len() <= 128);
    }

    #[test]
    fn aut264_fs_hysteresis_threshold_reset_idempotent_and_atomic() {
        let tmp = tempfile::TempDir::new().unwrap();
        let store = lab_store(&tmp);
        let saved = seed(&store, "ventana");
        let fp = saved.record.fingerprint.clone();
        let absent: Vec<String> = Vec::new();
        let n = 3u64;
        for step in 1..n {
            let report = store
                .apply_clean_window(&absent, &format!("2026-12-16T00:0{step}:00Z"), n)
                .unwrap();
            assert_eq!(report.written, 1);
            assert_eq!(report.incremented, 1);
            assert_eq!(report.transitioned, 0);
            let loaded = store.load_by_fingerprint(&fp).unwrap().unwrap();
            assert_eq!(loaded.status, AnomalyStatus::Observed);
            assert_eq!(loaded.clean_windows_count, step);
            assert!(loaded.recovered_at_utc.is_none());
            assert_no_tmp(&store);
        }
        let closed = store
            .apply_clean_window(&absent, "2026-12-16T00:03:00Z", n)
            .unwrap();
        assert_eq!(closed.transitioned, 1);
        let recovered = store.load_by_fingerprint(&fp).unwrap().unwrap();
        assert_eq!(recovered.status, AnomalyStatus::Recovered);
        assert_eq!(
            recovered.recovered_at_utc.as_deref(),
            Some("2026-12-16T00:03:00Z")
        );
        let before = file_bytes(&store, &saved.file_name);
        let second = store
            .apply_clean_window(&absent, "2026-12-16T00:04:00Z", n)
            .unwrap();
        assert_eq!(second.written, 0);
        assert_eq!(second.unchanged, 1);
        assert_eq!(file_bytes(&store, &saved.file_name), before);
        let reloaded = store.load_by_fingerprint(&fp).unwrap().unwrap();
        assert_eq!(
            reloaded.recovered_at_utc.as_deref(),
            Some("2026-12-16T00:03:00Z")
        );

        let reactivated = store
            .record_observation(&obs("ventana", "2026-12-16T00:05:00Z"))
            .unwrap();
        assert_eq!(reactivated.record.status, AnomalyStatus::Observed);
        assert_eq!(reactivated.record.clean_windows_count, 0);
        assert!(reactivated.record.recovered_at_utc.is_none());
        assert_no_tmp(&store);
    }

    #[test]
    fn aut264_pending_triage_reappearance_clears_recovered_stamp() {
        let tmp = tempfile::TempDir::new().unwrap();
        let store = lab_store(&tmp);
        let _saved = seed(&store, "triage-back");
        let closed = store
            .apply_clean_window(&[], "2026-12-16T01:00:00Z", 0)
            .unwrap();
        assert_eq!(closed.transitioned, 1);
        let input = PromoteAnomalyInput {
            observation: obs("triage-back", "2026-12-16T02:00:00Z"),
            occurrences: 1,
            extra_execution_ids: Vec::new(),
            extra_tracker_refs: Vec::new(),
        };
        let back = store.record_pending_triage(&input).unwrap();
        assert_eq!(back.record.status, AnomalyStatus::PendingTriage);
        assert_eq!(back.record.clean_windows_count, 0);
        assert!(back.record.recovered_at_utc.is_none());
    }

    #[test]
    fn aut264_terminal_statuses_are_immutable_on_disk() {
        let tmp = tempfile::TempDir::new().unwrap();
        let store = lab_store(&tmp);
        for (idx, status) in [
            AnomalyStatus::Promoted,
            AnomalyStatus::Linked,
            AnomalyStatus::Dismissed,
        ]
        .into_iter()
        .enumerate()
        {
            let context = format!("terminal-{idx}");
            let saved = seed(&store, &context);
            let mut raw = saved.record.clone();
            raw.status = status;
            raw.clean_windows_count = 2;
            raw.recovered_at_utc = Some("2026-12-16T00:00:00Z".into());
            store
                .persist_anomaly_update(&saved.file_name, &raw)
                .unwrap();
            let before = file_bytes(&store, &saved.file_name);
            let report = store
                .apply_clean_window(&[], "2026-12-16T09:00:00Z", 1)
                .unwrap();
            assert_eq!(report.written, 0);
            assert_eq!(file_bytes(&store, &saved.file_name), before);
            let seen = store
                .record_observation(&obs(&context, "2026-12-16T10:00:00Z"))
                .unwrap();
            assert_eq!(seen.record.status, status);
            assert_eq!(seen.record.clean_windows_count, 2);
            assert_eq!(
                seen.record.recovered_at_utc.as_deref(),
                Some("2026-12-16T00:00:00Z")
            );
        }
        assert_no_tmp(&store);
    }
}
