//! AUT-255: subcomando de solo lectura `repo-baseline-status --json`.
//! AUT-329: `porcelain_paths[]` acotado + `porcelain_truncated`.
//! Contrato DOMAIN_BLIND / DA-2 — 0 mutaciones Git/stash/disco.

use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

/// Techo duro del array `porcelain_paths` (D-LIMIT).
pub(crate) const PORCELAIN_PATHS_LIMIT: usize = 64;

/// Wiring CLI: exige `--json`; imprime el contrato y sale 0/1 según `success`.
pub fn run(repo: &Path, args: &[String]) -> i32 {
    if !args.iter().any(|a| a == "--json") {
        eprintln!("repo-baseline-status requiere --json\n  repo-baseline-status [--json]");
        return 1;
    }
    let value = match collect_baseline(repo) {
        Ok(v) => v,
        Err(_) => baseline_failure_value(),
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

/// JSON de fallo parseable (D-FAILJSON): claves AUT-255 + porcelain_paths / porcelain_truncated.
pub(crate) fn baseline_failure_value() -> Value {
    json!({
        "branch": "",
        "head_short": "",
        "head_full": "",
        "head_eq_main_eq_origin": false,
        "porcelain_count": 0,
        "porcelain_paths": [],
        "porcelain_truncated": false,
        "worktree_clean": false,
        "vscode_present": false,
        "vscode_ignored": false,
        "stash_top": Value::Null,
        "success": false
    })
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

    let porcelain = match git_stdout_preserve(repo, &["status", "--porcelain"]) {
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
    let parsed_paths = parse_porcelain_v1_paths(&porcelain);
    let (porcelain_paths, porcelain_truncated) = bound_porcelain_paths(parsed_paths);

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
        "porcelain_paths": porcelain_paths,
        "porcelain_truncated": porcelain_truncated,
        "worktree_clean": worktree_clean,
        "vscode_present": vscode_present,
        "vscode_ignored": vscode_ignored,
        "stash_top": stash_top,
        "success": success
    }))
}

pub(crate) fn git_stdout(repo: &Path, args: &[&str]) -> Result<String, String> {
    git_stdout_preserve(repo, args).map(|s| s.trim().to_string())
}

/// Captura stdout de Git sin recortar extremos (D-CAPTURE: preserva el espacio líder XY).
pub(crate) fn git_stdout_preserve(repo: &Path, args: &[&str]) -> Result<String, String> {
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
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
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

/// Extrae una ruta relativa por cada línea porcelain v1 no vacía (D-PARSE).
pub(crate) fn parse_porcelain_v1_paths(porcelain_raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in porcelain_raw.lines() {
        if line.trim_end().is_empty() {
            continue;
        }
        if let Some(path) = parse_porcelain_v1_path(line) {
            let sanitized = sanitize_relative_da2(&path);
            if !sanitized.is_empty() {
                out.push(sanitized);
            }
        }
    }
    out
}

/// Recorta a `PORCELAIN_PATHS_LIMIT` y señala truncado (D-TRUNC / D-LIMIT).
pub(crate) fn bound_porcelain_paths(paths: Vec<String>) -> (Vec<String>, bool) {
    let truncated = paths.len() > PORCELAIN_PATHS_LIMIT;
    let bounded = paths.into_iter().take(PORCELAIN_PATHS_LIMIT).collect();
    (bounded, truncated)
}

/// Parser de una línea porcelain v1 → path crudo (sin DA-2).
pub(crate) fn parse_porcelain_v1_path(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    if bytes.len() < 3 {
        return None;
    }
    let xy = &line[0..2];
    let rest = if bytes[2] == b' ' {
        &line[3..]
    } else {
        // Degradación defensiva si la línea perdió el espacio líder XY (`M README.md`).
        &line[2..]
    };
    let rest = rest.trim_end();
    if rest.is_empty() {
        return None;
    }

    let token = if rest.contains(" -> ") && (xy.contains('R') || xy.contains('C')) {
        rest.split_once(" -> ")
            .map(|(_, dest)| dest)
            .unwrap_or(rest)
    } else {
        rest
    };

    let path = unquote_git_c_path(token);
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

/// Desescape C-style Git de un token entrecomillado (D-QUOTE). Fail-soft.
fn unquote_git_c_path(token: &str) -> String {
    let bytes = token.as_bytes();
    if bytes.len() >= 2 && bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"' {
        let inner = &token[1..token.len() - 1];
        unescape_git_c(inner).unwrap_or_else(|| inner.to_string())
    } else {
        token.to_string()
    }
}

fn unescape_git_c(inner: &str) -> Option<String> {
    let mut out: Vec<u8> = Vec::with_capacity(inner.len());
    let b = inner.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' {
            out.push(b[i]);
            i += 1;
            continue;
        }
        i += 1;
        if i >= b.len() {
            return None;
        }
        match b[i] {
            b'\\' => {
                out.push(b'\\');
                i += 1;
            }
            b'"' => {
                out.push(b'"');
                i += 1;
            }
            b't' => {
                out.push(b'\t');
                i += 1;
            }
            b'n' => {
                out.push(b'\n');
                i += 1;
            }
            b'0'..=b'7' => {
                let mut val: u32 = 0;
                let mut digits = 0;
                while digits < 3 && i < b.len() && (b'0'..=b'7').contains(&b[i]) {
                    val = (val << 3) + u32::from(b[i] - b'0');
                    i += 1;
                    digits += 1;
                }
                if digits == 0 || val > 255 {
                    return None;
                }
                out.push(val as u8);
            }
            _ => return None,
        }
    }
    String::from_utf8(out).ok()
}

