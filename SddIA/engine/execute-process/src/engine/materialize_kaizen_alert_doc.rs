//! Handler nativo `materialize-kaizen-alert-doc` — cicatriz Kaizen DIA (D-P6T.1).
//! AUT-180: dedupe estable `missing_validation_post_fix`, reincidencia y WIP.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

const ALERT_KIND_POST_FIX: &str = "missing_validation_post_fix";
const DEFAULT_WIP_LIMIT: usize = 10;
const LIST_PAGE_CAP: usize = 50;
const MODULE_WALK_MAX: usize = 3;

fn required_str(inputs: &Value, key: &str) -> Result<String, String> {
    match inputs.get(key).and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => Ok(s.trim().to_string()),
        _ => Err(format!("{key} es obligatorio (string)")),
    }
}

fn alert_kind_of(inputs: &Value) -> &str {
    inputs
        .get("alert_kind")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("doc_parity")
}

fn parse_implicated_files(inputs: &Value) -> Result<Vec<String>, String> {
    let Some(arr) = inputs.get("implicated_files").and_then(|v| v.as_array()) else {
        return Err("implicated_files es obligatorio (array no vacío)".into());
    };
    if arr.is_empty() {
        return Err("implicated_files es obligatorio (array no vacío)".into());
    }
    let files: Vec<String> = arr
        .iter()
        .map(|v| v.as_str().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if files.is_empty() {
        return Err("implicated_files no contiene rutas válidas".into());
    }
    Ok(files)
}

fn parse_implicated_files_optional(inputs: &Value) -> Vec<String> {
    let Some(arr) = inputs.get("implicated_files").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .map(|v| v.as_str().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn parse_evidence_refs(inputs: &Value) -> Vec<String> {
    let Some(arr) = inputs.get("evidence_refs").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .map(|v| v.as_str().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Paridad `execute-action.py::_kaizen_alert_doc_hash`.
pub fn kaizen_alert_doc_hash(review_id: &str, implicated_files: &[String]) -> String {
    let mut sorted = implicated_files.to_vec();
    sorted.sort();
    let key = format!("{}{}", review_id.trim(), sorted.join(""));
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    format!("{:x}", hasher.finalize())[..8].to_string()
}

/// Huella estable sin `review_id` — anti-spam ola event-bus-audit.
pub fn kaizen_alert_content_fingerprint(alert_kind: &str, implicated_files: &[String]) -> String {
    let mut sorted = implicated_files.to_vec();
    sorted.sort();
    let key = format!("{}|{}", alert_kind.trim(), sorted.join("\n"));
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    format!("{:x}", hasher.finalize())[..12].to_string()
}

/// Huella de patrón post-fix (AUT-180): sin `review_id` ni `source_tracker_ref`.
pub fn kaizen_alert_pattern_hash(
    alert_kind: &str,
    validation_layer: &str,
    canonical_target_module: &str,
) -> String {
    let key = format!(
        "{}|{}|{}",
        alert_kind.trim(),
        validation_layer.trim(),
        canonical_target_module.trim()
    );
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    format!("{:x}", hasher.finalize())[..8].to_string()
}

fn looks_like_file_name(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            matches!(
                e,
                "rs" | "md" | "toml" | "json" | "py" | "ts" | "tsx" | "js" | "jsx" | "sh" | "yml"
                    | "yaml" | "txt" | "lock"
            )
        })
        .unwrap_or(false)
}

fn is_module_root(dir: &Path) -> bool {
    dir.join("mod.rs").is_file()
        || dir.join("lib.rs").is_file()
        || dir.join("main.rs").is_file()
}

/// Normaliza `target_module` a raíz canónica de módulo/directorio (POSIX, sin slash final).
pub fn canonical_target_module(repo: &Path, target_module: &str) -> Result<String, String> {
    let raw = target_module.trim().replace('\\', "/");
    let raw = raw.trim_start_matches("./").trim_end_matches('/').to_string();
    if raw.is_empty() {
        return Err("target_module vacío".into());
    }
    if raw.starts_with('/') || raw.contains("..") {
        return Err(format!("target_module inválido: {raw}"));
    }

    let abs = repo.join(&raw);
    let mut candidate = if abs.is_file() {
        abs.parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| abs.clone())
    } else if abs.is_dir() {
        abs
    } else if looks_like_file_name(Path::new(&raw).file_name().and_then(|n| n.to_str()).unwrap_or(""))
    {
        Path::new(&raw)
            .parent()
            .map(|p| repo.join(p))
            .unwrap_or_else(|| repo.join(&raw))
    } else {
        repo.join(&raw)
    };

    if candidate.is_dir() {
        let mut walk = candidate.clone();
        for _ in 0..MODULE_WALK_MAX {
            if is_module_root(&walk) {
                candidate = walk;
                break;
            }
            match walk.parent() {
                Some(parent) if parent != repo && parent.starts_with(repo) => {
                    walk = parent.to_path_buf();
                }
                _ => break,
            }
        }
    }

    let rel = candidate
        .strip_prefix(repo)
        .unwrap_or(&candidate)
        .to_string_lossy()
        .replace('\\', "/");
    let rel = rel.trim_start_matches("./").trim_end_matches('/').to_string();
    if rel.is_empty() {
        return Err("canonical_target_module resolvió a raíz".into());
    }
    Ok(rel)
}

fn parse_table_cell(raw: &str, field: &str) -> Option<String> {
    let needle = format!("| `{field}` |");
    for line in raw.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix(&needle) {
            let cell = rest.trim().trim_end_matches('|').trim();
            return Some(cell.to_string());
        }
    }
    None
}

fn parse_implicated_files_from_body(raw: &str) -> Vec<String> {
    let Some(cell) = parse_table_cell(raw, "implicated_files") else {
        return Vec::new();
    };
    cell.split(',')
        .map(|s| {
            s.trim()
                .trim_matches('`')
                .trim()
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .collect()
}

fn parse_occurrence_count(raw: &str) -> u64 {
    parse_table_cell(raw, "occurrence_count")
        .and_then(|c| {
            c.trim()
                .trim_matches('`')
                .parse::<u64>()
                .ok()
        })
        .unwrap_or(1)
}

/// Reescribe la celda `occurrence_count` en cuerpo estructurado; si falta, anexa fila.
pub fn bump_occurrence_count_in_body(raw: &str, next: u64) -> String {
    let needle = "| `occurrence_count` |";
    let mut found = false;
    let mut out = String::new();
    for line in raw.lines() {
        if line.trim().starts_with(needle) {
            out.push_str(&format!("| `occurrence_count` | `{next}` |\n"));
            found = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !found {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("| `occurrence_count` | `{next}` |\n"));
    }
    out
}

fn is_closed_state(state: &str) -> bool {
    matches!(
        state.trim().to_ascii_lowercase().as_str(),
        "done" | "cancelled" | "canceled" | "closed" | "archived" | "duplicate"
    )
}

fn is_open_issue(item: &Value) -> bool {
    let state = item.get("state").and_then(|v| v.as_str()).unwrap_or("Backlog");
    !is_closed_state(state)
}

fn issue_matches_hash(item: &Value, hash8: &str) -> bool {
    if hash8.is_empty() {
        return false;
    }
    let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("");
    if title.contains(hash8) {
        return true;
    }
    let desc = item.get("description").and_then(|v| v.as_str()).unwrap_or("");
    if desc.contains(hash8) {
        return true;
    }
    if let Some(cell) = parse_table_cell(desc, "hash8") {
        return cell.trim().trim_matches('`') == hash8;
    }
    false
}

fn issue_matches_structured_pattern(
    item: &Value,
    alert_kind: &str,
    validation_layer: &str,
    canonical: &str,
) -> bool {
    let desc = item.get("description").and_then(|v| v.as_str()).unwrap_or("");
    let kind = parse_table_cell(desc, "alert_kind")
        .unwrap_or_default()
        .trim_matches('`')
        .to_string();
    let layer = parse_table_cell(desc, "validation_layer")
        .unwrap_or_default()
        .trim_matches('`')
        .to_string();
    let module = parse_table_cell(desc, "canonical_target_module")
        .unwrap_or_default()
        .trim_matches('`')
        .to_string();
    kind == alert_kind && layer == validation_layer && module == canonical
}

fn is_automatic_kaizen_issue(item: &Value) -> bool {
    let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("");
    if title.starts_with("Kaizen ") && title.len() >= 15 {
        return true;
    }
    let desc = item.get("description").and_then(|v| v.as_str()).unwrap_or("");
    parse_table_cell(desc, "alert_kind")
        .map(|k| k.trim_matches('`') == ALERT_KIND_POST_FIX)
        .unwrap_or(false)
}

/// PENDING_AUDIT_DOC abierto: casilla DIA o de bus sin marcar.
fn is_open_kaizen_checklist(raw: &str) -> bool {
    raw.contains("- [ ] Revisar `spec.md`")
        || raw.contains("- [ ] Contrastar métricas de la alerta con el censo del bus")
        || raw.contains("- [ ] Cubrir validación faltante post-fix")
}

/// PENDING_AUDIT_DOC abierto con misma huella (alert_kind + files).
fn find_open_kaizen_audit_doc(
    repo: &Path,
    alert_kind: &str,
    implicated_files: &[String],
) -> Option<PathBuf> {
    let pending = super::tracker_lifecycle_port::pending_dir(repo).ok()?;
    if !pending.is_dir() {
        return None;
    }
    let want = kaizen_alert_content_fingerprint(alert_kind, implicated_files);
    let mut matches: Vec<PathBuf> = fs::read_dir(&pending)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("PENDING_AUDIT_DOC_") && n.ends_with(".md"))
                .unwrap_or(false)
        })
        .collect();
    matches.sort();
    for path in matches {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        if !is_open_kaizen_checklist(&raw) {
            continue;
        }
        let kind = parse_table_cell(&raw, "alert_kind")
            .unwrap_or_default()
            .trim_matches('`')
            .to_string();
        let files = parse_implicated_files_from_body(&raw);
        if kind == alert_kind
            && kaizen_alert_content_fingerprint(&kind, &files) == want
        {
            return Some(path);
        }
    }
    None
}

fn find_open_post_fix_audit_doc(
    repo: &Path,
    hash8_stable: &str,
    alert_kind: &str,
    validation_layer: &str,
    canonical: &str,
) -> Option<PathBuf> {
    let pending = super::tracker_lifecycle_port::pending_dir(repo).ok()?;
    if !pending.is_dir() {
        return None;
    }
    let mut matches: Vec<PathBuf> = fs::read_dir(&pending)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("PENDING_AUDIT_DOC_") && n.ends_with(".md"))
                .unwrap_or(false)
        })
        .collect();
    matches.sort();
    for path in matches {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        if !is_open_kaizen_checklist(&raw) {
            continue;
        }
        if raw.contains(hash8_stable) {
            return Some(path);
        }
        let kind = parse_table_cell(&raw, "alert_kind")
            .unwrap_or_default()
            .trim_matches('`')
            .to_string();
        let layer = parse_table_cell(&raw, "validation_layer")
            .unwrap_or_default()
            .trim_matches('`')
            .to_string();
        let module = parse_table_cell(&raw, "canonical_target_module")
            .unwrap_or_default()
            .trim_matches('`')
            .to_string();
        if kind == alert_kind && layer == validation_layer && module == canonical {
            return Some(path);
        }
    }
    None
}

