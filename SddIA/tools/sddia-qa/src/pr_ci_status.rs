//! AUT-292 F3: `pr-ci-status --json` — lectura única PR/CI remoto + pruebas/atestación EDA.

use crate::repo_baseline_status::{git_stdout, json_has_absolute_host_paths};
use crate::runtime_proofs_status::collect_proofs_status;
use execute_process::engine::accept_pr_remote_ci::{self, RemoteCiAssessment};
use serde_json::{json, Value};
use std::path::Path;

struct Parsed {
    tracker_ref: Option<String>,
    commit: Option<String>,
    branch: Option<String>,
    pr_url: Option<String>,
}

fn parse_args(args: &[String]) -> Result<Parsed, ()> {
    let mut json = false;
    let mut tracker_ref = None;
    let mut commit = None;
    let mut branch = None;
    let mut pr_url = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--tracker-ref" | "--commit" | "--branch" | "--pr-url" => {
                let raw = args.get(i + 1).ok_or(())?;
                if raw.trim().is_empty() {
                    return Err(());
                }
                match args[i].as_str() {
                    "--tracker-ref" => tracker_ref = Some(raw.clone()),
                    "--commit" => commit = Some(raw.clone()),
                    "--pr-url" => pr_url = Some(raw.clone()),
                    _ => branch = Some(raw.clone()),
                }
                i += 1;
            }
            _ => return Err(()),
        }
        i += 1;
    }
    if !json {
        return Err(());
    }
    Ok(Parsed {
        tracker_ref,
        commit,
        branch,
        pr_url,
    })
}

fn invalid_if_provided(raw: &Option<String>, ok: bool) -> bool {
    raw.as_ref().is_some_and(|s| !s.trim().is_empty()) && !ok
}

fn resolve_branch(repo: &Path, explicit: Option<&str>) -> Result<String, String> {
    if let Some(b) = explicit {
        return Ok(b.to_string());
    }
    git_stdout(repo, &["symbolic-ref", "--short", "HEAD"]).or_else(|_| {
        git_stdout(repo, &["rev-parse", "--abbrev-ref", "HEAD"])
    })
}

fn assessment_json(assessment: &RemoteCiAssessment) -> Value {
    json!({
        "ci_green": assessment.ci_green,
        "blocked": assessment.blocked,
        "pr_url": assessment.pr_url,
        "friction_id": assessment.friction_id,
        "checks": assessment.checks,
        "pr_state": assessment.pr_state,
        "head_ref_oid": assessment.head_ref_oid,
        "merge_commit_oid": assessment.merge_commit_oid,
    })
}

fn sanitize_pr_url_injected(raw: Option<&str>) -> Option<String> {
    let t = raw?.trim();
    if t.is_empty() {
        return None;
    }
    let probe = json!({ "pr_url": t });
    let serialized = serde_json::to_string(&probe).unwrap_or_default();
    if json_has_absolute_host_paths(&serialized) {
        return None;
    }
    Some(t.to_string())
}

pub fn collect_pr_ci_status(
    repo: &Path,
    tracker_raw: Option<&str>,
    commit_raw: Option<&str>,
    branch_raw: Option<&str>,
    pr_url_raw: Option<&str>,
    skip_lab: bool,
) -> Result<Value, String> {
    let tracker = sanitize_tracker_opt(tracker_raw);
    let commit = sanitize_commit_opt(commit_raw);
    let branch = sanitize_branch_opt(branch_raw);
    let pr_url_injected = sanitize_pr_url_injected(pr_url_raw);

    if invalid_if_provided(
        &tracker_raw.map(str::to_string),
        tracker_raw.is_none() || tracker.is_some(),
    ) || invalid_if_provided(
        &commit_raw.map(str::to_string),
        commit_raw.is_none() || commit.is_some(),
    ) || invalid_if_provided(
        &branch_raw.map(str::to_string),
        branch_raw.is_none() || branch.is_some(),
    ) || invalid_if_provided(
        &pr_url_raw.map(str::to_string),
        pr_url_raw.is_none() || pr_url_injected.is_some(),
    ) {
        return Ok(json!({
            "success": false,
            "error": "invalid_parameters",
            "branch": Value::Null,
            "pr_ci": Value::Null,
            "proofs": Value::Null
        }));
    }

    let branch_name = match resolve_branch(repo, branch) {
        Ok(b) if !b.is_empty() && b != "HEAD" => b,
        _ => {
            return Ok(json!({
                "success": false,
                "error": "branch_unresolvable",
                "branch": Value::Null,
                "pr_ci": Value::Null,
                "proofs": Value::Null
            }));
        }
    };

    let inputs = match pr_url_injected.as_ref() {
        Some(url) => json!({ "pr_url": url }),
        None => json!({}),
    };
    let state = json!({});
    let assessment = accept_pr_remote_ci::assess_for_accept_merge(
        repo,
        &inputs,
        &state,
        &branch_name,
        skip_lab,
    )
    .map_err(|e| e)?;

    let proofs = collect_proofs_status(
        repo,
        tracker,
        commit,
        Some(branch_name.as_str()),
    )
    .unwrap_or_else(|_| proofs_fail_closed());

    let out = json!({
        "success": true,
        "branch": branch_name,
        "pr_ci": assessment_json(&assessment),
        "proofs": proofs
    });
    let raw = serde_json::to_string(&out).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        return Ok(json!({
            "success": false,
            "error": "da2_host_path_leak",
            "branch": Value::Null,
            "pr_ci": Value::Null,
            "proofs": Value::Null
        }));
    }
    Ok(out)
}

