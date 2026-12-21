//! AUT-256: subcomando de solo lectura `runtime-proofs-status --json`.
//! Contrato DOMAIN_BLIND / DA-2 — 0 mutaciones de `.SddIA/`, Git o disco.
//!
//! `bak_count`: ficheros regulares del directorio padre de `events.redb` cuyo
//! nombre contiene `.bak` (cubre sufijo `.bak` y `events.redb*.bak`).
//! `reanchor_queue.matching_refs`: sin filtros, igual a `total_entries`;
//! con `--tracker-ref` y/o `--commit`, cuenta entradas cuyo nombre o cuerpo
//! referencia cualquiera de los filtros activos (unión).

use chrono::{DateTime, Utc};
use execute_process::engine::qa_attestation::{self, SCHEMA};
use serde_json::{json, Map, Value};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const REDB_REL: &str = ".SddIA/runtime/events.redb";
const NAME_BUDGET: usize = 128;

struct Filters<'a> {
    tracker_ref: Option<&'a str>,
    commit: Option<&'a str>,
    branch: Option<&'a str>,
}

struct Topology {
    proofs_rel: String,
    reanchor_rel: String,
    cards_rel: String,
    clusters_rel: String,
    redb_rel: String,
}

/// Wiring CLI. Exige `--json`. Imprime una línea JSON y sale 0/1 según `success`.
pub fn run(repo: &Path, args: &[String]) -> i32 {
    let parsed = match parse_args(args) {
        Ok(p) => p,
        Err(()) => {
            eprintln!(
                "runtime-proofs-status requiere --json\n  \
                 runtime-proofs-status [--json] [--tracker-ref <ITEM>] [--commit <SHA>] [--branch <BRANCH>]"
            );
            return 1;
        }
    };
    let value = collect_proofs_status(
        repo,
        parsed.tracker_ref.as_deref(),
        parsed.commit.as_deref(),
        parsed.branch.as_deref(),
    )
    .unwrap_or_else(|_| empty_report(false));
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

/// Núcleo puro testable (sin println).
pub fn collect_proofs_status(
    repo: &Path,
    tracker_ref: Option<&str>,
    commit: Option<&str>,
    branch: Option<&str>,
) -> Result<Value, String> {
    let filters = Filters {
        tracker_ref: sanitize_tracker(tracker_ref),
        commit: sanitize_commit(commit),
        branch: sanitize_branch(branch),
    };
    let topo = load_topology(repo)?;
    let mut success = true;

    let proofs = repo.join(&topo.proofs_rel);
    let pr = read_pr_merged(&proofs, filters.tracker_ref, &mut success);
    let dlt = locate_merkle(&proofs, pr.event_id.as_deref(), filters.commit, &mut success);
    let qa = list_attestations(&proofs, filters.branch, filters.commit, &mut success);
    let cards = card_stat(
        &repo.join(&topo.cards_rel),
        &topo.cards_rel,
        filters.tracker_ref,
        &mut success,
    );
    let clusters = cluster_health(&repo.join(&topo.clusters_rel), &mut success);
    let store = runtime_store(repo, &topo, &filters, &mut success);

    let event_id = json_opt(pr.event_id);
    let merge_hash = json_opt(pr.merge_commit_hash);
    let merged_at = json_opt(pr.merged_at);
    let pr_rel = json_opt(pr.rel);

    Ok(sanitize_value(json!({
        "success": success,
        "pr_merged": {
            "tracker_ref": json_opt(filters.tracker_ref.map(str::to_string)),
            "exists": pr.exists,
            "size_bytes": pr.size_bytes,
            "merge_commit_hash": merge_hash,
            "event_id": event_id,
            "merged_at": merged_at,
            "rel": pr_rel
        },
        "dlt_anchor": dlt,
        "qa_attestations": qa,
        "telemetry_cards": cards,
        "telemetry_clusters": clusters,
        "runtime_store": store
    })))
}

struct Parsed {
    tracker_ref: Option<String>,
    commit: Option<String>,
    branch: Option<String>,
}

fn parse_args(args: &[String]) -> Result<Parsed, ()> {
    let mut json = false;
    let mut tracker_ref = None;
    let mut commit = None;
    let mut branch = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--tracker-ref" | "--commit" | "--branch" => {
                let raw = args.get(i + 1).ok_or(())?;
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Err(());
                }
                match args[i].as_str() {
                    "--tracker-ref" => tracker_ref = Some(trimmed.to_string()),
                    "--commit" => commit = Some(trimmed.to_string()),
                    _ => branch = Some(trimmed.to_string()),
                }
                i += 1;
            }
            _ => return Err(()),
        }
        i += 1;
    }
    if !json {
        return Err(());
    }
    Ok(Parsed {
        tracker_ref,
        commit,
        branch,
    })
}

fn empty_report(success: bool) -> Value {
    json!({
        "success": success,
        "pr_merged": {
            "tracker_ref": Value::Null,
            "exists": false,
            "size_bytes": 0,
            "merge_commit_hash": Value::Null,
            "event_id": Value::Null,
            "merged_at": Value::Null,
            "rel": Value::Null
        },
        "dlt_anchor": {
            "found": false,
            "lookup": Value::Null,
            "rel": Value::Null,
            "merkle_anchored": false,
            "merkle_root": Value::Null,
            "transaction_digest": Value::Null,
            "event_id": Value::Null,
            "merge_commit_hash": Value::Null
        },
        "qa_attestations": { "count": 0, "names": [], "items": [] },
        "telemetry_cards": {
            "tracker_ref": Value::Null,
            "exists": false,
            "size_bytes": 0,
            "rel": Value::Null
        },
        "telemetry_clusters": {
            "count": 0,
            "max_name_bytes": 0,
            "within_128_bytes": true,
            "offenders": []
        },
        "runtime_store": {
            "events_redb": { "exists": false, "size_bytes": 0, "rel": REDB_REL },
            "bak_count": 0,
            "reanchor_queue": {
                "total_entries": 0,
                "matching_refs": 0,
                "rel": Value::Null
            }
        }
    })
}

