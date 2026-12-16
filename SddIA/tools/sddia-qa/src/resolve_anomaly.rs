//! Canal 1: `sddia-qa resolve-anomaly` (AUT-265).

use crate::linear_anomaly_tracker::LinearAnomalyTracker;
use crate::list_anomalies::canal1_stdout;
use crate::repo_baseline_status::json_has_absolute_host_paths;
use serde_json::{json, Value};
use sddia_telemetry_rollup::{
    anomalies_rel_path_from_cumulo, resolve_anomaly, AnomalyTrackerPort, CreateIssueDraft,
    FsAnomalyStore, GovernanceError, ResolveAction, ResolveCommand, TrackerPage,
};
use std::path::Path;

const SCHEMA_VERSION: &str = "1.0.0";

struct ResolveFlags {
    fingerprint: String,
    action: ResolveAction,
    tracker_ref: Option<String>,
    reason: Option<String>,
    priority: Option<u8>,
}

pub fn output_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "sddia.qa.resolve-anomaly.output/1.0.0",
        "title": "resolve-anomaly output",
        "type": "object",
        "additionalProperties": false,
        "required": ["schema_version", "success", "output_schema"],
        "properties": {
            "schema_version": {"type": "string", "const": "1.0.0"},
            "success": {"type": "boolean"},
            "action": {"type": "string", "enum": ["promote_to_pbi", "link_existing_pbi", "dismiss"]},
            "fingerprint": {"type": "string"},
            "status": {"type": "string"},
            "tracker_ref": {"type": ["string", "null"]},
            "dismiss_reason": {"type": ["string", "null"]},
            "record_rel": {"type": "string"},
            "create_issue_called": {"type": "boolean"},
            "priority": {"type": ["integer", "null"]},
            "error_code": {
                "type": "string",
                "enum": [
                    "INVALID_INPUT",
                    "NOT_FOUND",
                    "ILLEGAL_TRANSITION",
                    "DA2_HOST_PATH_VIOLATION",
                    "TRACKER_CREATE_FAILED",
                    "LIST_TRUNCATED",
                    "WIP_LIMIT",
                    "STORE_ERROR",
                    "TRACKER_UNCONFIGURED"
                ]
            },
            "message": {"type": "string"},
            "output_schema": {"type": "object"}
        }
    })
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    let (code, body) = execute(repo, args);
    println!("{}", canal1_stdout(&body));
    code
}

pub fn execute(repo: &Path, args: &[String]) -> (i32, Value) {
    let flags = match parse_flags(args) {
        Ok(flags) => flags,
        Err(message) => return fail("INVALID_INPUT", message),
    };
    if flags.action == ResolveAction::PromoteToPbi {
        match LinearAnomalyTracker::from_repo(repo) {
            Ok(tracker) => apply(repo, &flags, &tracker),
            Err(_) => fail("TRACKER_UNCONFIGURED", "tracker linear no configurado"),
        }
    } else {
        apply(repo, &flags, &SilentTracker)
    }
}

pub fn execute_with<T: AnomalyTrackerPort>(repo: &Path, args: &[String], tracker: &T) -> (i32, Value) {
    let flags = match parse_flags(args) {
        Ok(flags) => flags,
        Err(message) => return fail("INVALID_INPUT", message),
    };
    apply(repo, &flags, tracker)
}

fn apply<T: AnomalyTrackerPort>(repo: &Path, flags: &ResolveFlags, tracker: &T) -> (i32, Value) {
    let store = match FsAnomalyStore::from_repo_cumulo(repo) {
        Ok(store) => store,
        Err(_) => return fail("STORE_ERROR", "almacen de anomalias no disponible"),
    };
    let cmd = ResolveCommand {
        fingerprint: flags.fingerprint.clone(),
        action: flags.action,
        tracker_ref: flags.tracker_ref.clone(),
        reason: flags.reason.clone(),
        priority: flags.priority,
    };
    match resolve_anomaly(&store, tracker, &cmd) {
        Ok(out) => {
            let rel_dir = anomalies_rel_path_from_cumulo(repo).unwrap_or_default();
            let record_rel = if rel_dir.is_empty() {
                out.file_name.clone()
            } else {
                format!("{rel_dir}/{}", out.file_name)
            };
            let body = json!({
                "schema_version": SCHEMA_VERSION,
                "success": true,
                "action": action_token(flags.action),
                "fingerprint": flags.fingerprint,
                "status": status_token(out.status),
                "tracker_ref": out.tracker_ref,
                "dismiss_reason": out.dismiss_reason,
                "record_rel": record_rel,
                "create_issue_called": out.create_issue_called,
                "priority": out.priority_sent,
                "output_schema": output_schema(),
            });
            let raw = serde_json::to_string(&body).unwrap_or_default();
            if json_has_absolute_host_paths(&raw) || record_rel.starts_with('/') {
                return fail("DA2_HOST_PATH_VIOLATION", "DA-2: ruta absoluta de host en la salida");
            }
            (0, body)
        }
        Err(err) => {
            let (code, message) = map_err(err);
            fail(code, message)
        }
    }
}

