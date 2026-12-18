//! Puerto de `tracker:lifecycle`.
//! La rama de sustrato y los buckets de gestión viven aquí.
//! Los procesos piden una operación; este módulo lee Cúmulo y el manifiesto.

use crate::core::paths::load_paths_config;
use super::project_binding::{self, DoneGate, TrackerConfig};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// Sustrato resuelto. La lectura del manifiesto vive aquí.
pub enum Substrate {
    Local,
    Remote(TrackerConfig),
}

pub fn substrate(repo: &Path, inputs: &Value) -> Result<Substrate, String> {
    match project_binding::tracker_config_for_inputs(repo, inputs)? {
        Some(tc) => Ok(Substrate::Remote(tc)),
        None => Ok(Substrate::Local),
    }
}

/// La réplica local se cierra cuando el manifiesto pide el sello en el tracker.
pub fn local_replica_closes(gate: DoneGate) -> bool {
    matches!(gate, DoneGate::Linear | DoneGate::Both)
}

pub struct TodoLayout {
    pub pending: String,
    pub done: String,
    pub stories: String,
}

pub fn todo_layout(repo: &Path) -> Result<TodoLayout, String> {
    let cfg = load_paths_config(repo).unwrap_or(serde_json::json!({}));
    let pending = cfg
        .pointer("/paths/todos/pending")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("docs/todos/pending")
        .trim_start_matches("./")
        .to_string();
    let done = cfg
        .pointer("/paths/todos/done")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("docs/todos/done")
        .trim_start_matches("./")
        .to_string();
    let parent = Path::new(&pending)
        .parent()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "docs/todos".into());
    Ok(TodoLayout {
        pending,
        done,
        stories: format!("{parent}/historias"),
    })
}

/// `true` cuando el manifiesto del `project_slug` declara el proveedor remoto.
pub fn is_remote(repo: &Path, inputs: &Value) -> Result<bool, String> {
    Ok(super::project_binding::tracker_config_for_inputs(repo, inputs)?.is_some())
}

/// `tracker.provider` del manifiesto del `project_slug`. `None` si no hay clave.
pub fn manifest_provider(repo: &Path, payload: &Value) -> Result<Option<String>, String> {
    let payload = super::project_binding::inputs_with_self_hosted_slug(repo, payload)?;
    let Some(slug) = payload
        .get("project_slug")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return Ok(None);
    };
    let cfg = load_paths_config(repo)?;
    let projects = cfg
        .pointer("/instance/projects")
        .and_then(|v| v.as_str())
        .unwrap_or(".SddIA/projects");
    let index = repo
        .join(projects.trim().trim_start_matches("./"))
        .join(format!("{slug}.md"));
    if !index.is_file() {
        return Ok(None);
    }
    let index_fm = crate::core::parser::parse_frontmatter(&index).map_err(|e| e.to_string())?;
    let manifest_ref = index_fm
        .get("manifest_ref")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let project_root = index_fm
        .get("project_root")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if manifest_ref.is_empty() {
        return Ok(None);
    }
    let manifest = if project_root == "." || project_root == "./" || project_root.is_empty() {
        repo.join(manifest_ref.trim_start_matches("./"))
    } else {
        Path::new(project_root).join(manifest_ref.trim_start_matches("./"))
    };
    if !manifest.is_file() {
        return Ok(None);
    }
    let fm = crate::core::parser::parse_frontmatter(&manifest).map_err(|e| e.to_string())?;
    Ok(fm
        .get("tracker")
        .and_then(|t| t.get("provider"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string))
}

/// Proveedor de fichero declarado en el índice de proyecto del payload.
pub fn manifest_provider_is_local(repo: &Path, payload: &Value) -> Result<bool, String> {
    Ok(manifest_provider(repo, payload)?.as_deref() == Some("file"))
}

/// Implementación de `tracker.lifecycle` elegida por `tracker.provider`.
pub enum LifecycleTarget {
    File,
    Remote { tool: String },
    Unconfigured,
}

