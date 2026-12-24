//! Resolución SSOT de artefactos compilados (`compiled_capsules` en cumulo.paths.json).

use super::capsule_digest::sha256_file_hex;
use crate::core::paths::load_paths_config;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Raíces de scan de cápsulas binarias (paridad con KA-TOR-01).
pub const SCAN_ROOTS: &[&str] = &[
    "SddIA/engine",
    "SddIA/skills",
    "SddIA/tools",
    "SddIA/daemons",
    "SddIA/interfaces",
];

pub struct CompiledCapsuleRoots {
    pub native_root: PathBuf,
    pub wasm_root: PathBuf,
    pub profiles: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapsuleResolveError {
    NotFound,
    StaleHash { message: String },
}

pub struct CapsuleWitness {
    pub source_sha256: String,
    pub elf_sha256: String,
}

fn default_roots(repo: &Path) -> CompiledCapsuleRoots {
    CompiledCapsuleRoots {
        native_root: repo.join("SddIA/target"),
        wasm_root: repo.join("SddIA/target/wasm32-wasip1"),
        profiles: vec!["release".into(), "debug".into()],
    }
}

pub fn anchor_enabled() -> bool {
    std::env::var("SDDIA_CAPSULE_ANCHOR")
        .map(|v| {
            matches!(
                v.trim().to_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(false)
}

fn capsule_anchor_process_lock() -> &'static std::sync::Mutex<()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    &LOCK
}

/// Serializa `SDDIA_CAPSULE_ANCHOR` entre tests `--lib` y restaura el valor previo en `Drop`.
pub struct CapsuleAnchorEnvGuard {
    _lock: std::sync::MutexGuard<'static, ()>,
    prev: Option<String>,
}

impl CapsuleAnchorEnvGuard {
    fn acquire() -> Self {
        let lock = capsule_anchor_process_lock()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let prev = std::env::var("SDDIA_CAPSULE_ANCHOR").ok();
        Self { _lock: lock, prev }
    }

    pub fn set_on() -> Self {
        let guard = Self::acquire();
        std::env::set_var("SDDIA_CAPSULE_ANCHOR", "1");
        guard
    }

    pub fn clear() -> Self {
        let guard = Self::acquire();
        std::env::remove_var("SDDIA_CAPSULE_ANCHOR");
        guard
    }
}

impl Drop for CapsuleAnchorEnvGuard {
    fn drop(&mut self) {
        match self.prev.take() {
            Some(v) => std::env::set_var("SDDIA_CAPSULE_ANCHOR", v),
            None => std::env::remove_var("SDDIA_CAPSULE_ANCHOR"),
        }
    }
}

pub fn load_compiled_capsule_roots(repo: &Path) -> Result<CompiledCapsuleRoots, String> {
    let cfg = load_paths_config(repo)?;
    let Some(cc) = cfg.get("compiled_capsules") else {
        return Ok(default_roots(repo));
    };
    let mut roots = default_roots(repo);
    if let Some(native) = cc.get("native_root").and_then(|v| v.as_str()) {
        roots.native_root = repo.join(native.trim().trim_start_matches("./"));
    }
    if let Some(wasm) = cc.get("wasm_root").and_then(|v| v.as_str()) {
        roots.wasm_root = repo.join(wasm.trim().trim_start_matches("./"));
    }
    if let Some(profiles) = cc.get("profiles").and_then(|v| v.as_array()) {
        let parsed: Vec<String> = profiles
            .iter()
            .filter_map(|p| {
                p.as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .collect();
        if !parsed.is_empty() {
            roots.profiles = parsed;
        }
    }
    Ok(roots)
}

/// Primer ELF `native_root/{profile}/{name}` según `compiled_capsules.profiles`.
/// Sin inversión lab (`SDDIA_LAB_MOCK_OUTBOUND`); SSOT puro (AUT-214).
pub fn resolve_native_bin_by_profiles(repo: &Path, name: &str) -> Option<PathBuf> {
    let roots = load_compiled_capsule_roots(repo).ok()?;
    for profile in &roots.profiles {
        let p = roots.native_root.join(profile).join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Path canónico del primer profile (mensaje de ausencia), sin exigir existencia.
pub fn primary_native_bin_path(repo: &Path, name: &str) -> PathBuf {
    let roots = load_compiled_capsule_roots(repo).unwrap_or_else(|_| default_roots(repo));
    let profile = roots
        .profiles
        .first()
        .map(String::as_str)
        .unwrap_or("release");
    roots.native_root.join(profile).join(name)
}

fn resolve_capsule_native_legacy(repo: &Path, name: &str) -> Option<PathBuf> {
    let roots = load_compiled_capsule_roots(repo).ok()?;
    // Lab mock: preferir debug sobre release para no enganchar ELF release fosilizado
    // (p. ej. linear-tracker-adapter sin description / store) en `cargo test`.
    let lab = std::env::var("SDDIA_LAB_MOCK_OUTBOUND")
        .map(|v| {
            matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(false);
    if !lab {
        return resolve_native_bin_by_profiles(repo, name);
    }
    let mut ordered: Vec<&str> = Vec::new();
    for want in ["debug", "release"] {
        if roots.profiles.iter().any(|p| p == want) {
            ordered.push(want);
        }
    }
    for p in &roots.profiles {
        if !ordered.iter().any(|o| o == p) {
            ordered.push(p.as_str());
        }
    }
    for profile in ordered {
        let p = roots.native_root.join(profile).join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn read_package_name(cargo_toml: &Path) -> Option<String> {
    let text = fs::read_to_string(cargo_toml).ok()?;
    let mut in_package = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            if line != "[package]" {
                if in_package {
                    break;
                }
                continue;
            }
            in_package = true;
            continue;
        }
        if !in_package {
            continue;
        }
        if let Some(rest) = line.strip_prefix("name = ") {
            let raw = rest.trim().trim_matches('"');
            if !raw.is_empty() {
                return Some(raw.to_string());
            }
        }
    }
    None
}

/// Nombre ELF / slug canónico: `[[bin]] name` asociado a `src/main.rs` (o primer `[[bin]]`), fallback `[package] name` (AUT-324).
pub fn read_bin_name(cargo_toml: &Path) -> Option<String> {
    let text = fs::read_to_string(cargo_toml).ok()?;
    let flush_bin =
        |name: Option<String>, path: Option<String>, first: &mut Option<String>, main: &mut Option<String>| {
            let Some(name) = name.filter(|s| !s.is_empty()) else {
                return;
            };
            if first.is_none() {
                *first = Some(name.clone());
            }
            let path = path.unwrap_or_else(|| "src/main.rs".to_string());
            if path == "src/main.rs" && main.is_none() {
                *main = Some(name);
            }
        };
    let mut in_bin = false;
    let mut cur_name: Option<String> = None;
    let mut cur_path: Option<String> = None;
    let mut first_bin: Option<String> = None;
    let mut main_bin: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line == "[[bin]]" {
            if in_bin {
                flush_bin(cur_name.take(), cur_path.take(), &mut first_bin, &mut main_bin);
            }
            in_bin = true;
            continue;
        }
        if line.starts_with('[') {
            if in_bin {
                flush_bin(cur_name.take(), cur_path.take(), &mut first_bin, &mut main_bin);
                in_bin = false;
            }
            continue;
        }
        if !in_bin {
            continue;
        }
        if let Some(rest) = line.strip_prefix("name = ") {
            cur_name = Some(rest.trim().trim_matches('"').to_string());
        } else if let Some(rest) = line.strip_prefix("path = ") {
            cur_path = Some(rest.trim().trim_matches('"').to_string());
        }
    }
    if in_bin {
        flush_bin(cur_name.take(), cur_path.take(), &mut first_bin, &mut main_bin);
    }
    main_bin
        .or(first_bin)
        .or_else(|| read_package_name(cargo_toml))
}

/// Crates binarios bajo `SCAN_ROOTS`: clave `read_bin_name` (slug ELF), valor `crate_dir` real.
pub fn discover_binary_crates(repo: &Path) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    for root_rel in SCAN_ROOTS {
        let root = repo.join(root_rel);
        let Ok(rd) = fs::read_dir(&root) else {
            continue;
        };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|ent| ent.file_name());
        for entry in entries {
            let crate_dir = entry.path();
            if !crate_dir.is_dir() {
                continue;
            }
            if !crate_dir.join("src/main.rs").is_file() {
                continue;
            }
            let cargo = crate_dir.join("Cargo.toml");
            if !cargo.is_file() {
                continue;
            }
            let Some(bin_name) = read_bin_name(&cargo) else {
                continue;
            };
            out.entry(bin_name).or_insert(crate_dir);
        }
    }
    out
}

fn resolve_capsule_crate_dir(repo: &Path, name: &str) -> Option<PathBuf> {
    let discovered = discover_binary_crates(repo);
    if let Some(dir) = discovered.get(name) {
        return Some(dir.clone());
    }
    for dir in discovered.values() {
        let cargo = dir.join("Cargo.toml");
        if read_package_name(&cargo).as_deref() == Some(name)
            || read_bin_name(&cargo).as_deref() == Some(name)
        {
            return Some(dir.clone());
        }
    }
    for class in ["tools", "skills", "daemons"] {
        let p = repo.join("SddIA").join(class).join(name);
        if p.join("Cargo.toml").is_file() {
            return Some(p);
        }
    }
    if name == "execute-process" {
        let p = repo.join("SddIA/engine/execute-process");
        if p.join("Cargo.toml").is_file() {
            return Some(p);
        }
    }
    if name == "kalma2-bridge" {
        for rel in [
            "SddIA/interfaces/kalma2-bridge",
            "SddIA/engine/kalma2-bridge",
        ] {
            let p = repo.join(rel);
            if p.join("Cargo.toml").is_file() {
                return Some(p);
            }
        }
    }
    None
}

pub fn resolve_capsule_genome(repo: &Path, name: &str) -> Option<PathBuf> {
    for class in ["tools", "skills", "daemons"] {
        let p = repo.join("SddIA").join(class).join(format!("{name}.md"));
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn fm_string(
    fm: &std::collections::HashMap<String, serde_yaml::Value>,
    key: &str,
) -> Option<String> {
    fm.get(key).and_then(|v| match v {
        serde_yaml::Value::String(s) => Some(s.clone()),
        serde_yaml::Value::Number(n) => Some(n.to_string()),
        serde_yaml::Value::Bool(b) => Some(b.to_string()),
        _ => None,
    })
}

pub fn read_capsule_witness(elf_path: &Path) -> Result<CapsuleWitness, String> {
    let wit_path = PathBuf::from(format!("{}.sha256", elf_path.display()));
    let text = fs::read_to_string(&wit_path).map_err(|e| e.to_string())?;
    let mut source = None;
    let mut elf = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("source_sha256:") {
            source = Some(rest.trim().to_string());
        } else if let Some(rest) = line.strip_prefix("elf_sha256:") {
            elf = Some(rest.trim().to_string());
        }
    }
    let source_sha256 = source.ok_or_else(|| "testigo sin source_sha256".to_string())?;
    let elf_sha256 = elf.ok_or_else(|| "testigo sin elf_sha256".to_string())?;
    Ok(CapsuleWitness {
        source_sha256,
        elf_sha256,
    })
}

pub fn write_capsule_witness(elf_path: &Path, source_sha256: &str) -> Result<(), String> {
    let elf_sha256 = sha256_file_hex(elf_path)?;
    let wit_path = PathBuf::from(format!("{}.sha256", elf_path.display()));
    let body = format!("source_sha256: {source_sha256}\nelf_sha256: {elf_sha256}\n");
    fs::write(&wit_path, body).map_err(|e| e.to_string())
}


fn parse_frontmatter(md_path: &std::path::Path) -> Result<std::collections::HashMap<String, serde_yaml::Value>, String> {
    use serde_yaml::Value;
    use std::collections::HashMap;
    use std::fs;
    let text = fs::read_to_string(md_path)
        .map_err(|e| format!("read_to_string {}: {e}", md_path.display()))?;
    let parts: Vec<&str> = text.split("---").collect();
    if parts.len() < 3 {
        return Ok(HashMap::new());
    }
    let fm: Value = serde_yaml::from_str(parts[1].trim()).map_err(|e| e.to_string())?;
    match fm {
        Value::Mapping(m) => {
            let mut out = HashMap::new();
            for (k, v) in m {
                if let Some(key) = k.as_str() {
                    out.insert(key.to_string(), v);
                }
            }
            Ok(out)
        }
        _ => Ok(HashMap::new()),
    }
}

fn genome_source_sha256(repo: &Path, name: &str) -> Result<String, String> {
    let genome = resolve_capsule_genome(repo, name)
        .ok_or_else(|| format!("genome ausente para cápsula '{name}'"))?;
    let fm = parse_frontmatter(&genome)?;
    fm_string(&fm, "source_sha256")
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("genome-missing-source-sha256: {name}"))
}

fn artifact_satisfies_anchor(repo: &Path, name: &str, elf: &Path) -> Result<(), String> {
    let expected_source = genome_source_sha256(repo, name)?;
    let witness = read_capsule_witness(elf)?;
    let actual_elf = sha256_file_hex(elf)?;
    if witness.elf_sha256 != actual_elf {
        return Err(format!(
            "capsule-stale-hash: {name} — testigo elf_sha256 no coincide con ELF en disco"
        ));
    }
    if witness.source_sha256 != expected_source {
        return Err(format!(
            "capsule-stale-hash: {name} — genoma {expected_source} / testigo {}",
            witness.source_sha256
        ));
    }
    Ok(())
}

/// Resolución con aduana de anclaje (genoma + testigo + ELF).
pub fn resolve_capsule_native_anchored(repo: &Path, name: &str) -> Result<PathBuf, String> {
    let roots = load_compiled_capsule_roots(repo)?;
    for profile in &roots.profiles {
        let elf = roots.native_root.join(profile).join(name);
        if !elf.is_file() {
            continue;
        }
        match artifact_satisfies_anchor(repo, name, &elf) {
            Ok(()) => return Ok(elf),
            Err(e) if e.starts_with("capsule-stale-hash:") => return Err(e),
            Err(e) => {
                return Err(format!("capsule-stale-hash: {name} — {e}"));
            }
        }
    }
    Err(format!(
        "capsule-stale-hash: {name} — artefacto ausente o sin testigo conforme"
    ))
}

pub fn resolve_capsule_native(repo: &Path, name: &str) -> Option<PathBuf> {
    if anchor_enabled() {
        resolve_capsule_native_anchored(repo, name).ok()
    } else {
        resolve_capsule_native_legacy(repo, name)
    }
}

pub fn resolve_capsule_native_checked(
    repo: &Path,
    name: &str,
) -> Result<PathBuf, CapsuleResolveError> {
    if anchor_enabled() {
        resolve_capsule_native_anchored(repo, name)
            .map_err(|msg| CapsuleResolveError::StaleHash { message: msg })
    } else if let Some(p) = resolve_capsule_native_legacy(repo, name) {
        Ok(p)
    } else {
        Err(CapsuleResolveError::NotFound)
    }
}

pub fn resolve_capsule_wasm(repo: &Path, name: &str) -> Option<PathBuf> {
    let roots = load_compiled_capsule_roots(repo).ok()?;
    for profile in &roots.profiles {
        let p = roots.wasm_root.join(profile).join(format!("{name}.wasm"));
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Localiza el directorio crate de una cápsula indexada.
pub fn locate_capsule_crate_dir(repo: &Path, name: &str) -> Option<PathBuf> {
    resolve_capsule_crate_dir(repo, name)
}

/// Calcula digest de fuente para sellar genoma/testigo (paridad bundle).
pub fn compute_capsule_source_digest(repo: &Path, name: &str) -> Result<String, String> {
    let crate_dir = resolve_capsule_crate_dir(repo, name)
        .ok_or_else(|| format!("crate no localizable: {name}"))?;
    super::capsule_digest::compute_bundle_source_digest(repo, &crate_dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write_min_crate(root: &Path, class: &str, name: &str) {
        let crate_dir = root.join("SddIA").join(class).join(name);
        fs::create_dir_all(crate_dir.join("src")).unwrap();
        fs::write(
            crate_dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        )
        .unwrap();
        fs::write(crate_dir.join("src/main.rs"), "fn main() {}\n").unwrap();
        let genome = root.join("SddIA").join(class).join(format!("{name}.md"));
        fs::create_dir_all(genome.parent().unwrap()).unwrap();
        fs::write(
            &genome,
            format!("---\nname: {name}\nsource_sha256: sha256:placeholder\n---\n\n# {name}\n"),
        )
        .unwrap();
    }

    fn write_cumulo(root: &Path) {
        fs::create_dir_all(root.join("SddIA/core")).unwrap();
        fs::write(
            root.join("SddIA/core/cumulo.paths.json"),
            r#"{"compiled_capsules":{"native_root":"SddIA/target","wasm_root":"SddIA/target/wasm32-wasip1","profiles":["release","debug"]}}"#,
        )
        .unwrap();
    }

    #[test]
    fn aut324_bin_name_differs_from_package_name() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        let crate_dir = root.join("SddIA/tools/sw-cycle-persist");
        fs::create_dir_all(crate_dir.join("src")).unwrap();
        fs::write(
            crate_dir.join("Cargo.toml"),
            r#"[package]
name = "sw-cycle-persist-capsule"
version = "0.1.0"

[[bin]]
name = "sw-cycle-persist"
path = "src/main.rs"
"#,
        )
        .unwrap();
        fs::write(crate_dir.join("src/main.rs"), "fn main() {}\n").unwrap();
        let cargo = crate_dir.join("Cargo.toml");
        assert_eq!(
            read_package_name(&cargo).as_deref(),
            Some("sw-cycle-persist-capsule")
        );
        assert_eq!(read_bin_name(&cargo).as_deref(), Some("sw-cycle-persist"));
        let map = discover_binary_crates(root);
        assert!(map.contains_key("sw-cycle-persist"));
        assert!(!map.contains_key("sw-cycle-persist-capsule"));
        assert!(compute_capsule_source_digest(root, "sw-cycle-persist").is_ok());
        assert!(compute_capsule_source_digest(root, "sw-cycle-persist-capsule").is_ok());
    }

    #[test]
    fn aut324_bin_name_falls_back_to_package_without_bin_section() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_min_crate(root, "tools", "plain-bin");
        let cargo = root.join("SddIA/tools/plain-bin/Cargo.toml");
        assert_eq!(read_bin_name(&cargo).as_deref(), Some("plain-bin"));
    }

    #[test]
    fn legacy_returns_first_profile_file() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        fs::create_dir_all(root.join("SddIA/target/release")).unwrap();
        fs::create_dir_all(root.join("SddIA/target/debug")).unwrap();
        fs::write(root.join("SddIA/target/release/demo-tool"), b"elf-release").unwrap();
        fs::write(root.join("SddIA/target/debug/demo-tool"), b"elf-debug").unwrap();
        let _anchor = CapsuleAnchorEnvGuard::clear();
        std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        let p = resolve_capsule_native_legacy(root, "demo-tool").unwrap();
        assert!(p.ends_with("release/demo-tool"));
        let by_profiles = resolve_native_bin_by_profiles(root, "demo-tool").unwrap();
        assert!(by_profiles.ends_with("release/demo-tool"));
        assert!(primary_native_bin_path(root, "demo-tool").ends_with("release/demo-tool"));
    }

    #[test]
    fn anchored_rejects_without_witness() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        write_min_crate(root, "tools", "demo-tool");
        fs::create_dir_all(root.join("SddIA/target/release")).unwrap();
        fs::write(root.join("SddIA/target/release/demo-tool"), b"elf").unwrap();
        let _anchor = CapsuleAnchorEnvGuard::set_on();
        let err = resolve_capsule_native_anchored(root, "demo-tool").unwrap_err();
        assert!(err.contains("capsule-stale-hash"));
    }

    #[test]
    fn anchored_accepts_conformant_artifact() {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_cumulo(root);
        write_min_crate(root, "tools", "demo-tool");
        let digest = compute_capsule_source_digest(root, "demo-tool").unwrap();
        let genome = root.join("SddIA/tools/demo-tool.md");
        fs::write(
            &genome,
            format!("---\nname: demo-tool\nsource_sha256: {digest}\n---\n\n# demo-tool\n"),
        )
        .unwrap();
        fs::create_dir_all(root.join("SddIA/target/release")).unwrap();
        let elf = root.join("SddIA/target/release/demo-tool");
        fs::write(&elf, b"elf-v1").unwrap();
        write_capsule_witness(&elf, &digest).unwrap();
        let _anchor = CapsuleAnchorEnvGuard::set_on();
        let p = resolve_capsule_native_anchored(root, "demo-tool").unwrap();
        assert_eq!(p, elf);
    }
}
