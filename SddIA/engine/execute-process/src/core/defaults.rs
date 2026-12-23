//! Defaults deterministas pre-validación (MAN-59 / K-DEF).

use crate::core::paths::load_paths_config;
use crate::core::resolver::ProcessDef;
use serde_json::{json, Value};
use std::path::Path;

fn documentation_root(cfg: &Value) -> String {
    cfg.get("directories")
        .and_then(|d| d.get("documentation"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "docs".to_string())
}

fn resolve_documentation_features_path(cfg: &Value) -> String {
    cfg.get("paths")
        .and_then(|p| p.get("featurePath"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{}/features", documentation_root(cfg)))
}

fn resolve_documentation_fixes_path(cfg: &Value) -> String {
    cfg.get("paths")
        .and_then(|p| p.get("fixPath"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{}/fixes", documentation_root(cfg)))
}

fn resolve_documentation_refactors_path(cfg: &Value) -> String {
    cfg.get("paths")
        .and_then(|p| p.get("refactorPath"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{}/refactors", documentation_root(cfg)))
}

fn is_blank(v: Option<&Value>) -> bool {
    match v {
        None => true,
        Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        _ => false,
    }
}

fn set_if_blank(obj: &mut serde_json::Map<String, Value>, key: &str, val: Value) {
    if is_blank(obj.get(key)) {
        obj.insert(key.to_string(), val);
    }
}

fn trimmed_str(v: Option<&Value>) -> Option<String> {
    v.and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Id opaco de tracker: trim no vacío, sin `/`, sin sufijo `.md`.
fn opaque_tracker_id(raw: &str) -> bool {
    let t = raw.trim();
    !t.is_empty() && !t.contains('/') && !t.ends_with(".md")
}

fn slug_from_tracker_id(raw: &str) -> String {
    raw.trim().to_lowercase().replace('_', "-")
}

fn slug_after_slash(raw: &str) -> Option<String> {
    let b = raw.trim();
    let (_, slug) = b.split_once('/')?;
    let s = slug.trim();
    if s.is_empty() {
        None
    } else {
        Some(s.to_string())
    }
}

fn process_label(process_name: &str, inputs: &Value) -> String {
    if let Some(l) = inputs.get("process_label").and_then(|v| v.as_str()) {
        let t = l.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    if process_name == "refactorization"
        || inputs.get("source_process").and_then(|v| v.as_str()) == Some("refactorization")
    {
        return "refactorization".into();
    }
    if process_name == "bug-fix"
        || inputs.get("source_process").and_then(|v| v.as_str()) == Some("bug-fix")
    {
        return "bug-fix".into();
    }
    "feature".into()
}

fn default_branch_prefix(label: &str) -> &'static str {
    match label {
        "bug-fix" => "fix",
        "refactorization" => "refactor",
        _ => "feat",
    }
}

fn has_work_branch_prefix(branch: &str) -> bool {
    ["feat/", "feature/", "fix/", "refactor/"]
        .iter()
        .any(|p| branch.starts_with(p))
}

fn canonicalize_branch_name(branch_name: String, process_label: &str, task_name: &str) -> String {
    if has_work_branch_prefix(&branch_name) {
        return branch_name;
    }
    format!("{}/{task_name}", default_branch_prefix(process_label))
}

/// D4: label `feature` infiere kind desde prefijo de rama de trabajo.
fn effective_docs_label(process_label: &str, work_branch: Option<&str>) -> String {
    if process_label != "feature" {
        return process_label.to_string();
    }
    if let Some(b) = work_branch {
        if b.starts_with("fix/") {
            return "bug-fix".into();
        }
        if b.starts_with("refactor/") {
            return "refactorization".into();
        }
    }
    "feature".into()
}

fn hydrate_tracker_aliases(obj: &mut serde_json::Map<String, Value>) {
    let pbi = trimmed_str(obj.get("pbi_ref"));
    let tracker = trimmed_str(obj.get("tracker_ref"));
    if is_blank(obj.get("tracker_ref")) {
        if let Some(ref p) = pbi {
            if opaque_tracker_id(p) {
                obj.insert("tracker_ref".into(), json!(p));
            }
        }
    }
    if is_blank(obj.get("pbi_ref")) {
        if let Some(ref t) = tracker {
            if opaque_tracker_id(t) {
                obj.insert("pbi_ref".into(), json!(t));
            }
        }
    }
}

fn task_slug(inputs: &Value, process_label: &str) -> Option<String> {
    for key in ["refactor_name", "feature_name", "fix_name"] {
        if let Some(v) = inputs.get(key).and_then(|x| x.as_str()) {
            let t = v.trim();
            if !t.is_empty() {
                return Some(slug_from_label(t));
            }
        }
    }
    if let Some(slug) = inputs
        .get("branch_name")
        .and_then(|v| v.as_str())
        .and_then(slug_after_slash)
    {
        return Some(slug);
    }
    if let Some(slug) = inputs
        .get("pr_branch")
        .and_then(|v| v.as_str())
        .and_then(slug_after_slash)
    {
        return Some(slug);
    }
    if let Some(tr) = inputs.get("tracker_ref").and_then(|v| v.as_str()) {
        let t = tr.trim();
        if !t.is_empty() {
            return Some(slug_from_tracker_id(t));
        }
    }
    if let Some(pbi) = inputs.get("pbi_ref").and_then(|v| v.as_str()) {
        if opaque_tracker_id(pbi) {
            return Some(slug_from_tracker_id(pbi));
        }
    }
    if let Some(pref) = inputs.get("persist_ref").and_then(|v| v.as_str()) {
        if let Some(slug) = pref.rsplit('/').next().filter(|s| !s.is_empty()) {
            return Some(slug.to_string());
        }
    }
    let _ = process_label;
    None
}

fn slug_from_label(raw: &str) -> String {
    let s = raw.trim().to_lowercase();
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn default_docs_root(repo: &Path, process_label: &str) -> Result<String, String> {
    let cfg = load_paths_config(repo)?;
    Ok(if process_label == "bug-fix" {
        resolve_documentation_fixes_path(&cfg)
    } else if process_label == "refactorization" {
        resolve_documentation_refactors_path(&cfg)
    } else {
        resolve_documentation_features_path(&cfg)
    })
}

fn synthesize_persist_ref(
    repo: &Path,
    work_branch: Option<&str>,
    slug: &str,
    docs_label: &str,
) -> Result<String, String> {
    if let Some(branch) = work_branch {
        if let Some(inferred) =
            crate::engine::eda_bus_topology::infer_persist_ref_from_branch(repo, branch)
        {
            return Ok(inferred);
        }
        if let Ok(resolved) = crate::engine::cycle_persist::resolve_from_branch(branch, slug) {
            return Ok(resolved.as_relative_path().to_string());
        }
    }
    let docs = default_docs_root(repo, docs_label)?;
    Ok(format!("{docs}/{slug}"))
}

/// Rellena claves derivables antes de `validate_process_inputs`.
pub fn apply_deterministic_process_defaults(
    repo: &Path,
    process_name: &str,
    _process_def: &ProcessDef,
    process_inputs: &mut Value,
) -> Result<(), String> {
    {
        let obj = process_inputs
            .as_object_mut()
            .ok_or_else(|| "process_inputs debe ser objeto JSON".to_string())?;
        hydrate_tracker_aliases(obj);
    }

    let label = process_label(process_name, process_inputs);
    let slug = task_slug(process_inputs, &label);

    let obj = process_inputs
        .as_object_mut()
        .ok_or_else(|| "process_inputs debe ser objeto JSON".to_string())?;

    set_if_blank(obj, "base_branch", json!("main"));

    let pr_branch = trimmed_str(obj.get("pr_branch"));
    let tentative_work = pr_branch
        .clone()
        .or_else(|| trimmed_str(obj.get("branch_name")));
    let docs_label = effective_docs_label(&label, tentative_work.as_deref());

    if is_blank(obj.get("branch_name")) {
        if let Some(pr) = pr_branch.clone() {
            set_if_blank(obj, "branch_name", json!(pr));
        } else if let Some(task) = slug.clone() {
            let branch = format!("{}/{task}", default_branch_prefix(&docs_label));
            set_if_blank(obj, "branch_name", json!(branch));
        }
    } else if let Some(s) = obj.get("branch_name").and_then(|v| v.as_str()) {
        if let Some(task) = slug.clone().or_else(|| {
            s.split_once('/')
                .map(|(_, tail)| tail.to_string())
                .filter(|t| !t.is_empty())
        }) {
            let canon = canonicalize_branch_name(s.to_string(), &docs_label, &task);
            obj.insert("branch_name".into(), json!(canon));
        }
    }

    let work_branch = trimmed_str(obj.get("branch_name")).or(pr_branch);

    if is_blank(obj.get("persist_ref")) {
        if let Some(task) = slug {
            let persist = synthesize_persist_ref(repo, work_branch.as_deref(), &task, &docs_label)?;
            set_if_blank(obj, "persist_ref", json!(persist));
        }
    }

    set_if_blank(
        obj,
        "target_branch",
        obj.get("base_branch").cloned().unwrap_or(json!("main")),
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::resolver::validate_process_inputs;

    fn refactor_def() -> ProcessDef {
        serde_yaml::from_str(
            r#"
inputs:
  - refactor_goal: x
  - refined_constraints: y
  - persist_ref: z
  - base_branch: b
  - branch_name: n
"#,
        )
        .unwrap()
    }

    fn ppr_def() -> ProcessDef {
        serde_yaml::from_str(
            r#"
inputs:
  - pr_branch: x
  - persist_ref: z
"#,
        )
        .unwrap()
    }

    #[test]
    fn ac2_defaults_fill_refactorization_minimal_inputs() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let def = refactor_def();
        let mut inputs = json!({
            "refactor_goal": "unificar io",
            "refined_constraints": "sin fósiles",
            "tracker_ref": "MAN-59"
        });
        apply_deterministic_process_defaults(&repo, "refactorization", &def, &mut inputs).unwrap();
        validate_process_inputs(&def, &inputs, "refactorization").expect("defaults unblock validation");
        assert_eq!(inputs["base_branch"], "main");
        assert!(inputs["branch_name"]
            .as_str()
            .unwrap()
            .starts_with("refactor/"));
        assert!(inputs["persist_ref"].as_str().unwrap().contains("man-59"));
    }

    #[test]
    fn ac2_missing_irrecoverable_seed_still_input_validation() {
        let def = refactor_def();
        let mut inputs = json!({});
        let repo = crate::core::repo::find_repo_root().unwrap();
        apply_deterministic_process_defaults(&repo, "refactorization", &def, &mut inputs).unwrap();
        let err = validate_process_inputs(&def, &inputs, "refactorization").unwrap_err();
        assert!(err.contains("INPUT_VALIDATION"));
    }

    #[test]
    fn blank_string_treated_as_missing_for_defaults() {
        let repo = crate::core::repo::find_repo_root().unwrap();
        let def: ProcessDef = serde_yaml::from_str("inputs:\n  - base_branch: x\n").unwrap();
        let mut inputs = json!({"base_branch": ""});
        apply_deterministic_process_defaults(&repo, "feature", &def, &mut inputs).unwrap();
        assert_eq!(inputs["base_branch"], "main");
    }

    #[test]
    fn aut337_ppr_rama2_pbi_ref_fills_slug_and_fix_branch() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let def = ppr_def();
        let mut inputs = json!({
            "pr_branch": "fix/aut-337",
            "pbi_ref": "AUT-337"
        });
        apply_deterministic_process_defaults(&repo, "pull-request-review", &def, &mut inputs)
            .unwrap();
        assert_eq!(inputs["branch_name"], "fix/aut-337");
        let persist = inputs["persist_ref"].as_str().unwrap();
        assert!(
            persist.starts_with("docs/fixes/") && persist.contains("aut-337"),
            "persist={persist}"
        );
        assert_ne!(persist, "docs/features/aut-337");
        assert_eq!(inputs["tracker_ref"], "AUT-337");
        assert_eq!(inputs["pbi_ref"], "AUT-337");
    }

    #[test]
    fn aut337_ppr_rama2_tracker_ref_does_not_synthesize_feat() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let def = ppr_def();
        let mut inputs = json!({
            "pr_branch": "fix/aut-337",
            "tracker_ref": "AUT-337"
        });
        apply_deterministic_process_defaults(&repo, "pull-request-review", &def, &mut inputs)
            .unwrap();
        assert_eq!(inputs["branch_name"], "fix/aut-337");
        assert_ne!(inputs["branch_name"], "feat/aut-337");
        let persist = inputs["persist_ref"].as_str().unwrap();
        assert_ne!(persist, "docs/features/aut-337");
        assert!(
            persist.starts_with("docs/fixes/") && persist.contains("aut-337"),
            "persist={persist}"
        );
        assert_eq!(inputs["pbi_ref"], "AUT-337");
    }

    #[test]
    fn aut337_ppr_rama2_refactor_prefix_preserved() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let def = ppr_def();
        let mut inputs = json!({
            "pr_branch": "refactor/man-59",
            "pbi_ref": "MAN-59"
        });
        apply_deterministic_process_defaults(&repo, "pull-request-review", &def, &mut inputs)
            .unwrap();
        assert_eq!(inputs["branch_name"], "refactor/man-59");
        let persist = inputs["persist_ref"].as_str().unwrap();
        assert!(
            persist.contains("docs/refactors/") && persist.contains("man-59"),
            "persist={persist}"
        );
        assert_eq!(inputs["tracker_ref"], "MAN-59");
    }

    #[test]
    fn aut337_ppr_rama2_feat_prefix_preserved() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let def = ppr_def();
        let mut inputs = json!({
            "pr_branch": "feat/x",
            "tracker_ref": "AUT-100"
        });
        apply_deterministic_process_defaults(&repo, "pull-request-review", &def, &mut inputs)
            .unwrap();
        assert_eq!(inputs["branch_name"], "feat/x");
        let persist = inputs["persist_ref"].as_str().unwrap();
        assert!(
            persist.starts_with("docs/features/") && persist.ends_with("/x"),
            "persist={persist}"
        );
        assert_eq!(inputs["pbi_ref"], "AUT-100");
    }

    #[test]
    fn aut337_ppr_blank_persist_follows_fix_branch() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let def = ppr_def();
        let mut inputs = json!({
            "branch_name": "fix/aut-337"
        });
        apply_deterministic_process_defaults(&repo, "pull-request-review", &def, &mut inputs)
            .unwrap();
        assert_eq!(inputs["branch_name"], "fix/aut-337");
        let persist = inputs["persist_ref"].as_str().unwrap();
        assert!(
            persist.starts_with("docs/fixes/") && persist.contains("aut-337"),
            "persist={persist}"
        );
        assert_ne!(persist, "docs/features/aut-337");
    }

    #[test]
    fn aut337_ppr_rama1_prefilled_anchors_unchanged() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let def = ppr_def();
        let mut inputs = json!({
            "pr_branch": "fix/aut-337",
            "branch_name": "fix/aut-337",
            "persist_ref": "docs/fixes/aut-337",
            "pbi_ref": "AUT-337",
            "tracker_ref": "AUT-337"
        });
        apply_deterministic_process_defaults(&repo, "pull-request-review", &def, &mut inputs)
            .unwrap();
        assert_eq!(inputs["pr_branch"], "fix/aut-337");
        assert_eq!(inputs["branch_name"], "fix/aut-337");
        assert_eq!(inputs["persist_ref"], "docs/fixes/aut-337");
        assert_eq!(inputs["pbi_ref"], "AUT-337");
        assert_eq!(inputs["tracker_ref"], "AUT-337");
    }

    #[test]
    fn aut337_pbi_ref_path_not_used_as_slug() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let def = ppr_def();
        let mut inputs = json!({
            "pbi_ref": "docs/todos/pending/x.md"
        });
        apply_deterministic_process_defaults(&repo, "pull-request-review", &def, &mut inputs)
            .unwrap();
        assert_eq!(inputs["pbi_ref"], "docs/todos/pending/x.md");
        assert!(is_blank(inputs.get("tracker_ref")));
        assert!(is_blank(inputs.get("branch_name")));
        assert!(is_blank(inputs.get("persist_ref")));
    }
}