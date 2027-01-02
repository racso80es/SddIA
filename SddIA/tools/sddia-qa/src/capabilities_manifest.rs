//! Manifiesto declarativo de capacidades v1 (AUT-257). Solo lectura.

use execute_process::core::parser::load_frontmatter_yaml;
use execute_process::core::paths::load_paths_config;
use execute_process::core::resolver::process_search_roots;
use execute_process::engine::capsule_paths::load_compiled_capsule_roots;
use serde_json::{json, Value};
use serde_yaml::Value as YamlValue;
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
        "execution-status",
        "gate-allowlist-ratchet",
        "gate-capsule-kind",
        "gate-eda-unit-no-real-backend",
        "gate-entity-no-anemia",
        "gate-env-dotenv-shell-hazard",
        "gate-event-manager-port",
        "gate-evolution",
        "gate-no-env-bypass",
        "list-anomalies",
        "llm-runtime-status",
        "merge-thermo-timings-report",
        "merge-window-status",
        "memory-maintain",
        "memory-query",
        "memory-store-status",
        "migrate-evolution-history",
        "recalc-process-hash-signatures",
        "pr-ci-status",
        "record-friction",
        "repo-baseline-status",
        "reseal-diff-validacion",
        "resolve-anomaly",
        "run-cargo-test",
        "run-eda-e2e-lab",
        "run-iota-ci-smoke",
        "run-linear-direct-cycle-e2e-lab",
        "run-linear-done-gate-both-e2e-lab",
        "run-wasi-ci-smoke",
        "runtime-concurrency-status",
        "runtime-proofs-status",
        "sanitized-config",
        "telemetry-execution",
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
    // "io" = lista legacy io_contracts:; "provides" = Metadatos Activos provides[].contract
    let mut mode: Option<&'static str> = None;
    for line in block.lines() {
        let trimmed = line.trim();
        let is_top = !trimmed.is_empty()
            && !line.starts_with(' ')
            && !line.starts_with('\t')
            && !trimmed.starts_with('-')
            && !trimmed.starts_with('#');
        if is_top {
            if trimmed.starts_with("io_contracts:") {
                mode = Some("io");
                continue;
            }
            if trimmed.starts_with("provides:") {
                mode = Some("provides");
                continue;
            }
            mode = None;
            continue;
        }
        match mode {
            Some("io") => {
                if let Some(item) = trimmed.strip_prefix("- ") {
                    let item = item.trim().trim_matches('"').trim_matches('\'');
                    if is_relative_token(item) {
                        out.push(item.to_string());
                    }
                }
            }
            Some("provides") => {
                let contract_line = trimmed.strip_prefix("- ").unwrap_or(trimmed);
                if let Some(rest) = contract_line.strip_prefix("contract:") {
                    let item = rest.trim().trim_matches('"').trim_matches('\'');
                    if is_relative_token(item) {
                        out.push(item.to_string());
                    }
                }
            }
            Some(_) | None => {}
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

fn read_bin_name(cargo_toml: &Path) -> Option<String> {
    let text = fs::read_to_string(cargo_toml).ok()?;
    let mut in_bin = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_bin = line == "[[bin]]";
            continue;
        }
        if !in_bin {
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

/// Slug canónico de cápsula: genoma en `{parent}/{dirname}.md` → dirname; si no, `[[bin]] name`; si no, package name (AUT-324 / D3).
fn canonical_capsule_slug(repo: &Path, crate_rel: &Path, cargo: &Path) -> String {
    if let (Some(parent), Some(dirname)) = (crate_rel.parent(), crate_rel.file_name()) {
        let genome_rel = parent.join(format!("{}.md", dirname.to_string_lossy()));
        if repo.join(&genome_rel).is_file() {
            return dirname.to_string_lossy().into_owned();
        }
    }
    if let Some(bin) = read_bin_name(cargo) {
        return bin;
    }
    read_package_field(cargo, "name").unwrap_or_else(|| {
        crate_rel
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    })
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
            let rel = crate_dir
                .strip_prefix(repo)
                .unwrap_or(&crate_dir)
                .to_path_buf();
            let slug = canonical_capsule_slug(repo, &rel, &cargo);
            if slug.is_empty() {
                continue;
            }
            out.insert(slug, rel);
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

#[derive(Clone, Copy)]
struct CliFlag {
    name: &'static str,
    takes_value: bool,
    required: bool,
    value_hint: Option<&'static str>,
}

const fn fl(
    name: &'static str,
    takes_value: bool,
    required: bool,
    value_hint: Option<&'static str>,
) -> CliFlag {
    CliFlag {
        name,
        takes_value,
        required,
        value_hint,
    }
}

const F_AUDIT: &[CliFlag] = &[
    fl("--scan", false, true, None),
    fl("--json", false, false, None),
];
const F_CAPABILITIES: &[CliFlag] = &[fl("--json", false, true, None)];
const F_EVOL_REHASH: &[CliFlag] = &[
    fl("--id", true, true, Some("UUID")),
    fl("--json", false, false, None),
    fl("--dry-run", false, false, None),
];
const F_EVOL_IO: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--dry-run", false, false, None),
    fl("--request-file", true, false, Some("PATH")),
];
const F_ALLOWLIST: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--base", true, false, Some("REF")),
];
const F_JSON: &[CliFlag] = &[fl("--json", false, false, None)];
const F_ENTITY_ANEMIA: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--if-touched", false, false, None),
    fl("--base", true, false, Some("REF")),
];
const F_DOTENV: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--include-local-vault", false, false, None),
];
const F_GATE_EVOL: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--range", false, false, None),
    fl("--all", false, false, None),
    fl("--if-touched", false, false, None),
    fl("--sync-base", false, false, None),
    fl("--require-synced-base", false, false, None),
];
const F_MIGRATE: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--write", true, false, Some("PATH")),
    fl("--manifest", true, false, Some("PATH")),
    fl("--lote", true, false, Some("LOTE")),
    fl("--dry-run", false, false, None),
];
const F_RECALC: &[CliFlag] = &[
    fl("--write", false, false, None),
    fl("--files", true, false, Some("STEM")),
];
const F_LIST_ANOMALIES: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--state", true, false, Some("STATE")),
    fl("--sort", true, false, Some("pareto")),
    fl("--fingerprint", true, false, Some("FP")),
];
const F_RESOLVE_ANOMALY: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--fingerprint", true, true, Some("FP")),
    fl("--action", true, true, Some("ACTION")),
    fl("--tracker-ref", true, false, Some("REF")),
    fl("--reason", true, false, Some("TEXT")),
    fl("--priority", true, false, Some("1..4")),
];
const F_RECORD_FRICTION: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--request-file", true, false, Some("PATH")),
];
const F_MEMORY_IO: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--request-file", true, false, Some("PATH")),
];
const F_BASELINE: &[CliFlag] = &[fl("--json", false, true, None)];
const F_RESEAL: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--persist-ref", true, true, Some("PATH")),
    fl("--branch", true, false, Some("NAME")),
    fl("--head", true, false, Some("SHA")),
    fl("--target-branch", true, false, Some("NAME")),
];
const F_CARGO_TEST: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("-p", true, false, Some("CRATE")),
    fl("--package", true, false, Some("CRATE")),
    fl("--lib", false, false, None),
    fl("--exact", false, false, None),
    fl("--test-threads", true, false, Some("N")),
    fl("--nocapture", false, false, None),
    fl("--quiet", false, false, None),
];
const F_EDA_E2E: &[CliFlag] = &[
    fl("--entity-class", true, false, Some("CLASS")),
    fl("--entity-name", true, false, Some("NAME")),
    fl("--json", false, false, None),
    fl("--event-file-path", true, false, Some("PATH")),
    fl("--skip-create", false, false, None),
];
const F_IOTA: &[CliFlag] = &[
    fl("--simulate", false, false, None),
    fl("--require-physical", false, false, None),
    fl("--json", false, false, None),
    fl("--no-json", false, false, None),
];
const F_WASI: &[CliFlag] = &[
    fl("--skip-e2e", false, false, None),
    fl("--json", false, false, None),
];
const F_CONCURRENCY: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--execution-id", true, false, Some("ID")),
];
const F_PROOFS: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--tracker-ref", true, false, Some("ITEM")),
    fl("--commit", true, false, Some("SHA")),
    fl("--branch", true, false, Some("BRANCH")),
];
const F_PR_CI: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--branch", true, false, Some("BRANCH")),
    fl("--pr-url", true, false, Some("URL")),
    fl("--tracker-ref", true, false, Some("ITEM")),
    fl("--commit", true, false, Some("SHA")),
];
const F_MERGE_WINDOW: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--from", true, true, Some("SHA")),
    fl("--to", true, true, Some("SHA")),
];
const F_ROLLUP: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--date", true, false, Some("YYYY-MM-DD")),
    fl("--tracker-ref", true, false, Some("ITEM")),
    fl("--since", true, false, Some("ISO8601")),
    fl("--until", true, false, Some("ISO8601")),
];
const F_SESSION: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--date", true, true, Some("YYYY-MM-DD")),
];
const F_VALIDATE_EVOL: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--universe", true, false, Some("UNIVERSE")),
    fl("--audit-ref", true, false, Some("PATH")),
    fl("--manifest", true, false, Some("PATH")),
];
const F_DIFF: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--head", true, false, Some("SHA")),
    fl("--target-branch", true, false, Some("NAME")),
    fl("--base", true, false, Some("REF")),
];
const F_HOOKS: &[CliFlag] = &[
    fl("--json", false, false, None),
    fl("--fix", false, false, None),
];
const F_NONE: &[CliFlag] = &[];
const F_PRE_PUSH: &[CliFlag] = &[fl("--persist-ref", true, true, Some("PATH"))];
const F_PRUNE: &[CliFlag] = &[
    fl("--empty", false, true, None),
    fl("--json", false, false, None),
];
const F_EXECUTION_STATUS: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--execution-id", true, true, Some("ID")),
];
const F_TELEMETRY_EXECUTION: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--execution-id", true, true, Some("ID")),
    fl("--date", true, false, Some("YYYY-MM-DD")),
];
const F_SANITIZED_CONFIG: &[CliFlag] = &[
    fl("--json", false, true, None),
    fl("--get", true, false, Some("KEY")),
    fl("--set", true, false, Some("KEY")),
    fl("--value", true, false, Some("VAL")),
];

