//! `verify-tools-index` — texto retrocompatible y `--json` (AUT-257).

use regex::Regex;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

const EXCLUDE_STEMS: &[&str] = &["index", "tools-contract", "README"];
const EXCLUDE_SUFFIXES: &[&str] = &["-contract.md"];
const LEGACY_LOCAL_DIRNAME: &str = "Tools";
/// Basenames que el walk de legacy no debe atravesar (AUT-266).
const PRUNE_DIR_STEMS: &[&str] = &["target", ".git", "node_modules"];

struct Audit {
    text: Vec<String>,
    findings: Vec<Value>,
    definitions_count: u64,
    index_count: u64,
}

fn is_tool_definition(path: &Path) -> bool {
    if path.extension().and_then(|e| e.to_str()) != Some("md") {
        return false;
    }
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if EXCLUDE_STEMS.contains(&stem) {
        return false;
    }
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if EXCLUDE_SUFFIXES.iter().any(|s| name.ends_with(s)) {
        return false;
    }
    true
}

fn scan_definitions(tools_dir: &Path) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    let Ok(rd) = fs::read_dir(tools_dir) else {
        return out;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_file() && is_tool_definition(&path) {
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                out.insert(name.to_string());
            }
        }
    }
    out
}

fn parse_index_filenames(index_path: &Path) -> std::collections::HashSet<String> {
    let Ok(text) = fs::read_to_string(index_path) else {
        return std::collections::HashSet::new();
    };
    let re_backtick = Regex::new(r"`([^`]+)`").expect("regex");
    let re_table_rule = Regex::new(r"^\|\s*[-:]+").unwrap();
    let mut in_catalog = false;
    let mut indexed = std::collections::HashSet::new();
    for line in text.lines() {
        if line.contains("## Catálogo") || line.contains("## Catalogo") {
            in_catalog = true;
            continue;
        }
        if in_catalog && line.starts_with("## ") && !line.contains("Catálogo") && !line.contains("Catalogo")
        {
            break;
        }
        if !in_catalog || !line.trim().starts_with('|') {
            continue;
        }
        if re_table_rule.is_match(line) {
            continue;
        }
        if line.contains("Archivo fuente") || line.trim() == "| name |" {
            continue;
        }
        let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
        let cells: Vec<_> = inner.split('|').map(str::trim).filter(|s| !s.is_empty()).collect();
        if cells.is_empty() {
            continue;
        }
        let first = cells[0];
        let token = if let Some(caps) = re_backtick.captures(first) {
            caps[1].to_string()
        } else {
            first.to_string()
        };
        if token.is_empty() || token.eq_ignore_ascii_case("archivo fuente") || token == "name" {
            continue;
        }
        let name = if token.ends_with(".md") {
            token
        } else {
            format!("{token}.md")
        };
        indexed.insert(name);
    }
    indexed
}

fn sanitize_token(tok: &str) -> String {
    let wrapped = format!("\"{tok}\"");
    if tok.starts_with('/') || crate::repo_baseline_status::json_has_absolute_host_paths(&wrapped) {
        tok.rsplit('/').next().unwrap_or("token").to_string()
    } else {
        tok.to_string()
    }
}

fn rel_token(repo: &Path, path: &Path) -> String {
    let rel = path
        .strip_prefix(repo)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    sanitize_token(&rel)
}

fn push_finding(audit: &mut Audit, scope: &str, kind: &str, path_or_name: String) {
    audit.findings.push(json!({
        "scope": scope,
        "kind": kind,
        "path_or_name": sanitize_token(&path_or_name),
    }));
}

/// AUT-266: no recursar en árboles pesados/irrelevantes durante el audit legacy.
fn should_prune_walk_dir(path: &Path) -> bool {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if PRUNE_DIR_STEMS.contains(&name) {
        return true;
    }
    if name == "workspaces" {
        let parent = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("");
        return parent == ".SddIA";
    }
    false
}

fn audit_legacy_tools_dirs(repo: &Path, audit: &mut Audit) {
    fn walk(dir: &Path, repo: &Path, audit: &mut Audit) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().and_then(|s| s.to_str()) == Some(".SddIA") {
                    if let Ok(names) = fs::read_dir(&path) {
                        for child in names.flatten() {
                            if child.file_name().to_string_lossy() == LEGACY_LOCAL_DIRNAME {
                                let legacy = child.path();
                                let expected = path.join("tools");
                                audit.text.push(format!(
                                    "Violación de Simetría Fractal: {} — exigido `{}` en minúscula estricta",
                                    legacy.display(),
                                    expected.display()
                                ));
                                push_finding(
                                    audit,
                                    "legacy",
                                    "fractal_legacy",
                                    rel_token(repo, &legacy),
                                );
                            }
                        }
                    }
                }
                if should_prune_walk_dir(&path) {
                    continue;
                }
                walk(&path, repo, audit);
            }
        }
    }
    walk(repo, repo, audit);
}

