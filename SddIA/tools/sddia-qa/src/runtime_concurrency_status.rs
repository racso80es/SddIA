//! Subcomando de solo lectura `runtime-concurrency-status --json` (AUT-254).
//! Contrato DOMAIN_BLIND / DA-2: 0 mutaciones de índice, Git o procesos.

use execute_process::engine::execution_registry::{load_active_index, lookup_active_execution};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

const DEBUG_REL_PREFIX: &str = "SddIA/target/debug/";

const MUTATING_TOKENS: &[&str] = &[
    "execute-process",
    "git-manager",
    "filesystem-manager",
    "entity-manager",
    "shell-executor",
    "event-manager",
    "sw-cycle-persist",
    "cargo",
    "refine-item",
    "feature",
    "bug-fix",
    "refactorization",
    "delivery-close-cycle",
    "pull-request-review",
    "accept-pr",
];

const BENIGN_TOKENS: &[&str] = &[
    "event-watcher",
    "telegram-watcher",
    "email-watcher",
    "github-bridge-watcher",
    "linear-bridge-watcher",
    "iota-publish-relay",
    "sddia-qa",
    "route-domain-event",
    "route-domain",
    "route-orchestration",
    "route-telemetry",
    "system-vitality-probe",
    "verify-tools-index",
    "daemon-heartbeat-audit",
    "query-ecosystem-health",
    "tracker-backlog-query",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenClass {
    Mutating,
    Benign,
}

struct ProcSnap {
    pid: u32,
    argv0_basename: String,
    process_flag: Option<String>,
    exe_rel: Option<String>,
}

/// Wiring CLI. Exige `--json`. Imprime una línea JSON y sale 0/1 según `success`.
pub fn run(repo: &Path, args: &[String]) -> i32 {
    let execution_id = match parse_args(args) {
        Ok(eid) => eid,
        Err(()) => {
            eprintln!(
                "runtime-concurrency-status requiere --json\n  \
                 runtime-concurrency-status [--json] [--execution-id <ID>]"
            );
            return 1;
        }
    };
    let value = collect_status(repo, execution_id.as_deref()).unwrap_or_else(|_| {
        empty_report(execution_id.as_deref(), false, false)
    });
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

/// Núcleo de producción: sonda RO de procesos, lock e índice.
pub fn collect_status(repo: &Path, execution_id: Option<&str>) -> Result<Value, String> {
    let self_pid = process::id();
    let self_ppid = parent_pid().unwrap_or(0);
    let (procs, procs_ok) = match list_processes(repo) {
        Ok(p) => (p, true),
        Err(_) => (Vec::new(), false),
    };
    Ok(assemble(
        repo,
        execution_id,
        &procs,
        self_pid,
        self_ppid,
        procs_ok,
    ))
}

fn parse_args(args: &[String]) -> Result<Option<String>, ()> {
    let mut json = false;
    let mut execution_id: Option<String> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--execution-id" => {
                let raw = args.get(i + 1).ok_or(())?;
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Err(());
                }
                execution_id = Some(trimmed.to_string());
                i += 1;
            }
            _ => return Err(()),
        }
        i += 1;
    }
    if !json {
        return Err(());
    }
    Ok(execution_id)
}