fn qa_io_contracts_ssot(slug: &str) -> Vec<String> {
    match slug {
        "execution-status" => vec!["sddia.qa.execution-status.output/1.0.0".into()],
        "memory-maintain" => vec!["sddia.qa.memory-maintain.output/1.0.0".into()],
        "memory-query" => vec!["sddia.qa.memory-query.output/1.0.0".into()],
        "memory-store-status" => vec!["sddia.qa.memory-store-status.output/1.0.0".into()],
        "llm-runtime-status" => vec!["sddia.qa.llm-runtime-status.output/1.0.0".into()],
        "sanitized-config" => vec!["sddia.qa.sanitized-config.output/1.0.0".into()],
        _ => Vec::new(),
    }
}

/// Cobertura 1:1 de `qa_command_slugs()`. Slug ausente → slice vacío.
const QA_CLI_FLAG_TABLE: &[(&str, &[CliFlag])] = &[
    ("audit-eda-coverage", F_AUDIT),
    ("capabilities-manifest", F_CAPABILITIES),
    ("evolution-rehash", F_EVOL_REHASH),
    ("evolution-register", F_EVOL_IO),
    ("evolution-write", F_EVOL_IO),
    ("execution-status", F_EXECUTION_STATUS),
    ("gate-allowlist-ratchet", F_ALLOWLIST),
    ("gate-capsule-kind", F_JSON),
    ("gate-eda-unit-no-real-backend", F_JSON),
    ("gate-entity-no-anemia", F_ENTITY_ANEMIA),
    ("gate-env-dotenv-shell-hazard", F_DOTENV),
    ("gate-event-manager-port", F_JSON),
    ("gate-evolution", F_GATE_EVOL),
    ("gate-no-env-bypass", F_JSON),
    ("list-anomalies", F_LIST_ANOMALIES),
    ("llm-runtime-status", F_JSON),
    ("merge-thermo-timings-report", F_JSON),
    ("merge-window-status", F_MERGE_WINDOW),
    ("memory-maintain", F_MEMORY_IO),
    ("memory-query", F_MEMORY_IO),
    ("memory-store-status", F_JSON),
    ("migrate-evolution-history", F_MIGRATE),
    ("recalc-process-hash-signatures", F_RECALC),
    ("pr-ci-status", F_PR_CI),
    ("record-friction", F_RECORD_FRICTION),
    ("repo-baseline-status", F_BASELINE),
    ("reseal-diff-validacion", F_RESEAL),
    ("resolve-anomaly", F_RESOLVE_ANOMALY),
    ("run-cargo-test", F_CARGO_TEST),
    ("run-eda-e2e-lab", F_EDA_E2E),
    ("run-iota-ci-smoke", F_IOTA),
    ("run-linear-direct-cycle-e2e-lab", F_JSON),
    ("run-linear-done-gate-both-e2e-lab", F_JSON),
    ("run-wasi-ci-smoke", F_WASI),
    ("runtime-concurrency-status", F_CONCURRENCY),
    ("runtime-proofs-status", F_PROOFS),
    ("sanitized-config", F_SANITIZED_CONFIG),
    ("telemetry-execution", F_TELEMETRY_EXECUTION),
    ("telemetry-rollup", F_ROLLUP),
    ("telemetry-session-close", F_SESSION),
    ("validate-evolution-contract", F_VALIDATE_EVOL),
    ("verify-capability-contracts", F_JSON),
    ("verify-compiled-capsules", F_JSON),
    ("verify-contracts-parity", F_JSON),
    ("verify-diff-digest", F_DIFF),
    ("verify-domain-subscription-parity", F_JSON),
    ("verify-hooks", F_HOOKS),
    ("verify-process-integrity", F_NONE),
    ("verify-tools-index", F_JSON),
    ("verify-tracker-done-pre-push", F_PRE_PUSH),
    ("workspace-prune", F_PRUNE),
];