fn map_err(err: GovernanceError) -> (&'static str, &'static str) {
    match err {
        GovernanceError::NotFound => ("NOT_FOUND", "fingerprint ausente"),
        GovernanceError::IllegalTransition => ("ILLEGAL_TRANSITION", "transicion ilegal"),
        GovernanceError::InvalidInput(field) => ("INVALID_INPUT", field),
        GovernanceError::ListTruncated => ("LIST_TRUNCATED", "list_truncated"),
        GovernanceError::WipSaturated => ("WIP_LIMIT", "wip saturado"),
        GovernanceError::Tracker => ("TRACKER_CREATE_FAILED", "tracker rechazó la operacion"),
        GovernanceError::Store => ("STORE_ERROR", "almacen de anomalias no disponible"),
        GovernanceError::Da2 => ("DA2_HOST_PATH_VIOLATION", "DA-2: ruta absoluta de host"),
    }
}

struct SilentTracker;

impl AnomalyTrackerPort for SilentTracker {
    fn list_page(&self, _: Option<&str>) -> Result<TrackerPage, String> {
        Err("tracker no invocado".into())
    }
    fn create_issue(&self, _: &CreateIssueDraft) -> Result<String, String> {
        Err("tracker no invocado".into())
    }
}

fn parse_flags(args: &[String]) -> Result<ResolveFlags, &'static str> {
    let mut json = false;
    let mut fingerprint = None;
    let mut action = None;
    let mut tracker_ref = None;
    let mut reason = None;
    let mut priority = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--fingerprint" => {
                i += 1;
                fingerprint = Some(required(args.get(i), "fingerprint")?);
            }
            "--action" => {
                i += 1;
                action = Some(parse_action(required(args.get(i), "action")?)?);
            }
            "--tracker-ref" => {
                i += 1;
                tracker_ref = Some(required(args.get(i), "tracker_ref")?);
            }
            "--reason" => {
                i += 1;
                reason = Some(required(args.get(i), "reason")?);
            }
            "--priority" => {
                i += 1;
                let raw = required(args.get(i), "priority")?;
                let value: u8 = raw.parse().map_err(|_| "priority")?;
                if !(1..=4).contains(&value) {
                    return Err("priority");
                }
                priority = Some(value);
            }
            other if other.starts_with('-') => return Err("flag no admitida"),
            _ => return Err("argumento posicional no admitido"),
        }
        i += 1;
    }
    if !json {
        return Err("resolve-anomaly requiere --json");
    }
    Ok(ResolveFlags {
        fingerprint: fingerprint.ok_or("fingerprint")?,
        action: action.ok_or("action")?,
        tracker_ref,
        reason,
        priority,
    })
}

fn required(value: Option<&String>, field: &'static str) -> Result<String, &'static str> {
    value
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or(field)
}

fn parse_action(raw: String) -> Result<ResolveAction, &'static str> {
    match raw.as_str() {
        "promote_to_pbi" => Ok(ResolveAction::PromoteToPbi),
        "link_existing_pbi" => Ok(ResolveAction::LinkExistingPbi),
        "dismiss" => Ok(ResolveAction::Dismiss),
        _ => Err("action"),
    }
}

fn action_token(action: ResolveAction) -> &'static str {
    match action {
        ResolveAction::PromoteToPbi => "promote_to_pbi",
        ResolveAction::LinkExistingPbi => "link_existing_pbi",
        ResolveAction::Dismiss => "dismiss",
    }
}

fn status_token(status: sddia_io::AnomalyStatus) -> String {
    match serde_json::to_value(status) {
        Ok(Value::String(text)) => text,
        _ => String::new(),
    }
}

fn fail(code: &str, message: &str) -> (i32, Value) {
    (
        1,
        json!({
            "schema_version": SCHEMA_VERSION,
            "success": false,
            "error_code": code,
            "message": message,
            "output_schema": output_schema(),
        }),
    )
}

