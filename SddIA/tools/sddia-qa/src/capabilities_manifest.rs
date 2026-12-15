//! Manifiesto declarativo de capacidades v1 (AUT-257). Solo lectura.

use execute_process::core::paths::load_paths_config;
use execute_process::engine::capsule_paths::load_compiled_capsule_roots;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const SCHEMA_VERSION: &str = "1.0.0";
const DEFAULT_NATIVE_ROOT: &str = "SddIA/target";
const DEFAULT_WASM_ROOT: &str = "SddIA/target/wasm32-wasip1";
const SCAN_ROOTS: &[&str] = &[
    "SddIA/engine",
    "SddIA/skills",
    "SddIA/tools",
    "SddIA/daemons",
    "SddIA/interfaces",
];

/// SSOT de subcomandos alineado al `match cmd` de `sddia-qa`.
pub fn qa_command_slugs() -> &'static [&'static str] {
    &[
        "audit-eda-coverage",
        "capabilities-manifest",
        "evolution-rehash",
        "evolution-register",
        "evolution-write",
        "gate-allowlist-ratchet",
        "gate-capsule-kind",
        "gate-eda-unit-no-real-backend",
        "gate-entity-no-anemia",
        "gate-env-dotenv-shell-hazard",
        "gate-event-manager-port",
        "gate-evolution",
        "gate-no-env-bypass",
        "merge-thermo-timings-report",
        "migrate-evolution-history",
        "recalc-process-hash-signatures",
        "repo-baseline-status",
        "reseal-diff-validacion",
        "run-cargo-test",
        "run-eda-e2e-lab",
        "run-iota-ci-smoke",
        "run-linear-direct-cycle-e2e-lab",
        "run-linear-done-gate-both-e2e-lab",
        "run-wasi-ci-smoke",
        "runtime-concurrency-status",
        "runtime-proofs-status",
        "telemetry-rollup",
        "telemetry-session-close",
        "validate-evolution-contract",
        "verify-capability-contracts",
        "verify-compiled-capsules",
        "verify-contracts-parity",
        "verify-diff-digest",
        "verify-domain-subscription-parity",
        "verify-hooks",
        "verify-process-integrity",
        "verify-tools-index",
        "verify-tracker-done-pre-push",
        "workspace-prune",
    ]
}

fn rel_clean(raw: &str) -> String {
    raw.trim().trim_start_matches("./").trim_matches('/').to_string()
}

fn is_relative_token(raw: &str) -> bool {
    let t = raw.trim();
    !t.is_empty()
        && !t.starts_with('/')
        && !crate::repo_baseline_status::json_has_absolute_host_paths(&format!("\"{t}\""))
}

/// Une `native_root` + profile + slug sin duplicar un prefijo `SddIA/` consecutivo.
fn elf_rel_candidate(native_root: &str, profile: &str, slug: &str) -> String {
    let root = rel_clean(native_root);
    let mut parts: Vec<&str> = Vec::new();
    for part in root.split('/').filter(|s| !s.is_empty()) {
        if part == "SddIA" && parts.last().copied() == Some("SddIA") {
            continue;
        }
        parts.push(part);
    }
    let mut rel = parts.join("/");
    if !rel.is_empty() {
        rel.push('/');
    }
    rel.push_str(profile.trim().trim_matches('/'));
    rel.push('/');
    rel.push_str(slug);
    rel
}

fn capability_uuid(slug: &str, explicit: Option<&str>) -> String {
    if let Some(raw) = explicit {
        let raw = raw.trim();
        if !raw.is_empty() && is_relative_token(raw) {
            return raw.to_string();
        }
    }
    let ns = Uuid::new_v5(&Uuid::NAMESPACE_OID, b"sddia.capability.core");
    Uuid::new_v5(&ns, slug.as_bytes()).to_string()
}

fn frontmatter_block(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n"))?;
    let end = rest.find("\n---").unwrap_or(rest.len());
    Some(&rest[..end])
}

fn fm_scalars(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Some(block) = frontmatter_block(text) else {
        return out;
    };
    for line in block.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('-') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once(':') else {
            continue;
        };
        let v = v.trim().trim_matches('"').trim_matches('\'');
        if v.is_empty() || v.starts_with('[') || v.starts_with('{') || v == "|" || v == ">" {
            continue;
        }
        out.insert(k.trim().to_string(), v.to_string());
    }
    out
}

fn fm_io_contracts(text: &str) -> Vec<String> {
    let Some(block) = frontmatter_block(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut on = false;
    for line in block.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("io_contracts:") {
            on = true;
            continue;
        }
        if !on {
            continue;
        }
        if let Some(item) = trimmed.strip_prefix("- ") {
            let item = item.trim().trim_matches('"').trim_matches('\'');
            if is_relative_token(item) {
                out.push(item.to_string());
            }
            continue;
        }
        if !trimmed.is_empty() && !line.starts_with(' ') && !line.starts_with('\t') {
            break;
        }
    }
    out.sort();
    out.dedup();
    out
}