fn qa_cli_flags_ssot(slug: &str) -> &'static [CliFlag] {
    QA_CLI_FLAG_TABLE
        .iter()
        .find(|(name, _)| *name == slug)
        .map(|(_, flags)| *flags)
        .unwrap_or(&[])
}

fn cli_flags_json(slug: &str) -> Vec<Value> {
    qa_cli_flags_ssot(slug)
        .iter()
        .map(|flag| {
            json!({
                "name": flag.name,
                "takes_value": flag.takes_value,
                "required": flag.required,
                "value_hint": flag.value_hint,
            })
        })
        .collect()
}

fn yaml_text(value: &YamlValue) -> String {
    match value {
        YamlValue::String(text) => text.trim().to_string(),
        YamlValue::Number(number) => number.to_string(),
        YamlValue::Bool(bit) => bit.to_string(),
        _ => String::new(),
    }
}

fn summary_da2(summary: &str) -> String {
    let summary = summary.trim();
    if crate::repo_baseline_status::json_has_absolute_host_paths(&format!("\"{summary}\"")) {
        String::new()
    } else {
        summary.to_string()
    }
}

fn push_io(out: &mut Vec<Value>, name: &str, summary: &str) {
    let name = name.trim().trim_matches('"').trim_matches('\'');
    if name.is_empty() || !is_relative_token(name) {
        return;
    }
    out.push(json!({
        "name": name,
        "summary": summary_da2(summary),
    }));
}