fn remote_tool_name(repo: &Path) -> Result<String, String> {
    let phase = json!({
        "requires_capability": [{
            "id": "tracker:lifecycle",
            "contract": "tracker.lifecycle",
            "version": ">=1.0.0"
        }]
    });
    let bindings = super::capability_di_resolver::resolve_phase_bindings(repo, &phase)
        .map_err(|e| e.message)?;
    let provider = bindings
        .first()
        .map(|b| b.provider.clone())
        .ok_or_else(|| "sin fila tracker:lifecycle".to_string())?;
    let name = provider
        .split_once(':')
        .map(|(_, n)| n)
        .unwrap_or(provider.as_str())
        .trim();
    if name.is_empty() {
        return Err("provider tracker:lifecycle vacío".into());
    }
    Ok(name.to_string())
}

pub fn resolve_target(repo: &Path, inputs: &Value) -> Result<LifecycleTarget, String> {
    match manifest_provider(repo, inputs)?.as_deref() {
        Some("linear") => Ok(LifecycleTarget::Remote {
            tool: remote_tool_name(repo)?,
        }),
        Some("file") => Ok(LifecycleTarget::File),
        Some(other) => Err(format!("tracker.provider no admitido: {other}")),
        None => Ok(LifecycleTarget::Unconfigured),
    }
}

/// Pide un verbo. `file` no instancia la cápsula remota.
/// `linear` no abre el árbol de backlog.
/// `Unconfigured` no es alias de fichero.
fn project_id_missing_in_request(obj: &serde_json::Map<String, Value>) -> bool {
    match obj.get("project_id") {
        None => true,
        Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        _ => false,
    }
}

/// Inyecta `project_slug` y `project_id` del manifiesto cuando faltan en el verbo (AUT-294).
pub(crate) fn inject_tracker_scope(
    repo: &Path,
    inputs: &Value,
    request: &mut Value,
) -> Result<(), String> {
    let inputs = super::project_binding::inputs_with_self_hosted_slug(repo, inputs)?;
    let Some(obj) = request.as_object_mut() else {
        return Ok(());
    };
    if !obj.contains_key("project_slug") {
        if let Some(slug) = inputs.get("project_slug").filter(|v| !v.is_null()) {
            obj.insert("project_slug".into(), slug.clone());
        }
    }
    if project_id_missing_in_request(obj) {
        if let Some(tc) = super::project_binding::tracker_config_for_inputs(repo, &inputs)? {
            if let Some(pid) = tc.project_id.filter(|s| !s.trim().is_empty()) {
                obj.insert("project_id".into(), json!(pid));
            }
        }
    }
    Ok(())
}

pub fn invoke(
    repo: &Path,
    inputs: &Value,
    mut request: Value,
    process: &str,
) -> Result<Value, String> {
    inject_tracker_scope(repo, inputs, &mut request)?;
    passthrough_list_issues(&mut request);
    let result = match resolve_target(repo, inputs)? {
        LifecycleTarget::Remote { tool } => super::capsules::invoke_tool_for_process(
            repo,
            &tool,
            &json!({ "request": request }),
            Some(process),
        ),
        LifecycleTarget::File => {
            file_tracker_adapter::dispatch(repo, &json!({ "request": request }))
        }
        LifecycleTarget::Unconfigured => Err(
            "TRACKER_UNCONFIGURED: sin tracker.provider resuelto; no se escribe backlog local"
                .into(),
        ),
    }?;
    Ok(propagate_list_issues_meta(&request, result))
}

/// Inyecta los params aditivos de `list_issues` sin retirar `team_key`, `kind` ni el resto.
fn passthrough_list_issues(request: &mut Value) {
    if request.get("operation").and_then(|v| v.as_str()) != Some("list_issues") {
        return;
    }
    let params = sddia_io::tracker_list_issues::ListIssuesParams::from_value(request);
    let Some(obj) = request.as_object_mut() else {
        return;
    };
    obj.insert("paginate_all".into(), json!(params.paginate_all));
    obj.insert("only_open".into(), json!(params.only_open));
    obj.insert("max_pages".into(), json!(params.max_pages));
    obj.insert("max_items".into(), json!(params.max_items));
    obj.insert("first".into(), json!(params.first));
    obj.insert("labels".into(), json!(params.merged_labels()));
    match &params.state_types {
        Some(types) => {
            obj.insert("state_types".into(), json!(types));
        }
        None => {
            obj.remove("state_types");
        }
    }
    if let Some(after) = &params.after {
        obj.insert("after".into(), json!(after));
    }
    if let Some(label) = &params.label {
        obj.insert("label".into(), json!(label));
    }
}

