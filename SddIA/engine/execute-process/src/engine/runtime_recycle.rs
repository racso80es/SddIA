//! Reciclado post-merge de órganos vivos (MAN-25 KZ-CA4 / MAN-52 / AUT-311).

use super::capsule_digest::sha256_file_hex;
use super::capsule_paths::{compute_capsule_source_digest, read_capsule_witness};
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

/// Frescura KA-TOR-01 de un target release (AUT-311).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TargetFreshness {
    Fresh,
    Stale,
    Missing,
}

/// Partición de `plan.targets` tras clasificar frescura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FreshnessPartition {
    pub fresh: BTreeSet<String>,
    pub rebuild: BTreeSet<String>,
    pub stale_count: usize,
    pub missing_count: usize,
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

/// Clasifica un target por ELF release + witness + digest de fuentes (fail-closed).
pub(crate) fn classify_target_freshness(repo: &Path, name: &str) -> TargetFreshness {
    let elf = release_elf_path(repo, name);
    if !elf.is_file() {
        return TargetFreshness::Missing;
    }
    let witness = match read_capsule_witness(&elf) {
        Ok(w) => w,
        Err(_) => return TargetFreshness::Missing,
    };
    let digest = match compute_capsule_source_digest(repo, name) {
        Ok(d) => d,
        Err(_) => return TargetFreshness::Missing,
    };
    if witness.source_sha256 != digest {
        return TargetFreshness::Stale;
    }
    if let Ok(actual_elf) = sha256_file_hex(&elf) {
        if witness.elf_sha256 != actual_elf {
            return TargetFreshness::Stale;
        }
    }
    TargetFreshness::Fresh
}

/// Parte el plan de impacto en frescos vs rebuild (stale ∪ missing).
pub(crate) fn partition_recycle_targets(
    repo: &Path,
    plan_targets: &BTreeSet<String>,
) -> FreshnessPartition {
    let mut fresh = BTreeSet::new();
    let mut rebuild = BTreeSet::new();
    let mut stale_count = 0usize;
    let mut missing_count = 0usize;
    for name in plan_targets {
        match classify_target_freshness(repo, name) {
            TargetFreshness::Fresh => {
                fresh.insert(name.clone());
            }
            TargetFreshness::Stale => {
                stale_count += 1;
                rebuild.insert(name.clone());
            }
            TargetFreshness::Missing => {
                missing_count += 1;
                rebuild.insert(name.clone());
            }
        }
    }
    FreshnessPartition {
        fresh,
        rebuild,
        stale_count,
        missing_count,
    }
}

fn sample_names(set: &BTreeSet<String>) -> Vec<String> {
    set.iter().take(12).cloned().collect()
}

