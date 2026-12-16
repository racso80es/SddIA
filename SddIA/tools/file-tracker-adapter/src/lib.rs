//! Cápsula `tracker:lifecycle` para `provider: file`.
//! Lee el manifiesto y escribe el bucket de Cúmulo. El proceso no elige la ruta.

use sddia_io::tracker_list_issues::{ListIssuesParams, ListIssuesResult};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub fn dispatch(repo: &Path, req: &Value) -> Result<Value, String> {
    let inner = req.get("request").unwrap_or(req);
    let op = inner
        .get("operation")
        .and_then(|v| v.as_str())
        .ok_or("operation requerida")?;
    match op {
        "create_issue" => create_issue(repo, inner),
        "update_issue_description" => update_description(repo, inner),
        "fetch_issue" => fetch_issue(repo, inner),
        "list_issues" => list_issues(repo, inner),
        "update_issue_state" => update_state(repo, inner),
        "create_comment" => create_comment(repo, inner),
        "archive_issue" => archive_issue(repo, inner),
        other => Err(format!("operation no soportada: {other}")),
    }
}

struct Layout {
    root: PathBuf,
    pending: String,
    done: String,
    stories: String,
}

fn layout(repo: &Path, req: &Value) -> Result<Layout, String> {
    let (root, pending, done) = if let Some(slug) = req
        .get("project_slug")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        project_layout(repo, slug)?
    } else {
        let pending = cumulo_todo(repo, "pending").unwrap_or_else(|| "docs/todos/pending".into());
        let done = cumulo_todo(repo, "done").unwrap_or_else(|| "docs/todos/done".into());
        (repo.to_path_buf(), pending, done)
    };
    let stories = stories_rel(&pending);
    Ok(Layout {
        root,
        pending,
        done,
        stories,
    })
}

fn stories_rel(pending: &str) -> String {
    let parent = Path::new(pending)
        .parent()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "docs/todos".into());
    format!("{parent}/historias")
}

fn project_layout(repo: &Path, slug: &str) -> Result<(PathBuf, String, String), String> {
    let index = repo.join(".SddIA/projects").join(format!("{slug}.md"));
    let index_text = fs::read_to_string(&index).map_err(|e| e.to_string())?;
    let fm = frontmatter(&index_text)?;
    let project_root = fm
        .get("project_root")
        .and_then(|v| v.as_str())
        .unwrap_or(".")
        .trim()
        .to_string();
    let root = if project_root == "." || project_root.is_empty() {
        repo.to_path_buf()
    } else if Path::new(&project_root).is_absolute() {
        PathBuf::from(&project_root)
    } else {
        repo.join(&project_root)
    };
    let manifest_ref = fm
        .get("manifest_ref")
        .and_then(|v| v.as_str())
        .unwrap_or(".SddIA/project.md");
    let manifest = root.join(manifest_ref.trim_start_matches("./"));
    let (pending, done) = if manifest.is_file() {
        let text = fs::read_to_string(&manifest).unwrap_or_default();
        let m = frontmatter(&text).unwrap_or(Value::Null);
        let docs = m.get("docs_layout");
        let pending = docs
            .and_then(|d| d.get("todos_pending"))
            .and_then(|v| v.as_str())
            .unwrap_or("docs/todos/pending")
            .to_string();
        let done = docs
            .and_then(|d| d.get("todos_done"))
            .and_then(|v| v.as_str())
            .unwrap_or("docs/todos/done")
            .to_string();
        (pending, done)
    } else {
        ("docs/todos/pending".into(), "docs/todos/done".into())
    };
    Ok((root, pending, done))
}

fn cumulo_todo(repo: &Path, key: &str) -> Option<String> {
    let path = repo.join("SddIA/core/cumulo.paths.json");
    let text = fs::read_to_string(path).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    v.pointer(&format!("/paths/todos/{key}"))
        .and_then(|x| x.as_str())
        .map(str::to_string)
}

fn frontmatter(text: &str) -> Result<Value, String> {
    let rest = text.strip_prefix("---").ok_or("sin cabecera")?;
    let end = rest.find("\n---").ok_or("cabecera abierta")?;
    serde_yaml::from_str(&rest[..end]).map_err(|e| e.to_string())
}