fn load_topology(repo: &Path) -> Result<Topology, String> {
    let path = repo.join("SddIA/core/cumulo.paths.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("cumulo.paths.json: {e}"))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("cumulo.paths.json: {e}"))?;
    let proofs_rel = require_rel(&value, &["eda_instance", "proofs"])?;
    let reanchor_rel = require_rel(&value, &["eda_instance", "dlt_reanchor"])?;
    let tele = require_rel(&value, &["paths", "telemetryRoot"])?;
    let cards = require_rel(&value, &["paths", "telemetryCardsRel"])?;
    let clusters = require_rel(&value, &["paths", "telemetryClustersRel"])?;
    let redb_rel = optional_rel(&value, &["eda_instance", "events_redb"])
        .or_else(|| optional_rel(&value, &["paths", "eventsRedb"]))
        .unwrap_or_else(|| REDB_REL.to_string());
    reject_abs_rel(&redb_rel)?;
    Ok(Topology {
        proofs_rel,
        reanchor_rel,
        cards_rel: join_rel(&tele, &cards),
        clusters_rel: join_rel(&tele, &clusters),
        redb_rel,
    })
}

fn require_rel(root: &Value, path: &[&str]) -> Result<String, String> {
    match optional_rel(root, path) {
        Some(v) => {
            reject_abs_rel(&v)?;
            Ok(v)
        }
        None => Err(format!("cumulo.paths.json: falta {}", path.join("."))),
    }
}

fn optional_rel(root: &Value, path: &[&str]) -> Option<String> {
    let mut cur = root;
    for key in path {
        cur = cur.get(*key)?;
    }
    let s = cur.as_str()?.trim();
    if s.is_empty() {
        None
    } else if s.starts_with('/') || s.contains('\\') {
        Some(s.to_string())
    } else {
        Some(s.trim_matches('/').to_string())
    }
}

fn reject_abs_rel(rel: &str) -> Result<(), String> {
    if rel_is_hostile(rel) {
        Err("cumulo.paths.json: ruta no relativa".into())
    } else {
        Ok(())
    }
}

fn rel_is_hostile(rel: &str) -> bool {
    rel.starts_with('/')
        || rel.contains('\\')
        || rel.split('/').any(|p| p == ".." || p.is_empty())
        || looks_like_abs_host_path(rel)
}

fn join_rel(a: &str, b: &str) -> String {
    let a = a.trim_matches('/');
    let b = b.trim_matches('/');
    if a.is_empty() {
        b.to_string()
    } else if b.is_empty() {
        a.to_string()
    } else {
        format!("{a}/{b}")
    }
}

struct PrMerged {
    exists: bool,
    size_bytes: u64,
    merge_commit_hash: Option<String>,
    event_id: Option<String>,
    merged_at: Option<String>,
    rel: Option<String>,
}

fn read_pr_merged(proofs: &Path, tracker: Option<&str>, success: &mut bool) -> PrMerged {
    let Some(item) = tracker else {
        return PrMerged {
            exists: false,
            size_bytes: 0,
            merge_commit_hash: None,
            event_id: None,
            merged_at: None,
            rel: None,
        };
    };
    let rel = format!("pr-merged/{item}.json");
    let path = proofs.join("pr-merged").join(format!("{item}.json"));
    match file_meta(&path) {
        Meta::Missing => PrMerged {
            exists: false,
            size_bytes: 0,
            merge_commit_hash: None,
            event_id: None,
            merged_at: None,
            rel: None,
        },
        Meta::Error => {
            *success = false;
            PrMerged {
                exists: false,
                size_bytes: 0,
                merge_commit_hash: None,
                event_id: None,
                merged_at: None,
                rel: None,
            }
        }
        Meta::File(size) => {
            let doc = read_json(&path);
            PrMerged {
                exists: true,
                size_bytes: size,
                merge_commit_hash: doc.as_ref().and_then(|v| pick_str(v, "merge_commit_hash")),
                event_id: doc.as_ref().and_then(|v| pick_str(v, "event_id")),
                merged_at: doc.as_ref().and_then(|v| pick_str(v, "merged_at")),
                rel: Some(rel),
            }
        }
    }
}

fn locate_merkle(
    proofs: &Path,
    event_id: Option<&str>,
    commit: Option<&str>,
    success: &mut bool,
) -> Value {
    if let Some(id) = sanitize_tracker(event_id) {
        let name = format!("{id}.json");
        let path = proofs.join(&name);
        match file_meta(&path) {
            Meta::File(_) => {
                return anchor_from_file(&path, &name, "event_id", success);
            }
            Meta::Error => *success = false,
            Meta::Missing => {}
        }
    }
    if let Some(sha) = commit {
        if let Some(name) = sanitize_tracker(Some(sha)).map(|s| format!("{s}.json")) {
            let path = proofs.join(&name);
            if matches!(file_meta(&path), Meta::File(_)) {
                return anchor_from_file(&path, &name, "commit_basename", success);
            }
        }
        match scan_receipts(proofs, sha) {
            Ok(Some((path, name))) => {
                return anchor_from_file(&path, &name, "commit_scan", success);
            }
            Ok(None) => {}
            Err(()) => *success = false,
        }
    }
    json!({
        "found": false,
        "lookup": Value::Null,
        "rel": Value::Null,
        "merkle_anchored": false,
        "merkle_root": Value::Null,
        "transaction_digest": Value::Null,
        "event_id": Value::Null,
        "merge_commit_hash": Value::Null
    })
}

fn anchor_from_file(path: &Path, name: &str, lookup: &str, success: &mut bool) -> Value {
    let doc = match read_json(path) {
        Some(v) => v,
        None => {
            *success = false;
            return json!({
                "found": false,
                "lookup": lookup,
                "rel": name,
                "merkle_anchored": false,
                "merkle_root": Value::Null,
                "transaction_digest": Value::Null,
                "event_id": Value::Null,
                "merge_commit_hash": Value::Null
            });
        }
    };
    let merkle_root = pick_str(&doc, "merkle_root");
    let anchored = pick_bool(&doc, "merkle_anchored").unwrap_or_else(|| merkle_root.is_some());
    json!({
        "found": true,
        "lookup": lookup,
        "rel": name,
        "merkle_anchored": anchored,
        "merkle_root": json_opt(merkle_root),
        "transaction_digest": json_opt(pick_str(&doc, "transaction_digest")),
        "event_id": json_opt(pick_str(&doc, "event_id")),
        "merge_commit_hash": json_opt(pick_str(&doc, "merge_commit_hash"))
    })
}

fn scan_receipts(proofs: &Path, sha: &str) -> Result<Option<(PathBuf, String)>, ()> {
    let rd = match fs::read_dir(proofs) {
        Ok(rd) => rd,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
    };
    let mut names: Vec<(PathBuf, String)> = Vec::new();
    for ent in rd.flatten() {
        let path = ent.path();
        if !path.is_file() {
            continue;
        }
        let name = ent.file_name().to_string_lossy().to_string();
        if !name.ends_with(".json") {
            continue;
        }
        names.push((path, name));
    }
    names.sort_by(|a, b| a.1.cmp(&b.1));
    for (path, name) in names {
        if let Some(doc) = read_json(&path) {
            if receipt_mentions_commit(&doc, sha) {
                return Ok(Some((path, name)));
            }
        }
    }
    Ok(None)
}

fn receipt_mentions_commit(doc: &Value, sha: &str) -> bool {
    pick_str(doc, "merge_commit_hash").as_deref() == Some(sha)
        || pick_str(doc, "commit").as_deref() == Some(sha)
        || pick_str(doc, "merge_commit").as_deref() == Some(sha)
}

fn list_attestations(proofs: &Path, branch: Option<&str>, commit: Option<&str>, success: &mut bool) -> Value {
    let dir = proofs.join("qa-attestations");
    let rd = match fs::read_dir(&dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            return json!({ "count": 0, "names": [], "items": [] });
        }
        Err(_) => {
            *success = false;
            return json!({ "count": 0, "names": [], "items": [] });
        }
    };
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for ent in rd.flatten() {
        let path = ent.path();
        if !path.is_file() {
            continue;
        }
        let name = ent.file_name().to_string_lossy().to_string();
        if name.ends_with(".json") {
            files.push((name, path));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let slug = branch.map(qa_attestation::branch_slug);
    let mut names: Vec<String> = Vec::new();
    let mut items: Vec<Value> = Vec::new();
    for (name, path) in files {
        let doc = read_json(&path);
        let item_branch = doc.as_ref().and_then(|v| {
            pick_str(v, "branch").or_else(|| pick_str(v, "source_branch"))
        });
        let stem = name.strip_suffix(".json").unwrap_or(&name);
        let keep = match branch {
            None => true,
            Some(b) => {
                item_branch.as_deref() == Some(b)
                    || slug.as_deref() == Some(stem)
            }
        };
        if !keep {
            continue;
        }
        names.push(name.clone());
        items.push(attestation_item(&name, doc.as_ref(), commit, branch));
    }
    json!({
        "count": names.len(),
        "names": names,
        "items": items
    })
}

fn attestation_item(
    name: &str,
    doc: Option<&Value>,
    commit: Option<&str>,
    branch_filter: Option<&str>,
) -> Value {
    let Some(doc) = doc else {
        return stub_item(name);
    };
    let schema = pick_str(doc, "schema");
    let branch = pick_str(doc, "branch").or_else(|| pick_str(doc, "source_branch"));
    let head_sha = pick_str(doc, "head_sha");
    let tree_sha = pick_str(doc, "tree_sha");
    let issued = pick_str(doc, "issued_at");
    let ttl = pick_u64(doc, "ttl_secs");
    let age = issued.as_deref().and_then(age_secs);
    let schema_ok = schema.as_deref() == Some(SCHEMA);
    let ttl_ok = matches!((age, ttl), (Some(a), Some(t)) if a <= t as i64);
    // AUT-315: bind is_valid to --commit/--branch (exact); tree_sha required when commit set.
    let commit_bound = commit.map_or(true, |c| head_sha.as_deref() == Some(c));
    let branch_bound = branch_filter.map_or(true, |b| branch.as_deref() == Some(b));
    let tree_ok = commit.is_none() || tree_sha.is_some();
    let is_valid = schema_ok && ttl_ok && commit_bound && branch_bound && tree_ok;
    let expired = matches!((age, ttl), (Some(a), Some(t)) if a > t as i64);
    json!({
        "name": name,
        "schema": json_opt(schema),
        "branch": json_opt(branch.clone()),
        "source_branch": json_opt(branch),
        "head_sha": json_opt(head_sha),
        "tree_sha": json_opt(tree_sha),
        "verdict": json_opt(pick_str(doc, "verdict")),
        "qa_profile": json_opt(pick_str(doc, "qa_profile")),
        "issuer_process": json_opt(pick_str(doc, "issuer_process")),
        "author": json_opt(pick_str(doc, "author")),
        "correlation_id": json_opt(pick_str(doc, "correlation_id")),
        "execution_id": json_opt(pick_str(doc, "execution_id")),
        "issued_at": json_opt(issued),
        "ttl_secs": ttl.map(|n| json!(n)).unwrap_or(Value::Null),
        "age_secs": age.map(|n| json!(n)).unwrap_or(Value::Null),
        "is_valid": is_valid,
        "expired": expired
    })
}

fn stub_item(name: &str) -> Value {
    json!({
        "name": name,
        "schema": Value::Null,
        "branch": Value::Null,
        "source_branch": Value::Null,
        "head_sha": Value::Null,
        "tree_sha": Value::Null,
        "verdict": Value::Null,
        "qa_profile": Value::Null,
        "issuer_process": Value::Null,
        "author": Value::Null,
        "correlation_id": Value::Null,
        "execution_id": Value::Null,
        "issued_at": Value::Null,
        "ttl_secs": Value::Null,
        "age_secs": Value::Null,
        "is_valid": false,
        "expired": false
    })
}

fn age_secs(issued: &str) -> Option<i64> {
    let dt = DateTime::parse_from_rfc3339(issued).ok()?;
    Some((Utc::now() - dt.with_timezone(&Utc)).num_seconds())
}

fn card_stat(dir: &Path, dir_rel: &str, tracker: Option<&str>, success: &mut bool) -> Value {
    let Some(item) = tracker else {
        return json!({
            "tracker_ref": Value::Null,
            "exists": false,
            "size_bytes": 0,
            "rel": Value::Null
        });
    };
    let name = format!("{item}.json");
    let path = dir.join(&name);
    let rel = format!("{dir_rel}/{name}");
    match file_meta(&path) {
        Meta::Missing => json!({
            "tracker_ref": item,
            "exists": false,
            "size_bytes": 0,
            "rel": Value::Null
        }),
        Meta::Error => {
            *success = false;
            json!({
                "tracker_ref": item,
                "exists": false,
                "size_bytes": 0,
                "rel": Value::Null
            })
        }
        Meta::File(size) => json!({
            "tracker_ref": item,
            "exists": true,
            "size_bytes": size,
            "rel": rel
        }),
    }
}

fn cluster_health(dir: &Path, success: &mut bool) -> Value {
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            return json!({
                "count": 0,
                "max_name_bytes": 0,
                "within_128_bytes": true,
                "offenders": []
            });
        }
        Err(_) => {
            *success = false;
            return json!({
                "count": 0,
                "max_name_bytes": 0,
                "within_128_bytes": true,
                "offenders": []
            });
        }
    };
    let mut names: Vec<String> = rd
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let max_name_bytes = names.iter().map(|n| n.as_bytes().len()).max().unwrap_or(0);
    let mut offenders: Vec<String> = names
        .iter()
        .filter(|n| n.as_bytes().len() > NAME_BUDGET)
        .cloned()
        .collect();
    offenders.sort();
    json!({
        "count": names.len(),
        "max_name_bytes": max_name_bytes,
        "within_128_bytes": max_name_bytes <= NAME_BUDGET,
        "offenders": offenders
    })
}