#[cfg(test)]
mod aut265_resolve_tests {
    use super::*;
    use sddia_io::{AnomalyRecord, AnomalyStatus, FrictionCodeDto, FrictionOrigin, FrictionSeverity};
    use sddia_telemetry_rollup::AnomalyStorePort;
    use std::cell::RefCell;
    use sddia_telemetry_rollup::{
        anomaly_json_filename, fingerprint_marker, AnomalyTrackerPort, CreateIssueDraft, TrackerIssueView,
        TrackerPage, DEFAULT_WIP_LIMIT, LIST_PAGE_CAP,
    };
    use std::fs;

    struct ScriptTracker {
        pages: Vec<TrackerPage>,
        calls: RefCell<usize>,
        creates: RefCell<Vec<CreateIssueDraft>>,
        fail_create: bool,
    }

    impl ScriptTracker {
        fn new(pages: Vec<TrackerPage>, fail_create: bool) -> Self {
            Self {
                pages,
                calls: RefCell::new(0),
                creates: RefCell::new(Vec::new()),
                fail_create,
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
            if self.fail_create {
                Err("down".into())
            } else {
                Ok("AUT-265".into())
            }
        }
    }

    fn write_cumulo(repo: &Path) {
        let dir = repo.join("SddIA/core");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry/","telemetryAnomaliesRel":"anomalies/"}}"#,
        )
        .unwrap();
    }

