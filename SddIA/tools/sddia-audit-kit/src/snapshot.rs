//! Operación `snapshot`.

use crate::canal1::{Canal1Outcome, Canal1Source, CANAL1_SUBCOMMANDS};
use crate::clock::parse;
use crate::error::AuditKitError;
use crate::ops::SnapshotRequest;
use crate::sanitize::{RedactionCounts, Sanitizer};
use sddia_core::primitives::RelRepoPath;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

pub struct SnapshotDeps {
    pub canal1: Arc<dyn Canal1Source>,
}

pub fn run_snapshot(req: SnapshotRequest, deps: &SnapshotDeps) -> Result<Value, AuditKitError> {
    if !(1..=3650).contains(&req.window_days) {
        return Err(AuditKitError::RequestInvalid("window_days".into()));
    }
    let as_of = parse(&req.as_of)?;
    let until = as_of;
    let since = as_of.minus_days(req.window_days);
    let mut scope: Vec<String> = Vec::new();
    for p in &req.scope_paths {
        RelRepoPath::parse(p).map_err(|e| AuditKitError::RequestInvalid(e.to_string()))?;
        if !scope.contains(p) {
            scope.push(p.clone());
        }
    }
    scope.sort();
    let since_s = since.to_rfc3339_z();
    let until_s = until.to_rfc3339_z();
    let rollup_args = vec![
        "--since".into(),
        since_s.clone(),
        "--until".into(),
        until_s.clone(),
    ];
    let mut canal1 = BTreeMap::new();
    let mut gaps: Vec<String> = Vec::new();
    for sub in CANAL1_SUBCOMMANDS {
        let args = if sub == "telemetry-rollup" {
            rollup_args.as_slice()
        } else {
            &[]
        };
        let entry = match deps.canal1.run(sub, args) {
            Canal1Outcome::Ok { exit_code, body } => {
                let status = if exit_code == 0 {
                    "ok"
                } else {
                    "nonzero_exit"
                };
                json!({
                    "status": status,
                    "exit_code": exit_code,
                    "body": body,
                })
            }
            Canal1Outcome::Gap(reason) => {
                gaps.push(format!("canal1:{sub}:{reason}"));
                json!({
                    "status": "gap",
                    "reason": reason,
                })
            }
        };
        canal1.insert(sub.to_string(), entry);
    }
    let mut git_value = Value::Null;
    if let Some(commits) = req.git_log_stat {
        let (g, _) = crate::git_window::filter(&commits, since, until, &scope)?;
        git_value = g;
    } else {
        gaps.push("git:log_stat_absent".into());
    }
    gaps.sort();
    gaps.dedup();
    let mut out = json!({
        "schema": "sddia.audit.snapshot",
        "schema_version": "1.0.0",
        "as_of": as_of.to_rfc3339_z(),
        "window": {
            "days": req.window_days,
            "since": since_s,
            "until": until_s,
        },
        "scope_paths": scope,
        "canal1": canal1,
        "git": git_value,
        "unverified_gaps": gaps,
        "redactions": { "secrets": 0, "abs_paths": 0 },
    });
    let mut counts = RedactionCounts::default();
    Sanitizer::sanitize_value(&mut out, &mut counts);
    out["redactions"] = json!({
        "secrets": counts.secrets,
        "abs_paths": counts.abs_paths,
    });
    Ok(out)
}