fn optional_cell(inputs: &Value, key: &str) -> String {
    match inputs.get(key).and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => format!("`{}`", s.trim()),
        _ => "—".to_string(),
    }
}

fn impacts_doc_cell(inputs: &Value) -> String {
    match inputs.get("impacts_doc") {
        Some(v) if v.is_boolean() => format!("`{v}`"),
        _ => "—".to_string(),
    }
}

fn load_wip_limit(repo: &Path) -> usize {
    let path = repo.join(".SddIA/kaizen-alert-wip.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return DEFAULT_WIP_LIMIT;
    };
    let Ok(v) = serde_json::from_str::<Value>(&raw) else {
        return DEFAULT_WIP_LIMIT;
    };
    v.get("max_open_automatic_kaizen")
        .and_then(|x| x.as_u64())
        .map(|n| n as usize)
        .filter(|&n| n > 0)
        .unwrap_or(DEFAULT_WIP_LIMIT)
}

fn build_todo_body(
    todo_name: &str,
    review_id: &str,
    alert_justification: &str,
    alert_kind: &str,
    persist_cell: &str,
    branch_cell: &str,
    impacts_cell: &str,
    hits_md: &str,
) -> String {
    let (origen, alerta, checklist) = if alert_kind == "doc_parity" {
        (
            "> Origen: `Kaizen_Alert_Required` / sensor DIA / evento EDA v2",
            "**Alerta:** posible fuga de conocimiento documental.",
            "## Checklist DIA\n\n- [ ] Revisar `spec.md` § Impacto en Documentación\n- [ ] Actualizar README/manuales afectados o corregir `impacts_doc`\n",
        )
    } else if alert_kind == ALERT_KIND_POST_FIX {
        (
            "> Origen: `Kaizen_Alert_Required` / missing_validation_post_fix / evento EDA v2",
            "**Alerta:** validación faltante post-fix (patrón estable).",
            "## Checklist post-fix\n\n- [ ] Cubrir validación faltante post-fix\n- [ ] Confirmar que la reincidencia no requiere nuevo PBI\n",
        )
    } else {
        (
            "> Origen: `Kaizen_Alert_Required` / event-bus-audit / evento EDA v2",
            "**Alerta:** auditoría de infraestructura de bus EDA (no DIA).",
            "## Checklist bus\n\n- [ ] Contrastar métricas de la alerta con el censo del bus (no purgar dead-letter)\n- [ ] Confirmar que `needs_kaizen` no es acumulación histórica\n",
        )
    };
    format!(
        r#"# {todo_name}

{origen}

{alerta}

| Campo | Valor |
|-------|-------|
| `review_id` | `{review_id}` |
| `alert_justification` | `{alert_justification}` |
| `alert_kind` | `{alert_kind}` |
| `persist_ref` | {persist_cell} |
| `pr_branch` | {branch_cell} |
| `impacts_doc` | {impacts_cell} |
| `implicated_files` | {hits_md} |

{checklist}"#
    )
}

