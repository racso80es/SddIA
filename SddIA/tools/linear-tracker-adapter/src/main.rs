mod lab_state;

use sddia_io::outbound_lab::{lab_mock_linear_url, lab_mock_outbound_enabled};
use sddia_io::read_stdin_json;
use serde_json::{json, Map, Value};
use std::env;
use std::process;
use std::time::Duration;

const ENTITY_ID: &str = "linear-tracker-adapter";
const DEFAULT_GRAPHQL_URL: &str = "https://api.linear.app/graphql";

#[derive(Debug, Clone)]
struct LinearFail {
    code: &'static str,
    message: String,
    exit: i32,
}

fn emit_v2(success: bool, exit_code: i32, message: &str, result: Option<Value>, error_code: Option<&str>) -> ! {
    let mut body = json!({
        "meta": {
            "schemaVersion": "2.0",
            "entityKind": "tool",
            "entityId": ENTITY_ID,
        },
        "success": success,
        "exitCode": exit_code,
        "message": message,
    });
    if let Some(r) = result {
        body["result"] = r;
    }
    if let Some(code) = error_code {
        body["error"] = json!({ "code": code, "message": message });
    }
    println!("{body}");
    process::exit(exit_code);
}

fn fail(err: LinearFail) -> ! {
    emit_v2(false, err.exit, &err.message, None, Some(err.code));
}

fn ok(result: Value, message: &str) -> ! {
    emit_v2(true, 0, message, Some(result), None);
}

fn request_inner(doc: &Value) -> &Value {
    doc.get("request").unwrap_or(doc)
}

fn optional_str(req: &Value, key: &str) -> Option<String> {
    req.get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn required_str(req: &Value, key: &str) -> Result<String, LinearFail> {
    optional_str(req, key).ok_or_else(|| LinearFail {
        code: "LINEAR_GRAPHQL_ERROR",
        message: format!("request.{key} obligatorio"),
        exit: 1,
    })
}

/// AUT-68: comparación de nombres Linear (estados, labels) sin distinguir mayúsculas.
fn name_eq_ignore_case(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn team_key_from_issue_identifier(issue_ref: &str) -> Option<String> {
    issue_ref
        .split('-')
        .next()
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn resolve_issue_team_key(url: &str, token: &str, issue_ref: &str) -> Result<String, LinearFail> {
    let query = r#"query IssueTeam($ref: String!) {
  issue(id: $ref) { team { key } }
}"#;
    let body = graphql_post(url, token, query, json!({ "ref": issue_ref }))?;
    if body.pointer("/data/issue").is_none() || body.pointer("/data/issue").is_some_and(|n| n.is_null()) {
        return Err(LinearFail {
            code: "LINEAR_NOT_FOUND",
            message: "issue not found".into(),
            exit: 1,
        });
    }
    body.pointer("/data/issue/team/key")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| LinearFail {
            code: "LINEAR_GRAPHQL_ERROR",
            message: "issue team missing".into(),
            exit: 1,
        })
}

fn lab_team_label_catalog(team_key: &str) -> &'static [&'static str] {
    match team_key {
        "MAN" => &["Hu", "Pbi", "Fix", "Kaizen"],
        "AUT" => &["HU", "Pbi", "Bug", "Kaizen"],
        "OSC" => &["hu", "pbi", "fix"],
        "LAB" => &["hu", "pbi", "fix", "kaizen", "other"],
        _ => &["hu", "pbi", "fix", "other"],
    }
}

fn lab_validate_labels(team_key: &str, label_names: &[String]) -> Result<(), LinearFail> {
    let catalog = lab_team_label_catalog(team_key);
    for name in label_names {
        if name == "unknown-label" {
            return Err(LinearFail {
                code: "LINEAR_LABEL_UNKNOWN",
                message: format!("label not found on team {team_key}: {name}"),
                exit: 1,
            });
        }
        if !catalog
            .iter()
            .any(|c| name_eq_ignore_case(c, name))
        {
            return Err(LinearFail {
                code: "LINEAR_LABEL_UNKNOWN",
                message: format!("label not found on team {team_key}: {name}"),
                exit: 1,
            });
        }
    }
    Ok(())
}

fn lab_effective_team_key(inner: &Value, fallback_team: &str) -> String {
    if let Some(parent) = optional_str(inner, "parent_ref") {
        if let Some(stored) = lab_state::lab_fetch(&parent) {
            if let Some(id) = stored.get("identifier").and_then(|v| v.as_str()) {
                if let Some(t) = team_key_from_issue_identifier(id) {
                    return t;
                }
            }
        }
        if let Some(t) = team_key_from_issue_identifier(&parent) {
            return t;
        }
    }
    fallback_team.to_string()
}

fn graphql_url() -> String {
    env::var("SDDIA_LINEAR_API_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_GRAPHQL_URL.to_string())
}

fn resolve_token() -> Result<String, LinearFail> {
    if lab_mock_outbound_enabled() {
        return Ok("lab-mock-token".into());
    }
    env::var("LINEAR_API_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| LinearFail {
            code: "LINEAR_AUTH_MISSING",
            message: "LINEAR_API_TOKEN ausente".into(),
            exit: 1,
        })
}

fn issue_reduced(node: &Value) -> Value {
    let labels: Vec<Value> = node
        .pointer("/labels/nodes")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|n| n.get("name").and_then(|x| x.as_str()))
                .map(|name| json!(name))
                .collect()
        })
        .unwrap_or_default();
    json!({
        "id": node.get("id"),
        "identifier": node.get("identifier"),
        "title": node.get("title"),
        "description": node.get("description"),
        "state": node.pointer("/state/name"),
        "state_type": node.pointer("/state/type"),
        "priority": node.get("priority"),
        "labels": labels,
        "parent": node.pointer("/parent/identifier"),
        "children": node.pointer("/children/nodes").and_then(|c| c.as_array()).map(|a| {
            a.iter()
                .filter_map(|n| n.get("identifier").cloned())
                .collect::<Vec<_>>()
        }),
        "url": node.get("url"),
        "updated_at": node.get("updatedAt"),
        "project_id": node.pointer("/project/id"),
    })
}

fn graphql_post(url: &str, token: &str, query: &str, variables: Value) -> Result<Value, LinearFail> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build();
    let payload = json!({ "query": query, "variables": variables });
    let resp = match agent
        .post(url)
        .set("Content-Type", "application/json")
        .set("Authorization", token)
        .send_json(payload)
    {
        Ok(resp) => resp,
        Err(ureq::Error::Status(status, resp)) => {
            let text = resp.into_string().unwrap_or_default();
            let snippet: String = text.chars().take(500).collect();
            let code = match status {
                429 => "LINEAR_RATE_LIMITED",
                401 | 403 => "LINEAR_AUTH_REJECTED",
                _ => "LINEAR_TRANSPORT",
            };
            return Err(LinearFail {
                code,
                message: format!("http-status-{status}: {snippet}"),
                exit: 1,
            });
        }
        Err(e) => {
            return Err(LinearFail {
                code: "LINEAR_TRANSPORT",
                message: format!("http-post-failed: {e}"),
                exit: 1,
            });
        }
    };
    let status = resp.status();
    let body: Value = resp.into_json().map_err(|e| LinearFail {
        code: "LINEAR_TRANSPORT",
        message: format!("body-not-json: {e}"),
        exit: 1,
    })?;
    if status == 429 {
        return Err(LinearFail {
            code: "LINEAR_RATE_LIMITED",
            message: "rate limited".into(),
            exit: 1,
        });
    }
    if status == 401 || status == 403 {
        return Err(LinearFail {
            code: "LINEAR_AUTH_REJECTED",
            message: format!("http-status-{status}"),
            exit: 1,
        });
    }
    if status >= 400 {
        return Err(LinearFail {
            code: "LINEAR_TRANSPORT",
            message: format!("http-status-{status}: {body}"),
            exit: 1,
        });
    }
    if body.get("errors").is_some() {
        return Err(LinearFail {
            code: "LINEAR_GRAPHQL_ERROR",
            message: body.to_string(),
            exit: 1,
        });
    }
    Ok(body)
}