fn runtime_store(repo: &Path, topo: &Topology, filters: &Filters<'_>, success: &mut bool) -> Value {
    let redb = repo.join(&topo.redb_rel);
    let (exists, size_bytes) = match file_meta(&redb) {
        Meta::File(n) => (true, n),
        Meta::Missing => (false, 0),
        Meta::Error => {
            *success = false;
            (false, 0)
        }
    };
    let bak_count = match redb.parent() {
        Some(parent) => count_bak(parent, success),
        None => 0,
    };
    let queue_dir = repo.join(&topo.reanchor_rel);
    let (total, matching) = queue_stats(&queue_dir, filters, success);
    json!({
        "events_redb": {
            "exists": exists,
            "size_bytes": size_bytes,
            "rel": topo.redb_rel
        },
        "bak_count": bak_count,
        "reanchor_queue": {
            "total_entries": total,
            "matching_refs": matching,
            "rel": topo.reanchor_rel
        }
    })
}

fn count_bak(dir: &Path, success: &mut bool) -> u64 {
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == ErrorKind::NotFound => return 0,
        Err(_) => {
            *success = false;
            return 0;
        }
    };
    rd.flatten()
        .filter(|e| e.path().is_file())
        .filter(|e| e.file_name().to_string_lossy().contains(".bak"))
        .count() as u64
}