fn proofs_fail_closed() -> Value {
    json!({
        "success": false,
        "pr_merged": { "tracker_ref": Value::Null, "exists": false, "size_bytes": 0,
            "merge_commit_hash": Value::Null, "event_id": Value::Null, "merged_at": Value::Null, "rel": Value::Null },
        "dlt_anchor": { "found": false, "lookup": Value::Null, "rel": Value::Null,
            "merkle_anchored": false, "merkle_root": Value::Null, "transaction_digest": Value::Null,
            "event_id": Value::Null, "merge_commit_hash": Value::Null },
        "qa_attestations": { "count": 0, "names": [], "items": [] },
        "telemetry_cards": { "tracker_ref": Value::Null, "exists": false, "size_bytes": 0, "rel": Value::Null },
        "telemetry_clusters": { "count": 0, "max_name_bytes": 0, "within_128_bytes": true, "offenders": [] },
        "runtime_store": {
            "events_redb": { "exists": false, "size_bytes": 0, "rel": ".SddIA/runtime/events.redb" },
            "bak_count": 0,
            "reanchor_queue": { "total_entries": 0, "matching_refs": 0, "rel": Value::Null }
        }
    })
}

fn sanitize_tracker_opt(raw: Option<&str>) -> Option<&str> {
    let t = raw?.trim();
    if t.is_empty()
        || t.contains('/')
        || t.contains('\\')
        || t.contains("..")
        || t.contains('\0')
        || !t
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        None
    } else {
        Some(t)
    }
}

fn sanitize_commit_opt(raw: Option<&str>) -> Option<&str> {
    let t = raw?.trim();
    if (4..=64).contains(&t.len()) && t.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(t)
    } else {
        None
    }
}