/// DA-2 por path porcelain (D-SANITIZE).
pub(crate) fn sanitize_relative_da2(path: &str) -> String {
    let mut p = path.replace('\\', "/");
    if looks_like_abs_host_path(&p) || p.starts_with('/') {
        p = Path::new(&p)
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or("")
            .to_string();
    }
    if p.is_empty() || p == "." || p == ".." {
        String::new()
    } else {
        p
    }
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

    fn porcelain_paths_of(v: &Value) -> Vec<String> {
        v["porcelain_paths"]
            .as_array()
            .expect("porcelain_paths array")
            .iter()
            .map(|x| x.as_str().expect("path str").to_string())
            .collect()
    }

    fn assert_aut255_keys(v: &Value) {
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
            "porcelain_paths",
            "porcelain_truncated",
        ] {
            assert!(v.get(key).is_some(), "missing {key}");
        }
    }

    #[test]
    fn aut255_clean_worktree_reports_clean() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        let v = collect_baseline(&repo).expect("baseline");
        assert_eq!(v["success"], true);
        assert_eq!(v["worktree_clean"], true);
        assert_eq!(v["porcelain_count"], 0);
        assert_eq!(v["porcelain_paths"], json!([]));
        assert_eq!(v["porcelain_truncated"], false);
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
        let paths = porcelain_paths_of(&v);
        assert!(paths.iter().any(|p| p == "dirt.txt"), "paths={paths:?}");
        assert_eq!(v["porcelain_truncated"], false);
        write_named(&repo, "README.md", "changed\n");
        let modified = collect_baseline(&repo).expect("baseline");
        assert_eq!(modified["worktree_clean"], false);
        assert!(modified["porcelain_count"].as_u64().unwrap() >= 1);
        let mpaths = porcelain_paths_of(&modified);
        assert!(
            mpaths.iter().any(|p| p == "README.md"),
            "modified paths={mpaths:?}"
        );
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
        assert_eq!(v["porcelain_paths"], json!([]));
    }

    #[test]
    fn aut255_stash_top_present_and_absent() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        let absent = collect_baseline(&repo).expect("baseline");
        assert!(absent["stash_top"].is_null());
        assert_eq!(absent["porcelain_paths"], json!([]));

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
        assert!(present.get("porcelain_paths").is_some());
        assert!(present.get("porcelain_truncated").is_some());
    }

    #[test]
    fn aut255_json_has_no_absolute_host_paths() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        let v = collect_baseline(&repo).expect("baseline");
        let s = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&s), "DA-2: {s}");
        assert_aut255_keys(&v);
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

    #[test]
    fn aut329_clean_emits_empty_porcelain_paths() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        let v = collect_baseline(&repo).expect("baseline");
        assert_eq!(v["success"], true);
        assert_eq!(v["porcelain_paths"], json!([]));
        assert_eq!(v["porcelain_truncated"], false);
        assert_eq!(v["porcelain_count"], 0);
        assert_eq!(v["worktree_clean"], true);
    }

    #[test]
    fn aut329_untracked_lists_exact_relative_path() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        write_named(&repo, "p00.txt", "u\n");
        let v = collect_baseline(&repo).expect("baseline");
        let paths = porcelain_paths_of(&v);
        assert!(
            paths.iter().any(|p| p == "p00.txt"),
            "expected exact relative p00.txt, got {paths:?}"
        );
        assert_eq!(v["worktree_clean"], false);
        assert!(v["porcelain_count"].as_u64().unwrap() >= 1);
        assert_eq!(v["porcelain_truncated"], false);
        let s = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&s), "DA-2: {s}");
    }

    #[test]
    fn aut329_modified_lists_exact_relative_path() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        write_named(&repo, "README.md", "rewritten\n");
        let v = collect_baseline(&repo).expect("baseline");
        let paths = porcelain_paths_of(&v);
        assert!(
            paths.iter().any(|p| p == "README.md"),
            "expected README.md, got {paths:?}"
        );
        assert_eq!(v["worktree_clean"], false);
        assert!(v["porcelain_count"].as_u64().unwrap() >= 1);
    }

    #[test]
    fn aut329_rename_emits_destination_path() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        write_named(&repo, "oldn.txt", "r\n");
        git_ok(&repo, &["add", "oldn.txt"]);
        git_ok(&repo, &["commit", "-m", "add oldn"]);
        git_ok(&repo, &["mv", "oldn.txt", "newn.txt"]);
        let v = collect_baseline(&repo).expect("baseline");
        let paths = porcelain_paths_of(&v);
        assert!(
            paths.iter().any(|p| p == "newn.txt"),
            "expected dest newn.txt, got {paths:?}"
        );
        assert!(
            !paths.iter().any(|p| p.contains(" -> ")),
            "raw rename token leaked: {paths:?}"
        );
        assert_eq!(v["worktree_clean"], false);
    }

    #[test]
    fn aut329_parser_preserves_leading_xy_space() {
        let paths = parse_porcelain_v1_paths(" M README.md\n");
        assert_eq!(paths, vec!["README.md".to_string()]);
        let one = parse_porcelain_v1_path(" M README.md").expect("path");
        assert_eq!(one, "README.md");
    }

    #[test]
    fn aut329_quoted_path_unescapes() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        write_named(&repo, "my file.txt", "q\n");
        let v = collect_baseline(&repo).expect("baseline");
        let paths = porcelain_paths_of(&v);
        assert!(
            paths.iter().any(|p| p == "my file.txt"),
            "expected unescaped 'my file.txt', got {paths:?}"
        );
        assert!(
            !paths.iter().any(|p| p.contains('"')),
            "quoted token leaked: {paths:?}"
        );
        // Parser directo sobre línea C-quoted.
        let parsed = parse_porcelain_v1_paths("?? \"my file.txt\"\n");
        assert_eq!(parsed, vec!["my file.txt".to_string()]);
    }

    #[test]
    fn aut329_limit_boundary_not_truncated() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        for i in 0..64 {
            write_named(&repo, &format!("p{i:02}.txt"), "x\n");
        }
        let v = collect_baseline(&repo).expect("baseline");
        let paths = porcelain_paths_of(&v);
        assert_eq!(v["porcelain_count"], 64);
        assert_eq!(paths.len(), 64);
        assert_eq!(v["porcelain_truncated"], false);
        assert_eq!(v["worktree_clean"], false);
    }

    #[test]
    fn aut329_truncation_sets_porcelain_truncated() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        for i in 0..65 {
            write_named(&repo, &format!("p{i:02}.txt"), "x\n");
        }
        let v = collect_baseline(&repo).expect("baseline");
        let paths = porcelain_paths_of(&v);
        assert_eq!(v["porcelain_count"], 65);
        assert_eq!(paths.len(), 64);
        assert_eq!(v["porcelain_truncated"], true);
        assert_eq!(v["worktree_clean"], false);
    }

    #[test]
    fn aut329_compat_preserves_aut255_fields() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        write_named(&repo, "stash-me.txt", "a\n");
        git_ok(&repo, &["add", "stash-me.txt"]);
        git_ok(&repo, &["commit", "-m", "pre-stash"]);
        write_named(&repo, "stash-me.txt", "b\n");
        git_ok(&repo, &["stash", "push", "-m", "aut329 stash subject"]);
        git_ok(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);

        let v = collect_baseline(&repo).expect("baseline");
        assert_aut255_keys(&v);
        assert_eq!(v["success"], true);
        assert_eq!(v["stash_top"]["ref"], "stash@{0}");
        let subj = v["stash_top"]["subject"].as_str().unwrap_or("");
        assert!(
            subj.contains("aut329 stash subject"),
            "stash_top mutated: {subj}"
        );
        assert_eq!(v["worktree_clean"], true);
        assert_eq!(v["porcelain_count"], 0);
        assert_eq!(v["porcelain_paths"], json!([]));
        assert_eq!(v["porcelain_truncated"], false);
    }

    #[test]
    fn aut329_json_has_no_absolute_host_paths() {
        let tmp = TempDir::new().unwrap();
        let repo = init_repo(&tmp);
        write_named(&repo, "p00.txt", "d\n");
        let v = collect_baseline(&repo).expect("baseline");
        let s = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&s), "DA-2: {s}");
        for p in porcelain_paths_of(&v) {
            assert!(!p.starts_with('/'), "abs path leaked: {p}");
            assert!(!json_has_absolute_host_paths(&p), "DA-2 path: {p}");
        }
    }

    #[test]
    fn aut329_failure_json_includes_porcelain_keys() {
        let v = baseline_failure_value();
        assert_eq!(v["success"], false);
        assert_eq!(v["porcelain_paths"], json!([]));
        assert_eq!(v["porcelain_truncated"], false);
        assert_eq!(v["porcelain_count"], 0);
        assert_eq!(v["worktree_clean"], false);
        assert!(v["stash_top"].is_null());
        let s = serde_json::to_string(&v).unwrap();
        let parsed: Value = serde_json::from_str(&s).expect("failure json parseable");
        assert_eq!(parsed["porcelain_paths"], json!([]));
        assert_eq!(parsed["porcelain_truncated"], false);
        assert!(!json_has_absolute_host_paths(&s), "DA-2: {s}");
    }
}