fn audit_scope(repo: &Path, label: &str, tools_dir: &Path, index_path: &Path, audit: &mut Audit) {
    let dir_ok = tools_dir.is_dir();
    let idx_ok = index_path.is_file();
    if dir_ok {
        audit.definitions_count += scan_definitions(tools_dir).len() as u64;
    }
    if idx_ok {
        audit.index_count += parse_index_filenames(index_path).len() as u64;
    }
    if !dir_ok && !idx_ok {
        return;
    }
    if idx_ok && !dir_ok {
        audit.text.push(format!(
            "{label}: index exists but directory missing: {}",
            tools_dir.display()
        ));
        push_finding(audit, label, "index_without_dir", rel_token(repo, tools_dir));
        return;
    }
    if dir_ok && !idx_ok {
        audit.text.push(format!(
            "{label}: definitions present but index missing: {}",
            index_path.display()
        ));
        push_finding(audit, label, "dir_without_index", rel_token(repo, index_path));
        return;
    }
    let on_disk = scan_definitions(tools_dir);
    let in_index = parse_index_filenames(index_path);
    let mut orphans: Vec<_> = on_disk.difference(&in_index).cloned().collect();
    orphans.sort();
    for name in orphans {
        audit.text.push(format!(
            "{label}: orphan file (not in index): {}/{}",
            tools_dir.display(),
            name
        ));
        push_finding(
            audit,
            label,
            "orphan_file",
            format!("{}/{}", rel_token(repo, tools_dir), name),
        );
    }
    let mut missing: Vec<_> = in_index.difference(&on_disk).cloned().collect();
    missing.sort();
    for name in missing {
        audit.text.push(format!("{label}: orphan index row (no file): {name}"));
        push_finding(audit, label, "orphan_index_row", name);
    }
}

fn audit(repo: &Path) -> Audit {
    let mut audit = Audit {
        text: Vec::new(),
        findings: Vec::new(),
        definitions_count: 0,
        index_count: 0,
    };
    audit_legacy_tools_dirs(repo, &mut audit);
    let core_dir = repo.join("SddIA/tools");
    audit_scope(repo, "core", &core_dir, &core_dir.join("index.md"), &mut audit);
    let local_dir = repo.join(".SddIA/tools");
    let local_index = repo.join(".SddIA/tools/index.md");
    if local_index.is_file() || local_dir.is_dir() {
        audit_scope(repo, "local", &local_dir, &local_index, &mut audit);
    }
    let kind_report = crate::gate_capsule_kind::scan_repo(repo);
    for v in kind_report.violations {
        audit.text.push(format!(
            "capsule-kind-mismatch: {}:{} '{}' catalogado como '{}' pero invocado como '{}'",
            v.path, v.line, v.capsule, v.catalog_kind, v.invoked_as
        ));
        push_finding(
            &mut audit,
            "capsule-kind",
            "capsule_kind_mismatch",
            format!("{}:{}", v.path, v.capsule),
        );
    }
    audit
}

/// Informe JSON: `success`, conteos y `findings` con tokens relativos (DA-2).
pub fn collect_report(repo: &Path) -> Value {
    let audit = audit(repo);
    let findings_count = audit.findings.len() as u64;
    json!({
        "success": findings_count == 0,
        "definitions_count": audit.definitions_count,
        "index_count": audit.index_count,
        "findings_count": findings_count,
        "findings": audit.findings,
    })
}