fn find_by_ref(layout: &Layout, issue_ref: &str) -> Option<PathBuf> {
    if issue_ref.contains('/') {
        let p = layout.root.join(issue_ref.trim_start_matches("./"));
        return p.is_file().then_some(p);
    }
    for rel in [&layout.pending, &layout.done, &layout.stories] {
        let dir = layout.root.join(rel);
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for ent in rd.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            if let Ok(fm) = frontmatter(&text) {
                for key in ["tracker_ref", "document_id"] {
                    if fm.get(key).and_then(|v| v.as_str()).map(str::trim) == Some(issue_ref) {
                        return Some(path);
                    }
                }
            }
        }
    }
    None
}

fn create_issue(repo: &Path, req: &Value) -> Result<Value, String> {
    let layout = layout(repo, req)?;
    let description = req
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let title = req.get("title").and_then(|v| v.as_str()).unwrap_or("item");
    let fm = frontmatter(description).unwrap_or(Value::Null);
    let issue_ref = fm
        .get("document_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(title)
        .to_string();
    let file_name = if title.ends_with(".md") {
        title.to_string()
    } else {
        format!("{issue_ref}.md")
    };
    let dir = layout.root.join(&layout.pending);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(&file_name);
    fs::write(&path, description).map_err(|e| e.to_string())?;
    let rel = path
        .strip_prefix(&layout.root)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace('\\', "/");
    Ok(json!({
        "issue_ref": issue_ref,
        "artifact_path": rel,
        "title": title,
    }))
}

fn update_description(repo: &Path, req: &Value) -> Result<Value, String> {
    let layout = layout(repo, req)?;
    let issue_ref = req
        .get("issue_ref")
        .or_else(|| req.get("markdown_path"))
        .and_then(|v| v.as_str())
        .ok_or("issue_ref requerido")?;
    let description = req
        .get("description")
        .and_then(|v| v.as_str())
        .ok_or("description requerida")?;
    let path = find_by_ref(&layout, issue_ref).unwrap_or_else(|| layout.root.join(issue_ref.trim_start_matches("./")));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&path, description).map_err(|e| e.to_string())?;
    Ok(json!({
        "issue_ref": issue_ref,
        "description_bytes": description.len(),
    }))
}

fn fetch_issue(repo: &Path, req: &Value) -> Result<Value, String> {
    let layout = layout(repo, req)?;
    let issue_ref = req
        .get("issue_ref")
        .and_then(|v| v.as_str())
        .ok_or("issue_ref requerido")?;
    let path = find_by_ref(&layout, issue_ref).ok_or_else(|| format!("no está en el bucket: {issue_ref}"))?;
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let fm = frontmatter(&text).unwrap_or(Value::Null);
    let artifact_path = path
        .strip_prefix(&layout.root)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace('\\', "/");
    Ok(json!({
        "issue_ref": issue_ref,
        "description": text,
        "artifact_path": artifact_path,
        "title": fm.get("title").and_then(|v| v.as_str()).unwrap_or(issue_ref),
        "state": fm.get("status").and_then(|v| v.as_str()).unwrap_or("pending"),
    }))
}

fn list_issues(repo: &Path, req: &Value) -> Result<Value, String> {
    let params = ListIssuesParams::from_value(req);
    let layout = layout(repo, req)?;
    let kind = req.get("kind").and_then(|v| v.as_str()).unwrap_or("all");
    let wanted_labels = params.merged_labels();
    let state_filter = params.effective_state_types();
    let buckets: Vec<&String> = if kind == "hu" {
        vec![&layout.stories, &layout.pending, &layout.done]
    } else if kind == "all" {
        vec![&layout.pending, &layout.done, &layout.stories]
    } else {
        vec![&layout.pending, &layout.done]
    };
    let mut matched = Vec::new();
    for rel in buckets {
        let dir = layout.root.join(rel);
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = rd.flatten().map(|ent| ent.path()).collect();
        paths.sort();
        let bucket_closed = rel == &layout.done;
        for path in paths {
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if name.len() > 128 {
                return Err(format!("file_name supera 128 bytes: {name}"));
            }
            let item_kind = if name.contains("HU-") { "hu" } else { "pbi" };
            if kind != "all" && kind != item_kind {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap_or_default();
            let fm = frontmatter(&text).unwrap_or(Value::Null);
            let status = fm
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or(if bucket_closed { "done" } else { "pending" });
            let state_type = derive_state_type(bucket_closed, status);
            if !passes_state_filter(bucket_closed, status, state_type.as_deref(), state_filter.as_deref(), params.only_open)
            {
                continue;
            }
            let labels = fm_labels(&fm);
            if !wanted_labels.is_empty() && !labels.iter().any(|l| wanted_labels.iter().any(|w| w == l)) {
                continue;
            }
            let rel_path = format!("{}/{name}", rel.trim_end_matches('/'));
            if rel_path.starts_with('/') {
                return Err("path de ítem absoluto rechazado".into());
            }
            matched.push(json!({
                "kind": item_kind,
                "title": name,
                "path": rel_path,
                "issue_ref": name.trim_end_matches(".md"),
                "state": status,
                "state_type": state_type,
                "labels": labels,
            }));
        }
    }
    let total_matched = matched.len();
    let list_truncated = total_matched > params.max_items;
    if matched.len() > params.max_items {
        matched.truncate(params.max_items);
    }
    Ok(ListIssuesResult::assemble(matched, 1, list_truncated, false, None).to_value())
}

fn derive_state_type(bucket_closed: bool, status: &str) -> Option<String> {
    let normalized = status.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "cancelled" | "canceled" | "cerrado" => Some("canceled".into()),
        "done" | "completed" => Some("completed".into()),
        "backlog" | "pending" | "open" | "abierto" => Some("backlog".into()),
        "unstarted" | "todo" | "to do" | "to-do" => Some("unstarted".into()),
        "started" | "in progress" | "in_progress" | "doing" => Some("started".into()),
        _ if bucket_closed => Some("completed".into()),
        _ => None,
    }
}