fn build_list_issues_query(
    include_label_filter: bool,
    include_project: bool,
    include_state_filter: bool,
) -> String {
    let mut vars = "$teamKey: String!, $first: Int!, $after: String".to_string();
    let mut filter_parts = Vec::new();
    if include_label_filter {
        vars.push_str(", $labels: [String!]");
        filter_parts.push("labels: { name: { in: $labels } }");
    }
    if include_state_filter {
        vars.push_str(", $stateTypes: [String!]");
        filter_parts.push("state: { type: { in: $stateTypes } }");
    }
    if include_project {
        vars.push_str(", $projectId: ID!");
        filter_parts.push("project: { id: { eq: $projectId } }");
    }
    let issues = if filter_parts.is_empty() {
        "issues(first: $first, after: $after)".to_string()
    } else {
        format!(
            "issues(first: $first, after: $after, filter: {{ {} }})",
            filter_parts.join(", ")
        )
    };
    format!(
        r#"query ListIssues({vars}) {{
  teams(filter: {{ key: {{ eq: $teamKey }} }}) {{
    nodes {{
      {issues} {{
        nodes {{ id identifier title description priority url updatedAt state {{ name type }} labels {{ nodes {{ name }} }} parent {{ identifier }} }}
        pageInfo {{ hasNextPage endCursor }}
      }}
    }}
  }}
}}"#
    )
}

fn lab_fetch_issue_fixture(issue_ref: &str) -> Value {
    let base = |state: &str, labels: &[&str], parent: Option<&str>, children: Vec<&str>| {
        json!({
            "id": format!("issue-uuid-{issue_ref}"),
            "identifier": issue_ref,
            "title": format!("lab mock {issue_ref}"),
            "description": format!("---\n---\n\n# lab mock {issue_ref}\n"),
            "state": state,
            "priority": 0,
            "labels": labels,
            "parent": parent,
            "children": children,
            "url": format!("https://linear.app/issue/{issue_ref}"),
            "updated_at": "2026-10-02T00:00:00Z",
        })
    };
    match issue_ref {
        "LAB-PBI-OK" | "LAB-PBI-CYCLE" => {
            base("Backlog", &["pbi"], Some("LAB-HU-1"), vec![])
        }
        "LAB-PBI-CANCEL" => base("Cancelled", &["pbi"], Some("LAB-HU-1"), vec![]),
        "LAB-MD-APPLY-TITLE" => base("Backlog", &["pbi"], Some("LAB-HU-1"), vec![]),
        "LAB-MD-APPLY-CANCEL" => base("Cancelled", &["pbi"], Some("LAB-HU-1"), vec![]),
        "LAB-MD-APPLY-GIT" => base("Todo", &["pbi"], Some("LAB-HU-1"), vec![]),
        "LAB-MD-APPLY-DIV" => base("Todo", &["pbi"], Some("LAB-HU-1"), vec![]),
        "LAB-PBI-BADLABEL" => base("Backlog", &["hu"], Some("LAB-HU-1"), vec![]),
        "LAB-PBI-BADPARENT" => base("Backlog", &["pbi"], Some("LAB-HU-OTHER"), vec![]),
        "LAB-HU-1" => base("Backlog", &["hu"], None, vec!["LAB-PBI-OK", "LAB-PBI-CYCLE"]),
        "LAB-HU-OTHER" => base("Backlog", &["hu"], None, vec![]),
        "LAB-HU-AC9-READY" => base(
            "In Progress",
            &["hu"],
            None,
            vec!["LAB-PBI-CHILD-A", "LAB-PBI-CHILD-B", "LAB-PBI-MERGE-LAST"],
        ),
        "LAB-PBI-CHILD-A" | "LAB-PBI-CHILD-B" => {
            base("Done", &["pbi"], Some("LAB-HU-AC9-READY"), vec![])
        }
        "LAB-PBI-MERGE-LAST" => base("In Review", &["pbi"], Some("LAB-HU-AC9-READY"), vec![]),
        "LAB-DONE-GATE-DONE" => base("Done", &["pbi"], Some("LAB-HU-1"), vec![]),
        "LAB-DONE-GATE-REVIEW" => base("In Review", &["pbi"], Some("LAB-HU-1"), vec![]),
        "LAB-AC21-BOTH" => base("In Progress", &["pbi"], Some("LAB-HU-1"), vec![]),
        "LAB-PBI-FIXONLY" => base("Backlog", &["fix"], Some("LAB-HU-1"), vec![]),
        "LAB-PBI-TODO" => base("Backlog", &["pbi"], Some("LAB-HU-TODO"), vec![]),
        "LAB-HU-TODO" => base("Todo", &["hu"], None, vec!["LAB-PBI-TODO"]),
        "LAB-HU-TODO-WI" => base("Todo", &["hu"], None, vec!["LAB-PBI-OK"]),
        "LAB-PBI-DELIVERY" => base("In Progress", &["pbi"], Some("LAB-HU-DELIVERY"), vec![]),
        "LAB-HU-DELIVERY" => base(
            "In Progress",
            &["hu"],
            None,
            vec!["LAB-PBI-DELIVERY", "LAB-PBI-CHILD-B"],
        ),
        "LAB-PBI-CANCEL-A" => base("In Progress", &["pbi"], Some("LAB-HU-CANCEL"), vec![]),
        "LAB-PBI-CANCEL-B" => base("Done", &["pbi"], Some("LAB-HU-CANCEL"), vec![]),
        "LAB-HU-CANCEL" => base(
            "In Progress",
            &["hu"],
            None,
            vec!["LAB-PBI-CANCEL-A", "LAB-PBI-CANCEL-B"],
        ),
        "LAB-PBI-CHILD-OPEN" => base("In Progress", &["pbi"], Some("LAB-HU-AC9-PENDING"), vec![]),
        "LAB-HU-AC9-PENDING" => base(
            "In Progress",
            &["hu"],
            None,
            vec!["LAB-PBI-CHILD-OPEN", "LAB-PBI-CHILD-B"],
        ),
        _ => base("Backlog", &["hu"], None, vec![]),
    }
}

fn project_mismatch(issue_ref: &str) -> LinearFail {
    LinearFail {
        code: "LINEAR_PROJECT_MISMATCH",
        message: format!("issue {issue_ref} fuera del proyecto"),
        exit: 1,
    }
}

fn reject_project_slug_without_id(inner: &Value) -> Result<(), LinearFail> {
    if optional_str(inner, "project_slug").is_some() && optional_str(inner, "project_id").is_none() {
        return Err(LinearFail {
            code: "LINEAR_PROJECT_ID_REQUIRED",
            message: "project_slug sin project_id".into(),
            exit: 1,
        });
    }
    Ok(())
}

fn lab_enforce_project(inner: &Value, issue_ref: &str) -> Result<(), LinearFail> {
    let Some(pid) = optional_str(inner, "project_id") else {
        return Ok(());
    };
    if let Some(stored) = lab_state::lab_fetch(issue_ref) {
        if let Some(sp) = stored.get("project_id").and_then(|v| v.as_str()) {
            if !sp.is_empty() && sp != pid {
                return Err(project_mismatch(issue_ref));
            }
        }
    }
    Ok(())
}

