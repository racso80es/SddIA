//! Perfil de aduana local (`qa_profile`) — laudo D-1 HU merge-thermodynamics.
//! AUT-345: SSOT de clasificación de delta (`path_is_passive` / `delta_class_for_branch`).

use serde_json::Value;
use std::path::Path;
use std::process::Command;

pub const PROFILE_DOCS_ONLY: &str = "docs-only";
pub const PROFILE_FULL: &str = "full";
pub const DELTA_ACTIVE: &str = "active";
pub const DELTA_PASSIVE: &str = "passive";

pub fn qa_profile_from_value(v: Option<&Value>) -> Option<String> {
    v.and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub fn qa_profile_from_inputs(inputs: &Value) -> Option<String> {
    qa_profile_from_value(inputs.get("qa_profile"))
}

pub fn qa_profile_from_event_payload(event: &Value) -> Option<String> {
    event
        .get("payload")
        .and_then(|p| qa_profile_from_value(p.get("qa_profile")))
}

pub fn is_docs_only_profile(inputs: &Value) -> bool {
    qa_profile_from_inputs(inputs).as_deref() == Some(PROFILE_DOCS_ONLY)
}

/// Espejo de `hook_common.sh` `path_is_passive`.
pub fn path_is_passive(path: &str) -> bool {
    let path = path.trim().replace('\\', "/");
    if path.is_empty() {
        return false;
    }
    if path.starts_with("docs/") {
        return true;
    }
    if path == "README.md" {
        return false;
    }
    if path.ends_with(".md") {
        if path.starts_with("SddIA/") || path.starts_with(".SddIA/") {
            return false;
        }
        return true;
    }
    false
}

/// D2: diff vacío → `active` (fail-closed). Cualquier path no pasivo → `active`.
pub fn delta_class_for_paths(paths: &[String]) -> &'static str {
    let nonempty: Vec<&String> = paths.iter().filter(|p| !p.trim().is_empty()).collect();
    if nonempty.is_empty() {
        return DELTA_ACTIVE;
    }
    for path in nonempty {
        if !path_is_passive(path) {
            return DELTA_ACTIVE;
        }
    }
    DELTA_PASSIVE
}