fn closed_status(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "done" | "cancelled" | "canceled" | "cerrado" | "completed"
    )
}

fn passes_state_filter(
    bucket_closed: bool,
    status: &str,
    state_type: Option<&str>,
    filter: Option<&[String]>,
    only_open: bool,
) -> bool {
    if only_open && (bucket_closed || closed_status(status)) {
        return false;
    }
    let Some(filter) = filter else {
        return true;
    };
    if filter.is_empty() {
        return false;
    }
    if let Some(state_type) = state_type {
        return filter.iter().any(|t| t == state_type);
    }
    !bucket_closed && filter.iter().any(|t| matches!(t.as_str(), "backlog" | "unstarted" | "started"))
}

fn fm_labels(fm: &Value) -> Vec<String> {
    let mut out = Vec::new();
    match fm.get("labels") {
        Some(Value::Array(arr)) => {
            for item in arr {
                if let Some(s) = item.as_str() {
                    push_label(&mut out, s);
                }
            }
        }
        Some(Value::String(s)) => push_label(&mut out, s),
        _ => {}
    }
    if let Some(s) = fm.get("label").and_then(|v| v.as_str()) {
        push_label(&mut out, s);
    }
    out
}

fn push_label(out: &mut Vec<String>, raw: &str) {
    let trimmed = raw.trim();
    if trimmed.is_empty() || out.iter().any(|e| e == trimmed) {
        return;
    }
    out.push(trimmed.to_string());
}

fn update_state(repo: &Path, req: &Value) -> Result<Value, String> {
    let layout = layout(repo, req)?;
    let issue_ref = req
        .get("issue_ref")
        .and_then(|v| v.as_str())
        .ok_or("issue_ref requerido")?;
    let state = req
        .get("state_name")
        .and_then(|v| v.as_str())
        .unwrap_or("pending");
    let path = find_by_ref(&layout, issue_ref).ok_or_else(|| format!("no está en el bucket: {issue_ref}"))?;
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let updated = if let Some(body) = text.strip_prefix("---") {
        if let Some(end) = body.find("\n---") {
            let head = &body[..end];
            let rest = &body[end + 4..];
            if head.contains("status:") {
                let mut lines = String::new();
                for line in head.lines() {
                    if line.trim_start().starts_with("status:") {
                        lines.push_str(&format!("status: {state}\n"));
                    } else {
                        lines.push_str(line);
                        lines.push('\n');
                    }
                }
                format!("---\n{lines}---{rest}")
            } else {
                format!("---\n{head}\nstatus: {state}\n---{rest}")
            }
        } else {
            text
        }
    } else {
        text
    };
    let dest = if state.eq_ignore_ascii_case("done") || state.eq_ignore_ascii_case("cancelled") || state == "cerrado" {
        let dir = layout.root.join(&layout.done);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let name = path.file_name().unwrap_or_default();
        let target = dir.join(name);
        let _ = fs::rename(&path, &target);
        target
    } else {
        path.clone()
    };
    fs::write(&dest, updated).map_err(|e| e.to_string())?;
    Ok(json!({ "issue_ref": issue_ref, "state": state }))
}

