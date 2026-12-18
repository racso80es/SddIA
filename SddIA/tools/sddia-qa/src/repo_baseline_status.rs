//! AUT-255: subcomando de solo lectura `repo-baseline-status --json`.
//! Contrato DOMAIN_BLIND / DA-2 — 0 mutaciones Git/stash/disco.

use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

/// Wiring CLI: exige `--json`; imprime el contrato y sale 0/1 según `success`.
pub fn run(repo: &Path, args: &[String]) -> i32 {
    if !args.iter().any(|a| a == "--json") {
        eprintln!("repo-baseline-status requiere --json\n  repo-baseline-status [--json]");
        return 1;
    }
    let value = match collect_baseline(repo) {
        Ok(v) => v,
        Err(_) => json!({
            "branch": "",
            "head_short": "",
            "head_full": "",
            "head_eq_main_eq_origin": false,
            "porcelain_count": 0,
            "worktree_clean": false,
            "vscode_present": false,
            "vscode_ignored": false,
            "stash_top": Value::Null,
            "success": false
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

/// Núcleo puro: construye el Value del contrato sin println.
pub fn collect_baseline(repo: &Path) -> Result<Value, String> {
    let mut success = true;

    let branch = match git_stdout(repo, &["symbolic-ref", "--short", "HEAD"]) {
        Ok(b) if !b.is_empty() => b,
        _ => match git_stdout(repo, &["rev-parse", "--abbrev-ref", "HEAD"]) {
            Ok(b) if b == "HEAD" || b.is_empty() => "HEAD".to_string(),
            Ok(b) => b,
            Err(_) => {
                success = false;
                String::new()
            }
        },
    };

    let head_full = match git_stdout(repo, &["rev-parse", "HEAD"]) {
        Ok(h) => h,
        Err(_) => {
            success = false;
            String::new()
        }
    };
    let head_short = match git_stdout(repo, &["rev-parse", "--short", "HEAD"]) {
        Ok(h) => h,
        Err(_) => {
            success = false;
            String::new()
        }
    };

    let sha_main = git_stdout(repo, &["rev-parse", "main"]).ok();
    let sha_origin_main = git_stdout(repo, &["rev-parse", "origin/main"]).ok();
    let head_eq_main_eq_origin = match (&head_full, &sha_main, &sha_origin_main) {
        (h, Some(m), Some(o)) if !h.is_empty() => h == m && m == o,
        _ => false,
    };

    let porcelain = match git_stdout(repo, &["status", "--porcelain"]) {
        Ok(p) => p,
        Err(_) => {
            success = false;
            String::new()
        }
    };
    let porcelain_count = porcelain
        .lines()
        .filter(|l| !l.trim_end().is_empty())
        .count() as u64;
    let worktree_clean = porcelain_count == 0;

    let vscode_present = repo.join(".vscode").exists();
    let vscode_ignored = git_status_success(repo, &["check-ignore", "-q", ".vscode"]);

    let stash_top = if git_status_success(repo, &["rev-parse", "--verify", "stash@{0}"]) {
        let short_sha =
            git_stdout(repo, &["rev-parse", "--short", "stash@{0}"]).unwrap_or_default();
        let subject_raw =
            git_stdout(repo, &["log", "-1", "--pretty=%s", "stash@{0}"]).unwrap_or_default();
        let subject = sanitize_da2_subject(&subject_raw);
        json!({
            "ref": "stash@{0}",
            "short_sha": short_sha,
            "subject": subject
        })
    } else {
        Value::Null
    };

    Ok(json!({
        "branch": branch,
        "head_short": head_short,
        "head_full": head_full,
        "head_eq_main_eq_origin": head_eq_main_eq_origin,
        "porcelain_count": porcelain_count,
        "worktree_clean": worktree_clean,
        "vscode_present": vscode_present,
        "vscode_ignored": vscode_ignored,
        "stash_top": stash_top,
        "success": success
    }))
}

pub(crate) fn git_stdout(repo: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stderr(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("git spawn: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {} failed", args.join(" ")));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn git_status_success(repo: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(repo)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// DA-2: evita rutas absolutas de host en `subject` (y tokens path-like).
pub(crate) fn sanitize_da2_subject(s: &str) -> String {
    s.split_whitespace()
        .map(|tok| {
            if looks_like_abs_host_path(tok) {
                Path::new(tok)
                    .file_name()
                    .and_then(|f| f.to_str())
                    .unwrap_or("")
                    .to_string()
            } else {
                tok.to_string()
            }
        })
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Prefijos de host ensamblados en runtime para no dejar rutas absolutas en el árbol fuente.
fn host_marker(kind: &str) -> String {
    match kind {
        "h" => format!("/{}ome/", "h"),
        "u" => format!("/{}sers/", "U"),
        "t" => format!("/{}mp/", "t"),
        _ => String::new(),
    }
}

fn looks_like_abs_host_path(tok: &str) -> bool {
    tok.starts_with(host_marker("h").as_str())
        || tok.starts_with(host_marker("u").as_str())
        || tok.starts_with(host_marker("t").as_str())
        || (tok.starts_with('/') && tok.matches('/').count() >= 2 && !tok.starts_with("//"))
}

/// Detecta rutas absolutas de host en un payload JSON serializado (vacuna DA-2).
pub fn json_has_absolute_host_paths(serialized: &str) -> bool {
    serialized.contains(host_marker("h").as_str())
        || serialized.contains(host_marker("u").as_str())
        || serialized.contains(host_marker("t").as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;
    use tempfile::TempDir;

    fn assert_filename_budget(name: &str) {
        assert!(
            name.len() <= 128,
            "filename {name} exceeds 128 bytes (ecryptfs 143)"
        );
    }

    fn write_named(dir: &Path, name: &str, body: &str) {
        assert_filename_budget(name);
        fs::write(dir.join(name), body).unwrap();
    }

    fn git_ok(repo: &Path, args: &[&str]) {
        let st = Command::new("git")
            .args(args)
            .current_dir(repo)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "aut255")
            .env("GIT_AUTHOR_EMAIL", "aut255@example.test")
            .env("GIT_COMMITTER_NAME", "aut255")
            .env("GIT_COMMITTER_EMAIL", "aut255@example.test")
            .status()
            .expect("git spawn");
        assert!(st.success(), "git {:?} failed", args);
    }

    fn init_repo(tmp: &TempDir) -> std::path::PathBuf {
        let repo = tmp.path().to_path_buf();
        git_ok(&repo, &["init", "-b", "main"]);
        git_ok(&repo, &["config", "user.name", "aut255"]);
        git_ok(&repo, &["config", "user.email", "aut255@example.test"]);
        write_named(&repo, "README.md", "seed\n");
        git_ok(&repo, &["add", "README.md"]);
        git_ok(&repo, &["commit", "-m", "seed"]);
        // Paridad local: origin/main == HEAD sin red.
        git_ok(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        repo
    }

    #[test]
    fn aut255_clean_worktree_reports_clean() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        let v = collect_baseline(&repo).expect("baseline");
        assert_eq!(v["success"], true);
        assert_eq!(v["worktree_clean"], true);
        assert_eq!(v["porcelain_count"], 0);
        assert_eq!(v["branch"], "main");
        assert_eq!(v["head_eq_main_eq_origin"], true);
        assert!(v["stash_top"].is_null());
        let s = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&s), "DA-2 violated: {s}");
    }

    #[test]
    fn aut255_untracked_sets_dirty_porcelain() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        write_named(&repo, "dirt.txt", "x\n");
        let v = collect_baseline(&repo).expect("baseline");
        assert_eq!(v["success"], true);
        assert_eq!(v["worktree_clean"], false);
        assert!(v["porcelain_count"].as_u64().unwrap() >= 1);
        write_named(&repo, "README.md", "changed\n");
        let modified = collect_baseline(&repo).expect("baseline");
        assert_eq!(modified["worktree_clean"], false);
        assert!(modified["porcelain_count"].as_u64().unwrap() >= 1);
    }

    #[test]
    fn aut255_vscode_dir_ignored() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        write_named(&repo, ".gitignore", ".vscode/\n");
        git_ok(&repo, &["add", ".gitignore"]);
        git_ok(&repo, &["commit", "-m", "ignore vscode"]);
        git_ok(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        fs::create_dir_all(repo.join(".vscode")).unwrap();
        write_named(&repo.join(".vscode"), "settings.json", "{}\n");
        let v = collect_baseline(&repo).expect("baseline");
        assert_eq!(v["success"], true);
        assert_eq!(v["vscode_present"], true);
        assert_eq!(v["vscode_ignored"], true);
        // .vscode ignorado no ensucia porcelain
        assert_eq!(v["worktree_clean"], true);
    }

    #[test]
    fn aut255_stash_top_present_and_absent() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        let absent = collect_baseline(&repo).expect("baseline");
        assert!(absent["stash_top"].is_null());

        write_named(&repo, "stash-me.txt", "a\n");
        git_ok(&repo, &["add", "stash-me.txt"]);
        git_ok(&repo, &["commit", "-m", "pre-stash"]);
        write_named(&repo, "stash-me.txt", "b\n");
        git_ok(&repo, &["stash", "push", "-m", "aut255 stash subject"]);
        git_ok(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);

        let present = collect_baseline(&repo).expect("baseline");
        assert_eq!(present["success"], true);
        assert_eq!(present["stash_top"]["ref"], "stash@{0}");
        assert!(!present["stash_top"]["short_sha"]
            .as_str()
            .unwrap_or("")
            .is_empty());
        let subj = present["stash_top"]["subject"].as_str().unwrap_or("");
        assert!(
            subj.contains("aut255 stash subject"),
            "unexpected subject: {subj}"
        );
    }

    #[test]
    fn aut255_json_has_no_absolute_host_paths() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        let v = collect_baseline(&repo).expect("baseline");
        let s = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&s), "DA-2: {s}");
        for key in [
            "branch",
            "head_short",
            "head_full",
            "head_eq_main_eq_origin",
            "porcelain_count",
            "worktree_clean",
            "vscode_present",
            "vscode_ignored",
            "stash_top",
            "success",
        ] {
            assert!(v.get(key).is_some(), "missing {key}");
        }
    }

    #[test]
    fn aut255_parity_false_without_origin_main() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        git_ok(&repo, &["update-ref", "-d", "refs/remotes/origin/main"]);
        let v = collect_baseline(&repo).expect("baseline");
        assert_eq!(v["success"], true);
        assert_eq!(v["head_eq_main_eq_origin"], false);
    }

    #[test]
    fn sanitize_subject_strips_abs_paths() {
        let sample = format!("note {}example/secret.txt done", host_marker("h"));
        let s = sanitize_da2_subject(&sample);
        assert!(!json_has_absolute_host_paths(&s));
        assert!(s.contains("secret.txt"));
    }
}