    fn record(fp: &str, status: AnomalyStatus) -> AnomalyRecord {
        AnomalyRecord {
            fingerprint: fp.into(),
            code: FrictionCodeDto::DocCoherence,
            raw_code: None,
            severity: FrictionSeverity::Fracture,
            origin: FrictionOrigin::Agent,
            status,
            occurrences: 3,
            duration_ms_impacted: 4,
            pareto_score: 12.0,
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

    fn seed(repo: &Path, fp: &str, status: AnomalyStatus) {
        let store = FsAnomalyStore::from_repo_cumulo(repo).unwrap();
        let name = anomaly_json_filename(fp);
        assert!(name.len() <= 128);
        store.persist_anomaly_update(&name, &record(fp, status)).unwrap();
    }

    fn empty_page() -> Vec<TrackerPage> {
        vec![TrackerPage {
            items: Vec::new(),
            has_next_page: false,
            end_cursor: None,
        }]
    }

    fn status_of(repo: &Path, fp: &str) -> AnomalyStatus {
        FsAnomalyStore::from_repo_cumulo(repo)
            .unwrap()
            .load_by_fingerprint(fp)
            .unwrap()
            .unwrap()
            .status
    }

    #[test]
    fn dismiss_link_promote_guards_and_fail_closed() {
        let tmp = tempfile::tempdir().unwrap();
        write_cumulo(tmp.path());
        seed(tmp.path(), "fp-d", AnomalyStatus::PendingTriage);
        seed(tmp.path(), "fp-l", AnomalyStatus::Observed);
        seed(tmp.path(), "fp-p", AnomalyStatus::PendingTriage);
        seed(tmp.path(), "fp-t", AnomalyStatus::PendingTriage);
        seed(tmp.path(), "fp-w", AnomalyStatus::PendingTriage);
        seed(tmp.path(), "fp-dup", AnomalyStatus::Observed);
        seed(tmp.path(), "fp-f", AnomalyStatus::PendingTriage);
        seed(tmp.path(), "fp-x", AnomalyStatus::Recovered);

        let dismiss_tracker = ScriptTracker::new(empty_page(), false);
        let (code, body) = execute_with(
            tmp.path(),
            &[
                "--json".into(),
                "--fingerprint".into(),
                "fp-d".into(),
                "--action".into(),
                "dismiss".into(),
                "--reason".into(),
                "ruido de laboratorio".into(),
            ],
            &dismiss_tracker,
        );
        assert_eq!(code, 0, "{body}");
        assert_eq!(body["status"], "dismissed");
        assert_eq!(body["dismiss_reason"], "ruido de laboratorio");
        assert_eq!(body["create_issue_called"], false);
        assert_eq!(body["output_schema"]["$id"], "sddia.qa.resolve-anomaly.output/1.0.0");
        assert!(dismiss_tracker.creates.borrow().is_empty());
        assert_eq!(*dismiss_tracker.calls.borrow(), 0);

        let link_tracker = ScriptTracker::new(empty_page(), false);
        let (code, body) = execute_with(
            tmp.path(),
            &[
                "--json".into(),
                "--fingerprint".into(),
                "fp-l".into(),
                "--action".into(),
                "link_existing_pbi".into(),
                "--tracker-ref".into(),
                "AUT-77".into(),
            ],
            &link_tracker,
        );
        assert_eq!(code, 0, "{body}");
        assert_eq!(body["status"], "linked");
        assert_eq!(body["tracker_ref"], "AUT-77");
        assert_eq!(body["create_issue_called"], false);
        assert!(link_tracker.creates.borrow().is_empty());

        let promote = ScriptTracker::new(empty_page(), false);
        let (code, body) = execute_with(
            tmp.path(),
            &[
                "--json".into(),
                "--fingerprint".into(),
                "fp-p".into(),
                "--action".into(),
                "promote_to_pbi".into(),
                "--priority".into(),
                "3".into(),
            ],
            &promote,
        );
        assert_eq!(code, 0, "{body}");
        assert_eq!(body["status"], "promoted");
        assert_eq!(body["create_issue_called"], true);
        assert_eq!(body["priority"], 3);
        assert_eq!(body["tracker_ref"], "AUT-265");
        assert_eq!(promote.creates.borrow()[0].priority, 3);
        assert!(promote.creates.borrow()[0]
            .description
            .contains(&fingerprint_marker("fp-p")));

        let truncated = ScriptTracker::new(Vec::new(), false);
        let (code, body) = execute_with(
            tmp.path(),
            &[
                "--json".into(),
                "--fingerprint".into(),
                "fp-t".into(),
                "--action".into(),
                "promote_to_pbi".into(),
                "--priority".into(),
                "2".into(),
            ],
            &truncated,
        );
        assert_eq!(code, 1);
        assert_eq!(body["error_code"], "LIST_TRUNCATED");
        assert_eq!(*truncated.calls.borrow(), LIST_PAGE_CAP);
        assert!(truncated.creates.borrow().is_empty());
        assert_eq!(status_of(tmp.path(), "fp-t"), AnomalyStatus::PendingTriage);

        let open = (0..DEFAULT_WIP_LIMIT)
            .map(|i| TrackerIssueView {
                issue_ref: format!("AUT-{i}"),
                description: "fingerprint: other".into(),
                open: true,
            })
            .collect();
        let wip = ScriptTracker::new(
            vec![TrackerPage {
                items: open,
                has_next_page: false,
                end_cursor: None,
            }],
            false,
        );
        let (code, body) = execute_with(
            tmp.path(),
            &[
                "--json".into(),
                "--fingerprint".into(),
                "fp-w".into(),
                "--action".into(),
                "promote_to_pbi".into(),
                "--priority".into(),
                "1".into(),
            ],
            &wip,
        );
        assert_eq!(code, 1);
        assert_eq!(body["error_code"], "WIP_LIMIT");
        assert!(wip.creates.borrow().is_empty());
        assert_eq!(status_of(tmp.path(), "fp-w"), AnomalyStatus::PendingTriage);

        let dup = ScriptTracker::new(
            vec![TrackerPage {
                items: vec![TrackerIssueView {
                    issue_ref: "AUT-42".into(),
                    description: format!("{}\n", fingerprint_marker("fp-dup")),
                    open: true,
                }],
                has_next_page: false,
                end_cursor: None,
            }],
            false,
        );
        let (code, body) = execute_with(
            tmp.path(),
            &[
                "--json".into(),
                "--fingerprint".into(),
                "fp-dup".into(),
                "--action".into(),
                "promote_to_pbi".into(),
                "--priority".into(),
                "4".into(),
            ],
            &dup,
        );
        assert_eq!(code, 0, "{body}");
        assert_eq!(body["tracker_ref"], "AUT-42");
        assert_eq!(body["create_issue_called"], false);
        assert!(dup.creates.borrow().is_empty());
        assert_eq!(status_of(tmp.path(), "fp-dup"), AnomalyStatus::Promoted);

        let fail = ScriptTracker::new(empty_page(), true);
        let (code, body) = execute_with(
            tmp.path(),
            &[
                "--json".into(),
                "--fingerprint".into(),
                "fp-f".into(),
                "--action".into(),
                "promote_to_pbi".into(),
                "--priority".into(),
                "1".into(),
            ],
            &fail,
        );
        assert_eq!(code, 1);
        assert_eq!(body["error_code"], "TRACKER_CREATE_FAILED");
        assert_eq!(status_of(tmp.path(), "fp-f"), AnomalyStatus::PendingTriage);

        let illegal = ScriptTracker::new(empty_page(), false);
        let (code, body) = execute_with(
            tmp.path(),
            &[
                "--json".into(),
                "--fingerprint".into(),
                "fp-x".into(),
                "--action".into(),
                "dismiss".into(),
                "--reason".into(),
                "no".into(),
            ],
            &illegal,
        );
        assert_eq!(code, 1);
        assert_eq!(body["error_code"], "ILLEGAL_TRANSITION");
        assert_eq!(status_of(tmp.path(), "fp-x"), AnomalyStatus::Recovered);
        let raw = serde_json::to_string(&body).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
    }
}