fn queue_stats(dir: &Path, filters: &Filters<'_>, success: &mut bool) -> (u64, u64) {
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == ErrorKind::NotFound => return (0, 0),
        Err(_) => {
            *success = false;
            return (0, 0);
        }
    };
    let mut total = 0u64;
    let mut matching = 0u64;
    for ent in rd.flatten() {
        let path = ent.path();
        if !path.is_file() {
            continue;
        }
        total += 1;
        let name = ent.file_name().to_string_lossy().to_string();
        let body = fs::read(&path).map(|b| String::from_utf8_lossy(&b).into_owned());
        let body = match body {
            Ok(s) => s,
            Err(_) => {
                *success = false;
                String::new()
            }
        };
        if entry_matches(&name, &body, filters) {
            matching += 1;
        }
    }
    if filters.tracker_ref.is_none() && filters.commit.is_none() {
        matching = total;
    }
    (total, matching)
}

fn entry_matches(name: &str, body: &str, filters: &Filters<'_>) -> bool {
    let mut active = false;
    let mut hit = false;
    if let Some(t) = filters.tracker_ref {
        active = true;
        if name.contains(t) || body.contains(t) {
            hit = true;
        }
    }
    if let Some(c) = filters.commit {
        active = true;
        if name.contains(c) || body.contains(c) {
            hit = true;
        }
    }
    !active || hit
}

enum Meta {
    Missing,
    Error,
    File(u64),
}

fn file_meta(path: &Path) -> Meta {
    match fs::metadata(path) {
        Ok(m) if m.is_file() => Meta::File(m.len()),
        Ok(_) => Meta::Missing,
        Err(e) if e.kind() == ErrorKind::NotFound => Meta::Missing,
        Err(_) => Meta::Error,
    }
}