fn git_stdout(repo: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git spawn: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn git_ref_exists(repo: &Path, spec: &str) -> bool {
    Command::new("git")
        .args(["rev-parse", "--verify", "--quiet", spec])
        .current_dir(repo)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn paths_from_diff_stdout(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .map(|l| l.trim().replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .collect()
}

/// D1: paths de `git diff --name-only origin/main...<branch>` (fallback `main...<branch>`).
/// Ref ausente, git fallido o vacío → `active` (D2).
pub fn delta_class_for_branch(repo: &Path, branch: &str) -> String {
    let branch = branch.trim();
    if branch.is_empty() {
        return DELTA_ACTIVE.to_string();
    }
    let range_origin = format!("origin/main...{branch}");
    let range_main = format!("main...{branch}");
    let stdout = if git_ref_exists(repo, "origin/main") && git_ref_exists(repo, branch) {
        git_stdout(repo, &["diff", "--name-only", &range_origin]).ok()
    } else if git_ref_exists(repo, "main") && git_ref_exists(repo, branch) {
        git_stdout(repo, &["diff", "--name-only", &range_main]).ok()
    } else {
        None
    };
    let Some(stdout) = stdout else {
        return DELTA_ACTIVE.to_string();
    };
    delta_class_for_paths(&paths_from_diff_stdout(&stdout)).to_string()
}

/// D3/D4: perfil de despacho PPR. Activo o irresoluble → `full`. Pasivo → `docs-only`
/// si el payload es `docs-only` o está ausente. Payload `full` se conserva.
pub fn resolve_dispatch_qa_profile(repo: &Path, branch: &str, payload_profile: Option<&str>) -> String {
    let delta = delta_class_for_branch(repo, branch);
    if delta == DELTA_ACTIVE {
        return PROFILE_FULL.to_string();
    }
    match payload_profile.map(str::trim).filter(|s| !s.is_empty()) {
        Some(PROFILE_FULL) => PROFILE_FULL.to_string(),
        Some(PROFILE_DOCS_ONLY) | None => PROFILE_DOCS_ONLY.to_string(),
        Some(_) => PROFILE_FULL.to_string(),
    }
}

fn pr_branch_from_inputs(inputs: &Value) -> Option<String> {
    inputs
        .get("pr_branch")
        .or_else(|| inputs.get("branch_name"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// D5: si inputs dicen `docs-only` y el delta vivo de `pr_branch` es `active`, elevar a `full`.
pub fn upgrade_ppr_docs_only_if_branch_active(repo: &Path, inputs: &mut Value) {
    if !is_docs_only_profile(inputs) {
        return;
    }
    let Some(branch) = pr_branch_from_inputs(inputs) else {
        if let Some(obj) = inputs.as_object_mut() {
            obj.insert("qa_profile".into(), Value::String(PROFILE_FULL.to_string()));
        }
        return;
    };
    if delta_class_for_branch(repo, &branch) == DELTA_ACTIVE {
        if let Some(obj) = inputs.as_object_mut() {
            obj.insert("qa_profile".into(), Value::String(PROFILE_FULL.to_string()));
        }
    }
}

/// Fases solo-`agent:` que se omiten con `docs-only` (sin LLM).
pub fn ppr_agent_phase_skipped_by_docs_only(phase_name: &str) -> bool {
    matches!(
        phase_name,
        "Certificación RBAC" | "Veredicto y bloqueo" | "Cosecha Kaizen"
    )
}

pub fn skip_agent_phase_entry(process_name: &str, phase_name: &str, inputs: &Value) -> Option<Value> {
    if process_name != "pull-request-review" || !is_docs_only_profile(inputs) {
        return None;
    }
    if !ppr_agent_phase_skipped_by_docs_only(phase_name) {
        return None;
    }
    Some(serde_json::json!({
        "status": "executed",
        "handler": "qa-profile-skip",
        "note": "skipped-by-profile",
        "qa_profile": PROFILE_DOCS_ONLY,
        "phase_name": phase_name,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use std::path::Path;
    use std::process::Command;
    use tempfile::TempDir;

    fn git_ok(repo: &Path, args: &[&str]) {
        let st = Command::new("git")
            .args(args)
            .current_dir(repo)
            .status()
            .expect("git");
        assert!(st.success(), "git {args:?}");
    }

    fn init_repo_with_main(repo: &Path) {
        git_ok(repo, &["init", "-b", "main"]);
        git_ok(repo, &["config", "user.email", "aut345@test"]);
        git_ok(repo, &["config", "user.name", "aut345"]);
        fs::write(repo.join("seed.txt"), "base\n").unwrap();
        git_ok(repo, &["add", "seed.txt"]);
        git_ok(repo, &["commit", "-m", "base", "--no-verify"]);
        git_ok(repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    }

    fn commit_on_branch(repo: &Path, branch: &str, rel: &str, body: &str) {
        git_ok(repo, &["checkout", "-b", branch]);
        let path = repo.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, body).unwrap();
        git_ok(repo, &["add", rel]);
        git_ok(repo, &["commit", "-m", "delta", "--no-verify"]);
    }

    #[test]
    fn docs_only_skips_rbac_phase() {
        let inputs = json!({"qa_profile": "docs-only"});
        assert!(skip_agent_phase_entry("pull-request-review", "Certificación RBAC", &inputs).is_some());
    }

    #[test]
    fn full_profile_does_not_skip() {
        let inputs = json!({"qa_profile": "full"});
        assert!(skip_agent_phase_entry("pull-request-review", "Certificación RBAC", &inputs).is_none());
    }

    #[test]
    fn event_payload_qa_profile() {
        let ev = json!({"payload": {"branch": "feat/x", "qa_profile": "docs-only"}});
        assert_eq!(
            qa_profile_from_event_payload(&ev).as_deref(),
            Some(PROFILE_DOCS_ONLY)
        );
    }

    #[test]
    fn aut345_path_is_passive_mirrors_hook() {
        assert!(path_is_passive("docs/features/x/spec.md"));
        assert!(path_is_passive("notes.md"));
        assert!(!path_is_passive("README.md"));
        assert!(!path_is_passive("SddIA/engine/x.rs"));
        assert!(!path_is_passive("SddIA/README.md"));
        assert!(!path_is_passive(".SddIA/project.md"));
    }

    #[test]
    fn aut345_empty_paths_fail_closed_active() {
        assert_eq!(delta_class_for_paths(&[]), DELTA_ACTIVE);
        assert_eq!(delta_class_for_paths(&["".into()]), DELTA_ACTIVE);
    }

    #[test]
    fn aut345_watcher_overrides_docs_only_on_active_delta() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        init_repo_with_main(repo);
        commit_on_branch(repo, "fix/aut345-active", "SddIA/engine/x.rs", "fn x() {}\n");
        assert_eq!(delta_class_for_branch(repo, "fix/aut345-active"), DELTA_ACTIVE);
        assert_eq!(
            resolve_dispatch_qa_profile(repo, "fix/aut345-active", Some(PROFILE_DOCS_ONLY)),
            PROFILE_FULL
        );
        let src = include_str!("route_domain_core.rs");
        assert!(
            src.contains("resolve_dispatch_qa_profile"),
            "despacho PPR debe clasificar la rama"
        );
    }

    #[test]
    fn aut345_watcher_keeps_docs_only_on_passive_delta() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        init_repo_with_main(repo);
        commit_on_branch(
            repo,
            "fix/aut345-passive",
            "docs/features/x/spec.md",
            "# spec\n",
        );
        assert_eq!(delta_class_for_branch(repo, "fix/aut345-passive"), DELTA_PASSIVE);
        assert_eq!(
            resolve_dispatch_qa_profile(repo, "fix/aut345-passive", Some(PROFILE_DOCS_ONLY)),
            PROFILE_DOCS_ONLY
        );
        assert_eq!(
            resolve_dispatch_qa_profile(repo, "fix/aut345-passive", None),
            PROFILE_DOCS_ONLY
        );
    }

    #[test]
    fn aut345_watcher_unresolved_delta_fail_closed_full() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        init_repo_with_main(repo);
        assert_eq!(
            delta_class_for_branch(repo, "fix/no-such-branch"),
            DELTA_ACTIVE
        );
        assert_eq!(
            resolve_dispatch_qa_profile(repo, "fix/no-such-branch", Some(PROFILE_DOCS_ONLY)),
            PROFILE_FULL
        );
        assert_eq!(
            resolve_dispatch_qa_profile(repo, "", Some(PROFILE_DOCS_ONLY)),
            PROFILE_FULL
        );
    }

    #[test]
    fn aut345_ppr_upgrades_docs_only_when_branch_active() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        init_repo_with_main(repo);
        commit_on_branch(repo, "fix/aut345-ppr", "SddIA/engine/x.rs", "fn x() {}\n");
        let mut inputs = json!({
            "qa_profile": "docs-only",
            "pr_branch": "fix/aut345-ppr"
        });
        upgrade_ppr_docs_only_if_branch_active(repo, &mut inputs);
        assert_eq!(inputs["qa_profile"], PROFILE_FULL);
        assert!(skip_agent_phase_entry("pull-request-review", "Certificación RBAC", &inputs).is_none());
        let residual = include_str!("residual_runner.rs");
        let executor = include_str!("executor.rs");
        assert!(residual.contains("upgrade_ppr_docs_only_if_branch_active"));
        assert!(executor.contains("upgrade_ppr_docs_only_if_branch_active"));
    }

    #[test]
    fn aut345_hook_d7_origin_main_and_empty_active() {
        let gate = include_str!("../../../../scripts/qa/git-hooks/pre_push_gate.sh");
        let common = include_str!("../../../../scripts/qa/git-hooks/hook_common.sh");
        assert!(
            gate.contains("delta_paths_vs_main"),
            "PR OPEN debe clasificar vs origin/main"
        );
        assert!(
            !gate.contains("paths=$(delta_paths_for_push \"$remote_sha\" \"$local_sha\" || true)\n  delta_class=$(delta_class_for_paths \"$paths\")\n  HOOK_TIMING_DELTA_CLASS"),
            "handle_pre_push_pr_open no debe usar el rango incremental"
        );
        assert!(
            common.contains("printf 'active'"),
            "vacío en hook → active"
        );
        assert!(common.contains("path_is_passive"));
    }
}
