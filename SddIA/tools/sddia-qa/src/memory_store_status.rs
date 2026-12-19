//! Solo lectura `memory-store-status --json` (PBI-MEM-05 / AUT-302).
//! Metadatos del store vía resolución MAN-36 + sondeo FS de tablas `.lance` (sin `lancedb` en QA).

use crate::repo_baseline_status::json_has_absolute_host_paths;
use crate::runtime_concurrency_status::sanitize_value;
use execute_process::core::paths::load_paths_config;
use execute_process::engine::memory_provider_resolve::{
    resolve_memory_tool_id, CAP_EVOLUTION_STORE,
};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

const SCHEMA_ID: &str = "sddia.qa.memory-store-status.output/1.0.0";
const SCHEMA_VERSION: &str = "1.0.0";
const EMBEDDING_MODEL: &str = "sddia-local-hashing-v1";
const EMBEDDING_DIM: u32 = 384;

const VECTOR_STORE_DEFAULT: &str = ".SddIA/vector_store";
const LANCEDB_SUBDIR: &str = "lancedb";

fn rel_posix(repo: &Path, abs: &Path) -> String {
    abs.strip_prefix(repo)
        .unwrap_or(abs)
        .to_string_lossy()
        .replace('\\', "/")
}

pub fn resolve_lancedb_store_dir(repo: &Path) -> Result<PathBuf, String> {
    let cfg = load_paths_config(repo)?;
    if let Some(lance_rel) = cfg
        .pointer("/paths/lancedbStore")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Ok(repo.join(lance_rel.trim_start_matches("./")));
    }
    let vs = cfg
        .pointer("/paths/vectorStore")
        .and_then(|v| v.as_str())
        .unwrap_or(VECTOR_STORE_DEFAULT);
    let vs_rel = vs.trim().trim_start_matches("./");
    Ok(repo.join(vs_rel).join(LANCEDB_SUBDIR))
}