fn read_json(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn pick_str(doc: &Value, key: &str) -> Option<String> {
    str_at(doc, key).or_else(|| {
        doc.get("batch_iota_preseal")
            .and_then(|b| str_at(b, key))
    })
}

fn str_at(doc: &Value, key: &str) -> Option<String> {
    doc.get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn pick_bool(doc: &Value, key: &str) -> Option<bool> {
    doc.get(key)
        .and_then(|v| v.as_bool())
        .or_else(|| {
            doc.get("batch_iota_preseal")
                .and_then(|b| b.get(key))
                .and_then(|v| v.as_bool())
        })
}

fn pick_u64(doc: &Value, key: &str) -> Option<u64> {
    doc.get(key).and_then(|v| v.as_u64())
}

fn json_opt(v: Option<String>) -> Value {
    match v {
        Some(s) => Value::String(s),
        None => Value::Null,
    }
}

fn sanitize_tracker(raw: Option<&str>) -> Option<&str> {
    let t = raw?.trim();
    if t.is_empty()
        || t.contains('/')
        || t.contains('\\')
        || t.contains("..")
        || t.contains('\0')
        || !t
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        None
    } else {
        Some(t)
    }
}

fn sanitize_commit(raw: Option<&str>) -> Option<&str> {
    let t = raw?.trim();
    if (4..=64).contains(&t.len()) && t.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(t)
    } else {
        None
    }
}

