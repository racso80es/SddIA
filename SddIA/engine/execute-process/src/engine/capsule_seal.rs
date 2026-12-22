//! Sellado operativo de anclas de cápsula (genoma `source_sha256` + testigo ELF).

use super::capsule_digest;
use super::capsule_paths::{
    compute_capsule_source_digest, discover_binary_crates, load_compiled_capsule_roots,
    locate_capsule_crate_dir, resolve_capsule_genome, write_capsule_witness,
};
use super::capsules::invoke_git_manager;
use super::git_porcelain;
use crate::envelope::OrchestratorEnvelope;
use crate::forges::common::patch_genome_source_sha256;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct CapsuleInventoryEntry {
    pub name: String,
    pub genome_path: Option<PathBuf>,
    pub crate_dir: Option<PathBuf>,
}

fn indexed_genome_names(repo: &Path) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for class in ["tools", "skills", "daemons"] {
        let dir = repo.join("SddIA").join(class);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for ent in entries.flatten() {
            let p = ent.path();
            if !p.is_file() {
                continue;
            }
            if p.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if stem == "index" {
                continue;
            }
            names.push(stem.to_string());
        }
    }
    for name in sddia_runtime_parity::LIVE_ORGANS {
        names.push((*name).to_string());
    }
    names.sort();
    names.dedup();
    names
}

/// Inventario sellable: `.md` indexados ∪ `LIVE_ORGANS` ∪ bins descubiertos por slug ELF (`[[bin]] name`).
/// Ante colisión, conserva el `crate_dir` real del scan.
pub fn inventory_sealable_capsules(repo: &Path) -> Vec<CapsuleInventoryEntry> {
    let mut by_name: BTreeMap<String, CapsuleInventoryEntry> = BTreeMap::new();
    for (name, crate_dir) in discover_binary_crates(repo) {
        by_name.insert(
            name.clone(),
            CapsuleInventoryEntry {
                genome_path: resolve_capsule_genome(repo, &name),
                crate_dir: Some(crate_dir),
                name,
            },
        );
    }
    for name in indexed_genome_names(repo) {
        match by_name.get_mut(&name) {
            Some(entry) => {
                if entry.genome_path.is_none() {
                    entry.genome_path = resolve_capsule_genome(repo, &name);
                }
                if entry.crate_dir.is_none() {
                    entry.crate_dir = locate_capsule_crate_dir(repo, &name);
                }
            }
            None => {
                by_name.insert(
                    name.clone(),
                    CapsuleInventoryEntry {
                        genome_path: resolve_capsule_genome(repo, &name),
                        crate_dir: locate_capsule_crate_dir(repo, &name),
                        name,
                    },
                );
            }
        }
    }
    by_name
        .into_values()
        .filter(|entry| entry.crate_dir.is_some())
        .collect()
}

pub fn inventory_indexed_capsules(repo: &Path) -> Vec<CapsuleInventoryEntry> {
    inventory_sealable_capsules(repo)
}

fn resolve_elf(repo: &Path, name: &str, profile: &str) -> Option<PathBuf> {
    let roots = load_compiled_capsule_roots(repo).ok()?;
    let elf = roots.native_root.join(profile).join(name);
    if elf.is_file() {
        Some(elf)
    } else {
        None
    }
}

fn bool_input(v: &Value, key: &str, default: bool) -> bool {
    v.get(key).and_then(|x| x.as_bool()).unwrap_or(default)
}

/// Default fail-closed: omitir `write_genome` no muta genoma (opt-in explícito).
const RUN_BATCH_WRITE_GENOME_DEFAULT: bool = false;

fn str_input(v: &Value, key: &str, default: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(default)
        .to_string()
}