fn mode_of(fm: &BTreeMap<String, String>) -> &'static str {
    match fm.get("mode").map(String::as_str) {
        Some("async") => return "async",
        Some("sync") => return "sync",
        _ => {}
    }
    match fm.get("type").map(String::as_str) {
        Some("daemon") | Some("async") => "async",
        _ => "sync",
    }
}

fn read_package_field(cargo_toml: &Path, field: &str) -> Option<String> {
    let text = fs::read_to_string(cargo_toml).ok()?;
    let prefix = format!("{field} = ");
    let mut in_package = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
            continue;
        }
        if !in_package {
            continue;
        }
        if let Some(rest) = line.strip_prefix(&prefix) {
            let raw = rest.trim().trim_matches('"');
            if !raw.is_empty() {
                return Some(raw.to_string());
            }
        }
    }
    None
}

fn scan_root_set(cfg: &Value) -> BTreeSet<String> {
    let mut roots = BTreeSet::new();
    for rel in SCAN_ROOTS {
        roots.insert((*rel).to_string());
    }
    if let Some(obj) = cfg.get("execution_capsules").and_then(Value::as_object) {
        for value in obj.values() {
            if let Some(raw) = value.as_str() {
                let rel = rel_clean(raw);
                if is_relative_token(&rel) {
                    roots.insert(rel);
                }
            }
        }
    }
    roots
}

fn discover_crates(repo: &Path, cfg: &Value) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    for root_rel in scan_root_set(cfg) {
        let root = repo.join(&root_rel);
        let Ok(rd) = fs::read_dir(&root) else {
            continue;
        };
        for entry in rd.flatten() {
            let crate_dir = entry.path();
            if !crate_dir.is_dir() {
                continue;
            }
            let cargo = crate_dir.join("Cargo.toml");
            if !cargo.is_file() || !crate_dir.join("src/main.rs").is_file() {
                continue;
            }
            let Some(name) = read_package_field(&cargo, "name") else {
                continue;
            };
            let rel = crate_dir
                .strip_prefix(repo)
                .unwrap_or(&crate_dir)
                .to_path_buf();
            out.insert(name, rel);
        }
    }
    out
}

fn genome_text(repo: &Path, crate_rel: &Path, slug: &str) -> Option<String> {
    let file_name = format!("{slug}.md");
    let mut candidates = Vec::new();
    if let Some(parent) = crate_rel.parent() {
        candidates.push(parent.join(&file_name));
    }
    candidates.push(crate_rel.join(&file_name));
    for rel in candidates {
        let abs = repo.join(rel);
        if abs.is_file() {
            if let Ok(text) = fs::read_to_string(abs) {
                return Some(text);
            }
        }
    }
    None
}

fn string_field(value: &Value, key: &str, fallback: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(rel_clean)
        .filter(|s| is_relative_token(s))
        .unwrap_or_else(|| fallback.to_string())
}

fn profiles_of(cc: &Value) -> Vec<String> {
    let parsed: Vec<String> = cc
        .get("profiles")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty() && is_relative_token(s))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if parsed.is_empty() {
        vec!["release".into(), "debug".into()]
    } else {
        parsed
    }
}

fn first_elf_rel(repo: &Path, native_root: &str, profiles: &[String], slug: &str) -> Option<String> {
    for profile in profiles {
        let rel = elf_rel_candidate(native_root, profile, slug);
        if !is_relative_token(&rel) || rel.contains("SddIA/SddIA/") {
            continue;
        }
        if repo.join(&rel).is_file() {
            return Some(rel);
        }
    }
    None
}

fn identity(
    slug: &str,
    version: &str,
    origin: &str,
    mode: &str,
    explicit_uuid: Option<&str>,
    elf_rel: Option<String>,
    io_contracts: Vec<String>,
) -> Value {
    json!({
        "uuid": capability_uuid(slug, explicit_uuid),
        "slug": slug,
        "version": version,
        "origin": origin,
        "mode": mode,
        "elf_rel": elf_rel,
        "io_contracts": io_contracts,
    })
}

fn contracts_of(repo: &Path, cfg: &Value) -> Vec<Value> {
    let Some(map) = cfg.get("contracts").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    let mut tokens: Vec<&String> = map.keys().collect();
    tokens.sort();
    for token in tokens {
        let Some(rel_raw) = map.get(token).and_then(Value::as_str) else {
            continue;
        };
        let rel = rel_clean(rel_raw);
        if !is_relative_token(&rel) {
            continue;
        }
        let exists = repo.join(&rel).is_file();
        rows.push(json!({
            "token": token,
            "rel": rel,
            "exists": exists,
        }));
    }
    rows
}

