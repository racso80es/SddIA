//! Gate de checks CI remotos para `accept-pr` / handoff PPR (AUT-146).

use super::capsules::invoke_shell_executor;
use super::eda_bus_topology::is_lab_simulated_pr_url;
use serde_json::{json, Value};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct RemoteCiAssessment {
    pub ci_green: bool,
    pub pr_url: Option<String>,
    pub friction_id: Option<String>,
    pub checks: Vec<Value>,
    pub blocked: bool,
    pub pr_state: Option<String>,
    pub head_ref_oid: Option<String>,
    pub merge_commit_oid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PrUrlResolve {
    Found(String),
    Unresolvable,
    GhViewFailed,
}

fn is_shell_token_safe(token: &str) -> bool {
    !token.chars().any(|c| "\n\r;|><`".contains(c))
        && !token.contains("&&")
        && !token.contains("$(")
        && !token.contains('&')
}

fn url_from_inputs_state(inputs: &Value, state: &Value, key: &str) -> Option<String> {
    inputs
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            state
                .get(key)
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
}

fn resolve_pr_url_for_accept(
    repo: &Path,
    inputs: &Value,
    state: &Value,
    source_branch: &str,
) -> PrUrlResolve {
    if let Some(u) = url_from_inputs_state(inputs, state, "pr_url") {
        return PrUrlResolve::Found(u);
    }
    if let Some(u) = url_from_inputs_state(inputs, state, "remote_pr_url") {
        return PrUrlResolve::Found(u);
    }
    if source_branch.is_empty() || !is_shell_token_safe(source_branch) {
        return PrUrlResolve::Unresolvable;
    }
    let gh_args = vec![
        "pr".into(),
        "view".into(),
        source_branch.to_string(),
        "--json".into(),
        "url".into(),
        "-q".into(),
        ".url".into(),
    ];
    let view = match invoke_shell_executor(repo, "gh", &gh_args) {
        Ok(v) => v,
        Err(_) => {
            if repo.join(".git").exists() {
                return PrUrlResolve::GhViewFailed;
            }
            return PrUrlResolve::Unresolvable;
        }
    };
    match view
        .get("stdout")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
    {
        Some(url) => PrUrlResolve::Found(url),
        None => PrUrlResolve::Unresolvable,
    }
}

/// Extrae identidad PR desde el payload `gh pr view --json` (fail-soft).
fn extract_pr_identity(payload: &Value) -> (Option<String>, Option<String>, Option<String>) {
    let pr_state = payload
        .get("state")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let head_ref_oid = payload
        .get("headRefOid")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let merge_commit_oid = match payload.get("mergeCommit") {
        Some(Value::Object(obj)) => obj
            .get("oid")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        _ => None,
    };
    (pr_state, head_ref_oid, merge_commit_oid)
}

const GH_PR_VIEW_JSON_FIELDS: &str = "state,headRefOid,mergeCommit,statusCheckRollup";

pub fn assess_remote_pr_ci(
    repo: &Path,
    pr_url: Option<&str>,
    skip_lab: bool,
) -> Result<RemoteCiAssessment, String> {
    if skip_lab {
        return Ok(RemoteCiAssessment {
            ci_green: true,
            pr_url: pr_url.map(str::to_string),
            friction_id: None,
            checks: vec![],
            blocked: false,
            pr_state: None,
            head_ref_oid: None,
            merge_commit_oid: None,
        });
    }
    let Some(url) = pr_url.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(RemoteCiAssessment {
            ci_green: false,
            pr_url: None,
            friction_id: Some("remote_pr_unresolvable".into()),
            checks: vec![],
            blocked: true,
            pr_state: None,
            head_ref_oid: None,
            merge_commit_oid: None,
        });
    };
    if is_lab_simulated_pr_url(Some(url)) {
        return Ok(RemoteCiAssessment {
            ci_green: true,
            pr_url: Some(url.to_string()),
            friction_id: None,
            checks: vec![],
            blocked: false,
            pr_state: None,
            head_ref_oid: None,
            merge_commit_oid: None,
        });
    }
    let data = invoke_shell_executor(
        repo,
        "gh",
        &[
            "pr".into(),
            "view".into(),
            url.to_string(),
            "--json".into(),
            GH_PR_VIEW_JSON_FIELDS.into(),
        ],
    )
    .map_err(|e| format!("remote_ci_gh_view_failed: {e}"))?;
    let stdout = data
        .get("stdout")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if stdout.is_empty() {
        return Ok(RemoteCiAssessment {
            ci_green: false,
            pr_url: Some(url.to_string()),
            friction_id: Some("remote_ci_no_checks".into()),
            checks: vec![],
            blocked: true,
            pr_state: None,
            head_ref_oid: None,
            merge_commit_oid: None,
        });
    }
    let rollup: Value = serde_json::from_str(stdout)
        .map_err(|e| format!("remote_ci_rollup_parse: {e}"))?;
    let (pr_state, head_ref_oid, merge_commit_oid) = extract_pr_identity(&rollup);
    let items = rollup
        .get("statusCheckRollup")
        .or(Some(&rollup))
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if items.is_empty() {
        return Ok(RemoteCiAssessment {
            ci_green: false,
            pr_url: Some(url.to_string()),
            friction_id: Some("remote_ci_empty_rollup".into()),
            checks: vec![],
            blocked: true,
            pr_state,
            head_ref_oid,
            merge_commit_oid,
        });
    }
    let mut checks = Vec::new();
    let mut pending = Vec::new();
    let mut failed = Vec::new();
    for item in &items {
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .or_else(|| item.get("context").and_then(|v| v.as_str()))
            .unwrap_or("check");
        let status = item
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_ascii_uppercase();
        let conclusion = item
            .get("conclusion")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_ascii_uppercase();
        checks.push(json!({
            "name": name,
            "status": status,
            "conclusion": conclusion,
        }));
        let in_flight = matches!(
            status.as_str(),
            "IN_PROGRESS" | "QUEUED" | "PENDING" | "WAITING" | "REQUESTED"
        );
        let fail_conc = matches!(
            conclusion.as_str(),
            "FAILURE" | "FAILED" | "CANCELLED" | "TIMED_OUT" | "ACTION_REQUIRED" | "STARTUP_FAILURE"
        );
        if in_flight || (status != "COMPLETED" && conclusion.is_empty()) {
            pending.push(name);
        } else if fail_conc {
            failed.push(name);
        }
    }
    if !pending.is_empty() {
        return Ok(RemoteCiAssessment {
            ci_green: false,
            pr_url: Some(url.to_string()),
            friction_id: Some("remote_ci_checks_pending".into()),
            checks,
            blocked: true,
            pr_state,
            head_ref_oid,
            merge_commit_oid,
        });
    }
    if !failed.is_empty() {
        return Ok(RemoteCiAssessment {
            ci_green: false,
            pr_url: Some(url.to_string()),
            friction_id: Some("remote_ci_checks_failed".into()),
            checks,
            blocked: true,
            pr_state,
            head_ref_oid,
            merge_commit_oid,
        });
    }
    Ok(RemoteCiAssessment {
        ci_green: true,
        pr_url: Some(url.to_string()),
        friction_id: None,
        checks,
        blocked: false,
        pr_state,
        head_ref_oid,
        merge_commit_oid,
    })
}