pub fn seal_one(
    repo: &Path,
    name: &str,
    profile: &str,
    dry_run: bool,
    write_genome: bool,
    write_witness: bool,
) -> Result<Value, String> {
    let digest = compute_capsule_source_digest(repo, name)?;
    let genome = resolve_capsule_genome(repo, name);
    let elf = resolve_elf(repo, name, profile)
        .ok_or_else(|| format!("ELF ausente: {name} (profile={profile})"))?;

    let mut out = json!({
        "name": name,
        "profile": profile,
        "source_sha256": digest,
        "elf_path": elf.strip_prefix(repo).unwrap_or(&elf).to_string_lossy().replace('\\', "/"),
        "dry_run": dry_run,
    });
    if let Some(g) = &genome {
        out["genome_path"] = json!(g
            .strip_prefix(repo)
            .unwrap_or(g)
            .to_string_lossy()
            .replace('\\', "/"));
    }

    if dry_run {
        out["status"] = json!("dry-run");
        return Ok(out);
    }

    if write_genome {
        let genome = genome.ok_or_else(|| format!("genome ausente para '{name}'"))?;
        patch_genome_source_sha256(&genome, &digest)?;
        out["genome_patched"] = json!(true);
    }
    if write_witness {
        write_capsule_witness(&elf, &digest)?;
        out["witness_written"] = json!(true);
    }
    out["status"] = json!("sealed");
    Ok(out)
}

/// Mapea paths del diff activo a nombres de cápsula indexada.
pub fn paths_to_capsule_names(_repo: &Path, paths: &[String]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for raw in paths {
        let p = raw.replace('\\', "/");
        for class in ["tools", "skills", "daemons"] {
            let prefix = format!("SddIA/{class}/");
            if let Some(rest) = p.strip_prefix(&prefix) {
                let head = rest.split('/').next().unwrap_or("");
                if head.is_empty() {
                    continue;
                }
                if let Some(stem) = head.strip_suffix(".md") {
                    names.insert(stem.to_string());
                } else {
                    names.insert(head.to_string());
                }
            }
        }
        if p.starts_with("SddIA/engine/execute-process/") {
            names.insert("execute-process".into());
        }
    }
    names
}

fn crate_dir_repo_rel(repo: &Path, crate_dir: &Path) -> String {
    let canon_repo = fs::canonicalize(repo).unwrap_or_else(|_| repo.to_path_buf());
    let canon_crate = fs::canonicalize(crate_dir).unwrap_or_else(|_| crate_dir.to_path_buf());
    canon_crate
        .strip_prefix(&canon_repo)
        .unwrap_or(&canon_crate)
        .to_string_lossy()
        .replace('\\', "/")
}

pub(crate) fn path_intersects_crate_dir(repo: &Path, path: &str, crate_dir: &Path) -> bool {
    let rel = crate_dir_repo_rel(repo, crate_dir);
    if rel.is_empty() {
        return false;
    }
    let p = path.replace('\\', "/");
    p == rel || p.starts_with(&format!("{rel}/"))
}

/// Expande targets de sellado con órganos cuyo cierre path forward intersecta paths tocados (AC-2).
pub(crate) fn expand_seal_targets_with_inverse_path_deps(
    repo: &Path,
    paths: &[String],
    derived: &mut BTreeSet<String>,
    inventory: &[CapsuleInventoryEntry],
) {
    if paths.is_empty() {
        return;
    }
    for entry in inventory {
        if derived.contains(&entry.name) {
            continue;
        }
        let Some(crate_dir) = entry.crate_dir.as_ref() else {
            continue;
        };
        let Ok(dep_dirs) = capsule_digest::collect_path_dep_dirs(crate_dir) else {
            continue;
        };
        let intersects = dep_dirs.iter().any(|dep| {
            paths
                .iter()
                .any(|p| path_intersects_crate_dir(repo, p, dep))
        });
        if intersects {
            derived.insert(entry.name.clone());
        }
    }
}