fn build_post_fix_body(
    alert_kind: &str,
    validation_layer: &str,
    canonical: &str,
    hash8: &str,
    occurrence_count: u64,
    source_tracker_ref: &str,
    evidence_md: &str,
    review_id: &str,
    alert_justification: &str,
) -> String {
    format!(
        r#"# Kaizen {hash8}

> Origen: `Kaizen_Alert_Required` / `{alert_kind}`

| Campo | Valor |
|-------|-------|
| `alert_kind` | `{alert_kind}` |
| `validation_layer` | `{validation_layer}` |
| `canonical_target_module` | `{canonical}` |
| `hash8` | `{hash8}` |
| `occurrence_count` | `{occurrence_count}` |
| `source_tracker_ref` | `{source_tracker_ref}` |
| `evidence_refs` | {evidence_md} |
| `review_id` | `{review_id}` |
| `alert_justification` | `{alert_justification}` |

## Checklist post-fix

- [ ] Cubrir validación faltante post-fix
- [ ] Confirmar que la reincidencia no requiere nuevo PBI
"#
    )
}

fn recurrence_comment(hash8: &str, source_tracker_ref: &str, review_id: &str, occurrence: u64) -> String {
    format!(
        "Reincidencia Kaizen `{hash8}`\n- `source_tracker_ref`: {source_tracker_ref}\n- `review_id`: {review_id}\n- `occurrence_count`: {occurrence}\n"
    )
}