fn lab_inline_mock(req: &Value) -> Result<Value, LinearFail> {
    if env::var("SDDIA_LAB_RESET_STORE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
    {
        lab_state::lab_reset_store();
        env::remove_var("SDDIA_LAB_RESET_STORE");
    } else {
        lab_state::reload_store_from_disk();
    }
    let inner = request_inner(req);
    let op = required_str(inner, "operation")?;
    match op.as_str() {
        "fetch_issue" => {
            let issue_ref = required_str(inner, "issue_ref")?;
            lab_enforce_project(inner, &issue_ref)?;
            if issue_ref == "MISSING-1" {
                return Err(LinearFail {
                    code: "LINEAR_NOT_FOUND",
                    message: "issue not found".into(),
                    exit: 1,
                });
            }
            if let Some(stored) = lab_state::lab_fetch(&issue_ref) {
                return Ok(stored);
            }
            Ok(lab_fetch_issue_fixture(&issue_ref))
        }
        "list_issues" => {
            let team_key = required_str(inner, "team_key")?;
            let project_id = optional_str(inner, "project_id");
            let mut items = vec![
                json!({
                    "id": "i1",
                    "identifier": format!("{team_key}-1"),
                    "title": "HU mock",
                    "state": "Backlog",
                    "state_type": "backlog",
                    "priority": 2,
                    "labels": ["hu"],
                    "parent": null,
                    "children": [],
                    "url": format!("https://linear.app/{team_key}-1"),
                    "updated_at": "2026-10-02T00:00:00Z",
                }),
                json!({
                    "id": "i2",
                    "identifier": format!("{team_key}-2"),
                    "title": "other label",
                    "state": "Backlog",
                    "state_type": "backlog",
                    "priority": 1,
                    "labels": ["other"],
                    "parent": null,
                    "children": [],
                    "url": format!("https://linear.app/{team_key}-2"),
                    "updated_at": "2026-10-02T00:00:00Z",
                }),
            ];
            let prefix = format!("{team_key}-");
            for stored in lab_state::lab_list_issues() {
                let id = stored
                    .get("identifier")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if !id.starts_with(&prefix) {
                    continue;
                }
                if items
                    .iter()
                    .any(|item| item.get("identifier").and_then(|v| v.as_str()) == Some(id))
                {
                    continue;
                }
                items.push(stored);
            }
            if let Some(pid) = project_id {
                for item in &mut items {
                    if item.get("project_id").and_then(|v| v.as_str()).is_none() {
                        item["project_id"] = json!(pid);
                    }
                }
                items.retain(|item| {
                    item.get("project_id").and_then(|v| v.as_str()) == Some(pid.as_str())
                });
            }
            Ok(lab_list_result(inner, items))
        }
        "update_issue_state" => {
            let issue_ref_scope = optional_str(inner, "issue_ref").unwrap_or_default();
            lab_enforce_project(inner, &issue_ref_scope)?;
            if optional_str(inner, "state_name").as_deref() == Some("Ambiguous") {
                return Err(LinearFail {
                    code: "LINEAR_STATE_AMBIGUOUS",
                    message: "multiple workflow states match".into(),
                    exit: 1,
                });
            }
            if optional_str(inner, "state_name").as_deref() == Some("Unknown") {
                return Err(LinearFail {
                    code: "LINEAR_STATE_UNKNOWN",
                    message: "workflow state not found".into(),
                    exit: 1,
                });
            }
            let issue_ref = required_str(inner, "issue_ref")?;
            let state_name = inner
                .get("state_name")
                .and_then(|v| v.as_str())
                .unwrap_or("In Progress");
            if lab_state::lab_update_state(&issue_ref, state_name) {
                return Ok(json!({
                    "issue_ref": issue_ref,
                    "previous_state": "Backlog",
                    "state": state_name,
                }));
            }
            Ok(json!({
                "issue_ref": issue_ref,
                "previous_state": "Backlog",
                "state": state_name,
            }))
        }
        "create_comment" => {
            let issue_ref = required_str(inner, "issue_ref")?;
            lab_enforce_project(inner, &issue_ref)?;
            let body = optional_str(inner, "body").unwrap_or_default();
            lab_state::lab_register_comment(&issue_ref, &body);
            Ok(json!({
                "comment_id": "comment-lab-1",
                "url": format!("https://linear.app/issue/{issue_ref}#comment-lab-1"),
            }))
        }
        "update_issue_description" => {
            let issue_ref = required_str(inner, "issue_ref")?;
            lab_enforce_project(inner, &issue_ref)?;
            let description = required_str(inner, "description")?;
            lab_state::lab_set_description(&issue_ref, &description);
            Ok(json!({
                "issue_ref": issue_ref,
                "description_bytes": description.len(),
            }))
        }
        "update_issue_project" => {
            let issue_ref = required_str(inner, "issue_ref")?;
            let project_id = required_str(inner, "project_id")?;
            lab_state::lab_set_project(&issue_ref, &project_id);
            Ok(json!({
                "issue_ref": issue_ref,
                "project_id": project_id,
            }))
        }
        "archive_issue" => {
            let issue_ref = required_str(inner, "issue_ref")?;
            let project_id = required_str(inner, "project_id")?;
            lab_enforce_project(inner, &issue_ref)?;
            if lab_state::lab_fetch(&issue_ref).is_none() {
                return Err(LinearFail {
                    code: "LINEAR_NOT_FOUND",
                    message: "issue not found".into(),
                    exit: 1,
                });
            }
            lab_state::lab_archive(&issue_ref);
            Ok(json!({
                "issue_ref": issue_ref,
                "project_id": project_id,
                "archived": true,
            }))
        }
        "create_issue" => {
            reject_project_slug_without_id(inner)?;
            let team_key = required_str(inner, "team_key")?;
            let effective_team = lab_effective_team_key(inner, &team_key);
            let title = required_str(inner, "title")?;
            let labels: Vec<String> = inner
                .get("labels")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            lab_validate_labels(&effective_team, &labels)?;
            if let Some(parent) = optional_str(inner, "parent_ref") {
                if parent == "MISSING-PARENT" {
                    return Err(LinearFail {
                        code: "LINEAR_PARENT_NOT_FOUND",
                        message: "parent issue not found".into(),
                        exit: 1,
                    });
                }
            }
            if optional_str(inner, "state_name").as_deref() == Some("Unknown") {
                return Err(LinearFail {
                    code: "LINEAR_STATE_UNKNOWN",
                    message: format!("workflow state not found on team {effective_team}: Unknown"),
                    exit: 1,
                });
            }
            let state_name = optional_str(inner, "state_name").unwrap_or_else(|| "Backlog".into());
            let parent = optional_str(inner, "parent_ref");
            let project_id = optional_str(inner, "project_id");
            let ident = lab_state::lab_create_issue(
                &effective_team,
                &title,
                &labels,
                parent.as_deref(),
                &state_name,
                project_id.as_deref(),
                optional_str(inner, "description").as_deref().unwrap_or(""),
            );
            let mut out = json!({
                "issue_ref": ident,
                "id": format!("issue-uuid-{ident}"),
                "url": format!("https://linear.app/issue/{ident}"),
                "title": title,
            });
            if let Some(pid) = project_id {
                out["project_id"] = json!(pid);
            }
            Ok(out)
        }
        other => Err(LinearFail {
            code: "LINEAR_GRAPHQL_ERROR",
            message: format!("operation no soportada: {other}"),
            exit: 1,
        }),
    }
}

fn ensure_issue_in_project(
    url: &str,
    token: &str,
    issue_ref: &str,
    project_id: Option<&str>,
) -> Result<(), LinearFail> {
    let Some(expected) = project_id else {
        return Ok(());
    };
    let query = r#"query IssueProject($ref: String!) {
  issue(id: $ref) { project { id } }
}"#;
    let body = graphql_post(url, token, query, json!({ "ref": issue_ref }))?;
    let actual = body
        .pointer("/data/issue/project/id")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if actual != expected {
        return Err(project_mismatch(issue_ref));
    }
    Ok(())
}

fn run_fetch_issue(req: &Value, url: &str, token: &str) -> Result<Value, LinearFail> {
    let inner = request_inner(req);
    let issue_ref = required_str(inner, "issue_ref")?;
    let query = r#"query FetchIssue($ref: String!) {
  issue(id: $ref) { id identifier title description priority url updatedAt state { name } labels { nodes { name } } parent { identifier } children { nodes { identifier } } project { id } }
}"#;
    let mut variables = Map::new();
    variables.insert("ref".into(), json!(issue_ref));
    let body = graphql_post(url, token, query, Value::Object(variables))?;
    let node = body
        .pointer("/data/issue")
        .ok_or_else(|| LinearFail {
            code: "LINEAR_NOT_FOUND",
            message: "issue not found".into(),
            exit: 1,
        })?;
    if node.is_null() {
        return Err(LinearFail {
            code: "LINEAR_NOT_FOUND",
            message: "issue not found".into(),
            exit: 1,
        });
    }
    if let Some(expected) = optional_str(inner, "project_id") {
        let actual = node
            .pointer("/project/id")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if actual != expected {
            return Err(project_mismatch(&issue_ref));
        }
    }
    Ok(issue_reduced(node))
}

fn list_issues_first(inner: &Value) -> i64 {
    sddia_io::tracker_list_issues::ListIssuesParams::from_value(inner).first
}

