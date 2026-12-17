//! Reciclado post-merge de órganos vivos (MAN-25 KZ-CA4 / MAN-52).

use super::capsule_seal::{self, CapsuleInventoryEntry};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecycleTargets {
    pub skipped: bool,
    pub reason: &'static str,
    pub targets: BTreeSet<String>,
}

fn paths_touch_workspace_manifest(paths: &[String]) -> bool {
    paths.iter().any(|raw| {
        let path = raw.replace('\\', "/");
        path == "SddIA/Cargo.toml" || path == "SddIA/Cargo.lock"
    })
}

fn release_elf_path(repo: &Path, name: &str) -> PathBuf {
    repo.join("SddIA/target/release").join(name)
}

fn fanout_manifest_targets(repo: &Path, inventory: &[CapsuleInventoryEntry]) -> BTreeSet<String> {
    let mut with_elf = BTreeSet::new();
    let mut missing_witness = false;
    for entry in inventory {
        let elf = release_elf_path(repo, &entry.name);
        if !elf.is_file() {
            continue;
        }
        with_elf.insert(entry.name.clone());
        let witness = PathBuf::from(format!("{}.sha256", elf.display()));
        if !witness.is_file() {
            missing_witness = true;
        }
    }
    if missing_witness {
        inventory.iter().map(|entry| entry.name.clone()).collect()
    } else {
        with_elf
    }
}

/// Targets de recycle: impacto directo, cierre path inverso y fan-out de manifiesto.
pub(crate) fn compute_recycle_targets(
    repo: &Path,
    paths: &[String],
    inventory: &[CapsuleInventoryEntry],
) -> RecycleTargets {
    let mut targets = BTreeSet::new();
    for entry in inventory {
        let Some(crate_dir) = entry.crate_dir.as_ref() else {
            continue;
        };
        let direct = paths
            .iter()
            .any(|path| capsule_seal::path_intersects_crate_dir(repo, path, crate_dir));
        if direct {
            targets.insert(entry.name.clone());
        }
    }
    capsule_seal::expand_seal_targets_with_inverse_path_deps(repo, paths, &mut targets, inventory);
    if paths_touch_workspace_manifest(paths) {
        for name in fanout_manifest_targets(repo, inventory) {
            targets.insert(name);
        }
    }
    if targets.is_empty() {
        RecycleTargets {
            skipped: true,
            reason: "merge_sin_capsulas_afectadas",
            targets,
        }
    } else {
        RecycleTargets {
            skipped: false,
            reason: "",
            targets,
        }
    }
}

