//! Cliente de `linear-tracker-adapter` para `resolve-anomaly` (AUT-265).
//! Paginación `first = 20`, tope de barrido en el motor (`LIST_PAGE_CAP`).

use serde_json::{json, Value};
use serde_yaml::Value as Yaml;
use sddia_telemetry_rollup::{
    AnomalyTrackerPort, CreateIssueDraft, TrackerIssueView, TrackerPage, LIST_PAGE_FIRST,
};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct LinearBinding {
    pub team_key: String,
    pub project_id: Option<String>,
    pub label_pbi: String,
    pub state_backlog: String,
}

#[derive(Debug, Clone)]
pub struct LinearAnomalyTracker {
    bin: PathBuf,
    binding: LinearBinding,
}

impl LinearAnomalyTracker {
    pub fn from_repo(repo: &Path) -> Result<Self, &'static str> {
        let binding = load_binding(repo)?;
        let bin = adapter_bin(repo).ok_or("TRACKER_UNCONFIGURED")?;
        Ok(Self { bin, binding })
    }
}

pub fn load_binding(repo: &Path) -> Result<LinearBinding, &'static str> {
    let text = std::fs::read_to_string(repo.join(".SddIA/project.md")).map_err(|_| "TRACKER_UNCONFIGURED")?;
    let fm = frontmatter(&text).ok_or("TRACKER_UNCONFIGURED")?;
    let doc: Yaml = serde_yaml::from_str(fm).map_err(|_| "TRACKER_UNCONFIGURED")?;
    let tracker = doc.get("tracker").ok_or("TRACKER_UNCONFIGURED")?;
    let provider = tracker.get("provider").and_then(Yaml::as_str).unwrap_or("");
    if provider != "linear" {
        return Err("TRACKER_UNCONFIGURED");
    }
    let team_key = tracker
        .get("team_key")
        .and_then(Yaml::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("TRACKER_UNCONFIGURED")?
        .to_string();
    let project_id = tracker
        .get("project_id")
        .and_then(Yaml::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let label_pbi = tracker
        .get("labels")
        .and_then(|v| v.get("pbi"))
        .and_then(Yaml::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("pbi")
        .to_string();
    let state_backlog = tracker
        .get("state_map")
        .and_then(|v| v.get("backlog"))
        .and_then(Yaml::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Backlog")
        .to_string();
    Ok(LinearBinding {
        team_key,
        project_id,
        label_pbi,
        state_backlog,
    })
}

fn adapter_bin(repo: &Path) -> Option<PathBuf> {
    for rel in [
        "SddIA/target/release/linear-tracker-adapter",
        "SddIA/target/debug/linear-tracker-adapter",
    ] {
        let path = repo.join(rel);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn frontmatter(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n"))?;
    let end = rest.find("\n---")?;
    Some(&rest[..end])
}

pub fn list_issues_request(binding: &LinearBinding, after: Option<&str>) -> Value {
    let mut request = json!({
        "operation": "list_issues",
        "team_key": binding.team_key,
        "labels": [binding.label_pbi],
        "first": LIST_PAGE_FIRST,
    });
    if let Some(project_id) = binding.project_id.as_deref() {
        request["project_id"] = json!(project_id);
    }
    if let Some(cursor) = after {
        request["after"] = json!(cursor);
    }
    json!({ "request": request })
}

pub fn create_issue_request(binding: &LinearBinding, draft: &CreateIssueDraft) -> Value {
    let mut request = json!({
        "operation": "create_issue",
        "team_key": binding.team_key,
        "title": draft.title,
        "description": draft.description,
        "labels": [binding.label_pbi],
        "state_name": binding.state_backlog,
        "priority": draft.priority,
    });
    if let Some(project_id) = binding.project_id.as_deref() {
        request["project_id"] = json!(project_id);
    }
    json!({ "request": request })
}

fn invoke(bin: &Path, request: &Value) -> Result<Value, String> {
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "TRACKER_SPAWN".to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        let body = serde_json::to_string(request).map_err(|_| "TRACKER_SPAWN".to_string())?;
        stdin
            .write_all(body.as_bytes())
            .map_err(|_| "TRACKER_SPAWN".to_string())?;
    }
    let output = child.wait_with_output().map_err(|_| "TRACKER_SPAWN".to_string())?;
    if !output.status.success() {
        return Err("TRACKER_SPAWN".into());
    }
    let doc: Value = serde_json::from_slice(&output.stdout).map_err(|_| "TRACKER_SPAWN".to_string())?;
    if doc.get("success").and_then(|v| v.as_bool()) != Some(true) {
        return Err("TRACKER_SPAWN".into());
    }
    doc.get("result").cloned().ok_or_else(|| "TRACKER_SPAWN".into())
}

fn parse_page(result: &Value) -> Result<TrackerPage, String> {
    let items = result
        .get("items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "TRACKER_SPAWN".to_string())?;
    let views = items.iter().map(issue_view).collect();
    let has_next_page = result
        .pointer("/page_info/has_next_page")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let end_cursor = result
        .pointer("/page_info/end_cursor")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    Ok(TrackerPage {
        items: views,
        has_next_page,
        end_cursor,
    })
}

fn issue_view(item: &Value) -> TrackerIssueView {
    let issue_ref = item
        .get("identifier")
        .or_else(|| item.get("issue_ref"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let description = item
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let state = item
        .get("state_type")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let open = !matches!(state.as_str(), "completed" | "canceled" | "cancelled");
    TrackerIssueView {
        issue_ref,
        description,
        open,
    }
}

impl AnomalyTrackerPort for LinearAnomalyTracker {
    fn list_page(&self, after: Option<&str>) -> Result<TrackerPage, String> {
        let result = invoke(&self.bin, &list_issues_request(&self.binding, after))?;
        parse_page(&result)
    }

    fn create_issue(&self, draft: &CreateIssueDraft) -> Result<String, String> {
        let result = invoke(&self.bin, &create_issue_request(&self.binding, draft))?;
        result
            .get("issue_ref")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .ok_or_else(|| "TRACKER_SPAWN".into())
    }
}

#[cfg(test)]
mod aut265_client_tests {
    use super::*;

    fn binding() -> LinearBinding {
        LinearBinding {
            team_key: "AUT".into(),
            project_id: None,
            label_pbi: "Pbi".into(),
            state_backlog: "Backlog".into(),
        }
    }

    #[test]
    fn list_request_uses_page_size_20() {
        let req = list_issues_request(&binding(), Some("cursor-1"));
        assert_eq!(req["request"]["first"], LIST_PAGE_FIRST);
        assert_eq!(LIST_PAGE_FIRST, 20);
        assert_eq!(req["request"]["operation"], "list_issues");
        assert_eq!(req["request"]["after"], "cursor-1");
        assert_eq!(req["request"]["labels"][0], "Pbi");
    }

    #[test]
    fn create_request_carries_structured_priority() {
        let draft = CreateIssueDraft {
            title: "[friction] UNCLASSIFIED anomaly".into(),
            description: "fingerprint: fp-1\n".into(),
            priority: 4,
            fingerprint: "fp-1".into(),
        };
        let req = create_issue_request(&binding(), &draft);
        assert_eq!(req["request"]["operation"], "create_issue");
        assert_eq!(req["request"]["priority"], 4);
        assert_eq!(req["request"]["state_name"], "Backlog");
    }
}