/// Núcleo RO. Falla cerrada si el cúmulo no es legible.
pub fn collect_manifest(repo: &Path) -> Result<Value, String> {
    let cfg = load_paths_config(repo)?;
    let _roots = load_compiled_capsule_roots(repo)?;
    let cc = cfg.get("compiled_capsules").cloned().unwrap_or(Value::Null);
    let native_root = string_field(&cc, "native_root", DEFAULT_NATIVE_ROOT);
    let wasm_root = string_field(&cc, "wasm_root", DEFAULT_WASM_ROOT);
    let profiles = profiles_of(&cc);
    let qa_version = env!("CARGO_PKG_VERSION");

    let mut items = Vec::new();
    for (slug, crate_rel) in discover_crates(repo, &cfg) {
        let cargo = repo.join(&crate_rel).join("Cargo.toml");
        let genome = genome_text(repo, &crate_rel, &slug);
        let fm = genome.as_deref().map(fm_scalars).unwrap_or_default();
        let version = fm
            .get("version")
            .cloned()
            .filter(|v| is_relative_token(v))
            .or_else(|| read_package_field(&cargo, "version"))
            .unwrap_or_else(|| "0.0.0".to_string());
        let io = genome.as_deref().map(fm_io_contracts).unwrap_or_default();
        let elf = first_elf_rel(repo, &native_root, &profiles, &slug);
        items.push(identity(
            &slug,
            &version,
            "core",
            mode_of(&fm),
            fm.get("uuid").map(String::as_str),
            elf,
            io,
        ));
    }

    let mut commands = Vec::new();
    let mut slugs: Vec<&str> = qa_command_slugs().to_vec();
    slugs.sort_unstable();
    slugs.dedup();
    for slug in slugs {
        commands.push(identity(
            slug,
            qa_version,
            "core",
            "sync",
            None,
            None,
            Vec::new(),
        ));
    }

    Ok(json!({
        "schema_version": SCHEMA_VERSION,
        "compiled_capsules": {
            "native_root": native_root,
            "wasm_root": wasm_root,
            "profiles": profiles,
            "items": items,
        },
        "qa_commands": commands,
        "contracts": contracts_of(repo, &cfg),
        "dynamic_asset": {
            "descriptor": "dynamic_asset/1.0",
            "nft_ready": true,
            "domain_blind": true,
            "client_agnostic": true,
            "provider_agnostic": true,
            "dlt_agnostic": true,
            "slots": [],
            "extensions": {},
        }
    }))
}