fn io_list(value: Option<&YamlValue>) -> Vec<Value> {
    let mut out = Vec::new();
    let Some(YamlValue::Sequence(seq)) = value else {
        return out;
    };
    for item in seq {
        match item {
            YamlValue::Mapping(map) => {
                for (key, val) in map {
                    let Some(name) = key.as_str() else {
                        continue;
                    };
                    push_io(&mut out, name, &yaml_text(val));
                }
            }
            YamlValue::String(raw) => {
                let raw = raw.trim();
                if let Some((name, summary)) = raw.split_once(':') {
                    push_io(&mut out, name, summary);
                } else {
                    push_io(&mut out, raw, "");
                }
            }
            _ => {}
        }
    }
    out
}

fn rel_under_repo(repo: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(repo).ok()?;
    let token = rel.to_string_lossy().replace('\\', "/");
    if is_relative_token(&token) {
        Some(token)
    } else {
        None
    }
}

/// Procesos RO: `process_search_roots` (domain → core), dedupe por `name`, orden `(name, rel)`.
fn collect_actions_ro(repo: &Path) -> Vec<Value> {
    let Ok(cfg) = load_paths_config(repo) else {
        return Vec::new();
    };
    let Some(rel_raw) = cfg
        .get("directories")
        .and_then(|d| d.get("actions"))
        .and_then(Value::as_str)
    else {
        return Vec::new();
    };
    let root = repo.join(rel_clean(rel_raw));
    if !root.is_dir() {
        return Vec::new();
    }
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    let mut files = Vec::new();
    if let Ok(rd) = fs::read_dir(&root) {
        for entry in rd.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
                files.push(path);
            }
        }
    }
    files.sort();
    for path in files {
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stem.is_empty() || stem == "index" || stem == "actions-contract" {
            continue;
        }
        let fm = match load_frontmatter_yaml(&path) {
            Ok(fm) => fm,
            Err(_) => continue,
        };
        let fm_name = fm.get("name").and_then(YamlValue::as_str).map(str::trim);
        let name = match fm_name {
            Some(token) if is_relative_token(token) => token.to_string(),
            _ => stem.to_string(),
        };
        if !is_relative_token(&name) || !seen.insert(name.clone()) {
            continue;
        }
        let Some(rel) = rel_under_repo(repo, &path) else {
            seen.remove(&name);
            continue;
        };
        let contract = fm
            .get("contract")
            .and_then(YamlValue::as_str)
            .map(str::trim)
            .unwrap_or("");
        let contract = summary_da2(contract);
        rows.push(json!({
            "name": name,
            "contract": contract,
            "inputs": io_list(fm.get("inputs")),
            "outputs": io_list(fm.get("outputs")),
            "rel": rel,
        }));
    }
    rows.sort_by(|left, right| {
        let ln = left["name"].as_str().unwrap_or("");
        let rn = right["name"].as_str().unwrap_or("");
        ln.cmp(rn)
            .then_with(|| left["rel"].as_str().unwrap_or("").cmp(right["rel"].as_str().unwrap_or("")))
    });
    rows
}