/// Enumera issues Kaizen con paginación completa (page_size del adaptador ≤20).
pub fn list_all_kaizen_issues<F>(
    mut fetch_page: F,
) -> Result<(Vec<Value>, bool), String>
where
    F: FnMut(Option<String>) -> Result<Value, String>,
{
    let mut all: Vec<Value> = Vec::new();
    let mut after: Option<String> = None;
    let truncated = false;
    for _ in 0..LIST_PAGE_CAP {
        let page = fetch_page(after.clone())?;
        if let Some(items) = page.get("items").and_then(|v| v.as_array()) {
            all.extend(items.iter().cloned());
        }
        let has_next = page
            .pointer("/page_info/has_next_page")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !has_next {
            return Ok((all, truncated));
        }
        after = page
            .pointer("/page_info/end_cursor")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        if after.as_deref().unwrap_or("").is_empty() {
            return Ok((all, true));
        }
    }
    Ok((all, true))
}

fn invoke_list_page(
    repo: &Path,
    tool: &str,
    team_key: &str,
    project_id: Option<&str>,
    label: &str,
    after: Option<String>,
) -> Result<Value, String> {
    let mut req = json!({
        "request": {
            "operation": "list_issues",
            "team_key": team_key,
            "project_id": project_id,
            "labels": [label],
            "first": 20,
        }
    });
    if let Some(cursor) = after {
        req["request"]["after"] = json!(cursor);
    }
    super::capsules::invoke_tool_for_process(
        repo,
        tool,
        &req,
        Some("materialize-kaizen-alert-doc"),
    )
}

fn run_tracker_legacy(
    repo: &Path,
    inputs: &Value,
    tc: &super::project_binding::TrackerConfig,
    review_id: &str,
    alert_justification: &str,
    files: &[String],
) -> Result<Value, String> {
    let hash8 = kaizen_alert_doc_hash(review_id, files);
    let tool = super::handlers::tracker_stamp::lifecycle_tool_name(repo)?;
    let label = super::project_binding::tracker_label_for_inputs(repo, inputs, "kaizen")?
        .unwrap_or_else(|| "kaizen".into());
    let (items, _) = list_all_kaizen_issues(|after| {
        invoke_list_page(
            repo,
            &tool,
            &tc.team_key,
            tc.project_id.as_deref(),
            &label,
            after,
        )
    })?;
    for item in &items {
        if !is_open_issue(item) {
            continue;
        }
        if issue_matches_hash(item, &hash8) {
            let id = item
                .get("identifier")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            return Ok(json!({
                "success": true,
                "target_path": id,
                "issue_ref": id,
                "message": "issue Kaizen ya existente",
                "hash8": hash8,
                "outcome": "idempotent",
            }));
        }
    }
    let created = super::capsules::invoke_tool_for_process(
        repo,
        &tool,
        &json!({
            "request": {
                "operation": "create_issue",
                "team_key": tc.team_key,
                "project_id": tc.project_id,
                "title": format!("Kaizen {hash8}"),
                "description": alert_justification,
                "labels": [label],
                "state_name": "Backlog",
            }
        }),
        Some("materialize-kaizen-alert-doc"),
    )?;
    let id = created.get("issue_ref").and_then(|v| v.as_str()).unwrap_or("");
    Ok(json!({
        "success": true,
        "target_path": id,
        "issue_ref": id,
        "message": "issue Kaizen materializado",
        "hash8": hash8,
        "outcome": "created",
        "occurrence_count": 1,
    }))
}

