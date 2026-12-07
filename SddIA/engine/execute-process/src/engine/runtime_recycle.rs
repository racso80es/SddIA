//! Reciclado post-merge de órganos vivos (MAN-25 KZ-CA4 / MAN-52).

use super::capsule_seal;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

/// Invocación canónica `git diff-tree` para commits de merge (AC-1 / AUT-186).
pub(crate) const DIFF_TREE_MERGE_ARGS_PREFIX: &[&str] = &[
    "diff-tree",
    "--no-commit-id",
    "--name-only",
    "-r",
    "-m",
    "--first-parent",
];

pub fn maybe_recycle_after_merge(repo: &Path, merge_commit: &str) -> Result<Value, String> {
    if std::env::var("SDDIA_LAB_SKIP_RUNTIME_RECYCLE")
        .ok()
        .map(|s| matches!(s.trim(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
    {
        return Ok(json!({
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_RUNTIME_RECYCLE",
        }));
    }

    let paths = changed_paths_in_merge(repo, merge_commit)?;
    if !sddia_runtime_parity::merge_touches_live_organs(&paths) {
        return Ok(json!({
            "skipped": true,
            "reason": "merge_sin_organos_vivos",
            "changed_count": paths.len(),
        }));
    }

    let target_dir = repo.join("SddIA/target");
    let mut args: Vec<&str> = vec!["build", "--release"];
    for &organ in sddia_runtime_parity::LIVE_ORGANS {
        args.push("-p");
        args.push(organ);
    }
    let build = Command::new("cargo")
        .args(&args)
        .current_dir(repo.join("SddIA"))
        .env("CARGO_TARGET_DIR", &target_dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !build.status.success() {
        return Err(format!(
            "runtime-recycle: cargo build falló: {}",
            String::from_utf8_lossy(&build.stderr)
        ));
    }

    let rel_ep = target_dir.join("release/execute-process");
    if !rel_ep.is_file() {
        return Err("runtime-recycle: execute-process release ausente tras build".into());
    }

    let names: Vec<&str> = sddia_runtime_parity::LIVE_ORGANS.to_vec();
    let seal = capsule_seal::run_batch(
        repo,
        &json!({
            "profile": "release",
            "write_genome": false,
            "write_witness": true,
            "names": names,
        }),
    )?;

    let restart = restart_live_daemons(repo);

    Ok(json!({
        "recycled": true,
        "merge_commit": merge_commit,
        "touched_paths_sample": paths.into_iter().take(12).collect::<Vec<_>>(),
        "seal": seal,
        "restart": restart,
    }))
}

fn changed_paths_in_merge(repo: &Path, merge_commit: &str) -> Result<Vec<String>, String> {
    let repo_s = repo.to_string_lossy();
    let mut args: Vec<&str> = Vec::with_capacity(DIFF_TREE_MERGE_ARGS_PREFIX.len() + 3);
    args.push("-C");
    args.push(repo_s.as_ref());
    args.extend_from_slice(DIFF_TREE_MERGE_ARGS_PREFIX);
    args.push(merge_commit);
    let out = Command::new("git")
        .args(&args)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "git diff-tree falló: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

fn restart_live_daemons(repo: &Path) -> serde_json::Value {
    let esc = sddia_runtime_parity::escape_systemd_path(repo);
    let mut rows = Vec::new();
    for &organ in sddia_runtime_parity::SYSTEMD_DAEMON_ORGANS {
        let unit = format!("sddia-{organ}@{esc}.service");
        let attempt = Command::new("systemctl")
            .args(["--user", "try-restart", &unit])
            .output();
        rows.push(match attempt {
            Ok(o) => json!({
                "unit": unit,
                "ok": o.status.success(),
                "stderr": String::from_utf8_lossy(&o.stderr).trim(),
            }),
            Err(e) => json!({
                "unit": unit,
                "ok": false,
                "error": e.to_string(),
            }),
        });
    }
    json!({ "units": rows })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    fn git(repo: &Path, args: &[&str]) {
        let st = Command::new("git")
            .args(args)
            .current_dir(repo)
            .status()
            .expect("git");
        assert!(st.success(), "git {args:?} falló");
    }

    fn git_stdout(repo: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(repo)
            .output()
            .expect("git");
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// T1 — merge `--no-ff` temporal: `changed_paths_in_merge` lista el fichero tocado.
    #[test]
    fn aut186_changed_paths_in_merge_lists_first_parent_paths() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        git(repo, &["init", "-b", "main"]);
        git(repo, &["config", "user.email", "aut186@test"]);
        git(repo, &["config", "user.name", "AUT-186"]);
        fs::write(repo.join("base.txt"), "base\n").unwrap();
        git(repo, &["add", "base.txt"]);
        git(repo, &["commit", "-m", "base"]);

        git(repo, &["checkout", "-b", "feature"]);
        fs::create_dir_all(repo.join("SddIA/engine/execute-process/src")).unwrap();
        fs::write(
            repo.join("SddIA/engine/execute-process/src/lib.rs"),
            "// feature\n",
        )
        .unwrap();
        git(repo, &["add", "SddIA/engine/execute-process/src/lib.rs"]);
        git(repo, &["commit", "-m", "feature"]);

        git(repo, &["checkout", "main"]);
        git(repo, &["merge", "--no-ff", "-m", "merge feature", "feature"]);
        let merge_commit = git_stdout(repo, &["rev-parse", "HEAD"]);

        let paths = changed_paths_in_merge(repo, &merge_commit).expect("diff-tree");
        assert!(
            !paths.is_empty(),
            "paths no deben quedar vacíos tras merge --no-ff"
        );
        assert!(
            paths.iter().any(|p| p.contains("execute-process")),
            "esperado path execute-process; got {paths:?}"
        );
    }

    /// T2 — sin `-m --first-parent` el diff-tree del merge queda ciego; flags canónicos los incluyen.
    #[test]
    fn aut186_diff_tree_merge_flags_include_m_and_first_parent() {
        assert!(DIFF_TREE_MERGE_ARGS_PREFIX.contains(&"-m"));
        assert!(DIFF_TREE_MERGE_ARGS_PREFIX.contains(&"--first-parent"));

        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        git(repo, &["init", "-b", "main"]);
        git(repo, &["config", "user.email", "aut186@test"]);
        git(repo, &["config", "user.name", "AUT-186"]);
        fs::write(repo.join("base.txt"), "base\n").unwrap();
        git(repo, &["add", "base.txt"]);
        git(repo, &["commit", "-m", "base"]);
        git(repo, &["checkout", "-b", "feature"]);
        fs::write(repo.join("touched.txt"), "x\n").unwrap();
        git(repo, &["add", "touched.txt"]);
        git(repo, &["commit", "-m", "feature"]);
        git(repo, &["checkout", "main"]);
        git(repo, &["merge", "--no-ff", "-m", "merge", "feature"]);
        let merge_commit = git_stdout(repo, &["rev-parse", "HEAD"]);

        let blind = Command::new("git")
            .args([
                "-C",
                &repo.to_string_lossy(),
                "diff-tree",
                "--no-commit-id",
                "--name-only",
                "-r",
                &merge_commit,
            ])
            .output()
            .unwrap();
        assert!(blind.status.success());
        let blind_text = String::from_utf8_lossy(&blind.stdout).into_owned();
        let blind_paths: Vec<_> = blind_text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        assert!(
            blind_paths.is_empty(),
            "sin -m/--first-parent el merge debe quedar ciego; got {blind_paths:?}"
        );

        let fixed = changed_paths_in_merge(repo, &merge_commit).unwrap();
        assert!(
            fixed.iter().any(|p| p == "touched.txt"),
            "con flags canónicos debe listar touched.txt; got {fixed:?}"
        );
    }
}
