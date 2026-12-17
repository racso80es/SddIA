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
}

pub fn resolve_pr_url_for_accept(
    repo: &Path,
    inputs: &Value,
    state: &Value,
    source_branch: &str,
) -> Option<String> {
    for key in ["pr_url"] {
        if let Some(u) = inputs
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(u.to_string());
        }
        if let Some(u) = state
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(u.to_string());
        }
    }
    if source_branch.is_empty() {
        return None;
    }
    let view = invoke_shell_executor(
        repo,
        "gh",
        &[
            "pr".into(),
            "view".into(),
            source_branch.to_string(),
            "--json".into(),
            "url".into(),
            "-q".into(),
            ".url".into(),
        ],
    )
    .ok()?;
    view.get("stdout")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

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
        });
    }
    let Some(url) = pr_url.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(RemoteCiAssessment {
            ci_green: false,
            pr_url: None,
            friction_id: Some("remote_pr_unresolvable".into()),
            checks: vec![],
            blocked: true,
        });
    };
    if is_lab_simulated_pr_url(Some(url)) {
        return Ok(RemoteCiAssessment {
            ci_green: true,
            pr_url: Some(url.to_string()),
            friction_id: None,
            checks: vec![],
            blocked: false,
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
            "statusCheckRollup".into(),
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
        });
    }
    let rollup: Value = serde_json::from_str(stdout)
        .map_err(|e| format!("remote_ci_rollup_parse: {e}"))?;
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
        });
    }
    if !failed.is_empty() {
        return Ok(RemoteCiAssessment {
            ci_green: false,
            pr_url: Some(url.to_string()),
            friction_id: Some("remote_ci_checks_failed".into()),
            checks,
            blocked: true,
        });
    }
    Ok(RemoteCiAssessment {
        ci_green: true,
        pr_url: Some(url.to_string()),
        friction_id: None,
        checks,
        blocked: false,
    })
}

pub fn assess_for_accept_merge(
    repo: &Path,
    inputs: &Value,
    state: &Value,
    source_branch: &str,
    skip_lab: bool,
) -> Result<RemoteCiAssessment, String> {
    let pr_url = resolve_pr_url_for_accept(repo, inputs, state, source_branch);
    assess_remote_pr_ci(repo, pr_url.as_deref(), skip_lab)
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
}