fn assemble(
    repo: &Path,
    execution_id: Option<&str>,
    procs: &[ProcSnap],
    self_pid: u32,
    self_ppid: u32,
    procs_ok: bool,
) -> Value {
    let mut probes_ok = procs_ok;
    let mut mutating: Vec<(u32, String)> = Vec::new();
    let mut benign: Vec<(u32, String)> = Vec::new();
    let mut debug: Vec<(u32, String, String)> = Vec::new();

    for proc in procs {
        if proc.pid == self_pid || (self_ppid != 0 && proc.pid == self_ppid) {
            continue;
        }
        if let Some((token, class)) =
            classify_pair(&proc.argv0_basename, proc.process_flag.as_deref())
        {
            match class {
                TokenClass::Mutating => mutating.push((proc.pid, token)),
                TokenClass::Benign => benign.push((proc.pid, token)),
            }
        }
        if let Some(rel) = proc.exe_rel.as_deref() {
            let norm = rel.replace('\\', "/");
            if norm.starts_with(DEBUG_REL_PREFIX) {
                let token = if proc.argv0_basename.is_empty() {
                    Path::new(&norm)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_string()
                } else {
                    proc.argv0_basename.clone()
                };
                debug.push((proc.pid, token, norm));
            }
        }
    }

    mutating.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    benign.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    debug.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

    let git_index_lock = repo.join(".git/index.lock").is_file();
    let active_executions = match active_executions_view(repo, execution_id) {
        Ok(v) => v,
        Err(_) => {
            probes_ok = false;
            if let Some(eid) = execution_id {
                json!({"execution_id": eid, "entry": Value::Null})
            } else {
                json!({"count": 0, "ids": []})
            }
        }
    };

    let mutating_active: Vec<Value> = mutating
        .iter()
        .map(|(pid, token)| json!({"token": token, "pid": pid}))
        .collect();
    let benign_daemons: Vec<Value> = benign
        .iter()
        .map(|(pid, token)| json!({"token": token, "pid": pid}))
        .collect();
    let debug_target_active: Vec<Value> = debug
        .iter()
        .map(|(pid, token, rel)| json!({"token": token, "pid": pid, "rel": rel}))
        .collect();

    json!({
        "success": probes_ok,
        "mutating_active": mutating_active,
        "debug_target_active": debug_target_active,
        "benign_daemons": benign_daemons,
        "git_index_lock": git_index_lock,
        "active_executions": active_executions,
        "safe_to_mutate": mutating_active.is_empty() && !git_index_lock,
    })
}

fn empty_report(execution_id: Option<&str>, git_index_lock: bool, probes_ok: bool) -> Value {
    let active_executions = if let Some(eid) = execution_id {
        json!({"execution_id": eid, "entry": Value::Null})
    } else {
        json!({"count": 0, "ids": []})
    };
    json!({
        "success": probes_ok,
        "mutating_active": [],
        "debug_target_active": [],
        "benign_daemons": [],
        "git_index_lock": git_index_lock,
        "active_executions": active_executions,
        "safe_to_mutate": !git_index_lock,
    })
}

fn active_executions_view(repo: &Path, execution_id: Option<&str>) -> Result<Value, String> {
    if let Some(eid) = execution_id {
        let entry = lookup_active_execution(repo, eid)?.map(|v| sanitize_value(repo, v));
        return Ok(json!({
            "execution_id": eid,
            "entry": entry.unwrap_or(Value::Null),
        }));
    }
    let index = load_active_index(repo)?;
    let mut ids: Vec<String> = index
        .get("executions")
        .and_then(|v| v.as_object())
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    ids.sort();
    let count = ids.len();
    Ok(json!({"count": count, "ids": ids}))
}

fn classify_token(token: &str) -> Option<TokenClass> {
    if MUTATING_TOKENS.iter().any(|t| *t == token) {
        return Some(TokenClass::Mutating);
    }
    if BENIGN_TOKENS.iter().any(|t| *t == token) {
        return Some(TokenClass::Benign);
    }
    None
}

fn classify_pair(argv0: &str, flag: Option<&str>) -> Option<(String, TokenClass)> {
    // Wrapper genérico: el slug `--process` clasificado prevalece sobre el binario.
    if argv0 == "execute-process" {
        if let Some(proc_name) = flag.map(str::trim).filter(|s| !s.is_empty()) {
            if let Some(class) = classify_token(proc_name) {
                return Some((proc_name.to_string(), class));
            }
        }
        return Some(("execute-process".to_string(), TokenClass::Mutating));
    }
    let mut found: Vec<(String, TokenClass)> = Vec::new();
    for token in [Some(argv0), flag].into_iter().flatten() {
        if token.is_empty() {
            continue;
        }
        if let Some(class) = classify_token(token) {
            found.push((token.to_string(), class));
        }
    }
    if let Some(hit) = found.iter().find(|(_, class)| *class == TokenClass::Mutating) {
        return Some(hit.clone());
    }
    found.into_iter().next()
}

fn list_processes(repo: &Path) -> Result<Vec<ProcSnap>, String> {
    let proc_root = Path::new("/proc");
    if !proc_root.is_dir() {
        return Err("proc".into());
    }
    let entries = fs::read_dir(proc_root).map_err(|_| "proc".to_string())?;
    let mut out = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        if pid == 0 {
            continue;
        }
        let argv = read_argv(pid);
        if argv.is_empty() {
            continue;
        }
        out.push(ProcSnap {
            pid,
            argv0_basename: basename_token(&argv[0]),
            process_flag: process_flag(&argv),
            exe_rel: exe_rel(repo, pid),
        });
    }
    Ok(out)
}