fn lab_state_type(item: &Value) -> Option<String> {
    if let Some(explicit) = item.get("state_type").and_then(|v| v.as_str()) {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    match item
        .get("state")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "backlog" => Some("backlog".into()),
        "cancelled" | "canceled" => Some("canceled".into()),
        "done" | "completed" => Some("completed".into()),
        "todo" | "unstarted" => Some("unstarted".into()),
        "in progress" | "started" => Some("started".into()),
        _ => None,
    }
}

fn item_label_names(item: &Value) -> Vec<String> {
    item.get("labels")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|n| {
                    n.as_str().map(str::to_string).or_else(|| {
                        n.get("name")
                            .and_then(|v| v.as_str())
                            .map(str::to_string)
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn lab_list_result(inner: &Value, mut items: Vec<Value>) -> Value {
    use sddia_io::tracker_list_issues::{ListIssuesParams, ListIssuesResult};
    let params = ListIssuesParams::from_value(inner);
    let wanted = params.merged_labels();
    let state_filter = params.effective_state_types();
    for item in &mut items {
        if item.get("state_type").and_then(|v| v.as_str()).is_none() {
            item["state_type"] = json!(lab_state_type(item));
        }
    }
    items.retain(|item| {
        if !wanted.is_empty() {
            let names = item_label_names(item);
            if !names.iter().any(|n| wanted.iter().any(|w| w == n)) {
                return false;
            }
        }
        let state_type = item.get("state_type").and_then(|v| v.as_str());
        match state_filter.as_deref() {
            None => true,
            Some([]) => false,
            Some(filter) => match state_type {
                Some(st) => filter.iter().any(|t| t == st),
                None => filter
                    .iter()
                    .any(|t| matches!(t.as_str(), "backlog" | "unstarted" | "started")),
            },
        }
    });
    let total_matched = items.len();
    let list_truncated = total_matched > params.max_items;
    if items.len() > params.max_items {
        items.truncate(params.max_items);
    }
    ListIssuesResult::assemble(items, 1, list_truncated, false, None).to_value()
}

fn parse_issues_page(body: &Value) -> (Vec<Value>, bool, Option<String>) {
    let nodes = body
        .pointer("/data/teams/nodes/0/issues/nodes")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let page = body.pointer("/data/teams/nodes/0/issues/pageInfo");
    let has_next = page
        .and_then(|p| p.get("hasNextPage"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let end_cursor = page
        .and_then(|p| p.get("endCursor"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    (nodes, has_next, end_cursor)
}

fn run_list_issues(req: &Value, url: &str, token: &str) -> Result<Value, LinearFail> {
    use sddia_io::tracker_list_issues::{ListIssuesParams, ListIssuesResult};
    let inner = request_inner(req);
    let params = ListIssuesParams::from_value(inner);
    let team_key = required_str(inner, "team_key")?;
    let state_filter = params.effective_state_types();
    if matches!(state_filter.as_ref(), Some(v) if v.is_empty()) {
        return Ok(ListIssuesResult::assemble(Vec::new(), 0, false, false, None).to_value());
    }
    let labels = params.merged_labels();
    let include_labels = !labels.is_empty();
    let include_state = state_filter.as_ref().is_some_and(|v| !v.is_empty());
    let project_id = optional_str(inner, "project_id");
    let query = build_list_issues_query(include_labels, project_id.is_some(), include_state);

    let mut items = Vec::new();
    let mut pages_fetched = 0u32;
    let mut cursor = params.after.clone();
    let mut has_next = false;
    let mut end_cursor: Option<String> = None;
    let mut truncated = false;

    loop {
        if params.paginate_all {
            if pages_fetched >= params.max_pages || items.len() >= params.max_items {
                truncated = true;
                break;
            }
        } else if pages_fetched >= 1 {
            break;
        }
        let mut variables = Map::new();
        variables.insert("teamKey".into(), json!(team_key));
        variables.insert("first".into(), json!(list_issues_first(inner)));
        if let Some(after) = &cursor {
            variables.insert("after".into(), json!(after));
        }
        if include_labels {
            variables.insert("labels".into(), json!(labels));
        }
        if include_state {
            variables.insert("stateTypes".into(), json!(state_filter.clone().unwrap_or_default()));
        }
        if let Some(pid) = &project_id {
            variables.insert("projectId".into(), json!(pid));
        }
        let body = graphql_post(url, token, &query, Value::Object(variables))?;
        pages_fetched += 1;
        let (nodes, page_has_next, page_end) = parse_issues_page(&body);
        has_next = page_has_next;
        end_cursor = page_end.clone();
        for node in &nodes {
            if items.len() >= params.max_items {
                truncated = true;
                break;
            }
            items.push(issue_reduced(node));
        }
        if truncated {
            break;
        }
        if !params.paginate_all {
            truncated = page_has_next;
            break;
        }
        if !page_has_next {
            break;
        }
        match page_end {
            Some(next) => cursor = Some(next),
            None => {
                truncated = true;
                break;
            }
        }
    }
    Ok(ListIssuesResult::assemble(items, pages_fetched, truncated, has_next, end_cursor).to_value())
}

fn resolve_workflow_state_id(
    url: &str,
    token: &str,
    team_key: &str,
    state_name: &str,
) -> Result<String, LinearFail> {
    let states_query = r#"query States($teamKey: String!) {
  teams(filter: { key: { eq: $teamKey } }) { nodes { states { nodes { id name } } } }
}"#;
    let body = graphql_post(url, token, states_query, json!({ "teamKey": team_key }))?;
    let nodes = body
        .pointer("/data/teams/nodes/0/states/nodes")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let matches: Vec<&Value> = nodes
        .iter()
        .filter(|n| {
            n.get("name")
                .and_then(|s| s.as_str())
                .is_some_and(|n| name_eq_ignore_case(n, state_name))
        })
        .collect();
    match matches.len() {
        0 => Err(LinearFail {
            code: "LINEAR_STATE_UNKNOWN",
            message: format!("workflow state not found on team {team_key}: {state_name}"),
            exit: 1,
        }),
        1 => matches[0]
            .get("id")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .ok_or_else(|| LinearFail {
                code: "LINEAR_GRAPHQL_ERROR",
                message: "state id missing".into(),
                exit: 1,
            }),
        _ => Err(LinearFail {
            code: "LINEAR_STATE_AMBIGUOUS",
            message: "multiple workflow states match".into(),
            exit: 1,
        }),
    }
}

fn resolve_team_id(url: &str, token: &str, team_key: &str) -> Result<String, LinearFail> {
    let query = r#"query Team($teamKey: String!) {
  teams(filter: { key: { eq: $teamKey } }) { nodes { id } }
}"#;
    let body = graphql_post(url, token, query, json!({ "teamKey": team_key }))?;
    let id = body
        .pointer("/data/teams/nodes/0/id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty());
    id.map(str::to_string).ok_or_else(|| LinearFail {
        code: "LINEAR_GRAPHQL_ERROR",
        message: "team not found".into(),
        exit: 1,
    })
}

fn resolve_label_ids(
    url: &str,
    token: &str,
    team_key: &str,
    label_names: &[String],
) -> Result<Vec<String>, LinearFail> {
    if label_names.is_empty() {
        return Ok(vec![]);
    }
    let query = r#"query TeamLabels($teamKey: String!) {
  teams(filter: { key: { eq: $teamKey } }) { nodes { labels { nodes { id name } } } }
}"#;
    let body = graphql_post(url, token, query, json!({ "teamKey": team_key }))?;
    let nodes = body
        .pointer("/data/teams/nodes/0/labels/nodes")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut ids = Vec::with_capacity(label_names.len());
    for name in label_names {
        let found: Vec<&Value> = nodes
            .iter()
            .filter(|n| {
                n.get("name")
                    .and_then(|s| s.as_str())
                    .is_some_and(|ln| name_eq_ignore_case(ln, name))
            })
            .collect();
        match found.len() {
            0 => {
                return Err(LinearFail {
                    code: "LINEAR_LABEL_UNKNOWN",
                    message: format!("label not found on team {team_key}: {name}"),
                    exit: 1,
                });
            }
            1 => {
                let id = found[0]
                    .get("id")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| LinearFail {
                        code: "LINEAR_GRAPHQL_ERROR",
                        message: "label id missing".into(),
                        exit: 1,
                    })?;
                ids.push(id.to_string());
            }
            _ => {
                return Err(LinearFail {
                    code: "LINEAR_GRAPHQL_ERROR",
                    message: format!("ambiguous label: {name}"),
                    exit: 1,
                });
            }
        }
    }
    Ok(ids)
}

fn resolve_parent_id(url: &str, token: &str, parent_ref: &str) -> Result<String, LinearFail> {
    let query = r#"query ParentIssue($ref: String!) {
  issue(id: $ref) { id }
}"#;
    let body = graphql_post(url, token, query, json!({ "ref": parent_ref }))?;
    let node = body.pointer("/data/issue");
    if node.is_none() || node.is_some_and(|n| n.is_null()) {
        return Err(LinearFail {
            code: "LINEAR_PARENT_NOT_FOUND",
            message: "parent issue not found".into(),
            exit: 1,
        });
    }
    node.and_then(|n| n.get("id"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| LinearFail {
            code: "LINEAR_PARENT_NOT_FOUND",
            message: "parent issue not found".into(),
            exit: 1,
        })
}

fn run_create_issue(req: &Value, url: &str, token: &str) -> Result<Value, LinearFail> {
    let inner = request_inner(req);
    reject_project_slug_without_id(inner)?;
    let fallback_team = required_str(inner, "team_key")?;
    let effective_team = if let Some(parent_ref) = optional_str(inner, "parent_ref") {
        resolve_issue_team_key(url, token, &parent_ref)?
    } else {
        fallback_team.clone()
    };
    let title = required_str(inner, "title")?;
    let description = optional_str(inner, "description");
    let team_id = resolve_team_id(url, token, &effective_team)?;
    let label_names: Vec<String> = inner
        .get("labels")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let label_ids = resolve_label_ids(url, token, &effective_team, &label_names)?;
    let parent_id = match optional_str(inner, "parent_ref") {
        Some(p) => Some(resolve_parent_id(url, token, &p)?),
        None => None,
    };
    let state_id = match optional_str(inner, "state_name") {
        Some(s) => Some(resolve_workflow_state_id(url, token, &effective_team, &s)?),
        None => None,
    };
    let project_id = optional_str(inner, "project_id");
    let priority = inner.get("priority").and_then(|v| v.as_i64());

    let mut input = Map::new();
    input.insert("teamId".into(), json!(team_id));
    input.insert("title".into(), json!(title));
    if let Some(d) = description {
        input.insert("description".into(), json!(d));
    }
    if !label_ids.is_empty() {
        input.insert("labelIds".into(), json!(label_ids));
    }
    if let Some(p) = parent_id {
        input.insert("parentId".into(), json!(p));
    }
    if let Some(s) = state_id {
        input.insert("stateId".into(), json!(s));
    }
    if let Some(ref p) = project_id {
        input.insert("projectId".into(), json!(p));
    }
    if let Some(p) = priority {
        input.insert("priority".into(), json!(p));
    }

    let mutation = r#"mutation IssueCreate($input: IssueCreateInput!) {
  issueCreate(input: $input) {
    success
    issue { id identifier url project { id } }
  }
}"#;
    let body = graphql_post(url, token, mutation, json!({ "input": Value::Object(input) }))?;
    let success = body
        .pointer("/data/issueCreate/success")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !success {
        return Err(LinearFail {
            code: "LINEAR_GRAPHQL_ERROR",
            message: "issueCreate failed".into(),
            exit: 1,
        });
    }
    let issue = body.pointer("/data/issueCreate/issue").ok_or_else(|| LinearFail {
        code: "LINEAR_GRAPHQL_ERROR",
        message: "issueCreate issue missing".into(),
        exit: 1,
    })?;
    if let Some(expected) = project_id.as_deref() {
        let actual = issue
            .pointer("/project/id")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !actual.is_empty() && actual != expected {
            return Err(project_mismatch(
                issue
                    .get("identifier")
                    .and_then(|v| v.as_str())
                    .unwrap_or("issue"),
            ));
        }
    }
    let mut out = json!({
        "issue_ref": issue.get("identifier"),
        "id": issue.get("id"),
        "url": issue.get("url"),
    });
    if let Some(pid) = issue.pointer("/project/id").cloned().or_else(|| project_id.as_ref().map(|p| json!(p))) {
        out["project_id"] = pid;
    }
    Ok(out)
}

fn run_update_issue_state(req: &Value, url: &str, token: &str) -> Result<Value, LinearFail> {
    let inner = request_inner(req);
    let issue_ref = required_str(inner, "issue_ref")?;
    ensure_issue_in_project(url, token, &issue_ref, optional_str(inner, "project_id").as_deref())?;
    if let Some(state_name) = optional_str(inner, "state_name") {
        let effective_team = resolve_issue_team_key(url, token, &issue_ref)?;
        let state_id = resolve_workflow_state_id(url, token, &effective_team, &state_name)?;
        return apply_state_id(url, token, &issue_ref, &state_id, &state_name);
    }
    let state_id = required_str(inner, "state_id")?;
    apply_state_id(url, token, &issue_ref, &state_id, &state_id)
}

fn run_update_issue_project(req: &Value, url: &str, token: &str) -> Result<Value, LinearFail> {
    let inner = request_inner(req);
    let issue_ref = required_str(inner, "issue_ref")?;
    let project_id = required_str(inner, "project_id")?;
    let mutation = r#"mutation UpdateProject($id: String!, $projectId: String!) {
  issueUpdate(id: $id, input: { projectId: $projectId }) {
    success
    issue { identifier project { id } }
  }
}"#;
    let body = graphql_post(
        url,
        token,
        mutation,
        json!({ "id": issue_ref, "projectId": project_id }),
    )?;
    let success = body
        .pointer("/data/issueUpdate/success")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !success {
        return Err(LinearFail {
            code: "LINEAR_GRAPHQL_ERROR",
            message: "issueUpdate project failed".into(),
            exit: 1,
        });
    }
    ensure_issue_in_project(url, token, &issue_ref, Some(project_id.as_str()))?;
    let effective = body
        .pointer("/data/issueUpdate/issue/project/id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or(project_id);
    Ok(json!({
        "issue_ref": issue_ref,
        "project_id": effective,
    }))
}

fn apply_state_id(
    url: &str,
    token: &str,
    issue_ref: &str,
    state_id: &str,
    state_label: &str,
) -> Result<Value, LinearFail> {
    let mutation = r#"mutation UpdateState($id: String!, $stateId: String) {
  issueUpdate(id: $id, input: { stateId: $stateId }) {
    success
    issue { identifier state { name } }
  }
}"#;
    let body = graphql_post(
        url,
        token,
        mutation,
        json!({ "id": issue_ref, "stateId": state_id }),
    )?;
    let success = body
        .pointer("/data/issueUpdate/success")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !success {
        return Err(LinearFail {
            code: "LINEAR_GRAPHQL_ERROR",
            message: "issueUpdate failed".into(),
            exit: 1,
        });
    }
    let prev = body
        .pointer("/data/issueUpdate/issue/state/name")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    Ok(json!({
        "issue_ref": issue_ref,
        "previous_state": prev,
        "state": state_label,
    }))
}

fn run_create_comment(req: &Value, url: &str, token: &str) -> Result<Value, LinearFail> {
    let inner = request_inner(req);
    let issue_ref = required_str(inner, "issue_ref")?;
    ensure_issue_in_project(url, token, &issue_ref, optional_str(inner, "project_id").as_deref())?;
    let body_md = required_str(inner, "body")?;
    let mutation = r#"mutation Comment($issueId: String!, $body: String!) {
  commentCreate(input: { issueId: $issueId, body: $body }) {
    success
    comment { id url }
  }
}"#;
    let resp = graphql_post(
        url,
        token,
        mutation,
        json!({ "issueId": issue_ref, "body": body_md }),
    )?;
    let comment = resp.pointer("/data/commentCreate/comment").ok_or_else(|| LinearFail {
        code: "LINEAR_GRAPHQL_ERROR",
        message: "commentCreate failed".into(),
        exit: 1,
    })?;
    Ok(json!({
        "comment_id": comment.get("id"),
        "url": comment.get("url"),
    }))
}

fn run_update_issue_description(req: &Value, url: &str, token: &str) -> Result<Value, LinearFail> {
    let inner = request_inner(req);
    let issue_ref = required_str(inner, "issue_ref")?;
    ensure_issue_in_project(url, token, &issue_ref, optional_str(inner, "project_id").as_deref())?;
    let description = required_str(inner, "description")?;
    let mutation = r#"mutation UpdateDesc($id: String!, $description: String!) {
  issueUpdate(id: $id, input: { description: $description }) {
    success
    issue { identifier }
  }
}"#;
    let resp = graphql_post(
        url,
        token,
        mutation,
        json!({ "id": issue_ref, "description": description }),
    )?;
    let success = resp
        .pointer("/data/issueUpdate/success")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !success {
        return Err(LinearFail {
            code: "LINEAR_GRAPHQL_ERROR",
            message: "issueUpdate description failed".into(),
            exit: 1,
        });
    }
    let ident = resp
        .pointer("/data/issueUpdate/issue/identifier")
        .and_then(|v| v.as_str())
        .unwrap_or(&issue_ref);
    Ok(json!({
        "issue_ref": ident,
        "description_bytes": description.len(),
    }))
}

fn run_archive_issue(req: &Value, url: &str, token: &str) -> Result<Value, LinearFail> {
    let inner = request_inner(req);
    let issue_ref = required_str(inner, "issue_ref")?;
    let project_id = required_str(inner, "project_id")?;
    ensure_issue_in_project(url, token, &issue_ref, Some(project_id.as_str()))?;
    let mutation = r#"mutation Archive($id: String!) {
  issueArchive(id: $id) { success }
}"#;
    let body = graphql_post(url, token, mutation, json!({ "id": issue_ref }))?;
    let success = body
        .pointer("/data/issueArchive/success")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !success {
        return Err(LinearFail {
            code: "LINEAR_GRAPHQL_ERROR",
            message: "issueArchive failed".into(),
            exit: 1,
        });
    }
    Ok(json!({
        "issue_ref": issue_ref,
        "project_id": project_id,
        "archived": true,
    }))
}