fn run_tracker_post_fix(
    repo: &Path,
    inputs: &Value,
    tc: &super::project_binding::TrackerConfig,
    review_id: &str,
    alert_justification: &str,
    files: &[String],
) -> Result<Value, String> {
    let validation_layer = required_str(inputs, "validation_layer")?;
    let target_module = required_str(inputs, "target_module")?;
    let source_tracker_ref = required_str(inputs, "source_tracker_ref")?;
    let canonical = canonical_target_module(repo, &target_module)?;
    let hash8_stable =
        kaizen_alert_pattern_hash(ALERT_KIND_POST_FIX, &validation_layer, &canonical);
    let hash8_legacy = if !files.is_empty() {
        Some(kaizen_alert_doc_hash(review_id, files))
    } else {
        None
    };

    let tool = super::handlers::tracker_stamp::lifecycle_tool_name(repo)?;
    let label = super::project_binding::tracker_label_for_inputs(repo, inputs, "kaizen")?
        .unwrap_or_else(|| "kaizen".into());
    let (items, list_truncated) = list_all_kaizen_issues(|after| {
        invoke_list_page(
            repo,
            &tool,
            &tc.team_key,
            tc.project_id.as_deref(),
            &label,
            after,
        )
    })?;

    let open_items: Vec<&Value> = items.iter().filter(|i| is_open_issue(i)).collect();
    let mut matched: Option<&Value> = None;
    for item in &open_items {
        if issue_matches_hash(item, &hash8_stable)
            || hash8_legacy
                .as_ref()
                .map(|h| issue_matches_hash(item, h))
                .unwrap_or(false)
            || issue_matches_structured_pattern(
                item,
                ALERT_KIND_POST_FIX,
                &validation_layer,
                &canonical,
            )
        {
            matched = Some(item);
            break;
        }
    }

    if let Some(item) = matched {
        let id = item
            .get("identifier")
            .or_else(|| item.get("id"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let desc = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let next = parse_occurrence_count(desc).saturating_add(1);
        let evidence = parse_evidence_refs(inputs);
        let evidence_md = if evidence.is_empty() {
            "—".to_string()
        } else {
            evidence
                .iter()
                .map(|e| format!("`{e}`"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut new_body = if desc.contains("`canonical_target_module`") {
            bump_occurrence_count_in_body(desc, next)
        } else {
            build_post_fix_body(
                ALERT_KIND_POST_FIX,
                &validation_layer,
                &canonical,
                &hash8_stable,
                next,
                &source_tracker_ref,
                &evidence_md,
                review_id,
                alert_justification,
            )
        };
        // Anclar hash estable sin borrar evidencia heredada.
        if !new_body.contains(&hash8_stable) {
            new_body.push_str(&format!("\n| `hash8` | `{hash8_stable}` |\n"));
        }
        super::capsules::invoke_tool_for_process(
            repo,
            &tool,
            &json!({
                "request": {
                    "operation": "create_comment",
                    "issue_ref": id,
                    "project_id": tc.project_id,
                    "body": recurrence_comment(
                        &hash8_stable,
                        &source_tracker_ref,
                        review_id,
                        next
                    ),
                }
            }),
            Some("materialize-kaizen-alert-doc"),
        )?;
        super::capsules::invoke_tool_for_process(
            repo,
            &tool,
            &json!({
                "request": {
                    "operation": "update_issue_description",
                    "issue_ref": id,
                    "project_id": tc.project_id,
                    "description": new_body,
                }
            }),
            Some("materialize-kaizen-alert-doc"),
        )?;
        return Ok(json!({
            "success": true,
            "target_path": id,
            "issue_ref": id,
            "message": "reincidencia Kaizen registrada",
            "hash8": hash8_stable,
            "outcome": "recurrence",
            "occurrence_count": next,
            "canonical_target_module": canonical,
        }));
    }

    let open_auto = open_items
        .iter()
        .filter(|i| is_automatic_kaizen_issue(i))
        .count();
    let wip_limit = load_wip_limit(repo);
    if list_truncated || open_auto >= wip_limit {
        return Ok(json!({
            "success": true,
            "message": if list_truncated {
                "list_truncated: alta diferida sin match claro"
            } else {
                "wip_saturated: alta Kaizen diferida"
            },
            "hash8": hash8_stable,
            "outcome": "wip_saturated",
            "wip_limit": wip_limit,
            "open_kaizen_count": open_auto,
            "list_truncated": list_truncated,
            "canonical_target_module": canonical,
        }));
    }

    let evidence = parse_evidence_refs(inputs);
    let evidence_md = if evidence.is_empty() {
        "—".to_string()
    } else {
        evidence
            .iter()
            .map(|e| format!("`{e}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let body = build_post_fix_body(
        ALERT_KIND_POST_FIX,
        &validation_layer,
        &canonical,
        &hash8_stable,
        1,
        &source_tracker_ref,
        &evidence_md,
        review_id,
        alert_justification,
    );
    let created = super::capsules::invoke_tool_for_process(
        repo,
        &tool,
        &json!({
            "request": {
                "operation": "create_issue",
                "team_key": tc.team_key,
                "project_id": tc.project_id,
                "title": format!("Kaizen {hash8_stable}"),
                "description": body,
                "labels": [label],
                "state_name": "Backlog",
            }
        }),
        Some("materialize-kaizen-alert-doc"),
    )?;
    let id = created.get("issue_ref").and_then(|v| v.as_str()).unwrap_or("");
    Ok(json!({
        "success": true,
        "target_path": id,
        "issue_ref": id,
        "message": "issue Kaizen materializado",
        "hash8": hash8_stable,
        "outcome": "created",
        "occurrence_count": 1,
        "canonical_target_module": canonical,
    }))
}

fn run_file_post_fix(
    repo: &Path,
    inputs: &Value,
    review_id: &str,
    alert_justification: &str,
    files: &[String],
) -> Result<Value, String> {
    let validation_layer = required_str(inputs, "validation_layer")?;
    let target_module = required_str(inputs, "target_module")?;
    let source_tracker_ref = required_str(inputs, "source_tracker_ref")?;
    let canonical = canonical_target_module(repo, &target_module)?;
    let hash8 = kaizen_alert_pattern_hash(ALERT_KIND_POST_FIX, &validation_layer, &canonical);
    let todo_name = format!("PENDING_AUDIT_DOC_{hash8}.md");

    if let Some(existing) =
        find_open_post_fix_audit_doc(repo, &hash8, ALERT_KIND_POST_FIX, &validation_layer, &canonical)
    {
        let existing_rel = existing
            .strip_prefix(repo)
            .unwrap_or(&existing)
            .to_string_lossy()
            .replace('\\', "/");
        return Ok(json!({
            "success": true,
            "target_path": existing_rel,
            "message": "TODO Kaizen abierto misma huella estable (idempotente post-fix)",
            "hash8": hash8,
            "outcome": "idempotent",
            "canonical_target_module": canonical,
            "source_tracker_ref": source_tracker_ref,
        }));
    }

    // Match legado por hash con review_id si hay files.
    if !files.is_empty() {
        let legacy = kaizen_alert_doc_hash(review_id, files);
        let listed = super::tracker_lifecycle_port::invoke(
            repo,
            inputs,
            json!({"operation": "list_issues", "kind": "all"}),
            "materialize-kaizen-alert-doc",
        )
        .unwrap_or(json!({ "items": [] }));
        let already = listed
            .get("items")
            .and_then(|v| v.as_array())
            .map(|items| {
                items.iter().any(|item| {
                    item.get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .contains(&legacy)
                })
            })
            .unwrap_or(false);
        if already {
            return Ok(json!({
                "success": true,
                "target_path": format!("PENDING_AUDIT_DOC_{legacy}.md"),
                "message": "TODO Kaizen ya existente (idempotente legado)",
                "hash8": hash8,
                "hash8_legacy": legacy,
                "outcome": "idempotent",
                "canonical_target_module": canonical,
            }));
        }
    }

    let evidence = parse_evidence_refs(inputs);
    let evidence_md = if evidence.is_empty() {
        if files.is_empty() {
            "—".to_string()
        } else {
            files
                .iter()
                .map(|h| format!("`{h}`"))
                .collect::<Vec<_>>()
                .join(", ")
        }
    } else {
        evidence
            .iter()
            .map(|e| format!("`{e}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let body = build_post_fix_body(
        ALERT_KIND_POST_FIX,
        &validation_layer,
        &canonical,
        &hash8,
        1,
        &source_tracker_ref,
        &evidence_md,
        review_id,
        alert_justification,
    );
    let created = super::tracker_lifecycle_port::invoke(
        repo,
        inputs,
        json!({
            "operation": "create_issue",
            "title": todo_name,
            "description": body,
        }),
        "materialize-kaizen-alert-doc",
    )?;
    let rel_path = created
        .get("artifact_path")
        .and_then(|v| v.as_str())
        .unwrap_or(todo_name.as_str())
        .to_string();
    Ok(json!({
        "success": true,
        "target_path": rel_path,
        "message": "TODO Kaizen materializado",
        "hash8": hash8,
        "outcome": "created",
        "occurrence_count": 1,
        "canonical_target_module": canonical,
    }))
}

/// Ejecuta `materialize-kaizen-alert-doc` (paridad `execute-action.py::_run_materialize_kaizen_alert_doc`).
pub fn run(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let review_id = required_str(inputs, "review_id")?;
    let alert_justification = required_str(inputs, "alert_justification")?;
    let kind = alert_kind_of(inputs).to_string();

    let files = if kind == ALERT_KIND_POST_FIX {
        let mut f = parse_implicated_files_optional(inputs);
        if f.is_empty() {
            f = parse_evidence_refs(inputs);
        }
        f
    } else {
        parse_implicated_files(inputs)?
    };

    if let Some(tc) = super::project_binding::tracker_config_for_inputs(repo, inputs)? {
        if kind == ALERT_KIND_POST_FIX {
            return run_tracker_post_fix(
                repo,
                inputs,
                &tc,
                &review_id,
                &alert_justification,
                &files,
            );
        }
        return run_tracker_legacy(
            repo,
            inputs,
            &tc,
            &review_id,
            &alert_justification,
            &files,
        );
    }

    if kind == ALERT_KIND_POST_FIX {
        return run_file_post_fix(repo, inputs, &review_id, &alert_justification, &files);
    }

    let hash8 = kaizen_alert_doc_hash(&review_id, &files);
    let todo_name = format!("PENDING_AUDIT_DOC_{hash8}.md");
    let listed = super::tracker_lifecycle_port::invoke(
        repo,
        inputs,
        json!({"operation": "list_issues", "kind": "all"}),
        "materialize-kaizen-alert-doc",
    )
    .unwrap_or(json!({ "items": [] }));
    let already = listed
        .get("items")
        .and_then(|v| v.as_array())
        .map(|items| {
            items.iter().any(|item| {
                item.get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .contains(&hash8)
            })
        })
        .unwrap_or(false);
    if already {
        return Ok(json!({
            "success": true,
            "target_path": todo_name,
            "message": "TODO Kaizen ya existente (idempotente)",
            "hash8": hash8,
            "outcome": "idempotent",
        }));
    }

    let alert_kind = kind.as_str();

    if let Some(existing) = find_open_kaizen_audit_doc(repo, alert_kind, &files) {
        let existing_rel = existing
            .strip_prefix(repo)
            .unwrap_or(&existing)
            .to_string_lossy()
            .replace('\\', "/");
        return Ok(json!({
            "success": true,
            "target_path": existing_rel,
            "message": "TODO Kaizen abierto misma huella (idempotente por alert_kind+files)",
            "hash8": hash8,
            "content_fingerprint": kaizen_alert_content_fingerprint(alert_kind, &files),
            "outcome": "idempotent",
        }));
    }

    let persist_cell = optional_cell(inputs, "persist_ref");
    let branch_cell = optional_cell(inputs, "pr_branch");
    let impacts_cell = impacts_doc_cell(inputs);
    let hits_md = files
        .iter()
        .map(|h| format!("`{h}`"))
        .collect::<Vec<_>>()
        .join(", ");

    let body = build_todo_body(
        &todo_name,
        &review_id,
        &alert_justification,
        alert_kind,
        &persist_cell,
        &branch_cell,
        &impacts_cell,
        &hits_md,
    );
    let created = super::tracker_lifecycle_port::invoke(
        repo,
        inputs,
        json!({
            "operation": "create_issue",
            "title": todo_name,
            "description": body,
        }),
        "materialize-kaizen-alert-doc",
    )?;
    let rel_path = created
        .get("artifact_path")
        .and_then(|v| v.as_str())
        .unwrap_or(todo_name.as_str())
        .to_string();

    Ok(json!({
        "success": true,
        "target_path": rel_path,
        "message": "TODO Kaizen materializado",
        "hash8": hash8,
        "outcome": "created",
        "occurrence_count": 1,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use std::fs;

    fn feat(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Feature, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn seed_lab_file_tracker(repo: &Path) {
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"instance":{"projects":".SddIA/projects"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join(".SddIA/projects")).unwrap();
        fs::write(
            repo.join(".SddIA/projects/lab.md"),
            "---\nid: lab\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\nproject_root: \".\"\nmanifest_ref: .SddIA/project.md\ncodex_slug: codex-software-engineering\nstatus: active\n---\n",
        )
        .unwrap();
        fs::write(
            repo.join(".SddIA/project.md"),
            "---\nid: lab\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\ngit_remote: https://example.invalid/lab.git\ntracker:\n  provider: file\ndocs_layout:\n  todos_pending: docs/todos/pending\n  todos_done: docs/todos/done\n---\n",
        )
        .unwrap();
    }

    #[test]
    fn kaizen_alert_doc_hash_deterministic_and_order_invariant() {
        let h1 = kaizen_alert_doc_hash(
            "rev-1",
            &["b.md".to_string(), "a.md".to_string()],
        );
        let h2 = kaizen_alert_doc_hash(
            "rev-1",
            &["a.md".to_string(), "b.md".to_string()],
        );
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 8);
        assert_ne!(
            kaizen_alert_doc_hash("rev-2", &["a.md".to_string()]),
            h1
        );
    }

    #[test]
    fn ac_hash_pattern_independent_of_review_and_source() {
        let h1 = kaizen_alert_pattern_hash(
            ALERT_KIND_POST_FIX,
            "unit",
            "SddIA/engine/execute-process/src/engine/handlers/refine_item",
        );
        let h2 = kaizen_alert_pattern_hash(
            ALERT_KIND_POST_FIX,
            "unit",
            "SddIA/engine/execute-process/src/engine/handlers/refine_item",
        );
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 8);
        // Misma capa/módulo → mismo hash aunque review_id/source cambien (fuera de la huella).
        assert_ne!(
            kaizen_alert_pattern_hash(ALERT_KIND_POST_FIX, "unit", "other/module"),
            h1
        );
    }

    #[test]
    fn ac_canon_file_and_dir_converge() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let mod_dir = repo.join("SddIA/engine/execute-process/src/engine/handlers/refine_item");
        fs::create_dir_all(&mod_dir).unwrap();
        fs::write(mod_dir.join("mod.rs"), "pub mod run;\n").unwrap();
        fs::write(mod_dir.join("run.rs"), "pub fn run() {}\n").unwrap();

        let from_file = canonical_target_module(
            repo,
            "SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs",
        )
        .unwrap();
        let from_dir = canonical_target_module(
            repo,
            "SddIA/engine/execute-process/src/engine/handlers/refine_item/",
        )
        .unwrap();
        assert_eq!(from_file, from_dir);
        assert_eq!(
            from_file,
            "SddIA/engine/execute-process/src/engine/handlers/refine_item"
        );
        assert_eq!(
            kaizen_alert_pattern_hash(ALERT_KIND_POST_FIX, "unit", &from_file),
            kaizen_alert_pattern_hash(ALERT_KIND_POST_FIX, "unit", &from_dir)
        );
    }

    #[test]
    fn ac_list_paginates_until_exhausted() {
        let mut calls = 0usize;
        let (items, truncated) = list_all_kaizen_issues(|after| {
            calls += 1;
            match after.as_deref() {
                None => Ok(json!({
                    "items": [{ "title": "Kaizen aaaaaaaa", "state": "Backlog" }],
                    "page_info": { "has_next_page": true, "end_cursor": "c1" }
                })),
                Some("c1") => Ok(json!({
                    "items": [{ "title": "Kaizen bbbbbbbb", "state": "Backlog" }],
                    "page_info": { "has_next_page": false, "end_cursor": null }
                })),
                other => panic!("cursor inesperado: {other:?}"),
            }
        })
        .unwrap();
        assert_eq!(calls, 2);
        assert!(!truncated);
        assert_eq!(items.len(), 2);
        assert!(items[1]["title"].as_str().unwrap().contains("bbbbbbbb"));
    }

    #[test]
    fn ac_legacy_match_via_hash_in_title() {
        let item = json!({
            "title": "Kaizen deadbeef",
            "description": "legacy body",
            "state": "Backlog"
        });
        assert!(issue_matches_hash(&item, "deadbeef"));
        assert!(!issue_matches_hash(&item, "cafebabe"));
    }

    #[test]
    fn bump_occurrence_rewrites_cell() {
        let body = "| `occurrence_count` | `1` |\n| `hash8` | `abc` |\n";
        let next = bump_occurrence_count_in_body(body, 2);
        assert!(next.contains("| `occurrence_count` | `2` |"));
        assert_eq!(parse_occurrence_count(&next), 2);
    }

    #[test]
    fn materialize_kaizen_alert_doc_creates_and_idempotent() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join("docs/todos/pending")).unwrap();
        seed_lab_file_tracker(repo);

        let foo = feat("foo");
        let foo_spec = format!("{foo}/spec.md");
        let inputs = json!({
            "project_slug": "lab",
            "review_id": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
            "alert_justification": "DIA parity gap",
            "implicated_files": [foo_spec.clone(), "README.md"],
            "persist_ref": foo,
            "pr_branch": "feat/foo",
            "impacts_doc": false
        });

        let out = run(repo, &inputs).expect("first run");
        assert_eq!(out.get("success"), Some(&json!(true)));
        assert_eq!(out.get("message"), Some(&json!("TODO Kaizen materializado")));
        let hash8 = out.get("hash8").and_then(|v| v.as_str()).expect("hash8");
        assert_eq!(hash8.len(), 8);

        let path = out
            .get("target_path")
            .and_then(|v| v.as_str())
            .expect("target_path");
        let full = repo.join(path);
        assert!(full.is_file());
        let content = fs::read_to_string(&full).unwrap();
        assert!(content.contains("PENDING_AUDIT_DOC_"));
        assert!(content.contains("DIA parity gap"));
        assert!(content.contains(&foo_spec));
        assert!(content.contains("Checklist DIA"));

        let out2 = run(repo, &inputs).expect("second run");
        assert_eq!(
            out2.get("message"),
            Some(&json!("TODO Kaizen ya existente (idempotente)"))
        );
        assert_eq!(out2.get("hash8"), Some(&json!(hash8)));
    }

    #[test]
    fn materialize_kaizen_alert_doc_rejects_empty_files() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let err = run(
            tmp.path(),
            &json!({
                "review_id": "r",
                "alert_justification": "j",
                "implicated_files": ["", "  "]
            }),
        )
        .unwrap_err();
        assert!(err.contains("implicated_files no contiene rutas válidas"));
    }

    #[test]
    fn materialize_dedupes_open_doc_same_files_different_review() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join("docs/todos/pending")).unwrap();
        seed_lab_file_tracker(repo);

        let files = json!([
            "eda://domain/aaa",
            "eda://domain/bbb"
        ]);
        let first = json!({
            "project_slug": "lab",
            "review_id": "11111111-1111-1111-1111-111111111111",
            "alert_justification": "Auditoría event-bus-audit: 86 dead-letter",
            "alert_kind": "event-bus-audit",
            "implicated_files": files,
        });
        let second = json!({
            "project_slug": "lab",
            "review_id": "22222222-2222-2222-2222-222222222222",
            "alert_justification": "Auditoría event-bus-audit: 86 dead-letter (otra corrida)",
            "alert_kind": "event-bus-audit",
            "implicated_files": [
                "eda://domain/bbb",
                "eda://domain/aaa"
            ],
        });

        let out1 = run(repo, &first).expect("first");
        assert_eq!(out1.get("message"), Some(&json!("TODO Kaizen materializado")));
        let path1 = out1.get("target_path").and_then(|v| v.as_str()).unwrap().to_string();
        let content = fs::read_to_string(repo.join(&path1)).unwrap();
        assert!(!content.contains("fuga de conocimiento documental"), "{content}");
        assert!(!content.contains("sensor DIA"), "{content}");
        assert!(content.contains("Checklist bus"), "{content}");
        assert!(
            content.contains("- [ ] Contrastar métricas de la alerta con el censo del bus"),
            "{content}"
        );

        let out2 = run(repo, &second).expect("second");
        assert_eq!(
            out2.get("message"),
            Some(&json!("TODO Kaizen abierto misma huella (idempotente por alert_kind+files)"))
        );
        assert_eq!(
            out2.get("target_path").and_then(|v| v.as_str()),
            Some(path1.as_str())
        );

        let count = fs::read_dir(repo.join("docs/todos/pending"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("md"))
            .count();
        assert_eq!(count, 1);
    }

    #[test]
    fn ac_postfix_file_create_and_idempotent_different_review() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join("docs/todos/pending")).unwrap();
        seed_lab_file_tracker(repo);
        let mod_dir = repo.join("SddIA/engine/execute-process/src/engine/handlers/refine_item");
        fs::create_dir_all(&mod_dir).unwrap();
        fs::write(mod_dir.join("mod.rs"), "pub mod run;\n").unwrap();
        fs::write(mod_dir.join("run.rs"), "pub fn run() {}\n").unwrap();

        let first = json!({
            "project_slug": "lab",
            "review_id": "11111111-1111-1111-1111-111111111111",
            "alert_justification": "falta test unit",
            "alert_kind": ALERT_KIND_POST_FIX,
            "validation_layer": "unit",
            "target_module": "SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs",
            "source_tracker_ref": "AUT-101",
            "evidence_refs": ["docs/audits/x.md"],
        });
        let second = json!({
            "project_slug": "lab",
            "review_id": "22222222-2222-2222-2222-222222222222",
            "alert_justification": "falta test unit (otro PR)",
            "alert_kind": ALERT_KIND_POST_FIX,
            "validation_layer": "unit",
            "target_module": "SddIA/engine/execute-process/src/engine/handlers/refine_item/",
            "source_tracker_ref": "AUT-202",
        });

        let out1 = run(repo, &first).expect("first");
        assert_eq!(out1.get("outcome"), Some(&json!("created")));
        let h1 = out1.get("hash8").and_then(|v| v.as_str()).unwrap().to_string();
        let out2 = run(repo, &second).expect("second");
        assert_eq!(out2.get("outcome"), Some(&json!("idempotent")));
        assert_eq!(out2.get("hash8").and_then(|v| v.as_str()), Some(h1.as_str()));
        let count = fs::read_dir(repo.join("docs/todos/pending"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("md"))
            .count();
        assert_eq!(count, 1);
    }

    #[test]
    fn ac_postfix_rejects_missing_required_fields() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        seed_lab_file_tracker(repo);
        let err = run(
            repo,
            &json!({
                "project_slug": "lab",
                "review_id": "r",
                "alert_justification": "j",
                "alert_kind": ALERT_KIND_POST_FIX,
                "validation_layer": "unit",
            }),
        )
        .unwrap_err();
        assert!(err.contains("target_module") || err.contains("source_tracker_ref"));
    }
}