/// Conserva `list_truncated`, `pages_fetched` y `page_info` si el adaptador ya los emitió.
fn propagate_list_issues_meta(request: &Value, mut result: Value) -> Value {
    if request.get("operation").and_then(|v| v.as_str()) != Some("list_issues") {
        return result;
    }
    let Some(obj) = result.as_object_mut() else {
        return result;
    };
    let returned = obj
        .get("items")
        .and_then(|v| v.as_array())
        .map(|items| items.len())
        .unwrap_or(0);
    obj.entry("pages_fetched").or_insert(json!(1));
    obj.entry("total_returned").or_insert(json!(returned));
    obj.entry("list_truncated").or_insert(json!(false));
    obj.entry("page_info")
        .or_insert(json!({ "has_next_page": false, "end_cursor": null }));
    result
}

pub fn pending_dir(repo: &Path) -> Result<PathBuf, String> {
    Ok(repo.join(&todo_layout(repo)?.pending))
}

pub fn done_dir(repo: &Path) -> Result<PathBuf, String> {
    Ok(repo.join(&todo_layout(repo)?.done))
}

pub fn stories_dir(repo: &Path) -> Result<PathBuf, String> {
    Ok(repo.join(&todo_layout(repo)?.stories))
}

pub fn management_bucket_dirs(repo: &Path) -> Result<Vec<PathBuf>, String> {
    let layout = todo_layout(repo)?;
    Ok(vec![repo.join(&layout.pending), repo.join(&layout.done)])
}

pub fn ref_is_story(rel: &str) -> bool {
    rel.split(['/', '\\']).any(|s| s == "historias")
}

pub fn management_markdowns(repo: &Path) -> Result<Vec<PathBuf>, String> {
    let layout = todo_layout(repo)?;
    let mut out = Vec::new();
    for rel in [&layout.pending, &layout.done, &layout.stories] {
        let dir = repo.join(rel);
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for ent in rd.filter_map(|e| e.ok()) {
            let p = ent.path();
            if p.extension().and_then(|x| x.to_str()) == Some("md") {
                out.push(p);
            }
        }
    }
    out.sort();
    Ok(out)
}