fn dir_logical_bytes(root: &Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for ent in rd.flatten() {
            let path = ent.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(meta) = ent.metadata() {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

fn count_uncompacted_versions(table_dir: &Path) -> u32 {
    let versions = table_dir.join("_versions");
    if !versions.is_dir() {
        return 0;
    }
    fs::read_dir(&versions)
        .map(|rd| rd.flatten().filter(|e| e.path().is_file()).count() as u32)
        .unwrap_or(0)
}

fn ann_index_kinds(table_dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let indices = table_dir.join("_indices");
    if indices.is_dir() {
        out.push("lance_indices_dir".into());
        if let Ok(rd) = fs::read_dir(&indices) {
            for ent in rd.flatten() {
                if let Some(name) = ent.file_name().to_str() {
                    if !name.is_empty() {
                        out.push(format!("index:{name}"));
                    }
                }
            }
        }
        out.sort();
        out.dedup();
        return out;
    }
    out
}

fn scan_lance_table(repo: &Path, store_dir: &Path, entry_name: &str) -> Option<Value> {
    let table_dir = store_dir.join(entry_name);
    if !table_dir.is_dir() {
        return None;
    }
    let name = if entry_name.ends_with(".lance") {
        entry_name.to_string()
    } else {
        format!("{entry_name}.lance")
    };
    let table_rel = rel_posix(repo, &table_dir);
    Some(json!({
        "name": name,
        "table_rel": table_rel,
        "uncompacted_versions": count_uncompacted_versions(&table_dir),
        "logical_bytes": dir_logical_bytes(&table_dir),
        "embedding_model": EMBEDDING_MODEL,
        "embedding_dim": EMBEDDING_DIM,
        "ann_indices": ann_index_kinds(&table_dir),
    }))
}

pub fn collect_report(repo: &Path) -> Value {
    let active_provider = match resolve_memory_tool_id(repo, CAP_EVOLUTION_STORE) {
        Ok(id) => json!(id),
        Err(msg) => {
            return json!({
                "schema_version": SCHEMA_VERSION,
                "success": true,
                "output_schema": { "$id": SCHEMA_ID },
                "active_provider": Value::Null,
                "provider_resolution_error": msg,
                "store": { "present": false, "probe": "filesystem_metadata" },
                "tables": [],
                "aggregate": {
                    "table_count": 0,
                    "total_logical_bytes": 0,
                    "total_uncompacted_versions": 0,
                },
            });
        }
    };

    let store_dir = match resolve_lancedb_store_dir(repo) {
        Ok(p) => p,
        Err(msg) => {
            return json!({
                "schema_version": SCHEMA_VERSION,
                "success": true,
                "output_schema": { "$id": SCHEMA_ID },
                "active_provider": active_provider,
                "store": { "present": false, "probe": "filesystem_metadata", "config_error": msg },
                "tables": [],
                "aggregate": {
                    "table_count": 0,
                    "total_logical_bytes": 0,
                    "total_uncompacted_versions": 0,
                },
            });
        }
    };

    let present = store_dir.is_dir();
    let store_rel = rel_posix(repo, &store_dir);
    let mut tables: Vec<Value> = Vec::new();
    if present {
        if let Ok(rd) = fs::read_dir(&store_dir) {
            let mut names: Vec<String> = rd
                .flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .collect();
            names.sort();
            for name in names {
                let path = store_dir.join(&name);
                if !path.is_dir() {
                    continue;
                }
                if !name.ends_with(".lance") {
                    continue;
                }
                if let Some(row) = scan_lance_table(repo, &store_dir, &name) {
                    tables.push(row);
                }
            }
        }
    }

    let total_logical_bytes: u64 = tables
        .iter()
        .filter_map(|t| t.get("logical_bytes").and_then(|v| v.as_u64()))
        .sum();
    let total_uncompacted: u64 = tables
        .iter()
        .filter_map(|t| t.get("uncompacted_versions").and_then(|v| v.as_u64()))
        .sum();

    json!({
        "schema_version": SCHEMA_VERSION,
        "success": true,
        "output_schema": { "$id": SCHEMA_ID },
        "active_provider": active_provider,
        "store": {
            "present": present,
            "store_rel": store_rel,
            "probe": "filesystem_metadata",
        },
        "tables": tables,
        "aggregate": {
            "table_count": tables.len(),
            "total_logical_bytes": total_logical_bytes,
            "total_uncompacted_versions": total_uncompacted,
        },
    })
}

fn emit(repo: &Path, body: Value) -> ! {
    let sanitized = sanitize_value(repo, body);
    let raw = serde_json::to_string(&sanitized).unwrap_or_default();
    if json_has_absolute_host_paths(&raw) {
        eprintln!("DA2_HOST_PATH_VIOLATION en memory-store-status");
        process::exit(1);
    }
    println!("{raw}");
    process::exit(0);
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    if !args.iter().any(|a| a == "--json") {
        eprintln!("memory-store-status requiere --json");
        return 1;
    }
    let body = collect_report(repo);
    emit(repo, body);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture_repo(store_rel: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/capability-bindings.md"),
            r#"---
name: capability-bindings
bindings:
  - capability_id: "memory:evolution-store"
    contract: "memory.evolution_store"
    provider: "tool:lancedb-memory-adapter"
  - capability_id: "memory:pref-vector"
    contract: "memory.pref_vector"
    provider: "tool:lancedb-memory-adapter"
  - capability_id: "memory:thought-graph"
    contract: "memory.thought_graph"
    provider: "tool:lancedb-memory-adapter"
---
"#,
        )
        .unwrap();
        let body = format!(
            "{{\"capability_di\":{{\"bindings\":\"SddIA/core/capability-bindings.md\"}},\"paths\":{{\"lancedbStore\":\"{store_rel}\"}}}}"
        );
        fs::write(repo.join("SddIA/core/cumulo.paths.json"), body).unwrap();
        dir
    }

    #[test]
    fn absent_store_is_success_with_empty_tables() {
        let store_rel = ".SddIA/vector_store/lancedb_missing";
        let dir = fixture_repo(store_rel);
        let body = collect_report(dir.path());
        assert_eq!(body["success"], true);
        assert_eq!(body["store"]["present"], false);
        assert!(body["tables"].as_array().unwrap().is_empty());
        assert_eq!(
            body["active_provider"].as_str(),
            Some("lancedb-memory-adapter")
        );
    }

    #[test]
    fn scans_lance_table_metadata() {
        let store_rel = ".SddIA/vector_store/lancedb";
        let dir = fixture_repo(store_rel);
        let repo = dir.path();
        let table = repo.join(store_rel).join("evolution.lance");
        fs::create_dir_all(table.join("_versions")).unwrap();
        let manifest = table.join("_versions").join("1.manifest");
        fs::write(&manifest, "{}").unwrap();
        assert!(
            manifest
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .len()
                <= 128
        );
        let body = collect_report(repo);
        assert_eq!(body["success"], true);
        assert_eq!(body["store"]["present"], true);
        let tables = body["tables"].as_array().unwrap();
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0]["name"], "evolution.lance");
        assert_eq!(tables[0]["uncompacted_versions"], 1);
        assert_eq!(tables[0]["embedding_dim"], 384);
        assert!(tables[0]["logical_bytes"].as_u64().unwrap() > 0);
    }

    #[test]
    fn cargo_toml_has_no_store_deps() {
        let manifest = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"));
        for forbidden in ["lancedb", "arrow", "tokio"] {
            let hit = manifest.lines().any(|line| {
                let t = line.trim();
                !t.starts_with('#') && t.contains(forbidden)
            });
            assert!(!hit, "Cargo.toml de sddia-qa no debe declarar {forbidden}");
        }
    }

    #[test]
    fn io_contract_ssot_nonempty() {
        assert!(crate::capabilities_manifest::qa_command_slugs().contains(&"memory-store-status"));
        // Paridad con brazo `qa_io_contracts_ssot("memory-store-status")` en capabilities_manifest.
        assert_eq!(SCHEMA_ID, "sddia.qa.memory-store-status.output/1.0.0");
        assert!(!SCHEMA_ID.is_empty());
    }

    #[test]
    fn serialized_report_has_no_absolute_host_paths() {
        let store_rel = ".SddIA/vector_store/lancedb_missing";
        let dir = fixture_repo(store_rel);
        let body = collect_report(dir.path());
        let sanitized = sanitize_value(dir.path(), body.clone());
        let raw = serde_json::to_string(&sanitized).unwrap();
        assert!(!json_has_absolute_host_paths(&raw));
        assert_eq!(body["store"]["probe"], "filesystem_metadata");
    }
}