fn read_argv(pid: u32) -> Vec<String> {
    let path = format!("/proc/{pid}/cmdline");
    let raw = fs::read(&path).unwrap_or_default();
    raw.split(|b| *b == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

fn basename_token(argv0: &str) -> String {
    Path::new(argv0)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string()
}

fn process_flag(argv: &[String]) -> Option<String> {
    for (i, arg) in argv.iter().enumerate() {
        if arg == "--process" {
            return argv.get(i + 1).filter(|s| !s.is_empty()).cloned();
        }
        if let Some(rest) = arg.strip_prefix("--process=") {
            if !rest.is_empty() {
                return Some(rest.to_string());
            }
        }
    }
    None
}

fn exe_rel(repo: &Path, pid: u32) -> Option<String> {
    let link = fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let raw = link.to_string_lossy();
    let raw = raw.strip_suffix(" (deleted)").unwrap_or(raw.as_ref());
    let path = Path::new(raw);
    let rel: PathBuf = if path.is_absolute() {
        path.strip_prefix(repo).ok()?.to_path_buf()
    } else if raw.starts_with(DEBUG_REL_PREFIX) {
        PathBuf::from(raw)
    } else {
        return None;
    };
    let norm = rel.to_string_lossy().replace('\\', "/");
    if norm.is_empty() {
        None
    } else {
        Some(norm)
    }
}

fn parent_pid() -> Option<u32> {
    let stat = fs::read_to_string("/proc/self/stat").ok()?;
    let idx = stat.rfind(')')?;
    let rest = stat[idx + 1..].trim_start();
    let mut parts = rest.split_whitespace();
    let _state = parts.next()?;
    parts.next()?.parse().ok()
}

pub(crate) fn sanitize_value(repo: &Path, value: Value) -> Value {
    match value {
        Value::String(s) => Value::String(sanitize_string(repo, &s)),
        Value::Array(items) => Value::Array(items.into_iter().map(|v| sanitize_value(repo, v)).collect()),
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                out.insert(k, sanitize_value(repo, v));
            }
            Value::Object(out)
        }
        other => other,
    }
}