fn sanitize_branch_opt(raw: Option<&str>) -> Option<&str> {
    let t = raw?.trim();
    if t.is_empty() || t.contains('\0') || t.contains('\\') || t.contains("..") {
        None
    } else {
        Some(t)
    }
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    let parsed = match parse_args(args) {
        Ok(p) => p,
        Err(()) => {
            eprintln!(
                "pr-ci-status requiere --json\n  \
                 pr-ci-status [--json] [--branch <BRANCH>] [--pr-url <URL>] [--tracker-ref <ITEM>] [--commit <SHA>]"
            );
            return 1;
        }
    };
    let value = match collect_pr_ci_status(
        repo,
        parsed.tracker_ref.as_deref(),
        parsed.commit.as_deref(),
        parsed.branch.as_deref(),
        parsed.pr_url.as_deref(),
        false,
    ) {
        Ok(v) => v,
        Err(e) => json!({
            "success": false,
            "error": e,
            "branch": Value::Null,
            "pr_ci": Value::Null,
            "proofs": Value::Null
        }),
    };
    println!(
        "{}",
        serde_json::to_string(&value).unwrap_or_else(|_| "{}".into())
    );
    if value.get("success").and_then(|v| v.as_bool()) == Some(true) {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo_baseline_status::json_has_absolute_host_paths;
    use std::fs;
    use std::process::Command;
    use tempfile::TempDir;

    fn git_ok(repo: &Path, args: &[&str]) {
        let st = Command::new("git")
            .args(args)
            .current_dir(repo)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "aut292")
            .env("GIT_AUTHOR_EMAIL", "aut292@example.test")
            .env("GIT_COMMITTER_NAME", "aut292")
            .env("GIT_COMMITTER_EMAIL", "aut292@example.test")
            .status()
            .expect("git");
        assert!(st.success(), "git {:?} failed", args);
    }

    fn init_repo(tmp: &TempDir) -> std::path::PathBuf {
        let repo = tmp.path().to_path_buf();
        git_ok(&repo, &["init", "-b", "main"]);
        git_ok(&repo, &["config", "user.name", "aut292"]);
        git_ok(&repo, &["config", "user.email", "aut292@example.test"]);
        fs::write(repo.join("README.md"), "seed\n").unwrap();
        git_ok(&repo, &["add", "README.md"]);
        git_ok(&repo, &["commit", "-m", "seed"]);
        git_ok(&repo, &["branch", "feat/demo"]);
        repo
    }

    fn cumulo_min(repo: &Path) {
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs","dlt_reanchor":".SddIA/queue"},"paths":{"telemetryRoot":".SddIA/telemetry","telemetryCardsRel":"cards","telemetryClustersRel":"clusters"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join(".SddIA/proofs")).unwrap();
    }

    #[test]
    fn aut292_invalid_tracker_fail_closed() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        cumulo_min(&repo);
        let v = collect_pr_ci_status(
            &repo,
            Some("bad/item"),
            None,
            Some("feat/demo"),
            None,
            false,
        )
        .unwrap();
        assert_eq!(v["success"], false);
        assert_eq!(v["error"], "invalid_parameters");
    }

    #[test]
    fn aut292_lab_simulated_pr_ci_green_without_gh() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        cumulo_min(&repo);
        // AUT-296: DI skip_lab=true (sin puente env); assert proofs section present.
        let v = collect_pr_ci_status(&repo, None, None, Some("feat/demo"), None, true).unwrap();
        assert_eq!(v["success"], true);
        assert_eq!(v["branch"], "feat/demo");
        assert_eq!(v["pr_ci"]["blocked"], false);
        assert!(v.get("proofs").is_some());
        let raw = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut292_cli_requires_json() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        assert_eq!(run(&repo, &[]), 1);
    }

    #[test]
    fn aut296_cli_skip_lab_false_without_pr_is_blocked() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        cumulo_min(&repo);
        let v = collect_pr_ci_status(&repo, None, None, Some("feat/demo"), None, false).unwrap();
        assert_eq!(v["success"], true);
        assert_eq!(v["branch"], "feat/demo");
        assert_eq!(v["pr_ci"]["blocked"], true);
        assert!(v.get("proofs").is_some());
    }

    #[test]
    fn aut297_lab_pr_url_unblocked_without_gh() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        cumulo_min(&repo);
        let lab_url = "https://github.com/org/repo/pull/0";
        let v = collect_pr_ci_status(
            &repo,
            None,
            None,
            Some("feat/demo"),
            Some(lab_url),
            false,
        )
        .unwrap();
        assert_eq!(v["success"], true);
        assert_eq!(v["pr_ci"]["blocked"], false);
        assert_eq!(v["pr_ci"]["pr_url"], lab_url);
        let raw = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut297_invalid_pr_url_absolute_host_path() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        cumulo_min(&repo);
        let leak = format!("https://x.test/{}", "/home/leak");
        let v = collect_pr_ci_status(
            &repo,
            None,
            None,
            Some("feat/demo"),
            Some(&leak),
            false,
        )
        .unwrap();
        assert_eq!(v["success"], false);
        assert_eq!(v["error"], "invalid_parameters");
    }

    #[test]
    fn aut297_cli_accepts_pr_url_flag() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        cumulo_min(&repo);
        let url = "https://github.com/org/repo/pull/0";
        let args = vec![
            "--json".into(),
            "--branch".into(),
            "feat/demo".into(),
            "--pr-url".into(),
            url.into(),
        ];
        assert_eq!(run(&repo, &args), 0);
    }

    #[test]
    fn aut297_empty_pr_url_rejected_by_cli() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        let args = vec![
            "--json".into(),
            "--pr-url".into(),
            "   ".into(),
        ];
        assert_eq!(run(&repo, &args), 1);
    }

    #[test]
    fn aut314_assessment_json_emits_additive_fields() {
        let assessment = RemoteCiAssessment {
            ci_green: true,
            blocked: false,
            pr_url: Some("https://github.com/org/repo/pull/1".into()),
            friction_id: None,
            checks: vec![],
            pr_state: Some("OPEN".into()),
            head_ref_oid: Some("abc123".into()),
            merge_commit_oid: None,
        };
        let v = assessment_json(&assessment);
        assert_eq!(v["ci_green"], true);
        assert_eq!(v["blocked"], false);
        assert_eq!(v["pr_url"], "https://github.com/org/repo/pull/1");
        assert_eq!(v["friction_id"], Value::Null);
        assert!(v["checks"].is_array());
        assert_eq!(v["pr_state"], "OPEN");
        assert_eq!(v["head_ref_oid"], "abc123");
        assert_eq!(v["merge_commit_oid"], Value::Null);
    }

    #[test]
    fn aut314_assessment_json_no_absolute_host_paths() {
        let assessment = RemoteCiAssessment {
            ci_green: false,
            blocked: true,
            pr_url: Some("https://github.com/org/repo/pull/2".into()),
            friction_id: Some("remote_ci_checks_pending".into()),
            checks: vec![json!({"name": "ci", "status": "IN_PROGRESS"})],
            pr_state: Some("OPEN".into()),
            head_ref_oid: Some("deadbeef".into()),
            merge_commit_oid: None,
        };
        let v = assessment_json(&assessment);
        let envelope = json!({
            "success": true,
            "branch": "feat/demo",
            "pr_ci": v,
            "proofs": json!({})
        });
        let raw = serde_json::to_string(&envelope).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut314_skip_lab_emits_null_identity_fields() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        cumulo_min(&repo);
        let v = collect_pr_ci_status(&repo, None, None, Some("feat/demo"), None, true).unwrap();
        assert_eq!(v["success"], true);
        assert_eq!(v["pr_ci"]["pr_state"], Value::Null);
        assert_eq!(v["pr_ci"]["head_ref_oid"], Value::Null);
        assert_eq!(v["pr_ci"]["merge_commit_oid"], Value::Null);
        assert!(v["pr_ci"].get("ci_green").is_some());
        assert!(v["pr_ci"].get("blocked").is_some());
        assert!(v["pr_ci"].get("checks").is_some());
    }

    #[test]
    fn aut331_pr_ci_status_inherits_details_url() {
        let item = json!({
            "name": "quality",
            "status": "completed",
            "conclusion": "success",
            "detailsUrl": "https://github.com/org/repo/actions/runs/42",
            "workflowName": "CI"
        });
        let check = execute_process::engine::accept_pr_remote_ci::flatten_rollup_check(&item);
        let assessment = RemoteCiAssessment {
            ci_green: true,
            blocked: false,
            pr_url: Some("https://github.com/org/repo/pull/1".into()),
            friction_id: None,
            checks: vec![check],
            pr_state: Some("OPEN".into()),
            head_ref_oid: Some("abc123".into()),
            merge_commit_oid: None,
        };
        let v = assessment_json(&assessment);
        assert_eq!(v["checks"][0]["name"], "quality");
        assert_eq!(v["checks"][0]["status"], "COMPLETED");
        assert_eq!(v["checks"][0]["conclusion"], "SUCCESS");
        assert_eq!(
            v["checks"][0]["details_url"],
            "https://github.com/org/repo/actions/runs/42"
        );
        assert_eq!(v["checks"][0]["workflow_name"], "CI");
        assert!(v.get("ci_green").is_some());
        assert!(v.get("blocked").is_some());
        assert!(v.get("pr_state").is_some());
        assert!(v.get("head_ref_oid").is_some());
    }

    #[test]
    fn aut331_checks_no_absolute_host_paths() {
        let item = json!({
            "name": "quality",
            "status": "COMPLETED",
            "conclusion": "FAILURE",
            "detailsUrl": "https://github.com/org/repo/actions/runs/9",
            "workflowName": "CI"
        });
        let check = execute_process::engine::accept_pr_remote_ci::flatten_rollup_check(&item);
        let assessment = RemoteCiAssessment {
            ci_green: false,
            blocked: true,
            pr_url: Some("https://github.com/org/repo/pull/2".into()),
            friction_id: Some("remote_ci_checks_failed".into()),
            checks: vec![check],
            pr_state: Some("OPEN".into()),
            head_ref_oid: Some("deadbeef".into()),
            merge_commit_oid: None,
        };
        let v = assessment_json(&assessment);
        let envelope = json!({
            "success": true,
            "branch": "feat/demo",
            "pr_ci": v,
            "proofs": json!({})
        });
        let raw = serde_json::to_string(&envelope).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
        assert_eq!(
            envelope["pr_ci"]["checks"][0]["details_url"],
            "https://github.com/org/repo/actions/runs/9"
        );
    }

}