fn create_comment(repo: &Path, req: &Value) -> Result<Value, String> {
    let layout = layout(repo, req)?;
    let issue_ref = req
        .get("issue_ref")
        .and_then(|v| v.as_str())
        .ok_or("issue_ref requerido")?;
    let body = req.get("body").and_then(|v| v.as_str()).unwrap_or("");
    let path = find_by_ref(&layout, issue_ref).ok_or_else(|| format!("no está en el bucket: {issue_ref}"))?;
    let mut text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    text.push_str("\n\n## Comentario\n\n");
    text.push_str(body);
    text.push('\n');
    fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(json!({ "issue_ref": issue_ref }))
}

fn archive_issue(repo: &Path, req: &Value) -> Result<Value, String> {
    let mut owned = req.clone();
    if let Some(obj) = owned.as_object_mut() {
        obj.insert("state_name".into(), json!("cancelled"));
    }
    update_state(repo, &owned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write_md(dir: &Path, name: &str, body: &str) {
        assert!(name.len() <= 128, "file_name.len()={}", name.len());
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(name), body).unwrap();
    }

    fn seed(root: &Path) {
        write_md(
            &root.join("docs/todos/pending"),
            "pbi-open.md",
            "---\nstatus: backlog\nlabels:\n  - pbi\n---\n# open\n",
        );
        write_md(
            &root.join("docs/todos/pending"),
            "HU-story.md",
            "---\nstatus: started\nlabel: hu\n---\n# story\n",
        );
        write_md(
            &root.join("docs/todos/done"),
            "pbi-done.md",
            "---\nstatus: completed\nlabels:\n  - pbi\n---\n# done\n",
        );
        write_md(
            &root.join("docs/todos/pending"),
            "pbi-plain.md",
            "---\nstatus: pending\n---\n# plain\n",
        );
    }

    fn req(extra: Value) -> Value {
        let mut body = json!({
            "operation": "list_issues",
            "kind": "all",
        });
        if let (Some(obj), Some(extra_obj)) = (body.as_object_mut(), extra.as_object()) {
            for (k, v) in extra_obj {
                obj.insert(k.clone(), v.clone());
            }
        }
        body
    }

    #[test]
    fn aut271_file_list_meta_filters() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        seed(root);
        let all = dispatch(root, &req(json!({}))).unwrap();
        assert_eq!(all["pages_fetched"], 1);
        assert_eq!(all["total_returned"], 4);
        assert_eq!(all["list_truncated"], false);
        assert_eq!(all["page_info"]["has_next_page"], false);
        assert!(all["page_info"]["end_cursor"].is_null());

        let open_pbi = dispatch(
            root,
            &req(json!({"only_open": true, "label": "pbi"})),
        )
        .unwrap();
        let items = open_pbi["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["issue_ref"], "pbi-open");
        assert_eq!(items[0]["state"], "backlog");
        assert_eq!(items[0]["state_type"], "backlog");
        assert_eq!(open_pbi["total_returned"], 1);
        assert_eq!(open_pbi["pages_fetched"], 1);

        let started = dispatch(root, &req(json!({"state_types": ["started"]}))).unwrap();
        assert_eq!(started["items"].as_array().unwrap().len(), 1);
        assert_eq!(started["items"][0]["state_type"], "started");

        let both = dispatch(
            root,
            &req(json!({"only_open": true, "state_types": ["completed"]})),
        )
        .unwrap();
        assert_eq!(both["items"].as_array().unwrap().len(), 0);
        assert_eq!(both["list_truncated"], false);
    }

    #[test]
    fn aut271_file_list_truncated_when_exceeds_max_items() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        seed(root);
        let out = dispatch(root, &req(json!({"max_items": 2}))).unwrap();
        assert_eq!(out["pages_fetched"], 1);
        assert_eq!(out["total_returned"], 2);
        assert_eq!(out["list_truncated"], true);
        assert_eq!(out["items"].as_array().unwrap().len(), 2);
        assert_eq!(out["page_info"]["has_next_page"], false);
        assert!(out["page_info"]["end_cursor"].is_null());
    }

    #[test]
    fn aut271_file_list_no_host_abs_paths() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        seed(root);
        let out = dispatch(root, &req(json!({"labels": ["hu"], "label": "pbi"}))).unwrap();
        let blob = out.to_string();
        let host = root.to_string_lossy();
        assert!(!blob.contains(host.as_ref()));
        let items = out["items"].as_array().unwrap();
        assert_eq!(items.len(), 3);
        for item in items {
            let path = item["path"].as_str().unwrap();
            assert!(!path.starts_with('/'), "{path}");
            assert!(!path.contains('\\'));
        }
        assert!(out["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["path"] == "docs/todos/pending/pbi-open.md"));
    }
}