/// Exige `--json`. Sin flag: usage breve en stderr y exit 1.
pub fn run(repo: &Path, args: &[String]) -> i32 {
    if !args.iter().any(|a| a == "--json") {
        eprintln!("capabilities-manifest requiere --json\n  capabilities-manifest --json");
        return 1;
    }
    let value = match collect_manifest(repo) {
        Ok(v) => v,
        Err(_) => {
            eprintln!("capabilities-manifest: cumulo.paths.json ilegible");
            return 1;
        }
    };
    let raw = serde_json::to_string(&value).unwrap_or_else(|_| "{}".into());
    if crate::repo_baseline_status::json_has_absolute_host_paths(&raw) {
        eprintln!("capabilities-manifest: payload rechazado (DA-2)");
        return 1;
    }
    println!("{raw}");
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn assert_filename_budget(name: &str) {
        assert!(name.len() <= 128, "filename exceeds 128 bytes");
    }

    fn write_named(dir: &Path, name: &str, body: &str) {
        assert_filename_budget(name);
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(name), body).unwrap();
    }

    fn seed_repo(root: &Path) {
        write_named(
            &root.join("SddIA/core"),
            "cumulo.paths.json",
            r#"{"compiled_capsules":{"native_root":"SddIA/target","wasm_root":"SddIA/target/wasm32-wasip1","profiles":["release","debug"]},"contracts":{"tools":"SddIA/tools/tools-contract.md"},"execution_capsules":{"tools":"SddIA/tools/"}}"#,
        );
        let crate_dir = root.join("SddIA/tools/demo-cap");
        write_named(
            &crate_dir,
            "Cargo.toml",
            "[package]\nname = \"demo-cap\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write_named(&crate_dir.join("src"), "main.rs", "fn main() {}\n");
        write_named(
            &root.join("SddIA/tools"),
            "demo-cap.md",
            "---\nuuid: 11111111-1111-4111-8111-111111111111\nversion: 9.9.9\nmode: sync\ntype: tool\nio_contracts:\n  - tools-contract.md\n---\n\n# demo-cap\n",
        );
        write_named(
            &root.join("SddIA/tools"),
            "tools-contract.md",
            "# contract\n",
        );
        write_named(&root.join("SddIA/target/release"), "demo-cap", "elf\n");
        write_named(&root.join("SddIA/target/debug"), "demo-cap", "elf-debug\n");
    }

    #[test]
    fn aut257_manifest_v1_deterministic() {
        let tmp = tempfile::tempdir().unwrap();
        seed_repo(tmp.path());
        let a = collect_manifest(tmp.path()).unwrap();
        let b = collect_manifest(tmp.path()).unwrap();
        assert_eq!(a, b);
        assert_eq!(a["schema_version"], "1.0.0");
        assert_eq!(a["compiled_capsules"]["native_root"], "SddIA/target");
        assert_eq!(a["compiled_capsules"]["wasm_root"], "SddIA/target/wasm32-wasip1");
        let items = a["compiled_capsules"]["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["slug"], "demo-cap");
        assert_eq!(items[0]["version"], "9.9.9");
        assert_eq!(items[0]["origin"], "core");
        assert_eq!(items[0]["mode"], "sync");
        assert_eq!(items[0]["uuid"], "11111111-1111-4111-8111-111111111111");
        let slugs: Vec<&str> = a["qa_commands"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["slug"].as_str())
            .collect();
        assert!(slugs.contains(&"capabilities-manifest"));
        assert!(slugs.contains(&"verify-tools-index"));
        let mut sorted = slugs.clone();
        sorted.sort_unstable();
        assert_eq!(slugs, sorted);
        assert_eq!(a["contracts"][0]["token"], "tools");
        assert_eq!(a["contracts"][0]["exists"], true);
        let raw = serde_json::to_string(&a).unwrap();
        assert!(!crate::repo_baseline_status::json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut257_dynamic_asset_extensible() {
        let tmp = tempfile::tempdir().unwrap();
        seed_repo(tmp.path());
        let mut value = collect_manifest(tmp.path()).unwrap();
        let asset = &value["dynamic_asset"];
        assert_eq!(asset["descriptor"], "dynamic_asset/1.0");
        assert_eq!(asset["nft_ready"], true);
        assert_eq!(asset["domain_blind"], true);
        assert_eq!(asset["client_agnostic"], true);
        assert_eq!(asset["provider_agnostic"], true);
        assert_eq!(asset["dlt_agnostic"], true);
        assert!(asset["slots"].as_array().unwrap().is_empty());
        assert!(asset["extensions"].as_object().unwrap().is_empty());
        value["dynamic_asset"]["extensions"]["future_slot"] = json!("ok");
        let raw = serde_json::to_string(&value).unwrap();
        let parsed: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed["schema_version"], "1.0.0");
        assert_eq!(parsed["dynamic_asset"]["extensions"]["future_slot"], "ok");
        assert_eq!(parsed["dynamic_asset"]["domain_blind"], true);
    }

    #[test]
    fn aut257_elf_rel_no_duplicate_sddia_prefix() {
        assert_eq!(
            elf_rel_candidate("SddIA/target", "release", "demo-cap"),
            "SddIA/target/release/demo-cap"
        );
        assert_eq!(
            elf_rel_candidate("SddIA/SddIA/target", "release", "demo-cap"),
            "SddIA/target/release/demo-cap"
        );
        let tmp = tempfile::tempdir().unwrap();
        seed_repo(tmp.path());
        let value = collect_manifest(tmp.path()).unwrap();
        let elf = value["compiled_capsules"]["items"][0]["elf_rel"]
            .as_str()
            .unwrap();
        assert_eq!(elf, "SddIA/target/release/demo-cap");
        assert!(!elf.contains("SddIA/SddIA/"));
    }

    #[test]
    fn aut257_json_has_no_absolute_host_paths() {
        let tmp = tempfile::tempdir().unwrap();
        seed_repo(tmp.path());
        let manifest = collect_manifest(tmp.path()).unwrap();
        let manifest_raw = serde_json::to_string(&manifest).unwrap();
        assert!(!crate::repo_baseline_status::json_has_absolute_host_paths(
            &manifest_raw
        ));
        let tools = tmp.path().join("SddIA/tools");
        write_named(
            &tools,
            "index.md",
            "## Catálogo\n\n| Archivo fuente | nota |\n| --- | --- |\n| `demo-cap.md` | row |\n",
        );
        let report = crate::verify_tools_index::collect_report(tmp.path());
        let report_raw = serde_json::to_string(&report).unwrap();
        assert!(!crate::repo_baseline_status::json_has_absolute_host_paths(
            &report_raw
        ));
    }
}