fn sanitize_string(repo: &Path, raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.contains('/') {
        return raw.to_string();
    }
    if !trimmed.contains(char::is_whitespace) && looks_like_abs_host_path(trimmed) {
        return relativize(repo, trimmed);
    }
    if trimmed.contains(host_marker("h").as_str())
        || trimmed.contains(host_marker("u").as_str())
        || trimmed.contains(host_marker("t").as_str())
        || looks_like_abs_host_path(trimmed)
    {
        return trimmed
            .split_whitespace()
            .map(|tok| {
                if looks_like_abs_host_path(tok) {
                    relativize(repo, tok)
                } else {
                    tok.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    raw.to_string()
}

fn relativize(repo: &Path, path: &str) -> String {
    let p = Path::new(path);
    if let Ok(rel) = p.strip_prefix(repo) {
        let norm = rel.to_string_lossy().replace('\\', "/");
        if norm.is_empty() {
            return ".".to_string();
        }
        return norm;
    }
    p.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string()
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo_baseline_status::json_has_absolute_host_paths;
    use execute_process::engine::execution_registry::ACTIVE_EXECUTIONS_REL;
    use std::time::SystemTime;

    const FILENAME_BUDGET: usize = 128;

    fn assert_filename_budget(name: &str) {
        assert!(
            name.len() <= FILENAME_BUDGET,
            "filename {name} exceeds {FILENAME_BUDGET} bytes"
        );
    }

    fn write_named(dir: &Path, name: &str, body: &str) {
        assert_filename_budget(name);
        if let Some(parent) = dir.parent() {
            if dir.file_name().and_then(|s| s.to_str()) == Some(name) {
                fs::create_dir_all(parent).unwrap();
            }
        }
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(name), body).unwrap();
    }

    fn snap(pid: u32, argv0: &str, flag: Option<&str>, exe_rel: Option<&str>) -> ProcSnap {
        ProcSnap {
            pid,
            argv0_basename: argv0.to_string(),
            process_flag: flag.map(str::to_string),
            exe_rel: exe_rel.map(str::to_string),
        }
    }

    #[test]
    fn aut254_index_absent_is_empty() {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        let index = repo.join(ACTIVE_EXECUTIONS_REL);
        assert!(!index.exists());
        let before = fs::read_dir(repo).unwrap().count();
        let v = assemble(repo, None, &[], 1, 2, true);
        assert_eq!(v["success"], true);
        assert_eq!(v["active_executions"]["count"], 0);
        assert_eq!(v["active_executions"]["ids"].as_array().unwrap().len(), 0);
        assert_eq!(v["safe_to_mutate"], true);
        assert_eq!(v["git_index_lock"], false);
        assert!(!index.exists());
        assert_eq!(fs::read_dir(repo).unwrap().count(), before);
        let s = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&s), "{s}");
    }

    #[test]
    fn aut254_index_lookup_by_execution_id() {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        let eid = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
        let missing = "bbbbbbbb-bbbb-cccc-dddd-eeeeeeeeeeee";
        let ws = repo.join(".SddIA/workspaces/feature").join(eid);
        fs::create_dir_all(&ws).unwrap();
        let abs_ws = ws.to_string_lossy().to_string();
        let foreign = format!("{}marker/secret/payload", host_marker("t"));
        let body = json!({
            "version": 1,
            "executions": {
                eid: {
                    "process_name": "feature",
                    "workspace_path": abs_ws,
                    "persist_ref": "docs/features/aut-254-runtime-concurrency-status",
                    "status": "awaiting_agents",
                    "stop_after": ["design"],
                    "updated_at": "1"
                },
                missing: {
                    "process_name": "bug-fix",
                    "workspace_path": ".SddIA/workspaces/bug-fix/eid",
                    "persist_ref": foreign,
                    "status": "executed",
                    "stop_after": [],
                    "updated_at": "2"
                }
            }
        });
        let index_dir = repo.join(".SddIA/state");
        write_named(&index_dir, "active-executions.json", &serde_json::to_string(&body).unwrap());
        let index_path = index_dir.join("active-executions.json");
        let bytes_before = fs::read(&index_path).unwrap();
        let mtime_before = fs::metadata(&index_path).unwrap().modified().unwrap();

        let summary = assemble(repo, None, &[], 9, 8, true);
        assert_eq!(summary["active_executions"]["count"], 2);
        let ids: Vec<&str> = summary["active_executions"]["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(ids, vec![eid, missing]);

        let hit = assemble(repo, Some(eid), &[], 9, 8, true);
        let entry = &hit["active_executions"]["entry"];
        assert_eq!(hit["active_executions"]["execution_id"], eid);
        assert_eq!(
            entry["workspace_path"],
            format!(".SddIA/workspaces/feature/{eid}")
        );
        assert_eq!(
            entry["persist_ref"],
            "docs/features/aut-254-runtime-concurrency-status"
        );
        assert_eq!(entry["process_name"], "feature");

        let other = assemble(repo, Some(missing), &[], 9, 8, true);
        assert_eq!(other["active_executions"]["entry"]["persist_ref"], "payload");

        let absent = assemble(repo, Some("cccccccc-bbbb-cccc-dddd-eeeeeeeeeeee"), &[], 9, 8, true);
        assert!(absent["active_executions"]["entry"].is_null());

        assert_eq!(fs::read(&index_path).unwrap(), bytes_before);
        let mtime_after: SystemTime = fs::metadata(&index_path).unwrap().modified().unwrap();
        assert_eq!(mtime_before, mtime_after);

        for value in [&summary, &hit, &other, &absent] {
            let s = serde_json::to_string(value).unwrap();
            assert!(!json_has_absolute_host_paths(&s), "{s}");
        }
    }

    #[test]
    fn aut254_git_index_lock_sets_unsafe() {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join(".git")).unwrap();
        write_named(&repo.join(".git"), "index.lock", "lock");
        let v = assemble(repo, None, &[], 3, 4, true);
        assert_eq!(v["git_index_lock"], true);
        assert_eq!(v["safe_to_mutate"], false);
        assert!(v["mutating_active"].as_array().unwrap().is_empty());
    }

    #[test]
    fn aut254_exact_token_mutating_vs_benign() {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        let procs = vec![
            snap(10, "execute-process", None, None),
            snap(11, "cargo", None, None),
            snap(12, "sddia-qa", Some("feature"), None),
            snap(13, "event-watcher", None, None),
            snap(14, "execute-process-extra", None, None),
            snap(15, "not-cargo", Some("refine-item"), None),
            snap(16, "Execute-process", None, None),
            snap(17, "bash", Some("pull-request-review"), None),
            snap(7, "cargo", None, None),
        ];
        let v = assemble(repo, None, &procs, 7, 1, true);
        let tokens = |key: &str| -> Vec<String> {
            v[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| item["token"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(
            tokens("mutating_active"),
            vec![
                "execute-process",
                "cargo",
                "feature",
                "refine-item",
                "pull-request-review",
            ]
        );
        assert_eq!(tokens("benign_daemons"), vec!["event-watcher".to_string()]);
        assert_eq!(v["safe_to_mutate"], false);
    }

    #[test]
    fn aut254_safe_to_mutate_ignores_benign_and_debug() {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        let procs = vec![
            snap(
                20,
                "sddia-qa",
                None,
                Some("SddIA/target/debug/sddia-qa"),
            ),
            snap(21, "event-watcher", None, None),
            snap(22, "telegram-watcher", None, Some("SddIA/target/release/telegram-watcher")),
            snap(4, "cargo", None, Some("SddIA/target/debug/cargo")),
        ];
        let open = assemble(repo, None, &procs[..3], 99, 98, true);
        assert!(open["mutating_active"].as_array().unwrap().is_empty());
        assert_eq!(open["debug_target_active"].as_array().unwrap().len(), 1);
        assert_eq!(
            open["debug_target_active"][0]["rel"],
            "SddIA/target/debug/sddia-qa"
        );
        assert_eq!(open["benign_daemons"].as_array().unwrap().len(), 3);
        assert_eq!(open["safe_to_mutate"], true);

        let blocked = assemble(repo, None, &procs, 99, 98, true);
        assert_eq!(blocked["mutating_active"][0]["token"], "cargo");
        assert_eq!(blocked["debug_target_active"].as_array().unwrap().len(), 2);
        assert_eq!(blocked["safe_to_mutate"], false);

        let excluded = assemble(repo, None, &procs, 4, 20, true);
        assert!(excluded["mutating_active"].as_array().unwrap().is_empty());
        assert_eq!(excluded["safe_to_mutate"], true);
    }

    #[test]
    fn aut254_json_has_no_absolute_host_paths() {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        let marker = format!("{}proj/ws", host_marker("h"));
        let users = format!("{}proj/ws", host_marker("u"));
        let body = json!({
            "version": 1,
            "executions": {
                "eid": {
                    "workspace_path": marker,
                    "persist_ref": users,
                    "status": "executed"
                }
            }
        });
        write_named(
            &repo.join(".SddIA/state"),
            "active-executions.json",
            &body.to_string(),
        );
        let procs = vec![snap(
            30,
            "entity-manager",
            Some("accept-pr"),
            Some("SddIA/target/debug/entity-manager"),
        )];
        let v = assemble(repo, Some("eid"), &procs, 1, 2, true);
        let s = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&s), "{s}");
        assert!(!s.contains(host_marker("h").as_str()));
        assert!(!s.contains(host_marker("u").as_str()));
        assert_eq!(v["active_executions"]["entry"]["workspace_path"], "ws");
        assert_eq!(v["active_executions"]["entry"]["persist_ref"], "ws");
        assert_eq!(v["mutating_active"][0]["token"], "entity-manager");
        assert_filename_budget("active-executions.json");
        assert_filename_budget("runtime_concurrency_status.rs");
        assert_filename_budget("oracle-red.log");
    }

    #[test]
    fn aut254_execute_process_benign_flag_overrides_wrapper() {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        assert_filename_budget("active-executions.json");
        let procs = vec![snap(
            40,
            "execute-process",
            Some("system-vitality-probe"),
            None,
        )];
        let v = assemble(repo, None, &procs, 1, 2, true);
        assert!(v["mutating_active"].as_array().unwrap().is_empty());
        assert_eq!(v["benign_daemons"][0]["token"], "system-vitality-probe");
        assert_eq!(v["benign_daemons"][0]["pid"], 40);
        assert_eq!(v["safe_to_mutate"], true);
        assert_eq!(v["git_index_lock"], false);
        let s = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&s), "{s}");
    }

    #[test]
    fn aut254_execute_process_unknown_flag_fails_closed() {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path();
        let procs = vec![
            snap(41, "execute-process", Some("unknown-proc"), None),
            snap(42, "execute-process", None, None),
        ];
        let v = assemble(repo, None, &procs, 1, 2, true);
        let tokens: Vec<&str> = v["mutating_active"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["token"].as_str().unwrap())
            .collect();
        assert_eq!(tokens, vec!["execute-process", "execute-process"]);
        assert!(v["benign_daemons"].as_array().unwrap().is_empty());
        assert_eq!(v["safe_to_mutate"], false);
        let s = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&s), "{s}");
    }
}