pub(crate) fn targets_require_daemon_restart(targets: &BTreeSet<String>) -> bool {
    targets
        .iter()
        .any(|name| sddia_runtime_parity::SYSTEMD_DAEMON_ORGANS.contains(&name.as_str()))
}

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
    let inventory = capsule_seal::inventory_sealable_capsules(repo);
    let plan = compute_recycle_targets(repo, &paths, &inventory);
    if plan.skipped {
        return Ok(json!({
            "skipped": true,
            "reason": plan.reason,
            "changed_count": paths.len(),
            "target_count": 0,
            "targets_sample": [],
        }));
    }

    let target_list: Vec<String> = plan.targets.iter().cloned().collect();
    let target_dir = repo.join("SddIA/target");
    let mut cmd = Command::new("cargo");
    cmd.arg("build").arg("--release");
    for name in &target_list {
        cmd.arg("-p").arg(name);
    }
    let build = cmd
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

    for name in &target_list {
        let elf = target_dir.join("release").join(name);
        if !elf.is_file() {
            return Err(format!(
                "runtime-recycle: {name} release ausente tras build"
            ));
        }
    }

    let seal = capsule_seal::run_batch(
        repo,
        &json!({
            "profile": "release",
            "write_genome": false,
            "write_witness": true,
            "names": target_list,
        }),
    )?;

    let restart = if targets_require_daemon_restart(&plan.targets) {
        restart_live_daemons(repo)
    } else {
        json!({
            "skipped": true,
            "reason": "sin_interseccion_systemd_daemon_organs",
        })
    };

    Ok(json!({
        "recycled": true,
        "merge_commit": merge_commit,
        "touched_paths_sample": paths.into_iter().take(12).collect::<Vec<_>>(),
        "target_count": plan.targets.len(),
        "targets_sample": plan.targets.iter().take(12).cloned().collect::<Vec<_>>(),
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
    use std::path::Path;
    use std::process::Command;

    fn write_lib(dir: &Path, pkg: &str, dep_body: &str) {
        fs::create_dir_all(dir.join("src")).unwrap();
        let mut manifest =
            format!("[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
        if !dep_body.is_empty() {
            manifest.push_str("\n[dependencies]\n");
            manifest.push_str(dep_body);
            if !dep_body.ends_with('\n') {
                manifest.push('\n');
            }
        }
        fs::write(dir.join("Cargo.toml"), manifest).unwrap();
        fs::write(dir.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
    }

    fn write_bin(dir: &Path, pkg: &str, dep_body: &str) {
        fs::create_dir_all(dir.join("src")).unwrap();
        let mut manifest =
            format!("[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
        if !dep_body.is_empty() {
            manifest.push_str("\n[dependencies]\n");
            manifest.push_str(dep_body);
            if !dep_body.ends_with('\n') {
                manifest.push('\n');
            }
        }
        fs::write(dir.join("Cargo.toml"), manifest).unwrap();
        fs::write(dir.join("src/main.rs"), "fn main() {}\n").unwrap();
    }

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
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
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
        git(
            repo,
            &["merge", "--no-ff", "-m", "merge feature", "feature"],
        );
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

    /// T3 — hoja directa + dependiente transitivo no-LIVE; sin colisión de prefijo.
    #[test]
    fn aut281_t3_leaf_and_transitive_without_live_organs() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_lib(&repo.join("SddIA/sddia-io"), "sddia-io", "");
        write_lib(
            &repo.join("SddIA/engine/mid-lib"),
            "mid-lib",
            "sddia-io = { path = \"../../sddia-io\" }\n",
        );
        let consumer = repo.join("SddIA/tools/trans-consumer");
        write_bin(
            &consumer,
            "trans-consumer",
            "mid-lib = { path = \"../../engine/mid-lib\" }\n",
        );
        let foo = repo.join("SddIA/tools/foo");
        write_bin(&foo, "foo", "");
        let foo_bar = repo.join("SddIA/tools/foo-bar");
        write_bin(&foo_bar, "foo-bar", "");
        let inv = vec![
            CapsuleInventoryEntry {
                name: "trans-consumer".into(),
                genome_path: None,
                crate_dir: Some(consumer),
            },
            CapsuleInventoryEntry {
                name: "foo".into(),
                genome_path: None,
                crate_dir: Some(foo),
            },
            CapsuleInventoryEntry {
                name: "foo-bar".into(),
                genome_path: None,
                crate_dir: Some(foo_bar),
            },
        ];
        let paths = vec![
            "SddIA/sddia-io/src/lib.rs".into(),
            "SddIA/tools/foo/src/main.rs".into(),
        ];
        let plan = compute_recycle_targets(repo, &paths, &inv);
        assert!(!plan.skipped);
        assert!(plan.targets.contains("trans-consumer"));
        assert!(plan.targets.contains("foo"));
        assert!(!plan.targets.contains("foo-bar"));
        assert!(!plan
            .targets
            .iter()
            .any(|name| sddia_runtime_parity::LIVE_ORGANS.contains(&name.as_str())));
        assert!(!targets_require_daemon_restart(&plan.targets));
        let mut with_daemon = plan.targets.clone();
        with_daemon.insert("event-watcher".into());
        assert!(targets_require_daemon_restart(&with_daemon));
    }

    /// T4 — Cargo.lock / Cargo.toml: fan-out a ELF release; inventario completo si falta testigo.
    #[test]
    fn aut281_t4_manifest_fanout_release_elf() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_bin(&repo.join("SddIA/tools/elf-a"), "elf-a", "");
        write_bin(&repo.join("SddIA/tools/elf-b"), "elf-b", "");
        write_bin(&repo.join("SddIA/tools/no-elf"), "no-elf", "");
        let release = repo.join("SddIA/target/release");
        fs::create_dir_all(&release).unwrap();
        for name in ["elf-a", "elf-b"] {
            let elf = release.join(name);
            fs::write(&elf, b"elf").unwrap();
            let witness = PathBuf::from(format!("{}.sha256", elf.display()));
            fs::write(witness, "source_sha256: sha256:aa\nelf_sha256: sha256:bb\n").unwrap();
        }
        let inv = capsule_seal::inventory_sealable_capsules(repo);
        assert!(inv.iter().any(|entry| entry.name == "elf-a"));
        assert!(inv.iter().any(|entry| entry.name == "no-elf"));
        let lock_paths = vec!["SddIA/Cargo.lock".into()];
        let plan = compute_recycle_targets(repo, &lock_paths, &inv);
        assert!(plan.targets.contains("elf-a"));
        assert!(plan.targets.contains("elf-b"));
        assert!(!plan.targets.contains("no-elf"));
        let toml_paths = vec!["SddIA/Cargo.toml".into()];
        let plan_toml = compute_recycle_targets(repo, &toml_paths, &inv);
        assert_eq!(plan.targets, plan_toml.targets);
        let witness_a = PathBuf::from(format!("{}.sha256", release.join("elf-a").display()));
        fs::remove_file(witness_a).unwrap();
        let plan_gap = compute_recycle_targets(repo, &lock_paths, &inv);
        assert!(plan_gap.targets.contains("elf-a"));
        assert!(plan_gap.targets.contains("elf-b"));
        assert!(plan_gap.targets.contains("no-elf"));
    }
}