fn active_diff_paths(repo: &Path, base_branch: &str) -> Result<Vec<String>, String> {
    let origin_ref = format!("origin/{base_branch}");
    let ref_spec = if std::process::Command::new("git")
        .args(["rev-parse", "--verify", "--quiet", &origin_ref])
        .current_dir(repo)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        format!("{origin_ref}...HEAD")
    } else {
        format!("{base_branch}...HEAD")
    };
    let diff = invoke_git_manager(repo, "diff_name_only", &json!({"ref_spec": ref_spec}))?;
    let mut paths: Vec<String> = diff
        .get("files")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if let Ok(status) = invoke_git_manager(repo, "status", &json!({})) {
        let stdout = status
            .get("gitStdout")
            .or_else(|| status.get("stdout"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        for line in stdout.lines() {
            if let Some(path) = git_porcelain::porcelain_path_from_line(line) {
                paths.push(path);
            }
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

fn resolve_seal_targets(
    repo: &Path,
    inputs: &Value,
    only: &Option<Vec<String>>,
    inventory: &[CapsuleInventoryEntry],
) -> Result<Vec<String>, String> {
    if let Some(names) = only {
        return Ok(names.clone());
    }
    let base = str_input(inputs, "base_branch", "main");
    let paths = active_diff_paths(repo, &base)?;
    let mut derived = paths_to_capsule_names(repo, &paths);
    expand_seal_targets_with_inverse_path_deps(repo, &paths, &mut derived, inventory);
    if derived.is_empty() {
        return Ok(Vec::new());
    }
    Ok(inventory
        .iter()
        .filter(|e| derived.contains(&e.name))
        .map(|e| e.name.clone())
        .collect())
}

pub fn run_batch(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let profile = str_input(inputs, "profile", "release");
    let dry_run = bool_input(inputs, "dry_run", false);
    let write_genome = bool_input(inputs, "write_genome", RUN_BATCH_WRITE_GENOME_DEFAULT);
    let write_witness = bool_input(inputs, "write_witness", true);
    let only: Option<Vec<String>> = inputs.get("names").and_then(|v| {
        v.as_array().map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
    });
    let only_nonempty = only.as_ref().filter(|names| !names.is_empty()).cloned();

    let inventory = inventory_indexed_capsules(repo);
    let targets = resolve_seal_targets(repo, inputs, &only_nonempty, &inventory)?;
    let mut sealed = Vec::new();
    let mut errors = Vec::new();

    for entry in &inventory {
        if !targets.contains(&entry.name) {
            continue;
        }
        match seal_one(
            repo,
            &entry.name,
            &profile,
            dry_run,
            write_genome,
            write_witness,
        ) {
            Ok(row) => sealed.push(row),
            Err(e) => errors.push(json!({"name": entry.name, "error": e})),
        }
    }

    Ok(json!({
        "profile": profile,
        "dry_run": dry_run,
        "sealed": sealed,
        "errors": errors,
        "count_ok": sealed.len(),
        "count_err": errors.len(),
    }))
}

pub fn run_entity_anchor(repo: &Path, inputs: &Value) -> Result<OrchestratorEnvelope, String> {
    let class = inputs
        .get("entity_class")
        .and_then(|v| v.as_str())
        .ok_or("entity_class requerido para seal-anchor")?;
    if !matches!(class, "tool" | "skill" | "daemon") {
        return Err(format!("seal-anchor no aplica a entity_class={class}"));
    }
    let name = inputs
        .get("entity_name")
        .and_then(|v| v.as_str())
        .ok_or("entity_name requerido")?;
    let seed = inputs.get("semantic_seed").cloned().unwrap_or(json!({}));
    let profile = seed
        .get("profile")
        .and_then(|v| v.as_str())
        .unwrap_or("release");
    let dry_run = seed
        .get("dry_run")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let write_genome = seed
        .get("write_genome")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let write_witness = seed
        .get("write_witness")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    let row = seal_one(repo, name, profile, dry_run, write_genome, write_witness)?;

    Ok(OrchestratorEnvelope {
        success: true,
        status_code: 0,
        data: Some(json!({
            "process_name": "entity-manager",
            "lifecycle_operation": "seal-anchor",
            "entity_class": class,
            "entity_name": name,
            "seal": row,
        })),
        error: None,
        execution_report: None,
        exit_code: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use std::path::Path;

    fn write_lib(dir: &Path, pkg: &str) {
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        )
        .unwrap();
        fs::write(dir.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
    }

    fn write_bin(dir: &Path, pkg: &str, dep_body: &str) {
        write_bin_with_elf(dir, pkg, None, dep_body);
    }

    fn write_bin_with_elf(dir: &Path, pkg: &str, bin_name: Option<&str>, dep_body: &str) {
        fs::create_dir_all(dir.join("src")).unwrap();
        let mut manifest =
            format!("[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
        if let Some(bin) = bin_name.filter(|s| !s.is_empty() && *s != pkg) {
            manifest.push_str("\n[[bin]]\n");
            manifest.push_str(&format!("name = \"{bin}\"\npath = \"src/main.rs\"\n"));
        }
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

    #[test]
    fn ac4_paths_to_capsule_names_maps_crate_dirs() {
        let repo = crate::core::repo::find_repo_root().unwrap();
        let paths = vec![
            "SddIA/tools/linear-tracker-adapter/src/main.rs".into(),
            "SddIA/engine/execute-process/src/lib.rs".into(),
        ];
        let names = paths_to_capsule_names(&repo, &paths);
        assert!(names.contains("linear-tracker-adapter"));
        assert!(names.contains("execute-process"));
        assert_eq!(names.len(), 2);
    }

    #[test]
    fn ac4_explicit_names_filter_preserves_escape_hatch() {
        let repo = crate::core::repo::find_repo_root().unwrap();
        let inventory = inventory_indexed_capsules(&repo);
        let only = Some(vec!["linear-tracker-adapter".into()]);
        let targets = resolve_seal_targets(&repo, &json!({}), &only, &inventory).expect("targets");
        assert_eq!(targets, vec!["linear-tracker-adapter"]);
    }

    /// T3 — sin names: cambio en execute-process incluye sddia-qa (dependiente path inverso).
    #[test]
    fn aut186_inverse_path_deps_expand_sddia_qa_when_execute_process_changes() {
        let repo = crate::core::repo::find_repo_root().unwrap();
        let inventory = inventory_indexed_capsules(&repo);
        assert!(
            inventory.iter().any(|e| e.name == "sddia-qa"),
            "inventario debe incluir sddia-qa"
        );
        let paths = vec!["SddIA/engine/execute-process/src/lib.rs".into()];
        let mut derived = paths_to_capsule_names(&repo, &paths);
        assert!(derived.contains("execute-process"));
        expand_seal_targets_with_inverse_path_deps(&repo, &paths, &mut derived, &inventory);
        assert!(
            derived.contains("sddia-qa"),
            "esperado sddia-qa en targets; got {derived:?}"
        );
        assert!(derived.contains("execute-process"));
    }

    /// T4 — names explícitos: no fuerza expansión a sddia-qa (D4).
    #[test]
    fn aut186_explicit_names_skip_inverse_path_expansion() {
        let repo = crate::core::repo::find_repo_root().unwrap();
        let inventory = inventory_indexed_capsules(&repo);
        let only = Some(vec!["execute-process".into()]);
        let targets = resolve_seal_targets(&repo, &json!({}), &only, &inventory).expect("targets");
        assert_eq!(targets, vec!["execute-process"]);
        assert!(!targets.iter().any(|t| t == "sddia-qa"));
    }

    /// T5 — no-regresión mapeo directo + escape hatch.
    #[test]
    fn aut186_no_regression_paths_map_and_escape_hatch() {
        ac4_paths_to_capsule_names_maps_crate_dirs();
        ac4_explicit_names_filter_preserves_escape_hatch();
    }

    #[test]
    fn run_batch_write_genome_default_is_false() {
        assert!(!RUN_BATCH_WRITE_GENOME_DEFAULT);
        let omitted = json!({});
        assert!(!bool_input(
            &omitted,
            "write_genome",
            RUN_BATCH_WRITE_GENOME_DEFAULT
        ));
    }

    #[test]
    fn run_batch_write_genome_opt_in_explicit_true() {
        let explicit = json!({ "write_genome": true });
        assert!(bool_input(
            &explicit,
            "write_genome",
            RUN_BATCH_WRITE_GENOME_DEFAULT
        ));
    }

    /// T1 — binario sin `.md` y `dir != [package] name`.
    #[test]
    fn aut281_t1_inventory_discovers_orphan_and_renamed_package() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_bin(&repo.join("SddIA/tools/orphan-bin"), "orphan-bin", "");
        write_bin_with_elf(
            &repo.join("SddIA/tools/sw-cycle-persist"),
            "sw-cycle-persist-capsule",
            Some("sw-cycle-persist"),
            "",
        );
        let inv = inventory_sealable_capsules(repo);
        let orphan = inv.iter().find(|e| e.name == "orphan-bin").expect("orphan");
        assert!(orphan.genome_path.is_none());
        assert!(orphan.crate_dir.as_ref().unwrap().ends_with("orphan-bin"));
        let renamed = inv
            .iter()
            .find(|e| e.name == "sw-cycle-persist")
            .expect("renamed bin slug");
        assert!(!inv.iter().any(|e| e.name == "sw-cycle-persist-capsule"));
        let dir = renamed.crate_dir.as_ref().unwrap();
        assert!(dir.ends_with("sw-cycle-persist"));
        assert!(!dir.ends_with("sw-cycle-persist-capsule"));
        let digest = crate::engine::capsule_paths::compute_capsule_source_digest(
            repo,
            "sw-cycle-persist",
        )
        .expect("digest");
        assert!(digest.starts_with("sha256:"));
        let orphan_digest =
            crate::engine::capsule_paths::compute_capsule_source_digest(repo, "orphan-bin")
                .expect("orphan digest");
        assert!(orphan_digest.starts_with("sha256:"));
    }

    /// T2 — expansión inversa añade consumidores no-LIVE de sddia-io y telemetry-rollup.
    #[test]
    fn aut281_t2_inverse_deps_add_non_live_consumers() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        write_lib(&repo.join("SddIA/sddia-io"), "sddia-io");
        write_lib(
            &repo.join("SddIA/engine/sddia-telemetry-rollup"),
            "sddia-telemetry-rollup",
        );
        let io_consumer = repo.join("SddIA/tools/io-leaf-consumer");
        write_bin(
            &io_consumer,
            "io-leaf-consumer",
            "sddia-io = { path = \"../../sddia-io\" }\n",
        );
        let roll_consumer = repo.join("SddIA/tools/rollup-leaf-consumer");
        write_bin(
            &roll_consumer,
            "rollup-leaf-consumer",
            "sddia-telemetry-rollup = { path = \"../../engine/sddia-telemetry-rollup\" }\n",
        );
        let inv = vec![
            CapsuleInventoryEntry {
                name: "io-leaf-consumer".into(),
                genome_path: None,
                crate_dir: Some(io_consumer),
            },
            CapsuleInventoryEntry {
                name: "rollup-leaf-consumer".into(),
                genome_path: None,
                crate_dir: Some(roll_consumer),
            },
        ];
        let paths = vec![
            "SddIA/sddia-io/src/lib.rs".into(),
            "SddIA/engine/sddia-telemetry-rollup/src/lib.rs".into(),
        ];
        let mut derived = BTreeSet::new();
        expand_seal_targets_with_inverse_path_deps(repo, &paths, &mut derived, &inv);
        assert!(derived.contains("io-leaf-consumer"));
        assert!(derived.contains("rollup-leaf-consumer"));
        assert!(!sddia_runtime_parity::LIVE_ORGANS.contains(&"io-leaf-consumer"));
        assert!(!sddia_runtime_parity::LIVE_ORGANS.contains(&"rollup-leaf-consumer"));
    }
}

pub fn run_cli(repo: &Path, inputs: &Value) -> i32 {
    match run_batch(repo, inputs) {
        Ok(data) => {
            println!(
                "{}",
                serde_json::to_string(&data).unwrap_or_else(|_| "{}".into())
            );
            let errs = data.get("count_err").and_then(|v| v.as_u64()).unwrap_or(0);
            if errs > 0 {
                1
            } else {
                0
            }
        }
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            1
        }
    }
}