pub fn assess_for_accept_merge(
    repo: &Path,
    inputs: &Value,
    state: &Value,
    source_branch: &str,
    skip_lab: bool,
) -> Result<RemoteCiAssessment, String> {
    match resolve_pr_url_for_accept(repo, inputs, state, source_branch) {
        PrUrlResolve::Found(url) => assess_remote_pr_ci(repo, Some(url.as_str()), skip_lab),
        PrUrlResolve::Unresolvable => assess_remote_pr_ci(repo, None, skip_lab),
        PrUrlResolve::GhViewFailed if skip_lab => assess_remote_pr_ci(repo, None, skip_lab),
        PrUrlResolve::GhViewFailed => Ok(RemoteCiAssessment {
            ci_green: false,
            pr_url: None,
            friction_id: Some("remote_ci_gh_view_failed".into()),
            checks: vec![],
            blocked: true,
            pr_state: None,
            head_ref_oid: None,
            merge_commit_oid: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aut284_skip_lab_injected_bypasses_unresolvable_pr() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let assessment = assess_for_accept_merge(
            repo,
            &json!({}),
            &json!({}),
            "fix/no-pr",
            true,
        )
        .expect("assess");
        assert!(!assessment.blocked);
        assert!(assessment.ci_green);
    }

    #[test]
    fn aut284_skip_lab_false_blocks_without_pr() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let assessment = assess_for_accept_merge(
            repo,
            &json!({}),
            &json!({}),
            "fix/no-pr",
            false,
        )
        .expect("assess");
        assert!(assessment.blocked);
        assert_eq!(
            assessment.friction_id.as_deref(),
            Some("remote_pr_unresolvable")
        );
    }

    #[test]
    fn aut297_remote_pr_url_alias_in_state_resolves() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let url = "https://github.com/org/repo/pull/0";
        let assessment = assess_for_accept_merge(
            repo,
            &json!({}),
            &json!({ "remote_pr_url": url }),
            "fix/ignored-branch",
            false,
        )
        .expect("assess");
        assert!(!assessment.blocked);
        assert_eq!(assessment.friction_id, None);
    }

    #[test]
    fn aut297_pr_url_precedence_over_remote_pr_url() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let assessment = assess_for_accept_merge(
            repo,
            &json!({ "pr_url": "https://github.com/org/repo/pull/0" }),
            &json!({ "remote_pr_url": "https://github.com/other/repo/pull/99" }),
            "fix/branch",
            false,
        )
        .expect("assess");
        assert_eq!(
            assessment.pr_url.as_deref(),
            Some("https://github.com/org/repo/pull/0")
        );
    }

    #[test]
    fn aut297_unsafe_branch_skips_gh_view() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let assessment = assess_for_accept_merge(
            repo,
            &json!({}),
            &json!({}),
            "fix;drop",
            false,
        )
        .expect("assess");
        assert!(assessment.blocked);
        assert_eq!(
            assessment.friction_id.as_deref(),
            Some("remote_pr_unresolvable")
        );
    }

    #[test]
    fn aut297_git_repo_gh_view_failure_is_fail_closed() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        std::process::Command::new("git")
            .args(["init", "-b", "main"])
            .current_dir(repo)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .expect("git init");
        let assessment = assess_for_accept_merge(
            repo,
            &json!({}),
            &json!({}),
            "fix/demo",
            false,
        )
        .expect("assess");
        assert!(assessment.blocked);
        assert_eq!(
            assessment.friction_id.as_deref(),
            Some("remote_ci_gh_view_failed")
        );
    }

    #[test]
    fn rollup_pending_blocks() {
        let rollup = json!({
            "statusCheckRollup": [
                {"name": "smoke", "status": "IN_PROGRESS", "conclusion": ""}
            ]
        });
        let items = rollup["statusCheckRollup"].as_array().unwrap();
        let mut pending = Vec::new();
        for item in items {
            let status = item["status"].as_str().unwrap_or("").to_ascii_uppercase();
            if matches!(status.as_str(), "IN_PROGRESS" | "QUEUED" | "PENDING") {
                pending.push(item["name"].as_str().unwrap_or("check"));
            }
        }
        assert_eq!(pending, vec!["smoke"]);
    }

    #[test]
    fn aut314_gh_json_fields_include_state_oids() {
        assert!(GH_PR_VIEW_JSON_FIELDS.contains("state"));
        assert!(GH_PR_VIEW_JSON_FIELDS.contains("headRefOid"));
        assert!(GH_PR_VIEW_JSON_FIELDS.contains("mergeCommit"));
        assert!(GH_PR_VIEW_JSON_FIELDS.contains("statusCheckRollup"));
        assert_eq!(
            GH_PR_VIEW_JSON_FIELDS,
            "state,headRefOid,mergeCommit,statusCheckRollup"
        );
    }

    #[test]
    fn aut314_extract_identity_from_object_merge_commit() {
        let payload = json!({
            "state": "MERGED",
            "headRefOid": "abc123def456",
            "mergeCommit": { "oid": "mergeoid789" },
            "statusCheckRollup": []
        });
        let (state, head, merge) = extract_pr_identity(&payload);
        assert_eq!(state.as_deref(), Some("MERGED"));
        assert_eq!(head.as_deref(), Some("abc123def456"));
        assert_eq!(merge.as_deref(), Some("mergeoid789"));
    }

    #[test]
    fn aut314_extract_identity_null_merge_commit() {
        let payload = json!({
            "state": "OPEN",
            "headRefOid": "deadbeef",
            "mergeCommit": null,
            "statusCheckRollup": []
        });
        let (state, head, merge) = extract_pr_identity(&payload);
        assert_eq!(state.as_deref(), Some("OPEN"));
        assert_eq!(head.as_deref(), Some("deadbeef"));
        assert_eq!(merge, None);
    }

    #[test]
    fn aut314_extract_identity_string_merge_commit_tolerated() {
        let payload = json!({
            "state": "MERGED",
            "headRefOid": "aaa",
            "mergeCommit": "bbbccc",
            "statusCheckRollup": []
        });
        let (_, _, merge) = extract_pr_identity(&payload);
        assert_eq!(merge.as_deref(), Some("bbbccc"));
    }

    #[test]
    fn aut314_early_return_fields_are_none() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let skip = assess_remote_pr_ci(repo, None, true).expect("skip_lab");
        assert_eq!(skip.pr_state, None);
        assert_eq!(skip.head_ref_oid, None);
        assert_eq!(skip.merge_commit_oid, None);

        let unres = assess_remote_pr_ci(repo, None, false).expect("unresolvable");
        assert!(unres.blocked);
        assert_eq!(unres.pr_state, None);
        assert_eq!(unres.head_ref_oid, None);
        assert_eq!(unres.merge_commit_oid, None);

        let lab = assess_remote_pr_ci(
            repo,
            Some("https://github.com/org/repo/pull/0"),
            false,
        )
        .expect("lab");
        assert!(!lab.blocked);
        assert_eq!(lab.pr_state, None);
        assert_eq!(lab.head_ref_oid, None);
        assert_eq!(lab.merge_commit_oid, None);
    }
}