fn dispatch(req: &Value) -> Result<Value, LinearFail> {
    if lab_mock_outbound_enabled() && lab_mock_linear_url().is_none() {
        return lab_inline_mock(req);
    }
    let token = resolve_token()?;
    let url = if let Some(mock) = lab_mock_linear_url() {
        mock
    } else {
        graphql_url()
    };
    let inner = request_inner(req);
    let op = required_str(inner, "operation")?;
    match op.as_str() {
        "fetch_issue" => run_fetch_issue(req, &url, &token),
        "list_issues" => run_list_issues(req, &url, &token),
        "update_issue_state" => run_update_issue_state(req, &url, &token),
        "update_issue_project" => run_update_issue_project(req, &url, &token),
        "create_issue" => run_create_issue(req, &url, &token),
        "create_comment" => run_create_comment(req, &url, &token),
        "update_issue_description" => run_update_issue_description(req, &url, &token),
        "archive_issue" => run_archive_issue(req, &url, &token),
        other => Err(LinearFail {
            code: "LINEAR_GRAPHQL_ERROR",
            message: format!("operation no soportada: {other}"),
            exit: 1,
        }),
    }
}

fn main() {
    let req = read_stdin_json();
    match dispatch(&req) {
        Ok(result) => ok(result, "linear-tracker-adapter ok"),
        Err(e) => fail(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)] // usado solo en algunos targets de test (Read en stubs HTTP)
    use std::io::Read;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use tiny_http::{Response, Server};

    static TEST_ENV: Mutex<()> = Mutex::new(());

    fn with_lab<F: FnOnce()>(f: F) {
        let _guard = TEST_ENV.lock().unwrap();
        env::set_var("SDDIA_LAB_MOCK_OUTBOUND", "1");
        env::remove_var("LINEAR_API_TOKEN");
        env::remove_var("SDDIA_LAB_MOCK_LINEAR_URL");
        lab_state::lab_reset_store();
        f();
        env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
    }

    #[test]
    fn auth_missing_without_lab() {
        let _guard = TEST_ENV.lock().unwrap();
        env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        env::remove_var("LINEAR_API_TOKEN");
        let err = dispatch(&json!({"request": {"operation": "fetch_issue", "issue_ref": "BX-1"}})).unwrap_err();
        assert_eq!(err.code, "LINEAR_AUTH_MISSING");
    }

    #[test]
    fn four_operations_lab_inline() {
        with_lab(|| {
            let fetch = dispatch(&json!({"request": {"operation": "fetch_issue", "issue_ref": "BX-9"}})).unwrap();
            assert_eq!(fetch.get("identifier"), Some(&json!("BX-9")));

            let list = dispatch(&json!({"request": {"operation": "list_issues", "team_key": "BX"}})).unwrap();
            assert_eq!(list["items"].as_array().map(|a| a.len()), Some(2));

            let list_hu = dispatch(&json!({"request": {"operation": "list_issues", "team_key": "BX", "labels": ["hu"]}})).unwrap();
            assert_eq!(list_hu["items"].as_array().map(|a| a.len()), Some(1));

            let st = dispatch(&json!({"request": {"operation": "update_issue_state", "issue_ref": "BX-1", "state_name": "In Progress", "team_key": "BX"}})).unwrap();
            assert_eq!(st.get("issue_ref"), Some(&json!("BX-1")));

            let c = dispatch(&json!({"request": {"operation": "create_comment", "issue_ref": "BX-1", "body": "hi"}})).unwrap();
            assert!(c.get("comment_id").is_some());
        });
    }

    #[test]
    fn state_errors_do_not_mutate_in_lab() {
        with_lab(|| {
            let e = dispatch(&json!({"request": {"operation": "update_issue_state", "issue_ref": "BX-1", "state_name": "Ambiguous", "team_key": "BX"}})).unwrap_err();
            assert_eq!(e.code, "LINEAR_STATE_AMBIGUOUS");
            let e2 = dispatch(&json!({"request": {"operation": "update_issue_state", "issue_ref": "BX-1", "state_name": "Unknown", "team_key": "BX"}})).unwrap_err();
            assert_eq!(e2.code, "LINEAR_STATE_UNKNOWN");
        });
    }

    #[test]
    fn ac3_list_issues_first_clamped_to_twenty() {
        let inner = json!({"team_key": "BX", "first": 100});
        assert_eq!(list_issues_first(&inner), 20);
        let inner_def = json!({"team_key": "BX"});
        assert_eq!(list_issues_first(&inner_def), 20);
        let inner_zero = json!({"team_key": "BX", "first": 0});
        assert_eq!(list_issues_first(&inner_zero), 20);
    }

    #[test]
    fn list_issues_query_includes_label_filter() {
        let q = build_list_issues_query(true, false, false);
        assert!(q.contains("labels: { name: { in: $labels } }"));
        assert!(q.contains("state { name type }"));
        assert!(!q.contains("children { nodes"));
        let q2 = build_list_issues_query(false, true, false);
        assert!(q2.contains("project: { id: { eq: $projectId } }"));
        assert!(q2.contains("$projectId: ID!"));
        assert!(!q2.contains("$labels"));
        assert!(!q2.contains("children { nodes"));
    }

    #[test]
    fn mock_http_server_list_issues() {
        let _guard = TEST_ENV.lock().unwrap();
        let captured = Arc::new(Mutex::new(String::new()));
        let cap2 = captured.clone();
        let server = Server::http("127.0.0.1:0").unwrap();
        let listen = match server.server_addr() {
            tiny_http::ListenAddr::IP(addr) => addr,
            _ => panic!("expected IP listen addr"),
        };
        let port = listen.port();
        thread::spawn(move || {
            if let Ok(mut req) = server.recv() {
                let mut body = String::new();
                let _ = req.as_reader().read_to_string(&mut body);
                *cap2.lock().unwrap() = body;
                let resp = json!({"data": {"team": {"issues": {"nodes": [], "pageInfo": {"hasNextPage": false, "endCursor": null}}}}});
                let _ = req.respond(Response::from_string(resp.to_string()).with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap(),
                ));
            }
        });
        env::set_var("SDDIA_LAB_MOCK_OUTBOUND", "1");
        env::set_var("SDDIA_LAB_MOCK_LINEAR_URL", format!("http://127.0.0.1:{port}/graphql"));
        env::set_var("LINEAR_API_TOKEN", "test-token");
        let _ = dispatch(&json!({"request": {"operation": "list_issues", "team_key": "BX", "labels": ["hu"]}}));
        env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        env::remove_var("SDDIA_LAB_MOCK_LINEAR_URL");
        env::remove_var("LINEAR_API_TOKEN");
        let body = captured.lock().unwrap().clone();
        assert!(body.contains("hu"), "{body}");
    }

    #[test]
    fn envelope_never_contains_token() {
        with_lab(|| {
            env::set_var("LINEAR_API_TOKEN", "super-secret-token");
            let r = dispatch(&json!({"request": {"operation": "fetch_issue", "issue_ref": "BX-1"}})).unwrap();
            let blob = r.to_string();
            assert!(!blob.contains("super-secret-token"));
            env::remove_var("LINEAR_API_TOKEN");
        });
    }

    #[test]
    fn create_issue_lab_ac0a() {
        with_lab(|| {
            let r = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "OSC",
                    "title": "HU test",
                    "description": "body",
                    "labels": ["hu"],
                    "parent_ref": "LAB-HU-1",
                    "state_name": "Backlog"
                }
            }))
            .unwrap();
            let ir = r.get("issue_ref").and_then(|v| v.as_str()).expect("issue_ref");
            assert!(ir.starts_with("LAB-"), "child debe heredar equipo del padre LAB-HU-1, got {ir}");
            assert!(r.get("id").is_some());
            assert!(r.get("url").is_some());
        });
    }

    #[test]
    fn create_issue_lab_errors_ac0a2() {
        with_lab(|| {
            let e = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "OSC",
                    "title": "x",
                    "labels": ["unknown-label"]
                }
            }))
            .unwrap_err();
            assert_eq!(e.code, "LINEAR_LABEL_UNKNOWN");
            assert!(e.message.contains("OSC"));
            assert!(e.message.contains("unknown-label"));

            let e2 = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "OSC",
                    "title": "x",
                    "parent_ref": "MISSING-PARENT"
                }
            }))
            .unwrap_err();
            assert_eq!(e2.code, "LINEAR_PARENT_NOT_FOUND");

            env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
            let e3 = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "OSC",
                    "title": "x"
                }
            }))
            .unwrap_err();
            assert_eq!(e3.code, "LINEAR_AUTH_MISSING");
            env::set_var("SDDIA_LAB_MOCK_OUTBOUND", "1");
        });
    }

    #[test]
    fn create_issue_envelope_no_token() {
        with_lab(|| {
            env::set_var("LINEAR_API_TOKEN", "secret-create-token");
            let r = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "BX",
                    "title": "t"
                }
            }))
            .unwrap();
            let blob = r.to_string();
            assert!(!blob.contains("secret-create-token"));
            env::remove_var("LINEAR_API_TOKEN");
        });
    }

    #[test]
    fn project_scope_blocks_edit_and_archive() {
        with_lab(|| {
            env::set_var("SDDIA_LAB_RESET_STORE", "1");
            let created = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "OSC",
                    "title": "en proyecto",
                    "project_id": "P-OSC-1"
                }
            }))
            .unwrap();
            let issue_ref = created.get("issue_ref").and_then(|v| v.as_str()).unwrap();
            let mismatch = dispatch(&json!({
                "request": {
                    "operation": "update_issue_state",
                    "issue_ref": issue_ref,
                    "state_name": "Todo",
                    "team_key": "OSC",
                    "project_id": "OTHER"
                }
            }))
            .unwrap_err();
            assert_eq!(mismatch.code, "LINEAR_PROJECT_MISMATCH");
            let archived = dispatch(&json!({
                "request": {
                    "operation": "archive_issue",
                    "issue_ref": issue_ref,
                    "project_id": "P-OSC-1"
                }
            }))
            .unwrap();
            assert_eq!(archived.get("archived"), Some(&json!(true)));
            let gone = dispatch(&json!({
                "request": {
                    "operation": "archive_issue",
                    "issue_ref": issue_ref,
                    "project_id": "P-OSC-1"
                }
            }))
            .unwrap_err();
            assert_eq!(gone.code, "LINEAR_NOT_FOUND");
        });
    }

    #[test]
    fn aut68_name_eq_ignore_case() {
        assert!(name_eq_ignore_case("Pbi", "pbi"));
        assert!(name_eq_ignore_case("Todo", "todo"));
        assert!(!name_eq_ignore_case("Fix", "Bug"));
    }

    #[test]
    fn aut68_create_child_uses_parent_team_and_insensitive_pbi() {
        with_lab(|| {
            env::set_var("SDDIA_LAB_RESET_STORE", "1");
            let r = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "AUT",
                    "title": "PBI hijo MAN",
                    "labels": ["pbi"],
                    "parent_ref": "MAN-HU-1"
                }
            }))
            .unwrap();
            let ir = r.get("issue_ref").and_then(|v| v.as_str()).expect("issue_ref");
            assert!(ir.starts_with("MAN-"), "expected MAN team prefix, got {ir}");
            lab_state::lab_reset_store();
            env::remove_var("SDDIA_LAB_RESET_STORE");
        });
    }

    #[test]
    fn aut68_missing_label_names_team() {
        with_lab(|| {
            env::set_var("SDDIA_LAB_RESET_STORE", "1");
            let e = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "AUT",
                    "title": "etiqueta ausente en MAN",
                    "labels": ["other"],
                    "parent_ref": "MAN-HU-1"
                }
            }))
            .unwrap_err();
            assert_eq!(e.code, "LINEAR_LABEL_UNKNOWN");
            assert!(e.message.contains("MAN"), "{e:?}");
            assert!(e.message.contains("other"), "{e:?}");
            lab_state::lab_reset_store();
            env::remove_var("SDDIA_LAB_RESET_STORE");
        });
    }

    #[test]
    fn aut70_update_mutations_declare_id() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
        let text = std::fs::read_to_string(path).expect("main.rs");
        assert!(text.contains("mutation UpdateProject($id: String!, $projectId: String!)"));
        assert!(text.contains("mutation UpdateState($id: String!, $stateId: String)"));
    }

    #[test]
    fn aut294_issue_reduced_exposes_project_id() {
        let mut node = issue_node("AUT-294", "t", "backlog");
        node["project"] = json!({ "id": "proj-uuid" });
        let reduced = issue_reduced(&node);
        assert_eq!(reduced["project_id"], "proj-uuid");
    }

    #[test]
    fn aut294_create_issue_rejects_slug_without_project_id() {
        with_lab(|| {
            let err = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "OSC",
                    "title": "huérfano",
                    "project_slug": "core"
                }
            }))
            .unwrap_err();
            assert_eq!(err.code, "LINEAR_PROJECT_ID_REQUIRED");
        });
    }

    #[test]
    fn aut294_create_issue_echoes_project_id() {
        with_lab(|| {
            env::set_var("SDDIA_LAB_RESET_STORE", "1");
            let r = dispatch(&json!({
                "request": {
                    "operation": "create_issue",
                    "team_key": "OSC",
                    "title": "con proyecto",
                    "project_id": "P-OSC-1"
                }
            }))
            .unwrap();
            assert_eq!(r.get("project_id"), Some(&json!("P-OSC-1")));
        });
    }

    fn issue_node(id: &str, title: &str, state_type: &str) -> Value {
        json!({
            "id": id,
            "identifier": id,
            "title": title,
            "description": "",
            "priority": 0,
            "url": "https://linear.app/lab",
            "updatedAt": "2026-12-16T00:00:00Z",
            "state": { "name": state_type, "type": state_type },
            "labels": { "nodes": [{ "name": "pbi" }] },
            "parent": { "identifier": null }
        })
    }

    fn page_body(nodes: Vec<Value>, has_next: bool, cursor: Option<&str>) -> Value {
        json!({
            "data": {
                "teams": {
                    "nodes": [{
                        "issues": {
                            "nodes": nodes,
                            "pageInfo": { "hasNextPage": has_next, "endCursor": cursor }
                        }
                    }]
                }
            }
        })
    }

    fn serve_graphql(pages: Vec<Value>) -> (u16, Arc<Mutex<Vec<String>>>) {
        let captured = Arc::new(Mutex::new(Vec::new()));
        let cap = captured.clone();
        let server = Server::http("127.0.0.1:0").unwrap();
        let listen = match server.server_addr() {
            tiny_http::ListenAddr::IP(addr) => addr,
            _ => panic!("expected IP listen addr"),
        };
        let port = listen.port();
        thread::spawn(move || {
            for page in pages {
                let Ok(mut req) = server.recv() else {
                    break;
                };
                let mut body = String::new();
                let _ = req.as_reader().read_to_string(&mut body);
                cap.lock().unwrap().push(body);
                let _ = req.respond(Response::from_string(page.to_string()).with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap(),
                ));
            }
        });
        (port, captured)
    }

    fn with_mock_url<F: FnOnce()>(port: u16, f: F) {
        env::set_var("SDDIA_LAB_MOCK_OUTBOUND", "1");
        env::set_var("SDDIA_LAB_MOCK_LINEAR_URL", format!("http://127.0.0.1:{port}/graphql"));
        env::set_var("LINEAR_API_TOKEN", "pagination-token");
        f();
        env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        env::remove_var("SDDIA_LAB_MOCK_LINEAR_URL");
        env::remove_var("LINEAR_API_TOKEN");
    }

    #[test]
    fn aut271_query_builder_state_type_and_filters() {
        let q = build_list_issues_query(true, false, true);
        assert!(q.contains("state { name type }"));
        assert!(q.contains("state: { type: { in: $stateTypes } }"));
        assert!(q.contains("$stateTypes: [String!]"));
        assert!(q.contains("labels: { name: { in: $labels } }"));
        let reduced = issue_reduced(&issue_node("AUT-1", "uno", "started"));
        assert_eq!(reduced["state"], "started");
        assert_eq!(reduced["state_type"], "started");
    }

    #[test]
    fn aut271_paginate_all_multipage() {
        let _guard = TEST_ENV.lock().unwrap();
        let (port, _) = serve_graphql(vec![
            page_body(vec![issue_node("A-1", "uno", "backlog"), issue_node("A-2", "dos", "started")], true, Some("c1")),
            page_body(vec![issue_node("A-3", "tres", "unstarted")], false, Some("c2")),
        ]);
        with_mock_url(port, || {
            let out = dispatch(&json!({
                "request": {
                    "operation": "list_issues",
                    "team_key": "A",
                    "paginate_all": true,
                    "max_pages": 5,
                    "max_items": 10
                }
            }))
            .unwrap();
            assert_eq!(out["pages_fetched"], 2);
            assert_eq!(out["total_returned"], 3);
            assert_eq!(out["list_truncated"], false);
            assert_eq!(out["page_info"]["has_next_page"], false);
            assert_eq!(out["page_info"]["end_cursor"], "c2");
            assert_eq!(out["items"][0]["state_type"], "backlog");
        });

        let (port_cap, _) = serve_graphql(vec![
            page_body(vec![issue_node("B-1", "uno", "backlog")], true, Some("c1")),
        ]);
        with_mock_url(port_cap, || {
            let capped = dispatch(&json!({
                "request": {
                    "operation": "list_issues",
                    "team_key": "B",
                    "paginate_all": true,
                    "max_pages": 1,
                    "max_items": 10
                }
            }))
            .unwrap();
            assert_eq!(capped["pages_fetched"], 1);
            assert_eq!(capped["list_truncated"], true);
            assert_eq!(capped["page_info"]["has_next_page"], true);
        });

        let (port_items, _) = serve_graphql(vec![
            page_body(
                vec![issue_node("C-1", "uno", "backlog"), issue_node("C-2", "dos", "started")],
                true,
                Some("c1"),
            ),
        ]);
        with_mock_url(port_items, || {
            let cut = dispatch(&json!({
                "request": {
                    "operation": "list_issues",
                    "team_key": "C",
                    "paginate_all": true,
                    "max_items": 1
                }
            }))
            .unwrap();
            assert_eq!(cut["total_returned"], 1);
            assert_eq!(cut["list_truncated"], true);
            assert_eq!(cut["pages_fetched"], 1);
        });
    }

    #[test]
    fn aut271_paginate_false_truncation_flag() {
        let _guard = TEST_ENV.lock().unwrap();
        let (port, captured) = serve_graphql(vec![
            page_body(vec![issue_node("D-1", "uno", "backlog")], true, Some("c1")),
            page_body(vec![issue_node("D-2", "dos", "started")], false, Some("c2")),
        ]);
        with_mock_url(port, || {
            let out = dispatch(&json!({
                "request": {
                    "operation": "list_issues",
                    "team_key": "D",
                    "paginate_all": false
                }
            }))
            .unwrap();
            assert_eq!(out["pages_fetched"], 1);
            assert_eq!(out["total_returned"], 1);
            assert_eq!(out["list_truncated"], true);
            assert_eq!(out["page_info"]["has_next_page"], true);
            assert_eq!(out["list_truncated"], out["page_info"]["has_next_page"]);
        });
        assert_eq!(captured.lock().unwrap().len(), 1);

        let (port_done, _) = serve_graphql(vec![
            page_body(vec![issue_node("E-1", "uno", "backlog")], false, None),
        ]);
        with_mock_url(port_done, || {
            let done = dispatch(&json!({
                "request": { "operation": "list_issues", "team_key": "E" }
            }))
            .unwrap();
            assert_eq!(done["pages_fetched"], 1);
            assert_eq!(done["list_truncated"], false);
            assert_eq!(done["list_truncated"], done["page_info"]["has_next_page"]);
        });
    }

    #[test]
    fn aut271_lab_inline_mock_filters_and_meta() {
        with_lab(|| {
            let list = dispatch(&json!({
                "request": { "operation": "list_issues", "team_key": "BX" }
            }))
            .unwrap();
            assert_eq!(list["pages_fetched"], 1);
            assert_eq!(list["total_returned"], 2);
            assert_eq!(list["list_truncated"], false);
            assert_eq!(list["page_info"]["has_next_page"], false);
            assert!(list["page_info"]["end_cursor"].is_null());
            assert_eq!(list["items"][0]["state_type"], "backlog");

            let hu = dispatch(&json!({
                "request": { "operation": "list_issues", "team_key": "BX", "label": "hu" }
            }))
            .unwrap();
            assert_eq!(hu["items"].as_array().unwrap().len(), 1);
            assert_eq!(hu["items"][0]["identifier"], "BX-1");

            let open = dispatch(&json!({
                "request": {
                    "operation": "list_issues",
                    "team_key": "BX",
                    "only_open": true,
                    "state_types": ["backlog"]
                }
            }))
            .unwrap();
            assert_eq!(open["total_returned"], 2);

            let closed = dispatch(&json!({
                "request": {
                    "operation": "list_issues",
                    "team_key": "BX",
                    "state_types": ["completed"]
                }
            }))
            .unwrap();
            assert_eq!(closed["items"].as_array().unwrap().len(), 0);
            assert_eq!(closed["list_truncated"], false);

            let cut = dispatch(&json!({
                "request": {
                    "operation": "list_issues",
                    "team_key": "BX",
                    "max_items": 1
                }
            }))
            .unwrap();
            assert_eq!(cut["pages_fetched"], 1);
            assert_eq!(cut["total_returned"], 1);
            assert_eq!(cut["list_truncated"], true);

            let synthetic = vec![
                json!({"identifier": "Z-1", "state": "Cancelled", "labels": ["pbi"]}),
                json!({"identifier": "Z-2", "state": "Backlog", "labels": ["pbi"]}),
            ];
            let filtered = lab_list_result(
                &json!({"only_open": true, "labels": ["pbi"]}),
                synthetic,
            );
            assert_eq!(filtered["items"].as_array().unwrap().len(), 1);
            assert_eq!(filtered["items"][0]["identifier"], "Z-2");
            assert_eq!(filtered["items"][0]["state_type"], "backlog");
        });
    }
}