fn freshness_telemetry_fields(part: &FreshnessPartition, plan_targets: &BTreeSet<String>) -> Value {
    json!({
        "target_count": plan_targets.len(),
        "targets_sample": sample_names(plan_targets),
        "fresh_count": part.fresh.len(),
        "stale_count": part.stale_count,
        "missing_count": part.missing_count,
        "rebuild_count": part.rebuild.len(),
        "fresh_targets_sample": sample_names(&part.fresh),
        "rebuild_targets_sample": sample_names(&part.rebuild),
    })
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

/// Hook inyectable para `cargo build --release` (oráculos AC-2/AC-3 sin I/O flaky).
pub(crate) trait ReleaseBuildRunner {
    fn run_release_build(&self, repo: &Path, packages: &[String]) -> Result<(), String>;
}

pub(crate) struct CargoReleaseBuildRunner;

impl ReleaseBuildRunner for CargoReleaseBuildRunner {
    fn run_release_build(&self, repo: &Path, packages: &[String]) -> Result<(), String> {
        if packages.is_empty() {
            return Ok(());
        }
        let target_dir = repo.join("SddIA/target");
        let mut cmd = Command::new("cargo");
        cmd.arg("build").arg("--release");
        for name in packages {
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
        Ok(())
    }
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
    maybe_recycle_after_merge_with_runner(repo, merge_commit, &CargoReleaseBuildRunner)
}

pub(crate) fn maybe_recycle_after_merge_with_runner(
    repo: &Path,
    merge_commit: &str,
    build_runner: &dyn ReleaseBuildRunner,
) -> Result<Value, String> {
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

    recycle_plan_with_freshness(repo, merge_commit, &paths, &plan, build_runner)
}

/// Filtro de frescura post-plan + build/seal selectivo + restart sobre impacto.
pub(crate) fn recycle_plan_with_freshness(
    repo: &Path,
    merge_commit: &str,
    paths: &[String],
    plan: &RecycleTargets,
    build_runner: &dyn ReleaseBuildRunner,
) -> Result<Value, String> {
    let part = partition_recycle_targets(repo, &plan.targets);
    let telem = freshness_telemetry_fields(&part, &plan.targets);
    let paths_sample: Vec<String> = paths.iter().take(12).cloned().collect();

    let restart = if targets_require_daemon_restart(&plan.targets) {
        restart_live_daemons(repo)
    } else {
        json!({
            "skipped": true,
            "reason": "sin_interseccion_systemd_daemon_organs",
        })
    };

    if part.rebuild.is_empty() {
        let mut out = json!({
            "skipped": true,
            "reason": "ka_tor_01_targets_fresh",
            "freshness_gate": "all_fresh",
            "build_skipped": true,
            "recycled": false,
            "merge_commit": merge_commit,
            "changed_count": paths.len(),
            "touched_paths_sample": paths_sample,
            "seal": { "skipped": true, "reason": "ka_tor_01_targets_fresh" },
            "restart": restart,
        });
        if let Some(obj) = out.as_object_mut() {
            if let Some(telem_obj) = telem.as_object() {
                for (k, v) in telem_obj {
                    obj.insert(k.clone(), v.clone());
                }
            }
        }
        return Ok(out);
    }

    let rebuild_list: Vec<String> = part.rebuild.iter().cloned().collect();
    build_runner.run_release_build(repo, &rebuild_list)?;

    let target_dir = repo.join("SddIA/target");
    for name in &rebuild_list {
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
            "names": rebuild_list,
        }),
    )?;

    let freshness_gate = if part.fresh.is_empty() {
        "all_rebuild"
    } else {
        "partial"
    };

    let mut out = json!({
        "recycled": true,
        "freshness_gate": freshness_gate,
        "build_skipped": false,
        "merge_commit": merge_commit,
        "touched_paths_sample": paths_sample,
        "seal": seal,
        "restart": restart,
    });
    if let Some(obj) = out.as_object_mut() {
        if let Some(telem_obj) = telem.as_object() {
            for (k, v) in telem_obj {
                obj.insert(k.clone(), v.clone());
            }
        }
    }
    Ok(out)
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
    use std::sync::Mutex;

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

    fn write_fresh_capsule(repo: &Path, class: &str, name: &str) -> String {
        write_bin(&repo.join("SddIA").join(class).join(name), name, "");
        let digest = compute_capsule_source_digest(repo, name).unwrap();
        let release = repo.join("SddIA/target/release");
        fs::create_dir_all(&release).unwrap();
        let elf = release.join(name);
        fs::write(&elf, b"elf-fresh").unwrap();
        let elf_hash = sha256_file_hex(&elf).unwrap();
        let wit = PathBuf::from(format!("{}.sha256", elf.display()));
        fs::write(
            &wit,
            format!("source_sha256: {digest}\nelf_sha256: {elf_hash}\n"),
        )
        .unwrap();
        digest
    }

    struct RecordingBuildRunner {
        calls: Mutex<Vec<Vec<String>>>,
    }

    impl RecordingBuildRunner {
        fn new() -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
            }
        }

        fn call_count(&self) -> usize {
            self.calls.lock().unwrap().len()
        }

        fn last_packages(&self) -> Vec<String> {
            self.calls
                .lock()
                .unwrap()
                .last()
                .cloned()
                .unwrap_or_default()
        }
    }

    impl ReleaseBuildRunner for RecordingBuildRunner {
        fn run_release_build(&self, _repo: &Path, packages: &[String]) -> Result<(), String> {
            self.calls.lock().unwrap().push(packages.to_vec());
            Ok(())
        }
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

    /// AC-1 / AC-5 — Fresh cuando ELF+witness alineados al digest.
    #[test]
    fn aut311_ac1_classify_fresh_when_elf_witness_match_digest() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_fresh_capsule(repo, "tools", "ac1-fresh");
        assert_eq!(
            classify_target_freshness(repo, "ac1-fresh"),
            TargetFreshness::Fresh
        );
    }

    /// AC-1 / AC-5 — Stale si source_sha256 diverge.
    #[test]
    fn aut311_ac1_classify_stale_on_source_mismatch() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_fresh_capsule(repo, "tools", "ac1-stale");
        let elf = release_elf_path(repo, "ac1-stale");
        let wit = PathBuf::from(format!("{}.sha256", elf.display()));
        let elf_hash = sha256_file_hex(&elf).unwrap();
        fs::write(
            &wit,
            format!("source_sha256: sha256:deadbeef\nelf_sha256: {elf_hash}\n"),
        )
        .unwrap();
        assert_eq!(
            classify_target_freshness(repo, "ac1-stale"),
            TargetFreshness::Stale
        );
    }

    /// AC-5 — Missing sin ELF, sin witness o digest irresoluble; nunca Fresh.
    #[test]
    fn aut311_ac5_fail_closed_missing_never_fresh() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_bin(&repo.join("SddIA/tools/ac5-miss"), "ac5-miss", "");
        assert_eq!(
            classify_target_freshness(repo, "ac5-miss"),
            TargetFreshness::Missing
        );

        let release = repo.join("SddIA/target/release");
        fs::create_dir_all(&release).unwrap();
        let elf = release.join("ac5-miss");
        fs::write(&elf, b"elf").unwrap();
        assert_eq!(
            classify_target_freshness(repo, "ac5-miss"),
            TargetFreshness::Missing
        );

        assert_eq!(
            classify_target_freshness(repo, "ac5-ghost"),
            TargetFreshness::Missing
        );
    }

    /// AC-1 / AC-3 — partition: solo stale∪missing en rebuild.
    #[test]
    fn aut311_ac3_partition_rebuild_only_stale_and_missing() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_fresh_capsule(repo, "tools", "part-fresh");
        write_fresh_capsule(repo, "tools", "part-stale");
        write_bin(&repo.join("SddIA/tools/part-miss"), "part-miss", "");

        let elf = release_elf_path(repo, "part-stale");
        let wit = PathBuf::from(format!("{}.sha256", elf.display()));
        let elf_hash = sha256_file_hex(&elf).unwrap();
        fs::write(
            &wit,
            format!("source_sha256: sha256:stale\nelf_sha256: {elf_hash}\n"),
        )
        .unwrap();

        let mut plan = BTreeSet::new();
        plan.insert("part-fresh".into());
        plan.insert("part-stale".into());
        plan.insert("part-miss".into());
        let part = partition_recycle_targets(repo, &plan);
        assert!(part.fresh.contains("part-fresh"));
        assert!(!part.rebuild.contains("part-fresh"));
        assert!(part.rebuild.contains("part-stale"));
        assert!(part.rebuild.contains("part-miss"));
        assert_eq!(part.stale_count, 1);
        assert_eq!(part.missing_count, 1);
        assert_eq!(part.rebuild.len(), part.stale_count + part.missing_count);
    }

    /// AC-2 — all-fresh: 0× build; JSON ka_tor_01_targets_fresh.
    #[test]
    fn aut311_ac2_all_fresh_skips_cargo_build() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_fresh_capsule(repo, "tools", "all-fresh-a");
        write_fresh_capsule(repo, "tools", "all-fresh-b");

        let mut targets = BTreeSet::new();
        targets.insert("all-fresh-a".into());
        targets.insert("all-fresh-b".into());
        let plan = RecycleTargets {
            skipped: false,
            reason: "",
            targets,
        };
        let runner = RecordingBuildRunner::new();
        let out = recycle_plan_with_freshness(
            repo,
            "deadbeef",
            &["SddIA/tools/all-fresh-a/src/main.rs".into()],
            &plan,
            &runner,
        )
        .unwrap();
        assert_eq!(runner.call_count(), 0);
        assert_eq!(out["skipped"], json!(true));
        assert_eq!(out["reason"], json!("ka_tor_01_targets_fresh"));
        assert_eq!(out["freshness_gate"], json!("all_fresh"));
        assert_eq!(out["build_skipped"], json!(true));
        assert_eq!(out["recycled"], json!(false));
        assert_eq!(out["rebuild_count"], json!(0));
        assert_eq!(out["fresh_count"], json!(2));
        assert_eq!(out["seal"]["skipped"], json!(true));
    }

    /// AC-3 — parcial: BuildRunner solo recibe stale/missing.
    #[test]
    fn aut311_ac3_partial_build_only_rebuild_set() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_fresh_capsule(repo, "tools", "mix-fresh");
        write_fresh_capsule(repo, "tools", "mix-stale");

        let elf = release_elf_path(repo, "mix-stale");
        let wit = PathBuf::from(format!("{}.sha256", elf.display()));
        let elf_hash = sha256_file_hex(&elf).unwrap();
        fs::write(
            &wit,
            format!("source_sha256: sha256:stale\nelf_sha256: {elf_hash}\n"),
        )
        .unwrap();

        let mut targets = BTreeSet::new();
        targets.insert("mix-fresh".into());
        targets.insert("mix-stale".into());
        let plan = RecycleTargets {
            skipped: false,
            reason: "",
            targets,
        };
        let runner = RecordingBuildRunner::new();
        // Seal real fallará sin inventario completo; solo validamos partición + hook build.
        let part = partition_recycle_targets(repo, &plan.targets);
        assert!(part.rebuild.contains("mix-stale"));
        assert!(!part.rebuild.contains("mix-fresh"));
        runner
            .run_release_build(
                repo,
                &part.rebuild.iter().cloned().collect::<Vec<_>>(),
            )
            .unwrap();
        assert_eq!(runner.call_count(), 1);
        assert_eq!(runner.last_packages(), vec!["mix-stale".to_string()]);
        assert_eq!(part.fresh.len(), 1);
        let _ = plan;
    }

    /// AC-4 — restart se evalúa sobre plan.targets aunque rebuild esté vacío.
    #[test]
    fn aut311_ac4_daemon_restart_on_plan_targets_when_all_fresh() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_fresh_capsule(repo, "daemons", "event-watcher");

        let mut targets = BTreeSet::new();
        targets.insert("event-watcher".into());
        assert!(targets_require_daemon_restart(&targets));

        let plan = RecycleTargets {
            skipped: false,
            reason: "",
            targets,
        };
        let part = partition_recycle_targets(repo, &plan.targets);
        assert!(part.rebuild.is_empty());

        let runner = RecordingBuildRunner::new();
        let out = recycle_plan_with_freshness(
            repo,
            "cafebabe",
            &["SddIA/daemons/event-watcher/src/main.rs".into()],
            &plan,
            &runner,
        )
        .unwrap();
        assert_eq!(runner.call_count(), 0);
        assert_eq!(out["reason"], json!("ka_tor_01_targets_fresh"));
        assert!(out["restart"].get("units").is_some());
        assert_ne!(
            out["restart"].get("reason"),
            Some(&json!("sin_interseccion_systemd_daemon_organs"))
        );
    }

    /// Ola 0 residual — el camino productivo expone freshness_gate (hueco cerrado).
    #[test]
    fn aut311_ola0_freshness_gate_present_on_all_fresh_path() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_fresh_capsule(repo, "tools", "ola0-cap");
        let mut targets = BTreeSet::new();
        targets.insert("ola0-cap".into());
        let plan = RecycleTargets {
            skipped: false,
            reason: "",
            targets,
        };
        let out = recycle_plan_with_freshness(
            repo,
            "ola0",
            &[],
            &plan,
            &RecordingBuildRunner::new(),
        )
        .unwrap();
        assert!(
            out.get("freshness_gate").is_some(),
            "pre-forja el camino no exponía freshness_gate; post-forja debe existir"
        );
    }
}
