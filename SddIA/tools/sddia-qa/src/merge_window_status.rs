//! AUT-292 F3: `merge-window-status --json` — ventana `git log --first-parent --merges`.

use crate::repo_baseline_status::{
    git_stdout, json_has_absolute_host_paths, sanitize_da2_subject,
};
use serde_json::{json, Value};
use std::path::Path;

const RECORD_SEP: char = '\x1e';
const FIELD_SEP: char = '\x1f';

struct Parsed {
    from: String,
    to: String,
}

fn parse_args(args: &[String]) -> Result<Parsed, ()> {
    let mut json = false;
    let mut from = None;
    let mut to = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--from" | "--to" => {
                let raw = args.get(i + 1).ok_or(())?;
                if raw.trim().is_empty() {
                    return Err(());
                }
                match args[i].as_str() {
                    "--from" => from = Some(raw.clone()),
                    _ => to = Some(raw.clone()),
                }
                i += 1;
            }
            _ => return Err(()),
        }
        i += 1;
    }
    if !json || from.is_none() || to.is_none() {
        return Err(());
    }
    Ok(Parsed {
        from: from.unwrap(),
        to: to.unwrap(),
    })
}

fn validate_sha(token: &str) -> bool {
    let t = token.trim();
    (4..=64).contains(&t.len()) && t.chars().all(|c| c.is_ascii_hexdigit())
}

fn verify_commit(repo: &Path, sha: &str) -> Result<String, String> {
    if !validate_sha(sha) {
        return Err("invalid_sha".into());
    }
    let spec = format!("{sha}^{{commit}}");
    git_stdout(repo, &["rev-parse", "--verify", &spec])
}

pub fn collect_merge_window(repo: &Path, from_raw: &str, to_raw: &str) -> Value {
    if !validate_sha(from_raw) || !validate_sha(to_raw) {
        return fail("invalid_sha");
    }
    let from = match verify_commit(repo, from_raw) {
        Ok(s) => s,
        Err(e) => return fail(&e),
    };
    let to = match verify_commit(repo, to_raw) {
        Ok(s) => s,
        Err(e) => return fail(&e),
    };

    let range = format!("{from}..{to}");
    let format_spec = format!("%H{FIELD_SEP}%h{FIELD_SEP}%s{FIELD_SEP}%aI{RECORD_SEP}");
    let raw = match git_stdout(
        repo,
        &[
            "log",
            "--first-parent",
            "--merges",
            &format!("--pretty=format:{format_spec}"),
            &range,
        ],
    ) {
        Ok(s) => s,
        Err(_) => return fail("git_log_failed"),
    };

    let mut merges = Vec::new();
    for rec in raw.split(RECORD_SEP).filter(|r| !r.trim().is_empty()) {
        let fields: Vec<&str> = rec.split(FIELD_SEP).collect();
        if fields.len() < 4 {
            continue;
        }
        merges.push(json!({
            "sha": fields[0],
            "short_sha": fields[1],
            "subject": sanitize_da2_subject(fields[2]),
            "committed_at": fields[3],
        }));
    }
    let count = merges.len();
    let out = json!({
        "success": true,
        "from": from,
        "to": to,
        "count": count,
        "merges": merges,
    });
    let serialized = serde_json::to_string(&out).unwrap_or_default();
    if json_has_absolute_host_paths(&serialized) {
        return fail("da2_host_path_leak");
    }
    out
}

fn fail(code: &str) -> Value {
    json!({
        "success": false,
        "error": code,
        "from": Value::Null,
        "to": Value::Null,
        "count": 0,
        "merges": []
    })
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    let parsed = match parse_args(args) {
        Ok(p) => p,
        Err(()) => {
            eprintln!(
                "merge-window-status requiere --json --from <SHA> --to <SHA>\n  \
                 merge-window-status --json --from <SHA> --to <SHA>"
            );
            return 1;
        }
    };
    let value = collect_merge_window(repo, &parsed.from, &parsed.to);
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

    fn init_merge_repo(tmp: &TempDir) -> (std::path::PathBuf, String, String) {
        let repo = tmp.path().to_path_buf();
        git_ok(&repo, &["init", "-b", "main"]);
        git_ok(&repo, &["config", "user.name", "aut292"]);
        git_ok(&repo, &["config", "user.email", "aut292@example.test"]);
        fs::write(repo.join("README.md"), "main\n").unwrap();
        git_ok(&repo, &["add", "README.md"]);
        git_ok(&repo, &["commit", "-m", "main seed"]);
        let base = git_stdout(&repo, &["rev-parse", "HEAD"]).unwrap();

        git_ok(&repo, &["checkout", "-b", "feat/a"]);
        fs::write(repo.join("README.md"), "feat a\n").unwrap();
        git_ok(&repo, &["add", "README.md"]);
        git_ok(&repo, &["commit", "-m", "feat a"]);
        git_ok(&repo, &["checkout", "main"]);
        git_ok(&repo, &["merge", "--no-ff", "-m", "merge feat a", "feat/a"]);

        let head = git_stdout(&repo, &["rev-parse", "HEAD"]).unwrap();
        (repo, base, head)
    }

    #[test]
    fn aut292_merge_window_first_parent_merges() {
        let tmp = TempDir::new().unwrap();
        let (repo, from, to) = init_merge_repo(&tmp);
        let v = collect_merge_window(&repo, &from, &to);
        assert_eq!(v["success"], true);
        assert!(v["count"].as_u64().unwrap() >= 1);
        let merges = v["merges"].as_array().unwrap();
        assert!(!merges.is_empty());
        assert!(merges[0].get("sha").is_some());
        assert!(merges[0].get("subject").is_some());
        let raw = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut292_missing_sha_fail_closed() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path().to_path_buf();
        git_ok(&repo, &["init", "-b", "main"]);
        let v = collect_merge_window(&repo, "abcd", "deadbeef");
        assert_eq!(v["success"], false);
    }

    #[test]
    fn aut292_invalid_sha_chars() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path().to_path_buf();
        git_ok(&repo, &["init", "-b", "main"]);
        let v = collect_merge_window(&repo, "not-hex!", "abcd1234");
        assert_eq!(v["success"], false);
        assert_eq!(v["error"], "invalid_sha");
    }
}