/// `json_out`: JSON puro por stdout y silencio en stderr. Sin flag: texto OK/FAILED.
pub fn run(repo: &Path, json_out: bool) -> i32 {
    let audit = audit(repo);
    if json_out {
        let findings_count = audit.findings.len() as u64;
        let value = json!({
            "success": findings_count == 0,
            "definitions_count": audit.definitions_count,
            "index_count": audit.index_count,
            "findings_count": findings_count,
            "findings": audit.findings,
        });
        println!(
            "{}",
            serde_json::to_string(&value).unwrap_or_else(|_| "{}".into())
        );
        return if findings_count == 0 { 0 } else { 1 };
    }
    if audit.text.is_empty() {
        println!("verify-tools-index: OK");
        0
    } else {
        eprintln!("verify-tools-index: FAILED");
        for e in audit.text {
            eprintln!("{e}");
        }
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn assert_filename_budget(name: &str) {
        assert!(name.len() <= 128, "filename exceeds 128 bytes");
    }

    fn write_named(dir: &Path, name: &str, body: &str) {
        assert_filename_budget(name);
        fs::write(dir.join(name), body).unwrap();
    }

    fn catalog(names: &[&str]) -> String {
        let mut body = String::from("## Catálogo\n\n| Archivo fuente | nota |\n| --- | --- |\n");
        for name in names {
            body.push_str(&format!("| `{name}` | row |\n"));
        }
        body
    }

    fn seed_tools(repo: &Path, indexed: &[&str], extra: &[&str]) {
        let tools = repo.join("SddIA/tools");
        fs::create_dir_all(&tools).unwrap();
        write_named(&tools, "index.md", &catalog(indexed));
        for name in indexed.iter().chain(extra.iter()) {
            write_named(&tools, name, "---\nid: fixture\n---\n\n# fixture\n");
        }
    }

    fn plant_legacy_tools(under: &Path) {
        let legacy = under.join(".SddIA").join(LEGACY_LOCAL_DIRNAME);
        fs::create_dir_all(&legacy).unwrap();
        write_named(&legacy, "dummy.md", "# fixture\n");
    }

    fn legacy_findings(report: &Value) -> Vec<&Value> {
        report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|f| {
                f["scope"] == "legacy" && f["kind"] == "fractal_legacy"
            })
            .collect()
    }

    #[test]
    fn aut257_verify_tools_index_json_ok() {
        let tmp = tempfile::tempdir().unwrap();
        seed_tools(tmp.path(), &["listed.md"], &[]);
        let report = collect_report(tmp.path());
        assert_eq!(report["success"], true);
        assert_eq!(report["findings_count"], 0);
        assert_eq!(report["definitions_count"], 1);
        assert_eq!(report["index_count"], 1);
        assert!(report["findings"].as_array().unwrap().is_empty());
        let raw = serde_json::to_string(&report).unwrap();
        assert!(!crate::repo_baseline_status::json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut257_verify_tools_index_json_mismatch() {
        let tmp = tempfile::tempdir().unwrap();
        seed_tools(tmp.path(), &["listed.md"], &["extra.md"]);
        let report = collect_report(tmp.path());
        assert_eq!(report["success"], false);
        assert!(report["findings_count"].as_u64().unwrap() >= 1);
        let raw = serde_json::to_string(&report).unwrap();
        assert!(!crate::repo_baseline_status::json_has_absolute_host_paths(&raw));
        let finding = &report["findings"][0];
        let token = finding["path_or_name"].as_str().unwrap();
        assert!(!token.starts_with('/'));
        assert!(token.contains("extra.md"));
    }

    #[test]
    fn aut266_should_prune_walk_dir_stems_and_workspaces() {
        assert!(should_prune_walk_dir(Path::new("target")));
        assert!(should_prune_walk_dir(Path::new(".git")));
        assert!(should_prune_walk_dir(Path::new("node_modules")));
        assert!(should_prune_walk_dir(Path::new("prefix/target")));
        assert!(should_prune_walk_dir(Path::new(".SddIA/workspaces")));
        assert!(!should_prune_walk_dir(Path::new("workspaces")));
        assert!(!should_prune_walk_dir(Path::new("apps/workspaces")));
        assert!(!should_prune_walk_dir(Path::new(".SddIA")));
        assert!(!should_prune_walk_dir(Path::new("apps")));
    }

    #[test]
    fn aut266_prunes_target_git_node_modules() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        seed_tools(repo, &["listed.md"], &[]);

        plant_legacy_tools(&repo.join("target").join("deep"));
        plant_legacy_tools(&repo.join(".git").join("objects"));
        plant_legacy_tools(&repo.join("node_modules").join("pkg"));

        let report = collect_report(repo);
        let legacy = legacy_findings(&report);
        assert!(
            legacy.is_empty(),
            "poda debe omitir Tools bajo target/.git/node_modules: {legacy:?}"
        );
        assert_eq!(report["success"], true);
        let raw = serde_json::to_string(&report).unwrap();
        assert!(!crate::repo_baseline_status::json_has_absolute_host_paths(&raw));
    }

    #[test]
    fn aut266_prunes_sddia_workspaces() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        seed_tools(repo, &["listed.md"], &[]);

        let buried = repo
            .join(".SddIA")
            .join("workspaces")
            .join("bug-fix")
            .join("exec-id");
        plant_legacy_tools(&buried);

        let report = collect_report(repo);
        let legacy = legacy_findings(&report);
        assert!(
            legacy.is_empty(),
            "poda debe omitir Tools bajo .SddIA/workspaces: {legacy:?}"
        );
        assert_eq!(report["success"], true);
    }

    #[test]
    fn aut266_detects_legacy_tools_intact() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        seed_tools(repo, &["listed.md"], &[]);

        plant_legacy_tools(repo);
        plant_legacy_tools(&repo.join("apps").join("foo"));

        let report = collect_report(repo);
        let legacy = legacy_findings(&report);
        assert_eq!(legacy.len(), 2, "esperado 2 fractal_legacy: {legacy:?}");
        for f in &legacy {
            let token = f["path_or_name"].as_str().unwrap();
            assert!(!token.starts_with('/'));
            assert!(token.contains(LEGACY_LOCAL_DIRNAME) || token.contains("Tools"));
        }
        let raw = serde_json::to_string(&report).unwrap();
        assert!(!crate::repo_baseline_status::json_has_absolute_host_paths(&raw));
        assert_eq!(report["success"], false);

        // basename workspaces fuera de .SddIA no se poda
        let mut orphan_ws = PathBuf::from(repo);
        orphan_ws.push("workspaces");
        orphan_ws.push("other");
        plant_legacy_tools(&orphan_ws);
        let report2 = collect_report(repo);
        let legacy2 = legacy_findings(&report2);
        assert!(
            legacy2.len() >= 3,
            "workspaces fuera de .SddIA debe seguir detectando: {legacy2:?}"
        );
    }
}