fn sanitize_branch(raw: Option<&str>) -> Option<&str> {
    let t = raw?.trim();
    if t.is_empty() || t.contains('\0') || t.contains('\\') || t.contains("..") || rel_is_hostile(t)
    {
        None
    } else {
        Some(t)
    }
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

fn sanitize_string(raw: &str) -> String {
    if !raw.split_whitespace().any(looks_like_abs_host_path)
        && !looks_like_abs_host_path(raw)
        && !raw.contains(host_marker("h").as_str())
        && !raw.contains(host_marker("u").as_str())
        && !raw.contains(host_marker("t").as_str())
    {
        return raw.to_string();
    }
    raw.split_whitespace()
        .map(|tok| {
            if looks_like_abs_host_path(tok) {
                Path::new(tok)
                    .file_name()
                    .and_then(|f| f.to_str())
                    .unwrap_or("")
                    .to_string()
            } else {
                tok.to_string()
            }
        })
        .filter(|t| !t.is_empty() && !looks_like_abs_host_path(t))
        .collect::<Vec<_>>()
        .join(" ")
}

fn sanitize_value(value: Value) -> Value {
    match value {
        Value::String(s) => Value::String(sanitize_string(&s)),
        Value::Array(items) => Value::Array(items.into_iter().map(sanitize_value).collect()),
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                out.insert(k, sanitize_value(v));
            }
            Value::Object(out)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo_baseline_status::json_has_absolute_host_paths;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn assert_name_budget(name: &str) {
        assert!(
            name.len() <= NAME_BUDGET,
            "filename {name} exceeds {NAME_BUDGET} bytes"
        );
    }

    struct Fx {
        tmp: tempfile::TempDir,
    }

    impl Fx {
        fn new() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let repo = tmp.path();
            fs::create_dir_all(repo.join("SddIA/core")).unwrap();
            Self { tmp }
        }

        fn repo(&self) -> &Path {
            self.tmp.path()
        }

        fn cumulo(
            &self,
            proofs: &str,
            reanchor: &str,
            tele: &str,
            cards: &str,
            clusters: &str,
        ) {
            for rel in [proofs, reanchor, tele, cards, clusters] {
                for part in rel.split('/') {
                    if !part.is_empty() {
                        assert_name_budget(part);
                    }
                }
            }
            let body = json!({
                "eda_instance": { "proofs": proofs, "dlt_reanchor": reanchor },
                "paths": {
                    "telemetryRoot": tele,
                    "telemetryCardsRel": cards,
                    "telemetryClustersRel": clusters
                }
            });
            fs::write(
                self.repo().join("SddIA/core/cumulo.paths.json"),
                serde_json::to_string(&body).unwrap(),
            )
            .unwrap();
        }

        fn write(&self, rel: &str, body: &str) {
            for part in rel.split('/') {
                if !part.is_empty() {
                    assert_name_budget(part);
                }
            }
            let path = self.repo().join(rel);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(path, body).unwrap();
        }
    }

    fn standard(fx: &Fx) {
        fx.cumulo(
            ".SddIA/proofs",
            ".SddIA/dlt/reanchor-queue",
            ".SddIA/telemetry",
            "cards",
            "clusters",
        );
    }

    #[test]
    fn aut256_paths_resolve_via_cumulo_paths_json() {
        let fx = Fx::new();
        fx.cumulo(
            ".SddIA/alt-proofs",
            ".SddIA/alt-queue",
            ".SddIA/alt-tele",
            "cards",
            "clusters",
        );
        fx.write(
            ".SddIA/alt-proofs/pr-merged/AUT-256.json",
            r#"{"merge_commit_hash":"aaaa1111bbbb2222","event_id":"evt-1","merged_at":"2026-01-01T00:00:00Z"}"#,
        );
        fx.write(
            ".SddIA/proofs/pr-merged/AUT-256.json",
            r#"{"merge_commit_hash":"should-not-read","event_id":"nope","merged_at":"x"}"#,
        );
        let v = collect_proofs_status(fx.repo(), Some("AUT-256"), None, None).unwrap();
        assert_eq!(v["success"], true);
        assert_eq!(v["pr_merged"]["exists"], true);
        assert_eq!(v["pr_merged"]["merge_commit_hash"], "aaaa1111bbbb2222");
        assert_eq!(v["pr_merged"]["rel"], "pr-merged/AUT-256.json");
        assert_eq!(v["runtime_store"]["reanchor_queue"]["rel"], ".SddIA/alt-queue");
        assert_eq!(v["runtime_store"]["events_redb"]["rel"], REDB_REL);
        for key in [
            "pr_merged",
            "dlt_anchor",
            "qa_attestations",
            "telemetry_cards",
            "telemetry_clusters",
            "runtime_store",
        ] {
            assert!(v.get(key).is_some(), "missing {key}");
        }
    }

    #[test]
    fn aut256_pr_merged_and_merkle_by_event_id() {
        let fx = Fx::new();
        standard(&fx);
        fx.write(
            ".SddIA/proofs/pr-merged/AUT-256.json",
            r#"{"merge_commit_hash":"abc123def456","event_id":"evt-anchor","merged_at":"2026-02-02T00:00:00Z"}"#,
        );
        fx.write(
            ".SddIA/proofs/evt-anchor.json",
            r#"{"merkle_anchored":true,"merkle_root":"root1","transaction_digest":"tx1","event_id":"evt-anchor","merge_commit_hash":"abc123def456"}"#,
        );
        let v = collect_proofs_status(fx.repo(), Some("AUT-256"), None, None).unwrap();
        assert_eq!(v["pr_merged"]["event_id"], "evt-anchor");
        assert_eq!(v["dlt_anchor"]["found"], true);
        assert_eq!(v["dlt_anchor"]["lookup"], "event_id");
        assert_eq!(v["dlt_anchor"]["rel"], "evt-anchor.json");
        assert_eq!(v["dlt_anchor"]["merkle_root"], "root1");
        assert_eq!(v["dlt_anchor"]["transaction_digest"], "tx1");
        assert_eq!(v["dlt_anchor"]["merkle_anchored"], true);
    }

    #[test]
    fn aut256_merkle_by_merge_commit_hash() {
        let fx = Fx::new();
        standard(&fx);
        fx.write(
            ".SddIA/proofs/rcpt-9.json",
            r#"{"merkle_root":"root9","transaction_digest":"tx9","merge_commit_hash":"deadbeefcafebabe","event_id":"evt-9"}"#,
        );
        let v = collect_proofs_status(fx.repo(), None, Some("deadbeefcafebabe"), None).unwrap();
        assert_eq!(v["pr_merged"]["exists"], false);
        assert_eq!(v["dlt_anchor"]["found"], true);
        assert_eq!(v["dlt_anchor"]["lookup"], "commit_scan");
        assert_eq!(v["dlt_anchor"]["merge_commit_hash"], "deadbeefcafebabe");
        assert_eq!(v["dlt_anchor"]["merkle_anchored"], true);
    }

    #[test]
    fn aut256_qa_attestations_detail_and_branch_filter() {
        let fx = Fx::new();
        standard(&fx);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let fresh = chrono::DateTime::from_timestamp(now as i64 - 30, 0)
            .unwrap()
            .to_rfc3339();
        fx.write(
            ".SddIA/proofs/qa-attestations/fresh.json",
            &format!(
                r#"{{"schema":"qa-attestation/1.0","branch":"feat/demo","head_sha":"aaaabbbb","tree_sha":"ccccdddd","verdict":"aprobado","qa_profile":"full","issuer_process":"pull-request-review","author":"op","correlation_id":"c1","execution_id":"e1","issued_at":"{fresh}","ttl_secs":86400}}"#
            ),
        );
        fx.write(
            ".SddIA/proofs/qa-attestations/old.json",
            r#"{"schema":"qa-attestation/1.0","branch":"feat/demo","issued_at":"2020-01-01T00:00:00Z","ttl_secs":1,"verdict":"aprobado"}"#,
        );
        fx.write(
            ".SddIA/proofs/qa-attestations/demo.json",
            r#"{"schema":"qa-attestation/1.0","branch":"other","issued_at":"2020-01-01T00:00:00Z","ttl_secs":1}"#,
        );
        fx.write(
            ".SddIA/proofs/qa-attestations/other.json",
            r#"{"schema":"qa-attestation/1.0","branch":"main","issued_at":"2024-01-01T00:00:00Z","ttl_secs":86400}"#,
        );
        fx.write(".SddIA/proofs/qa-attestations/broken.json", "not-json");
        let all = collect_proofs_status(fx.repo(), None, None, None).unwrap();
        assert_eq!(all["qa_attestations"]["count"], 5);
        let filtered = collect_proofs_status(fx.repo(), None, None, Some("feat/demo")).unwrap();
        let names = filtered["qa_attestations"]["names"]
            .as_array()
            .unwrap()
            .clone();
        let name_set: Vec<&str> = names.iter().filter_map(|v| v.as_str()).collect();
        assert!(name_set.contains(&"fresh.json"));
        assert!(name_set.contains(&"old.json"));
        assert!(name_set.contains(&"demo.json"));
        assert!(!name_set.contains(&"other.json"));
        assert!(!name_set.contains(&"broken.json"));
        let items = filtered["qa_attestations"]["items"].as_array().unwrap();
        let fresh_item = items.iter().find(|i| i["name"] == "fresh.json").unwrap();
        assert_eq!(fresh_item["is_valid"], true);
        assert_eq!(fresh_item["expired"], false);
        assert_eq!(fresh_item["source_branch"], "feat/demo");
        assert!(fresh_item["age_secs"].as_i64().unwrap() >= 0);
        let old_item = items.iter().find(|i| i["name"] == "old.json").unwrap();
        assert_eq!(old_item["is_valid"], false);
        assert_eq!(old_item["expired"], true);
        let slug_item = items.iter().find(|i| i["name"] == "demo.json").unwrap();
        assert_eq!(slug_item["branch"], "other");
        // AUT-315 D4: listing by slug may keep the item, but is_valid requires exact branch field.
        assert_eq!(slug_item["is_valid"], false);
    }

    #[test]
    fn aut256_clusters_within_128_and_offenders() {
        let fx = Fx::new();
        standard(&fx);
        fx.write(".SddIA/telemetry/clusters/ok.json", "{}");
        let ok = collect_proofs_status(fx.repo(), None, None, None).unwrap();
        assert_eq!(ok["telemetry_clusters"]["within_128_bytes"], true);
        assert_eq!(ok["telemetry_clusters"]["offenders"].as_array().unwrap().len(), 0);
        assert!(ok["telemetry_clusters"]["max_name_bytes"].as_u64().unwrap() <= 128);

        let offender: String = std::iter::repeat('a').take(129).collect();
        assert!(offender.len() > 128 && offender.len() < 143);
        fs::write(fx.repo().join(".SddIA/telemetry/clusters").join(&offender), "{}").unwrap();
        let bad = collect_proofs_status(fx.repo(), None, None, None).unwrap();
        assert_eq!(bad["telemetry_clusters"]["within_128_bytes"], false);
        assert_eq!(bad["telemetry_clusters"]["offenders"][0], offender);
    }

    #[test]
    fn aut256_bak_count_and_reanchor_queue() {
        let fx = Fx::new();
        standard(&fx);
        fx.write(REDB_REL, "redb");
        fx.write(&format!("{REDB_REL}.bak"), "b1");
        fx.write(".SddIA/runtime/snapshot.bak", "b2");
        fx.write(".SddIA/runtime/notes.txt", "no");
        fx.write(
            ".SddIA/dlt/reanchor-queue/one.json",
            r#"{"tracker_ref":"AUT-256"}"#,
        );
        fx.write(
            ".SddIA/dlt/reanchor-queue/two.json",
            r#"{"merge_commit_hash":"abc123def456"}"#,
        );
        fx.write(".SddIA/telemetry/cards/AUT-256.json", "{}");
        let none = collect_proofs_status(fx.repo(), None, None, None).unwrap();
        assert_eq!(none["runtime_store"]["events_redb"]["exists"], true);
        assert_eq!(none["runtime_store"]["bak_count"], 2);
        assert_eq!(none["runtime_store"]["reanchor_queue"]["total_entries"], 2);
        assert_eq!(none["runtime_store"]["reanchor_queue"]["matching_refs"], 2);
        let filtered =
            collect_proofs_status(fx.repo(), Some("AUT-256"), Some("abc123def456"), None).unwrap();
        assert_eq!(filtered["runtime_store"]["reanchor_queue"]["matching_refs"], 2);
        assert_eq!(filtered["telemetry_cards"]["exists"], true);
        assert_eq!(
            filtered["telemetry_cards"]["rel"],
            ".SddIA/telemetry/cards/AUT-256.json"
        );
        let only = collect_proofs_status(fx.repo(), Some("AUT-256"), None, None).unwrap();
        assert_eq!(only["runtime_store"]["reanchor_queue"]["matching_refs"], 1);
    }

    #[test]
    fn aut256_json_has_no_absolute_host_paths() {
        let fx = Fx::new();
        standard(&fx);
        let poison = format!("{}secret/leak", host_marker("h"));
        fx.write(
            ".SddIA/proofs/pr-merged/AUT-256.json",
            &format!(
                r#"{{"merge_commit_hash":"abc123def456","event_id":"evt-1","merged_at":"{poison}"}}"#
            ),
        );
        let v = collect_proofs_status(fx.repo(), Some("AUT-256"), None, None).unwrap();
        let raw = serde_json::to_string(&v).unwrap();
        assert!(!json_has_absolute_host_paths(&raw), "{raw}");
        assert!(!raw.contains(&poison));
        assert_eq!(run(fx.repo(), &["--json".into(), "--tracker-ref".into(), "AUT-256".into()]), 0);
        assert_eq!(run(fx.repo(), &[]), 1);
    }

    #[test]
    fn aut256_missing_cumulo_is_error() {
        let fx = Fx::new();
        let err = collect_proofs_status(fx.repo(), None, None, None);
        assert!(err.is_err());
    }

    fn aut315_fresh_issued_at() -> String {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        chrono::DateTime::from_timestamp(now as i64 - 30, 0)
            .unwrap()
            .to_rfc3339()
    }

    fn aut315_write_attestation(fx: &Fx, name: &str, body: &str) {
        fx.write(&format!(".SddIA/proofs/qa-attestations/{name}"), body);
    }

    /// T1: TTL fresco + --commit == head_sha + --branch == branch + tree_sha ⇒ is_valid true.
    #[test]
    fn aut315_is_valid_true_when_commit_branch_and_tree_match() {
        let fx = Fx::new();
        standard(&fx);
        let fresh = aut315_fresh_issued_at();
        aut315_write_attestation(
            &fx,
            "fresh.json",
            &format!(
                r#"{{"schema":"qa-attestation/1.0","branch":"feat/demo","head_sha":"aaaabbbb","tree_sha":"ccccdddd","verdict":"aprobado","qa_profile":"full","issuer_process":"pull-request-review","author":"op","correlation_id":"c1","execution_id":"e1","issued_at":"{fresh}","ttl_secs":86400}}"#
            ),
        );
        let v = collect_proofs_status(fx.repo(), None, Some("aaaabbbb"), Some("feat/demo")).unwrap();
        let item = v["qa_attestations"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["name"] == "fresh.json")
            .unwrap();
        assert_eq!(item["is_valid"], true);
        assert_eq!(item["expired"], false);
    }

    /// T2: TTL fresco + head_sha ≠ --commit ⇒ is_valid false; expired sigue TTL-only.
    #[test]
    fn aut315_is_valid_false_when_commit_mismatches_head_sha() {
        let fx = Fx::new();
        standard(&fx);
        let fresh = aut315_fresh_issued_at();
        aut315_write_attestation(
            &fx,
            "fresh.json",
            &format!(
                r#"{{"schema":"qa-attestation/1.0","branch":"feat/demo","head_sha":"aaaabbbb","tree_sha":"ccccdddd","verdict":"aprobado","qa_profile":"full","issuer_process":"pull-request-review","author":"op","correlation_id":"c1","execution_id":"e1","issued_at":"{fresh}","ttl_secs":86400}}"#
            ),
        );
        let v = collect_proofs_status(
            fx.repo(),
            None,
            Some("deadbeefcafebabe"),
            Some("feat/demo"),
        )
        .unwrap();
        let item = v["qa_attestations"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["name"] == "fresh.json")
            .unwrap();
        assert_eq!(item["is_valid"], false, "head_sha≠--commit must invalidate");
        assert_eq!(item["expired"], false, "expired remains TTL-only");
    }

    /// T3: listado por slug con campo branch distinto ⇒ ítem presente, is_valid false.
    #[test]
    fn aut315_is_valid_false_when_branch_field_diverges_under_slug_listing() {
        let fx = Fx::new();
        standard(&fx);
        let fresh = aut315_fresh_issued_at();
        aut315_write_attestation(
            &fx,
            "demo.json",
            &format!(
                r#"{{"schema":"qa-attestation/1.0","branch":"other","head_sha":"aaaabbbb","tree_sha":"ccccdddd","verdict":"aprobado","qa_profile":"full","issuer_process":"pull-request-review","author":"op","correlation_id":"c1","execution_id":"e1","issued_at":"{fresh}","ttl_secs":86400}}"#
            ),
        );
        let v = collect_proofs_status(fx.repo(), None, None, Some("feat/demo")).unwrap();
        let names: Vec<&str> = v["qa_attestations"]["names"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|n| n.as_str())
            .collect();
        assert!(names.contains(&"demo.json"));
        let item = v["qa_attestations"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["name"] == "demo.json")
            .unwrap();
        assert_eq!(item["is_valid"], false);
        assert_eq!(item["expired"], false);
    }

    /// T4: --commit set + tree_sha ausente/vacío ⇒ is_valid false.
    #[test]
    fn aut315_is_valid_false_when_commit_set_but_tree_sha_missing() {
        let fx = Fx::new();
        standard(&fx);
        let fresh = aut315_fresh_issued_at();
        aut315_write_attestation(
            &fx,
            "fresh.json",
            &format!(
                r#"{{"schema":"qa-attestation/1.0","branch":"feat/demo","head_sha":"aaaabbbb","verdict":"aprobado","qa_profile":"full","issuer_process":"pull-request-review","author":"op","correlation_id":"c1","execution_id":"e1","issued_at":"{fresh}","ttl_secs":86400}}"#
            ),
        );
        let v = collect_proofs_status(fx.repo(), None, Some("aaaabbbb"), Some("feat/demo")).unwrap();
        let item = v["qa_attestations"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["name"] == "fresh.json")
            .unwrap();
        assert_eq!(item["is_valid"], false);
        assert_eq!(item["expired"], false);
    }

    /// T5: sin --commit/--branch conserva semántica AUT-256 (schema+TTL).
    #[test]
    fn aut315_without_filters_keeps_aut256_ttl_semantics() {
        let fx = Fx::new();
        standard(&fx);
        let fresh = aut315_fresh_issued_at();
        aut315_write_attestation(
            &fx,
            "fresh.json",
            &format!(
                r#"{{"schema":"qa-attestation/1.0","branch":"feat/demo","head_sha":"aaaabbbb","tree_sha":"ccccdddd","verdict":"aprobado","qa_profile":"full","issuer_process":"pull-request-review","author":"op","correlation_id":"c1","execution_id":"e1","issued_at":"{fresh}","ttl_secs":86400}}"#
            ),
        );
        aut315_write_attestation(
            &fx,
            "old.json",
            r#"{"schema":"qa-attestation/1.0","branch":"feat/demo","issued_at":"2020-01-01T00:00:00Z","ttl_secs":1,"verdict":"aprobado"}"#,
        );
        let v = collect_proofs_status(fx.repo(), None, None, None).unwrap();
        let items = v["qa_attestations"]["items"].as_array().unwrap();
        let fresh_item = items.iter().find(|i| i["name"] == "fresh.json").unwrap();
        let old_item = items.iter().find(|i| i["name"] == "old.json").unwrap();
        assert_eq!(fresh_item["is_valid"], true);
        assert_eq!(fresh_item["expired"], false);
        assert_eq!(old_item["is_valid"], false);
        assert_eq!(old_item["expired"], true);
    }

    /// T6: --commit sanitizado inválido → None → no aplica commit_bound.
    #[test]
    fn aut315_invalid_commit_filter_sanitizes_to_none() {
        let fx = Fx::new();
        standard(&fx);
        let fresh = aut315_fresh_issued_at();
        aut315_write_attestation(
            &fx,
            "fresh.json",
            &format!(
                r#"{{"schema":"qa-attestation/1.0","branch":"feat/demo","head_sha":"aaaabbbb","tree_sha":"ccccdddd","verdict":"aprobado","qa_profile":"full","issuer_process":"pull-request-review","author":"op","correlation_id":"c1","execution_id":"e1","issued_at":"{fresh}","ttl_secs":86400}}"#
            ),
        );
        // "not-hex!!!" falla sanitize_commit → filters.commit = None → TTL-only binding.
        let v = collect_proofs_status(fx.repo(), None, Some("not-hex!!!"), None).unwrap();
        let item = v["qa_attestations"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["name"] == "fresh.json")
            .unwrap();
        assert_eq!(item["is_valid"], true);
        assert_eq!(item["expired"], false);
    }
}
