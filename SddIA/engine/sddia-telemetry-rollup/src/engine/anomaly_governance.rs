//! Gobernanza operador de anomalías (AUT-265). Sin `std::fs`, sin proceso, sin reloj.
//! El barrido de tracker replica el tope `LIST_PAGE_CAP × first=20` y el corte `list_truncated`.

use crate::ports::anomaly_store::AnomalyStorePort;
use sddia_io::{AnomalyRecord, AnomalyStatus};
use serde_json::Value;

pub const LIST_PAGE_CAP: usize = 50;
pub const LIST_PAGE_FIRST: u32 = 20;
pub const DEFAULT_WIP_LIMIT: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolveAction {
    PromoteToPbi,
    LinkExistingPbi,
    Dismiss,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrackerIssueView {
    pub issue_ref: String,
    pub description: String,
    pub open: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrackerPage {
    pub items: Vec<TrackerIssueView>,
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreateIssueDraft {
    pub title: String,
    pub description: String,
    pub priority: u8,
    pub fingerprint: String,
}

pub trait AnomalyTrackerPort {
    fn list_page(&self, after: Option<&str>) -> Result<TrackerPage, String>;
    fn create_issue(&self, draft: &CreateIssueDraft) -> Result<String, String>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolveCommand {
    pub fingerprint: String,
    pub action: ResolveAction,
    pub tracker_ref: Option<String>,
    pub reason: Option<String>,
    pub priority: Option<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolveOutcome {
    pub status: AnomalyStatus,
    pub tracker_ref: Option<String>,
    pub dismiss_reason: Option<String>,
    pub create_issue_called: bool,
    pub priority_sent: Option<u8>,
    pub file_name: String,
    pub list_truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernanceError {
    NotFound,
    IllegalTransition,
    InvalidInput(&'static str),
    ListTruncated,
    WipSaturated,
    Tracker,
    Store,
    Da2,
}

pub fn fingerprint_marker(fingerprint: &str) -> String {
    format!("fingerprint: {fingerprint}")
}

pub fn issue_matches_fingerprint(issue: &TrackerIssueView, fingerprint: &str) -> bool {
    let marker = fingerprint_marker(fingerprint);
    issue
        .description
        .lines()
        .any(|line| line.trim() == marker)
}

/// Barrido paginado. `list_truncated` queda en true si se agotan `LIST_PAGE_CAP` páginas con continuación.
pub fn sweep_tracker_pages<F>(mut fetch: F) -> Result<(Vec<TrackerIssueView>, bool), String>
where
    F: FnMut(Option<String>) -> Result<TrackerPage, String>,
{
    let mut all = Vec::new();
    let mut after: Option<String> = None;
    for _ in 0..LIST_PAGE_CAP {
        let page = fetch(after.clone())?;
        all.extend(page.items);
        if !page.has_next_page {
            return Ok((all, false));
        }
        match page.end_cursor {
            Some(cursor) if !cursor.is_empty() => after = Some(cursor),
            _ => return Ok((all, true)),
        }
    }
    Ok((all, true))
}

pub fn resolve_anomaly<S, T>(
    store: &S,
    tracker: &T,
    cmd: &ResolveCommand,
) -> Result<ResolveOutcome, GovernanceError>
where
    S: AnomalyStorePort,
    T: AnomalyTrackerPort,
{
    let fingerprint = cmd.fingerprint.trim();
    if fingerprint.is_empty() || text_has_host_path(fingerprint) {
        return Err(GovernanceError::InvalidInput("fingerprint"));
    }
    let record = store
        .load_by_fingerprint(fingerprint)
        .map_err(|_| GovernanceError::Store)?
        .ok_or(GovernanceError::NotFound)?;
    if illegal_status(record.status) {
        return Err(GovernanceError::IllegalTransition);
    }
    let file_name = file_name_for(store, fingerprint)?;
    if file_name.len() > 128 {
        return Err(GovernanceError::Store);
    }
    match cmd.action {
        ResolveAction::Dismiss => dismiss(store, &file_name, record, cmd),
        ResolveAction::LinkExistingPbi => link(store, &file_name, record, cmd),
        ResolveAction::PromoteToPbi => promote(store, tracker, &file_name, record, cmd),
    }
}

fn illegal_status(status: AnomalyStatus) -> bool {
    matches!(
        status,
        AnomalyStatus::Promoted
            | AnomalyStatus::Linked
            | AnomalyStatus::Dismissed
            | AnomalyStatus::Recovered
    )
}

fn file_name_for<S: AnomalyStorePort>(
    store: &S,
    fingerprint: &str,
) -> Result<String, GovernanceError> {
    let listed = store.list_anomalies().map_err(|_| GovernanceError::Store)?;
    listed
        .into_iter()
        .find(|row| row.record.fingerprint == fingerprint)
        .map(|row| row.file_name)
        .ok_or(GovernanceError::Store)
}

fn dismiss<S: AnomalyStorePort>(
    store: &S,
    file_name: &str,
    mut record: AnomalyRecord,
    cmd: &ResolveCommand,
) -> Result<ResolveOutcome, GovernanceError> {
    let reason = cmd
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(GovernanceError::InvalidInput("reason"))?;
    if text_has_host_path(reason) {
        return Err(GovernanceError::Da2);
    }
    record.status = AnomalyStatus::Dismissed;
    record.dismiss_reason = Some(reason.to_string());
    store
        .persist_anomaly_update(file_name, &record)
        .map_err(|_| GovernanceError::Store)?;
    Ok(outcome(&record, file_name, false, None, false))
}

fn link<S: AnomalyStorePort>(
    store: &S,
    file_name: &str,
    mut record: AnomalyRecord,
    cmd: &ResolveCommand,
) -> Result<ResolveOutcome, GovernanceError> {
    let tracker_ref = cmd
        .tracker_ref
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(GovernanceError::InvalidInput("tracker_ref"))?;
    if text_has_host_path(tracker_ref) {
        return Err(GovernanceError::Da2);
    }
    record.status = AnomalyStatus::Linked;
    record.tracker_ref = Some(tracker_ref.to_string());
    if !record.tracker_refs.iter().any(|r| r == tracker_ref) {
        record.tracker_refs.push(tracker_ref.to_string());
    }
    store
        .persist_anomaly_update(file_name, &record)
        .map_err(|_| GovernanceError::Store)?;
    Ok(outcome(&record, file_name, false, None, false))
}

fn promote<S, T>(
    store: &S,
    tracker: &T,
    file_name: &str,
    mut record: AnomalyRecord,
    cmd: &ResolveCommand,
) -> Result<ResolveOutcome, GovernanceError>
where
    S: AnomalyStorePort,
    T: AnomalyTrackerPort,
{
    let priority = match cmd.priority {
        Some(p) if (1..=4).contains(&p) => p,
        Some(_) => return Err(GovernanceError::InvalidInput("priority")),
        None => 2,
    };
    let (items, list_truncated) = sweep_tracker_pages(|after| tracker.list_page(after.as_deref()))
        .map_err(|_| GovernanceError::Tracker)?;
    if let Some(hit) = items
        .iter()
        .find(|item| issue_matches_fingerprint(item, &record.fingerprint))
    {
        let issue_ref = hit.issue_ref.trim();
        if issue_ref.is_empty() {
            return Err(GovernanceError::Tracker);
        }
        return seal_promoted(store, file_name, &mut record, issue_ref, false, None, list_truncated);
    }
    if list_truncated {
        return Err(GovernanceError::ListTruncated);
    }
    let open_count = items.iter().filter(|item| item.open).count();
    if open_count >= DEFAULT_WIP_LIMIT {
        return Err(GovernanceError::WipSaturated);
    }
    let draft = CreateIssueDraft {
        title: promote_title(&record),
        description: promote_description(&record),
        priority,
        fingerprint: record.fingerprint.clone(),
    };
    if text_has_host_path(&draft.title) || text_has_host_path(&draft.description) {
        return Err(GovernanceError::Da2);
    }
    let created = tracker.create_issue(&draft).map_err(|_| GovernanceError::Tracker)?;
    let issue_ref = created.trim();
    if issue_ref.is_empty() || text_has_host_path(issue_ref) {
        return Err(GovernanceError::Tracker);
    }
    seal_promoted(
        store,
        file_name,
        &mut record,
        issue_ref,
        true,
        Some(priority),
        false,
    )
}

fn seal_promoted<S: AnomalyStorePort>(
    store: &S,
    file_name: &str,
    record: &mut AnomalyRecord,
    issue_ref: &str,
    create_issue_called: bool,
    priority_sent: Option<u8>,
    list_truncated: bool,
) -> Result<ResolveOutcome, GovernanceError> {
    record.status = AnomalyStatus::Promoted;
    record.tracker_ref = Some(issue_ref.to_string());
    if !record.tracker_refs.iter().any(|r| r == issue_ref) {
        record.tracker_refs.push(issue_ref.to_string());
    }
    store
        .persist_anomaly_update(file_name, record)
        .map_err(|_| GovernanceError::Store)?;
    Ok(outcome(
        record,
        file_name,
        create_issue_called,
        priority_sent,
        list_truncated,
    ))
}

fn outcome(
    record: &AnomalyRecord,
    file_name: &str,
    create_issue_called: bool,
    priority_sent: Option<u8>,
    list_truncated: bool,
) -> ResolveOutcome {
    ResolveOutcome {
        status: record.status,
        tracker_ref: record.tracker_ref.clone(),
        dismiss_reason: record.dismiss_reason.clone(),
        create_issue_called,
        priority_sent,
        file_name: file_name.to_string(),
        list_truncated,
    }
}

fn promote_title(record: &AnomalyRecord) -> String {
    let severity = enum_token(&record.severity);
    let code = enum_token(&record.code);
    format!("[{severity}] {code} anomaly")
}

fn promote_description(record: &AnomalyRecord) -> String {
    format!(
        "{marker}\ncode: {code}\nseverity: {severity}\npareto_score: {score}\noccurrences: {occ}\n",
        marker = fingerprint_marker(&record.fingerprint),
        code = enum_token(&record.code),
        severity = enum_token(&record.severity),
        score = record.pareto_score,
        occ = record.occurrences,
    )
}

fn enum_token<T: serde::Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(text)) => text,
        _ => String::new(),
    }
}

fn text_has_host_path(raw: &str) -> bool {
    raw.split_whitespace().any(token_is_absolute) || token_is_absolute(raw.trim())
}

fn token_is_absolute(token: &str) -> bool {
    let t = token.trim_matches(|c: char| {
        matches!(c, '"' | '\'' | '`' | ',' | ';' | '(' | ')' | '[' | ']' | ':')
    });
    if t.starts_with('/') || t.starts_with("~/") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

#[cfg(test)]
mod aut265_tests {
    use super::*;
    use crate::ports::anomaly_store::AnomalyStoreError;
    use sddia_io::{FrictionCodeDto, FrictionOrigin, FrictionSeverity};
    use std::cell::RefCell;

    struct MemStore {
        record: RefCell<Option<AnomalyRecord>>,
        file_name: String,
    }

    impl MemStore {
        fn new(record: AnomalyRecord) -> Self {
            Self {
                record: RefCell::new(Some(record)),
                file_name: "anomaly.json".into(),
            }
        }

        fn current(&self) -> AnomalyRecord {
            self.record.borrow().clone().expect("record")
        }
    }

    impl AnomalyStorePort for MemStore {
        fn record_observation(
            &self,
            _: &crate::RecordAnomalyObservation,
        ) -> Result<crate::PersistedAnomalyResult, AnomalyStoreError> {
            Err(AnomalyStoreError::Validation("unused".into()))
        }
        fn load_by_fingerprint(
            &self,
            fingerprint: &str,
        ) -> Result<Option<AnomalyRecord>, AnomalyStoreError> {
            Ok(self.record.borrow().clone().filter(|r| r.fingerprint == fingerprint))
        }
        fn record_pending_triage(
            &self,
            _: &crate::PromoteAnomalyInput,
        ) -> Result<crate::PersistedAnomalyResult, AnomalyStoreError> {
            Err(AnomalyStoreError::Validation("unused".into()))
        }
        fn mark_telegram_notified(&self, _: &str, _: &str) -> Result<bool, AnomalyStoreError> {
            Err(AnomalyStoreError::Validation("unused".into()))
        }
        fn list_anomalies(&self) -> Result<Vec<crate::ListedAnomaly>, AnomalyStoreError> {
            Ok(self
                .record
                .borrow()
                .clone()
                .into_iter()
                .map(|record| crate::ListedAnomaly {
                    file_name: self.file_name.clone(),
                    record,
                })
                .collect())
        }
        fn persist_anomaly_update(
            &self,
            file_name: &str,
            record: &AnomalyRecord,
        ) -> Result<(), AnomalyStoreError> {
            if file_name != self.file_name {
                return Err(AnomalyStoreError::Validation("file_name".into()));
            }
            *self.record.borrow_mut() = Some(record.clone());
            Ok(())
        }
        fn apply_clean_window(
            &self,
            _: &[String],
            _: &str,
            _: u64,
        ) -> Result<crate::CleanWindowReport, AnomalyStoreError> {
            Err(AnomalyStoreError::Validation("unused".into()))
        }
    }

    struct ScriptTracker {
        pages: Vec<TrackerPage>,
        calls: RefCell<usize>,
        creates: RefCell<Vec<CreateIssueDraft>>,
        create_result: Result<String, ()>,
    }

    impl ScriptTracker {
        fn pages(pages: Vec<TrackerPage>) -> Self {
            Self {
                pages,
                calls: RefCell::new(0),
                creates: RefCell::new(Vec::new()),
                create_result: Ok("AUT-900".into()),
            }
        }

        fn failing_create(pages: Vec<TrackerPage>) -> Self {
            Self {
                pages,
                calls: RefCell::new(0),
                creates: RefCell::new(Vec::new()),
                create_result: Err(()),
            }
        }
    }

    impl AnomalyTrackerPort for ScriptTracker {
        fn list_page(&self, _: Option<&str>) -> Result<TrackerPage, String> {
            let mut calls = self.calls.borrow_mut();
            let idx = *calls;
            *calls += 1;
            if idx < self.pages.len() {
                return Ok(self.pages[idx].clone());
            }
            Ok(TrackerPage {
                items: Vec::new(),
                has_next_page: true,
                end_cursor: Some(format!("c{idx}")),
            })
        }
        fn create_issue(&self, draft: &CreateIssueDraft) -> Result<String, String> {
            self.creates.borrow_mut().push(draft.clone());
            self.create_result
                .clone()
                .map_err(|_| "tracker down".into())
        }
    }

    fn sample(fp: &str, status: AnomalyStatus) -> AnomalyRecord {
        AnomalyRecord {
            fingerprint: fp.into(),
            code: FrictionCodeDto::Unclassified,
            raw_code: None,
            severity: FrictionSeverity::Friction,
            origin: FrictionOrigin::Engine,
            status,
            occurrences: 2,
            duration_ms_impacted: 5,
            pareto_score: 10.0,
            execution_ids: Vec::new(),
            tracker_refs: Vec::new(),
            first_seen_at_utc: "2026-12-16T00:00:00Z".into(),
            last_seen_at_utc: "2026-12-16T00:00:00Z".into(),
            tracker_ref: None,
            dismiss_reason: None,
            telegram_notified_at_utc: None,
            recovered_at_utc: None,
            clean_windows_count: 0,
        }
    }

    fn open_issue(issue_ref: &str, description: &str) -> TrackerIssueView {
        TrackerIssueView {
            issue_ref: issue_ref.into(),
            description: description.into(),
            open: true,
        }
    }

    fn one_page(items: Vec<TrackerIssueView>) -> Vec<TrackerPage> {
        vec![TrackerPage {
            items,
            has_next_page: false,
            end_cursor: None,
        }]
    }

    #[test]
    fn sweep_stops_at_page_cap_and_marks_truncated() {
        let calls = RefCell::new(0usize);
        let (items, truncated) = sweep_tracker_pages(|_| {
            *calls.borrow_mut() += 1;
            Ok(TrackerPage {
                items: vec![open_issue("AUT-1", "other")],
                has_next_page: true,
                end_cursor: Some("cursor".into()),
            })
        })
        .unwrap();
        assert_eq!(*calls.borrow(), LIST_PAGE_CAP);
        assert_eq!(LIST_PAGE_CAP, 50);
        assert_eq!(LIST_PAGE_FIRST, 20);
        assert!(truncated);
        assert_eq!(items.len(), 50);
    }

    #[test]
    fn dismiss_requires_reason_and_skips_tracker() {
        let store = MemStore::new(sample("fp-d", AnomalyStatus::PendingTriage));
        let tracker = ScriptTracker::pages(one_page(vec![]));
        let missing = resolve_anomaly(
            &store,
            &tracker,
            &ResolveCommand {
                fingerprint: "fp-d".into(),
                action: ResolveAction::Dismiss,
                tracker_ref: None,
                reason: Some("  ".into()),
                priority: None,
            },
        );
        assert_eq!(missing, Err(GovernanceError::InvalidInput("reason")));
        assert_eq!(store.current().status, AnomalyStatus::PendingTriage);
        let ok = resolve_anomaly(
            &store,
            &tracker,
            &ResolveCommand {
                fingerprint: "fp-d".into(),
                action: ResolveAction::Dismiss,
                tracker_ref: None,
                reason: Some("ruido de laboratorio".into()),
                priority: None,
            },
        )
        .unwrap();
        assert_eq!(ok.status, AnomalyStatus::Dismissed);
        assert_eq!(ok.dismiss_reason.as_deref(), Some("ruido de laboratorio"));
        assert!(!ok.create_issue_called);
        assert_eq!(*tracker.calls.borrow(), 0);
        assert!(tracker.creates.borrow().is_empty());
    }

    #[test]
    fn link_existing_seals_ref_without_create_issue() {
        let store = MemStore::new(sample("fp-l", AnomalyStatus::Observed));
        let tracker = ScriptTracker::pages(one_page(vec![]));
        let ok = resolve_anomaly(
            &store,
            &tracker,
            &ResolveCommand {
                fingerprint: "fp-l".into(),
                action: ResolveAction::LinkExistingPbi,
                tracker_ref: Some("AUT-77".into()),
                reason: None,
                priority: None,
            },
        )
        .unwrap();
        assert_eq!(ok.status, AnomalyStatus::Linked);
        assert_eq!(ok.tracker_ref.as_deref(), Some("AUT-77"));
        assert!(!ok.create_issue_called);
        assert!(tracker.creates.borrow().is_empty());
        assert_eq!(*tracker.calls.borrow(), 0);
        assert_eq!(store.current().tracker_refs, vec!["AUT-77".to_string()]);
    }

    #[test]
    fn promote_blocks_when_list_truncated_and_does_not_mutate() {
        let store = MemStore::new(sample("fp-t", AnomalyStatus::PendingTriage));
        let tracker = ScriptTracker::pages(Vec::new());
        let err = resolve_anomaly(
            &store,
            &tracker,
            &ResolveCommand {
                fingerprint: "fp-t".into(),
                action: ResolveAction::PromoteToPbi,
                tracker_ref: None,
                reason: None,
                priority: Some(2),
            },
        );
        assert_eq!(err, Err(GovernanceError::ListTruncated));
        assert_eq!(*tracker.calls.borrow(), LIST_PAGE_CAP);
        assert!(tracker.creates.borrow().is_empty());
        assert_eq!(store.current().status, AnomalyStatus::PendingTriage);
        assert!(store.current().tracker_ref.is_none());
    }

    #[test]
    fn promote_blocks_when_wip_reaches_default_limit() {
        let store = MemStore::new(sample("fp-w", AnomalyStatus::PendingTriage));
        let items = (0..DEFAULT_WIP_LIMIT)
            .map(|i| open_issue(&format!("AUT-{i}"), "fingerprint: other"))
            .collect();
        let tracker = ScriptTracker::pages(one_page(items));
        let err = resolve_anomaly(
            &store,
            &tracker,
            &ResolveCommand {
                fingerprint: "fp-w".into(),
                action: ResolveAction::PromoteToPbi,
                tracker_ref: None,
                reason: None,
                priority: Some(1),
            },
        );
        assert_eq!(DEFAULT_WIP_LIMIT, 10);
        assert_eq!(err, Err(GovernanceError::WipSaturated));
        assert!(tracker.creates.borrow().is_empty());
        assert_eq!(store.current().status, AnomalyStatus::PendingTriage);
    }

    #[test]
    fn promote_dedup_by_fingerprint_skips_create_and_seals_promoted() {
        let store = MemStore::new(sample("fp-dup", AnomalyStatus::Observed));
        let tracker = ScriptTracker::pages(one_page(vec![open_issue(
            "AUT-42",
            "fingerprint: fp-dup\ncode: UNCLASSIFIED\n",
        )]));
        let ok = resolve_anomaly(
            &store,
            &tracker,
            &ResolveCommand {
                fingerprint: "fp-dup".into(),
                action: ResolveAction::PromoteToPbi,
                tracker_ref: None,
                reason: None,
                priority: Some(4),
            },
        )
        .unwrap();
        assert_eq!(ok.status, AnomalyStatus::Promoted);
        assert_eq!(ok.tracker_ref.as_deref(), Some("AUT-42"));
        assert!(!ok.create_issue_called);
        assert!(tracker.creates.borrow().is_empty());
        assert_eq!(store.current().status, AnomalyStatus::Promoted);
    }

    #[test]
    fn promote_sends_priority_and_transitions_only_after_issue_ref() {
        let store = MemStore::new(sample("fp-p", AnomalyStatus::PendingTriage));
        let tracker = ScriptTracker::pages(one_page(vec![]));
        let ok = resolve_anomaly(
            &store,
            &tracker,
            &ResolveCommand {
                fingerprint: "fp-p".into(),
                action: ResolveAction::PromoteToPbi,
                tracker_ref: None,
                reason: None,
                priority: Some(3),
            },
        )
        .unwrap();
        assert!(ok.create_issue_called);
        assert_eq!(ok.priority_sent, Some(3));
        assert_eq!(ok.tracker_ref.as_deref(), Some("AUT-900"));
        assert_eq!(ok.status, AnomalyStatus::Promoted);
        let draft = tracker.creates.borrow()[0].clone();
        assert_eq!(draft.priority, 3);
        assert!(draft.description.contains("fingerprint: fp-p"));
        assert_eq!(store.current().status, AnomalyStatus::Promoted);
    }

    #[test]
    fn promote_tracker_failure_does_not_mutate_record() {
        let store = MemStore::new(sample("fp-f", AnomalyStatus::PendingTriage));
        let tracker = ScriptTracker::failing_create(one_page(vec![]));
        let err = resolve_anomaly(
            &store,
            &tracker,
            &ResolveCommand {
                fingerprint: "fp-f".into(),
                action: ResolveAction::PromoteToPbi,
                tracker_ref: None,
                reason: None,
                priority: Some(1),
            },
        );
        assert_eq!(err, Err(GovernanceError::Tracker));
        assert_eq!(tracker.creates.borrow().len(), 1);
        assert_eq!(store.current().status, AnomalyStatus::PendingTriage);
        assert!(store.current().tracker_ref.is_none());
    }

    #[test]
    fn illegal_transition_on_terminal_and_recovered() {
        for status in [
            AnomalyStatus::Promoted,
            AnomalyStatus::Linked,
            AnomalyStatus::Dismissed,
            AnomalyStatus::Recovered,
        ] {
            let store = MemStore::new(sample("fp-x", status));
            let tracker = ScriptTracker::pages(one_page(vec![]));
            let err = resolve_anomaly(
                &store,
                &tracker,
                &ResolveCommand {
                    fingerprint: "fp-x".into(),
                    action: ResolveAction::Dismiss,
                    tracker_ref: None,
                    reason: Some("no".into()),
                    priority: None,
                },
            );
            assert_eq!(err, Err(GovernanceError::IllegalTransition));
            assert_eq!(store.current().status, status);
            assert_eq!(*tracker.calls.borrow(), 0);
        }
    }

    #[test]
    fn persisted_file_name_stays_within_128_bytes() {
        let store = MemStore::new(sample("fp-name", AnomalyStatus::PendingTriage));
        assert!(store.file_name.len() <= 128);
        let tracker = ScriptTracker::pages(one_page(vec![]));
        let ok = resolve_anomaly(
            &store,
            &tracker,
            &ResolveCommand {
                fingerprint: "fp-name".into(),
                action: ResolveAction::Dismiss,
                tracker_ref: None,
                reason: Some("nombre acotado".into()),
                priority: None,
            },
        )
        .unwrap();
        assert!(ok.file_name.len() <= 128);
    }
}