fn collect_processes_ro(repo: &Path) -> Vec<Value> {
    let Ok(roots) = process_search_roots(repo) else {
        return Vec::new();
    };
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for root in roots {
        if !root.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        if let Ok(rd) = fs::read_dir(&root) {
            for entry in rd.flatten() {
                let path = entry.path();
                if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
                    files.push(path);
                }
            }
        }
        files.sort();
        for path in files {
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            if stem.is_empty() || stem == "index" || stem == "process-contract" {
                continue;
            }
            let fm = match load_frontmatter_yaml(&path) {
                Ok(fm) => fm,
                Err(_) => continue,
            };
            let fm_name = fm.get("name").and_then(YamlValue::as_str).map(str::trim);
            let name = match fm_name {
                Some(token) if is_relative_token(token) => token.to_string(),
                _ => stem.to_string(),
            };
            if !is_relative_token(&name) || !seen.insert(name.clone()) {
                continue;
            }
            let Some(rel) = rel_under_repo(repo, &path) else {
                seen.remove(&name);
                continue;
            };
            let contract = fm
                .get("contract")
                .and_then(YamlValue::as_str)
                .map(str::trim)
                .unwrap_or("");
            let contract = summary_da2(contract);
            rows.push(json!({
                "name": name,
                "contract": contract,
                "inputs": io_list(fm.get("inputs")),
                "outputs": io_list(fm.get("outputs")),
                "rel": rel,
            }));
        }
    }
    rows.sort_by(|left, right| {
        let ln = left["name"].as_str().unwrap_or("");
        let rn = right["name"].as_str().unwrap_or("");
        ln.cmp(rn)
            .then_with(|| left["rel"].as_str().unwrap_or("").cmp(right["rel"].as_str().unwrap_or("")))
    });
    rows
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
        let mut entry = identity(
            slug,
            qa_version,
            "core",
            "sync",
            None,
            None,
            qa_io_contracts_ssot(slug),
        );
        entry["cli_flags"] = Value::Array(cli_flags_json(slug));
        commands.push(entry);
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
        "processes": collect_processes_ro(repo),
        "actions": collect_actions_ro(repo),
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

    fn flag_names(value: &Value, slug: &str) -> Vec<String> {
        value["qa_commands"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["slug"].as_str() == Some(slug))
            .unwrap()["cli_flags"]
            .as_array()
            .unwrap()
            .iter()
            .map(|flag| flag["name"].as_str().unwrap().to_string())
            .collect()
    }

    fn seed_proc(root: &Path, rel_dir: &str, stem: &str, body: &str) {
        let name = format!("{stem}.md");
        write_named(&root.join(rel_dir), &name, body);
    }

    fn seed_aut272(root: &Path) {
        seed_repo(root);
        write_named(
            &root.join("SddIA/core"),
            "cumulo.paths.json",
            r#"{"compiled_capsules":{"native_root":"SddIA/target","wasm_root":"SddIA/target/wasm32-wasip1","profiles":["release","debug"]},"contracts":{"tools":"SddIA/tools/tools-contract.md"},"execution_capsules":{"tools":"SddIA/tools/"},"directories":{"process":"SddIA/process","process_domain_roots":["SddIA/library/codexes/codex-se/process"]}}"#,
        );
        let domain = "SddIA/library/codexes/codex-se/process";
        let core = "SddIA/process";
        let sovereign = [
            ("refine-item", "item_ref: Referencia opaca", "item_ref: Referencia sellada"),
            ("feature", "feature_name: Nombre kebab-case", "delivery_artifacts: Artefactos de codigo"),
            ("bug-fix", "bug_summary: Semilla del defecto", "fix_artifacts: Artefactos de codigo"),
            (
                "delivery-close-cycle",
                "source_process: Origen del flujo",
                "pr_url: URL del pull request",
            ),
            ("accept-pr", "source_branch: Rama feature", "verdict: aprobado o abortado"),
        ];
        for (stem, input, output) in sovereign {
            let body = format!(
                "---\nname: {stem}\ncontract: process-contract v1.4.0\ninputs:\n- {input}\noutputs:\n- {output}\n---\n\n# {stem}\n"
            );
            seed_proc(root, domain, stem, &body);
        }
        seed_proc(
            root,
            domain,
            "index",
            "---\nname: index\ncontract: skip\n---\n\n# index\n",
        );
        seed_proc(
            root,
            domain,
            "process-contract",
            "---\nname: process-contract\ncontract: skip\n---\n\n# contract\n",
        );
        seed_proc(
            root,
            core,
            "feature",
            "---\nname: feature\ncontract: core-loses\ninputs:\n- feature_name: no debe ganar\noutputs:\n- delivery_artifacts: no\n---\n\n# feature\n",
        );
        seed_proc(
            root,
            core,
            "core-aux",
            "---\nname: core-aux\ncontract: process-contract v1.4.0\ninputs:\n- only_core: solo nucleo\noutputs:\n- 'echo: texto simple'\n---\n\n# core-aux\n",
        );
    }

    #[test]
    fn aut272_cli_flags_parity_with_slugs() {
        let mut table: Vec<&str> = QA_CLI_FLAG_TABLE.iter().map(|(slug, _)| *slug).collect();
        table.sort_unstable();
        let mut slugs = qa_command_slugs().to_vec();
        slugs.sort_unstable();
        assert_eq!(table, slugs);
        let mut uniq = table.clone();
        uniq.dedup();
        assert_eq!(uniq, table);
        assert!(qa_cli_flags_ssot("slug-ausente").is_empty());

        let tmp = tempfile::tempdir().unwrap();
        seed_repo(tmp.path());
        let value = collect_manifest(tmp.path()).unwrap();
        let commands = value["qa_commands"].as_array().unwrap();
        assert_eq!(commands.len(), slugs.len());
        for row in commands {
            for key in ["uuid", "slug", "version", "origin", "mode", "elf_rel", "io_contracts", "cli_flags"] {
                assert!(row.get(key).is_some(), "falta {key}");
            }
            let flags = row["cli_flags"].as_array().unwrap();
            let slug = row["slug"].as_str().unwrap();
            assert_eq!(flags.len(), qa_cli_flags_ssot(slug).len());
            for flag in flags {
                assert!(flag["name"].as_str().unwrap().starts_with('-'));
                assert!(flag["takes_value"].is_boolean());
                assert!(flag["required"].is_boolean());
                assert!(flag["value_hint"].is_string() || flag["value_hint"].is_null());
            }
        }
        let items = value["compiled_capsules"]["items"].as_array().unwrap();
        assert!(items[0].get("cli_flags").is_none());
        assert_eq!(flag_names(&value, "runtime-proofs-status"), ["--json", "--tracker-ref", "--commit", "--branch"]);
        assert_eq!(
            flag_names(&value, "telemetry-rollup"),
            ["--json", "--date", "--tracker-ref", "--since", "--until"]
        );
        assert_eq!(
            flag_names(&value, "telemetry-execution"),
            ["--json", "--execution-id", "--date"]
        );
        let cap = value["qa_commands"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["slug"].as_str() == Some("capabilities-manifest"))
            .unwrap();
        assert_eq!(cap["cli_flags"][0]["name"], "--json");
        assert_eq!(cap["cli_flags"][0]["required"], true);
        assert_eq!(value["schema_version"], "1.0.0");
        assert!(value.get("processes").unwrap().is_array());
        assert!(value.get("contracts").is_some());
        assert!(value.get("dynamic_asset").is_some());
        assert!(value.get("compiled_capsules").is_some());
    }

    #[test]
    fn aut272_processes_sovereign_order_and_da2() {
        let tmp = tempfile::tempdir().unwrap();
        seed_aut272(tmp.path());
        let first = collect_manifest(tmp.path()).unwrap();
        let second = collect_manifest(tmp.path()).unwrap();
        assert_eq!(first, second);
        let processes = first["processes"].as_array().unwrap();
        let names: Vec<&str> = processes.iter().filter_map(|row| row["name"].as_str()).collect();
        assert_eq!(
            names,
            vec!["accept-pr", "bug-fix", "core-aux", "delivery-close-cycle", "feature", "refine-item"]
        );
        assert!(!names.contains(&"index"));
        assert!(!names.contains(&"process-contract"));
        let feature = processes.iter().find(|row| row["name"] == "feature").unwrap();
        assert_eq!(feature["contract"], "process-contract v1.4.0");
        assert!(feature["rel"].as_str().unwrap().contains("codex-se/process/feature.md"));
        assert_eq!(feature["inputs"][0]["name"], "feature_name");
        assert!(feature["inputs"][0]["summary"].as_str().unwrap().contains("kebab-case"));
        assert_eq!(feature["outputs"][0]["name"], "delivery_artifacts");
        let aux = processes.iter().find(|row| row["name"] == "core-aux").unwrap();
        assert!(aux["rel"].as_str().unwrap().starts_with("SddIA/process/"));
        assert_eq!(aux["outputs"][0]["name"], "echo");
        assert_eq!(aux["outputs"][0]["summary"], "texto simple");
        for row in processes {
            for key in ["name", "contract", "inputs", "outputs", "rel"] {
                assert!(row.get(key).is_some());
            }
            assert!(is_relative_token(row["rel"].as_str().unwrap()));
        }
        let raw = serde_json::to_string(&first).unwrap();
        assert!(!crate::repo_baseline_status::json_has_absolute_host_paths(&raw));
        assert_eq!(first["schema_version"], "1.0.0");
        assert_eq!(first["dynamic_asset"]["domain_blind"], true);
    }

    #[test]
    fn aut288_fm_io_contracts_from_provides_only() {
        let text = "---\nversion: 1.0.0\nprovides:\n  - id: cap:demo\n    contract: demo.contract\n    version: 1.0.0\n---\n\n# genome\n";
        assert_eq!(fm_io_contracts(text), vec!["demo.contract".to_string()]);
    }

    #[test]
    fn aut288_fm_io_contracts_union_sorted_dedup() {
        let text = "---\nio_contracts:\n  - b.contract\nprovides:\n  - id: cap:a\n    contract: a.contract\n  - id: cap:dup\n    contract: b.contract\n---\n\n# genome\n";
        assert_eq!(
            fm_io_contracts(text),
            vec!["a.contract".to_string(), "b.contract".to_string()]
        );
    }

    #[test]
    fn aut288_fm_io_contracts_empty_without_either() {
        let text = "---\nversion: 1.0.0\nmode: sync\ntype: tool\n---\n\n# genome\n";
        assert!(fm_io_contracts(text).is_empty());
    }

    #[test]
    fn aut288_collect_manifest_projects_provides_contract() {
        let tmp = tempfile::tempdir().unwrap();
        seed_repo(tmp.path());
        write_named(
            &tmp.path().join("SddIA/tools"),
            "demo-cap.md",
            "---\nuuid: 11111111-1111-4111-8111-111111111111\nversion: 9.9.9\nmode: sync\ntype: tool\nprovides:\n  - id: cap:demo\n    contract: demo.contract\n    version: 1.0.0\n---\n\n# demo-cap\n",
        );
        let value = collect_manifest(tmp.path()).unwrap();
        assert_eq!(value["schema_version"], "1.0.0");
        let items = value["compiled_capsules"]["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        let contracts = items[0]["io_contracts"].as_array().unwrap();
        let tokens: Vec<&str> = contracts.iter().filter_map(|v| v.as_str()).collect();
        assert!(tokens.contains(&"demo.contract"));
        let raw = serde_json::to_string(&value).unwrap();
        assert!(!crate::repo_baseline_status::json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut288_processes_bug_fix_meta_inputs() {
        let tmp = tempfile::tempdir().unwrap();
        seed_aut272(tmp.path());
        let domain = "SddIA/library/codexes/codex-se/process";
        seed_proc(
            tmp.path(),
            domain,
            "bug-fix",
            "---\nname: bug-fix\ncontract: process-contract v1.4.0\ninputs:\n- bug_summary: Semilla del defecto\n- tracker_ref: Referencia opaca tracker\n- project_slug: Slug de proyecto\n- resume: Reanudar ejecucion\noutputs:\n- fix_artifacts: Artefactos de codigo\n---\n\n# bug-fix\n",
        );
        let value = collect_manifest(tmp.path()).unwrap();
        let processes = value["processes"].as_array().unwrap();
        let bug_fix = processes
            .iter()
            .find(|row| row["name"].as_str() == Some("bug-fix"))
            .unwrap();
        let names: Vec<&str> = bug_fix["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|row| row["name"].as_str())
            .collect();
        assert!(names.contains(&"tracker_ref"));
        assert!(names.contains(&"project_slug"));
        assert!(names.contains(&"resume"));
    }

    #[test]
    fn aut324_canonical_slug_dirname_genome_and_elf() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        write_named(
            &repo.join("SddIA/core"),
            "cumulo.paths.json",
            r#"{"compiled_capsules":{"native_root":"SddIA/target","wasm_root":"SddIA/target/wasm32-wasip1","profiles":["release","debug"]},"contracts":{"tools":"SddIA/tools/tools-contract.md"},"execution_capsules":{"tools":"SddIA/tools/"}}"#,
        );
        write_named(
            &repo.join("SddIA/tools"),
            "tools-contract.md",
            "# contract\n",
        );
        let tool_dir = repo.join("SddIA/tools/sw-cycle-persist");
        fs::create_dir_all(tool_dir.join("src")).unwrap();
        fs::write(
            tool_dir.join("Cargo.toml"),
            r#"[package]
name = "sw-cycle-persist-capsule"
version = "0.1.0"

[[bin]]
name = "sw-cycle-persist"
path = "src/main.rs"
"#,
        )
        .unwrap();
        fs::write(tool_dir.join("src/main.rs"), "fn main() {}\n").unwrap();
        let genome_uuid = "aaaaaaaa-bbbb-4ccc-dddd-eeeeeeeeeeee";
        fs::write(
            repo.join("SddIA/tools/sw-cycle-persist.md"),
            format!(
                "---\nuuid: \"{genome_uuid}\"\nname: sw-cycle-persist\nversion: 2.5.0\n---\n\n# sw-cycle-persist\n"
            ),
        )
        .unwrap();
        let native = repo.join("SddIA/target/release");
        fs::create_dir_all(&native).unwrap();
        fs::write(native.join("sw-cycle-persist"), b"\x7fELF\n").unwrap();
        let cfg = json!({
            "compiled_capsules": {
                "native_root": "SddIA/target",
                "profiles": ["release"]
            }
        });
        let crates = discover_crates(repo, &cfg);
        let rel = crates.get("sw-cycle-persist").expect("slug canónico");
        assert!(rel.ends_with("SddIA/tools/sw-cycle-persist"));
        let value = collect_manifest(repo).unwrap();
        let items = value["compiled_capsules"]["items"].as_array().unwrap();
        let item = items
            .iter()
            .find(|row| row["slug"] == "sw-cycle-persist")
            .expect("manifest item");
        assert_eq!(item["uuid"], genome_uuid);
        assert_eq!(item["version"], "2.5.0");
        let elf = item["elf_rel"].as_str().unwrap();
        assert!(elf.ends_with("/sw-cycle-persist"));
    }
}