pub fn backlog_items(repo: &Path, kind: &str) -> Result<Vec<Value>, String> {
    let layout = todo_layout(repo)?;
    let mut items = Vec::new();
    for bucket in [&layout.pending, &layout.done] {
        let dir = repo.join(bucket);
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let item_kind = if name.contains("HU-") { "hu" } else { "pbi" };
            if kind != "all" && kind != item_kind {
                continue;
            }
            items.push(json!({
                "kind": item_kind,
                "title": name,
                "path": path.strip_prefix(repo).unwrap_or(&path).to_string_lossy().replace('\\', "/"),
            }));
        }
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::PersistKind;
    use std::fs;

    fn docs_layout_yaml(pending: &str, done: &str) -> String {
        let feat_root = PersistKind::Feature.canonical_root();
        let fix_root = PersistKind::Fix.canonical_root();
        format!(
            "docs_layout:\n  features: {feat_root}\n  fixes: {fix_root}\n  todos_pending: {pending}\n  todos_done: {done}"
        )
    }

    #[test]
    fn inject_project_id_from_manifest_without_overwriting_explicit() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"todos":{"pending":"cola/abiertos","done":"cola/cerrados"}}}"#,
        )
        .unwrap();
        let pid = "359ebe2e-311b-46f9-8623-fa665179bac3";
        project_pair(
            repo,
            "core-like",
            &format!(
                "tracker:\n  provider: linear\n  team_key: MAN\n  project_id: {pid}\n  state_map:\n    done: Done\n"
            ),
        );
        let inputs = json!({"project_slug": "core-like"});
        let mut req = json!({"operation": "fetch_issue", "issue_ref": "AUT-1"});
        inject_tracker_scope(repo, &inputs, &mut req).unwrap();
        assert_eq!(req["project_id"], pid);
        assert_eq!(req["project_slug"], "core-like");
        let mut explicit = json!({
            "operation": "fetch_issue",
            "issue_ref": "AUT-2",
            "project_id": "other-project"
        });
        inject_tracker_scope(repo, &inputs, &mut explicit).unwrap();
        assert_eq!(explicit["project_id"], "other-project");
    }

    #[test]
    fn layout_follows_cumulo_and_backlog_ignores_other_dirs() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"todos":{"pending":"cola/abiertos","done":"cola/cerrados"}}}"#,
        )
        .unwrap();
        let layout = todo_layout(repo).unwrap();
        assert_eq!(layout.pending, "cola/abiertos");
        assert_eq!(layout.done, "cola/cerrados");
        assert_eq!(layout.stories, "cola/historias");
        fs::create_dir_all(repo.join("cola/abiertos")).unwrap();
        fs::write(repo.join("cola/abiertos/HU-uno.md"), "# u\n").unwrap();
        fs::create_dir_all(repo.join("docs/todos/pending")).unwrap();
        fs::write(repo.join("docs/todos/pending/HU-ajeno.md"), "# x\n").unwrap();
        let items = backlog_items(repo, "all").unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["path"], "cola/abiertos/HU-uno.md");
    }

    fn project_pair(repo: &Path, slug: &str, tracker_yaml: &str) {
        fs::create_dir_all(repo.join(".SddIA/projects")).unwrap();
        fs::create_dir_all(repo.join(".SddIA")).unwrap();
        fs::write(
            repo.join(".SddIA/projects").join(format!("{slug}.md")),
            format!(
                "---\nid: {slug}\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\nproject_root: \".\"\nmanifest_ref: .SddIA/{slug}.md\ncodex_slug: codex-software-engineering\nstatus: active\n---\n"
            ),
        )
        .unwrap();
        let layout = docs_layout_yaml("cola/abiertos", "cola/cerrados");
        fs::write(
            repo.join(".SddIA").join(format!("{slug}.md")),
            format!(
                "---\nid: {slug}\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\ngit_remote: https://example.invalid/lab.git\ndefault_branch: main\ndelivery_mode: branch_pr\ncontract_version: \"1.4.0\"\ncodex_slug: codex-software-engineering\n{tracker_yaml}{layout}\n---\n"
            ),
        )
        .unwrap();
    }

    #[test]
    fn substrate_file_reads_buckets_remote_does_not() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"todos":{"pending":"cola/abiertos","done":"cola/cerrados"}}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("cola/abiertos")).unwrap();
        fs::write(repo.join("cola/abiertos/PBI-local.md"), "# l\n").unwrap();
        fs::create_dir_all(repo.join("docs/todos/pending")).unwrap();
        fs::write(repo.join("docs/todos/pending/PBI-ajeno.md"), "# a\n").unwrap();

        project_pair(repo, "lab-file", "tracker:\n  provider: file\n");
        let local = substrate(repo, &json!({"project_slug": "lab-file"})).unwrap();
        assert!(matches!(local, Substrate::Local));
        assert!(!is_remote(repo, &json!({"project_slug": "lab-file"})).unwrap());
        let items = backlog_items(repo, "pbi").unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["path"], "cola/abiertos/PBI-local.md");

        project_pair(
            repo,
            "lab-remote",
            "tracker:\n  provider: linear\n  team_key: MAN\n  state_map:\n    done: Done\n",
        );
        let remote = substrate(repo, &json!({"project_slug": "lab-remote"})).unwrap();
        assert!(matches!(remote, Substrate::Remote(_)));
        assert!(is_remote(repo, &json!({"project_slug": "lab-remote"})).unwrap());
        assert!(local_replica_closes(DoneGate::Linear));
        assert!(!local_replica_closes(DoneGate::Git));
    }

    fn verb_request(op: &str, issue_ref: &str) -> Value {
        match op {
            "create_issue" => json!({
                "operation": "create_issue",
                "title": "PBI-VERB",
                "description": "---\ndocument_id: PBI-VERB\nstatus: pending\n---\n\n# v\n",
                "team_key": "MAN",
                "labels": ["pbi"],
            }),
            "list_issues" => json!({
                "operation": "list_issues",
                "team_key": "MAN",
                "kind": "all",
            }),
            "fetch_issue" => json!({
                "operation": "fetch_issue",
                "issue_ref": issue_ref,
                "team_key": "MAN",
            }),
            "update_issue_state" => json!({
                "operation": "update_issue_state",
                "issue_ref": issue_ref,
                "state_name": "In Progress",
                "team_key": "MAN",
            }),
            "update_issue_description" => json!({
                "operation": "update_issue_description",
                "issue_ref": issue_ref,
                "description": "---\ndocument_id: PBI-VERB\nstatus: refinado\n---\n\n# v\n",
                "team_key": "MAN",
            }),
            "create_comment" => json!({
                "operation": "create_comment",
                "issue_ref": issue_ref,
                "body": "nota",
                "team_key": "MAN",
            }),
            other => panic!("verbo {other}"),
        }
    }

    #[test]
    fn resolver_file_does_not_open_remote_and_linear_does_not_open_backlog() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"todos":{"pending":"cola/abiertos","done":"cola/cerrados"}}}"#,
        )
        .unwrap();
        project_pair(repo, "lab-file", "tracker:\n  provider: file\n");
        let file_target = resolve_target(repo, &json!({"project_slug": "lab-file"})).unwrap();
        assert!(matches!(file_target, LifecycleTarget::File));
        let created = invoke(
            repo,
            &json!({"project_slug": "lab-file"}),
            verb_request("create_issue", "PBI-VERB"),
            "verb-test",
        )
        .unwrap();
        assert_eq!(created["issue_ref"], "PBI-VERB");
        assert!(repo.join("cola/abiertos/PBI-VERB.md").is_file());

        project_pair(
            repo,
            "lab-absent",
            "",
        );
        let absent = resolve_target(repo, &json!({"project_slug": "lab-absent"})).unwrap();
        assert!(matches!(absent, LifecycleTarget::Unconfigured));
        let err = invoke(
            repo,
            &json!({"project_slug": "lab-absent"}),
            verb_request("create_issue", "PBI-VERB"),
            "verb-test",
        )
        .unwrap_err();
        assert!(err.contains("TRACKER_UNCONFIGURED"));
    }

    #[test]
    fn same_verb_input_on_file_and_linear() {
        let verbs = [
            "create_issue",
            "list_issues",
            "fetch_issue",
            "update_issue_state",
            "update_issue_description",
            "create_comment",
        ];
        let td = tempfile::tempdir().unwrap();
        let file_repo = td.path();
        fs::create_dir_all(file_repo.join("SddIA/core")).unwrap();
        fs::write(
            file_repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"todos":{"pending":"cola/abiertos","done":"cola/cerrados"}}}"#,
        )
        .unwrap();
        project_pair(file_repo, "lab-file", "tracker:\n  provider: file\n");
        let file_inputs = json!({"project_slug": "lab-file"});
        let mut file_ref = "PBI-VERB".to_string();
        for op in verbs {
            let req = verb_request(op, &file_ref);
            let out = invoke(file_repo, &file_inputs, req, "tracker-stamp").unwrap_or_else(|e| {
                panic!("file {op}: {e}")
            });
            if op == "create_issue" {
                file_ref = out["issue_ref"].as_str().unwrap().to_string();
            }
            assert!(out.is_object(), "{op}");
        }
        assert!(!file_repo.join("SddIA/target").exists());

        let _parallel = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let lab = crate::engine::eda_port::test_lab::isolated_repo_with_sddia_symlink();
        let core_path = lab.root.clone();
        let slug = format!("verb-linear-{}", uuid::Uuid::new_v4().simple());
        let _hold = lab;
        let core = core_path.as_path();
        let _env =
            crate::engine::eda_port::test_lab::LabOutboundEnvGuard::enter(Some(core));
        std::env::remove_var("SDDIA_LAB_MOCK_LINEAR_URL");
        std::env::remove_var("SDDIA_LINEAR_API_URL");
        std::env::set_var("SDDIA_LAB_RESET_STORE", "1");
        let _ = fs::remove_file(core.join(".SddIA/lab-linear-store.json"));
        fs::create_dir_all(core.join(".SddIA/projects")).unwrap();
        fs::write(
            core.join(".SddIA/projects").join(format!("{slug}.md")),
            format!(
                "---\nid: {slug}\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\nproject_root: \".\"\nmanifest_ref: .SddIA/{slug}.md\n---\n"
            ),
        )
        .unwrap();
        let layout = docs_layout_yaml("docs/todos/pending", "docs/todos/done");
        fs::write(
            core.join(".SddIA").join(format!("{slug}.md")),
            format!(
                "---\nid: verb-linear\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\ngit_remote: https://example.invalid/lab.git\ndefault_branch: main\ndelivery_mode: branch_pr\ncontract_version: \"1.4.0\"\ncodex_slug: codex-software-engineering\ntracker:\n  provider: linear\n  team_key: MAN\n  project_id: lab-project-uuid\n  state_map:\n    done: Done\n{layout}\n---\n"
            ),
        )
        .unwrap();
        let linear_inputs = json!({"project_slug": slug});
        let target = resolve_target(core, &linear_inputs).unwrap();
        assert!(matches!(target, LifecycleTarget::Remote { .. }));
        let mut linear_ref = String::new();
        for op in verbs {
            let req = match op {
                "create_issue" | "list_issues" => verb_request(op, ""),
                _ => verb_request(op, &linear_ref),
            };
            let out = invoke(core, &linear_inputs, req, "tracker-stamp").unwrap_or_else(|e| {
                panic!("linear {op}: {e}")
            });
            if op == "create_issue" {
                linear_ref = out["issue_ref"].as_str().unwrap().to_string();
                assert!(linear_ref.starts_with("MAN-"), "{linear_ref}");
            }
        }
        let real = crate::core::repo::find_repo_root().expect("repo");
        assert!(
            !real.join(".SddIA/lab-linear-store.json").exists(),
            "store lab no debe quedar en worktree real"
        );
        let _ = fs::remove_file(core.join(".SddIA/projects").join(format!("{slug}.md")));
        let _ = fs::remove_file(core.join(".SddIA").join(format!("{slug}.md")));
        let _ = fs::remove_file(core.join(".SddIA/lab-linear-store.json"));
    }

    #[test]
    fn list_issues_passthrough_keeps_additive_meta() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"todos":{"pending":"cola/abiertos","done":"cola/cerrados"}}}"#,
        )
        .unwrap();
        project_pair(repo, "lab-file", "tracker:\n  provider: file\n");
        let names = ["pbi-open.md", "HU-story.md", "pbi-done.md"];
        for name in names {
            assert!(name.len() <= 128, "file_name.len()={}", name.len());
        }
        fs::create_dir_all(repo.join("cola/abiertos")).unwrap();
        fs::create_dir_all(repo.join("cola/cerrados")).unwrap();
        fs::write(
            repo.join("cola/abiertos/pbi-open.md"),
            "---\nstatus: backlog\nlabels:\n  - pbi\n---\n# open\n",
        )
        .unwrap();
        fs::write(
            repo.join("cola/abiertos/HU-story.md"),
            "---\nstatus: started\nlabel: hu\n---\n# story\n",
        )
        .unwrap();
        fs::write(
            repo.join("cola/cerrados/pbi-done.md"),
            "---\nstatus: completed\nlabels:\n  - pbi\n---\n# done\n",
        )
        .unwrap();
        let out = invoke(
            repo,
            &json!({"project_slug": "lab-file"}),
            json!({
                "operation": "list_issues",
                "team_key": "MAN",
                "kind": "all",
                "paginate_all": true,
                "only_open": true,
                "label": "pbi",
                "max_items": 10,
                "state_types": ["backlog", "started"]
            }),
            "tracker-stamp",
        )
        .unwrap();
        assert_eq!(out["pages_fetched"], 1);
        assert_eq!(out["list_truncated"], false);
        assert_eq!(out["page_info"]["has_next_page"], false);
        assert!(out["page_info"]["end_cursor"].is_null());
        let items = out["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["issue_ref"], "pbi-open");
        assert_eq!(items[0]["state_type"], "backlog");
        let path = items[0]["path"].as_str().unwrap();
        assert_eq!(path, "cola/abiertos/pbi-open.md");
        assert!(!path.starts_with('/'));
        assert_eq!(out["total_returned"], 1);

        let truncated = invoke(
            repo,
            &json!({"project_slug": "lab-file"}),
            json!({
                "operation": "list_issues",
                "kind": "all",
                "max_items": 1
            }),
            "tracker-stamp",
        )
        .unwrap();
        assert_eq!(truncated["list_truncated"], true);
        assert_eq!(truncated["pages_fetched"], 1);
        assert_eq!(truncated["total_returned"], 1);
    }
}
