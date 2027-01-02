//! Auditoría de interacciones LLM por `tracker_ref` (AUT-7).

use super::done_gate::fetch_issue;
use super::item_lifecycle_frontmatter::normalize_item_markdown;
use super::project_binding;
use super::workspace::load_paths_config;
use chrono::Utc;
use serde_json::{json, Value};
use serde_yaml::Value as YamlValue;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const FM_LLMA_AUDIT: &str = "llm_audit";
const ACTIVE: &str = "active";
const INACTIVE: &str = "inactive";

const KARMA2_ENTITY_TYPES: &[&str] = &["skill", "tool", "action", "process"];

pub struct InteractionRow {
    pub entity_type: String,
    pub entity_id: String,
    pub invoked_by: String,
    pub timestamp: String,
}

pub fn normalize_entity_type(raw: &str) -> Result<String, String> {
    let t = raw.trim().to_lowercase();
    if KARMA2_ENTITY_TYPES.contains(&t.as_str()) {
        Ok(t)
    } else {
        Err(format!(
            "entity_type inválido: '{raw}' (esperado skill|tool|action|process)"
        ))
    }
}

pub struct FrictionRow {
    pub comando: String,
    pub success: bool,
    pub error_code: String,
    pub handler: String,
    pub mensaje: String,
}

/// Fila de auditoría para la sección dedicada `## Ejecuciones de Agente` (AUT-122).
/// Preserva intacta la tabla de 4 columnas `entity_type | entity_id | invoked_by | timestamp`.
#[derive(Debug, Clone)]
pub struct AgentExecutionAuditRow {
    pub agent_id: String,
    pub thinking_profile: String,
    pub llm_provider: String,
    pub resolved_model: String,
    pub phase_id: String,
    pub timestamp: String,
}

fn audits_dir(repo: &Path) -> Result<PathBuf, String> {
    let cfg = load_paths_config(repo)?;
    let rel = cfg
        .get("paths")
        .and_then(|p| p.get("auditsPath"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "paths.auditsPath no resuelto".to_string())?;
    Ok(repo.join(rel))
}


fn audit_path_for_json(repo: &Path, path: &Path) -> String {
    crate::engine::diff_seal::path_for_json(repo, path).unwrap_or_else(|| {
        crate::engine::diff_seal::normalize_persist_ref_relative(repo, &path.to_string_lossy())
    })
}

fn audit_path(repo: &Path, tracker_ref: &str) -> Result<PathBuf, String> {
    let safe = tracker_ref
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect::<String>();
    if safe.is_empty() {
        return Err("tracker_ref inválido".into());
    }
    Ok(audits_dir(repo)?.join(format!("{safe}.md")))
}

/// Ruta de audit FS para limpieza post-init fallido (AUT-381).
pub(crate) fn tracker_audit_path(repo: &Path, tracker_ref: &str) -> Result<PathBuf, String> {
    audit_path(repo, tracker_ref)
}

fn fm_from_description(description: &str) -> Result<YamlValue, String> {
    let normalized = normalize_item_markdown(description)?;
    let trimmed = normalized.trim_start();
    if !trimmed.starts_with("---") {
        return Err("sin frontmatter".into());
    }
    let rest = trimmed.strip_prefix("---").unwrap_or(trimmed);
    let end = rest
        .find("\n---")
        .ok_or_else(|| "frontmatter sin cierre".to_string())?;
    let fm_text = rest[..end].trim();
    serde_yaml::from_str(fm_text).map_err(|e| e.to_string())
}

fn llm_audit_from_fm(fm: &YamlValue) -> &'static str {
    match fm.get(FM_LLMA_AUDIT).and_then(|v| v.as_str()).map(str::trim) {
        Some(ACTIVE) => ACTIVE,
        Some(INACTIVE) => INACTIVE,
        _ => INACTIVE,
    }
}

pub fn llm_audit_mode_from_description(description: &str) -> Result<&'static str, String> {
    let fm = fm_from_description(description)?;
    Ok(llm_audit_from_fm(&fm))
}

/// Peaje lifecycle: solo `llm_audit: inactive` bloquea; ausente equivale a active (AUT-47).
pub fn lifecycle_peaje_audit_blocked(description: &str) -> Result<bool, String> {
    let fm = fm_from_description(description)?;
    Ok(matches!(
        fm.get(FM_LLMA_AUDIT).and_then(|v| v.as_str()).map(str::trim),
        Some(INACTIVE)
    ))
}

pub fn resolve_tracker_ref(inputs: &Value) -> Option<String> {
    for key in ["tracker_ref", "item_ref", "pbi_ref", "issue_ref"] {
        if let Some(s) = inputs.get(key).and_then(|v| v.as_str()) {
            let t = s.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn resolve_tracker_ref_for_peaje(repo: &Path, process_inputs: &Value) -> Option<String> {
    resolve_tracker_ref(process_inputs).or_else(|| {
        super::tracker_pbi_meta::resolve_tracker_ref_for_lifecycle(repo, process_inputs)
    })
}

pub fn fetch_llm_audit_active(repo: &Path, tracker_ref: &str) -> Result<bool, String> {
    let project_id = project_binding::tracker_config_for_inputs(repo, &json!({}))?
        .and_then(|tc| tc.project_id);
    let issue = fetch_issue(repo, tracker_ref, "llm-interaction-audit", project_id.as_deref())?;
    let desc = issue
        .get("description")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "fetch_issue sin description".to_string())?;
    Ok(llm_audit_mode_from_description(desc)? == ACTIVE)
}

fn row_key(row: &InteractionRow) -> String {
    format!(
        "{}|{}|{}|{}",
        row.entity_type.trim(),
        row.entity_id.trim(),
        row.invoked_by.trim(),
        row.timestamp.trim()
    )
}

fn parse_existing_rows(body: &str) -> std::collections::HashSet<String> {
    let mut keys = std::collections::HashSet::new();
    let karma2 = body.contains("entity_type") && body.contains("invoked_by");
    for line in body.lines() {
        let line = line.trim();
        if !line.starts_with('|') || line.contains("---") {
            continue;
        }
        if line.contains("Timestamp") || line.contains("entity_type") {
            continue;
        }
        let cols: Vec<&str> = line.split('|').map(str::trim).filter(|s| !s.is_empty()).collect();
        if karma2 && cols.len() >= 4 {
            keys.insert(format!(
                "{}|{}|{}|{}",
                cols[0].to_lowercase(),
                cols[1],
                cols[2],
                cols[3]
            ));
        } else if !karma2 && cols.len() >= 4 {
            let (ts, resumen) = if cols.len() >= 5 {
                (cols[1], cols[4])
            } else {
                (cols[0], cols[3])
            };
            if resumen != "Resumen" {
                keys.insert(format!("legacy|{ts}|{resumen}"));
            }
        }
    }
    keys
}

fn ensure_audit_shell(_repo: &Path, path: &Path, tracker_ref: &str) -> Result<(), String> {
    if path.is_file() {
        return Ok(());
    }
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let created = Utc::now().format("%Y-%m-%d").to_string();
    let doc_uuid = Uuid::new_v4();
    let content = format!(
        "---\nuuid: \"{doc_uuid}\"\nid: llm-interaction-audit-{tracker_ref}\n\
type: audit\nversion: \"1.0.0\"\ntracker_ref: {tracker_ref}\n\
process: llm-interaction-audit\ncreated: \"{created}\"\n---\n\n\
# Auditoría de interacciones LLM — {tracker_ref}\n\n\
| entity_type | entity_id | invoked_by | timestamp |\n\
| --- | --- | --- | --- |\n"
    );
    fs::write(path, content).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn append_interaction(
    repo: &Path,
    tracker_ref: &str,
    row: &InteractionRow,
    require_active: bool,
) -> Result<Value, String> {
    if require_active && !fetch_llm_audit_active(repo, tracker_ref)? {
        return Ok(json!({"skipped": true, "reason": "llm_audit_inactive"}));
    }
    let path = audit_path(repo, tracker_ref)?;
    ensure_audit_shell(repo, &path, tracker_ref)?;
    let mut text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    normalize_entity_type(&row.entity_type)?;
    let keys = parse_existing_rows(&text);
    let key = row_key(row);
    if keys.contains(&key) {
        return Ok(json!({
            "skipped": true,
            "reason": "duplicate_row",
            "path": audit_path_for_json(repo, &path)
        }));
    }
    let line = format!(
        "| {} | {} | {} | {} |\n",
        row.entity_type, row.entity_id, row.invoked_by, row.timestamp
    );
    let sep = "| --- | --- | --- | --- |";
    if let Some(idx) = text.find(sep) {
        let insert_at = text[idx..]
            .find('\n')
            .map(|o| idx + o + 1)
            .unwrap_or(text.len());
        text.insert_str(insert_at, &line);
    } else {
        text.push('\n');
        text.push_str(&line);
    }
    fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(json!({"written": true, "path": audit_path_for_json(repo, &path)}))
}

pub fn append_friction(
    repo: &Path,
    tracker_ref: &str,
    friction: &FrictionRow,
    require_active: bool,
) -> Result<Value, String> {
    if require_active && !fetch_llm_audit_active(repo, tracker_ref)? {
        return Ok(json!({"skipped": true, "reason": "llm_audit_inactive"}));
    }
    let path = audit_path(repo, tracker_ref)?;
    ensure_audit_shell(repo, &path, tracker_ref)?;
    let mut text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    if !text.contains("## Fricción") {
        text.push_str("\n## Fricción — `./sddia-run.sh`\n\n");
        text.push_str("| Campo | Valor |\n| --- | --- |\n");
    }
    let block = format!(
        "\n| Comando | `{}` |\n| `success` | `{}` |\n| `error_code` | `{}` |\n| handler | `{}` |\n| mensaje | {} |\n",
        friction.comando.replace('`', "'"),
        friction.success,
        friction.error_code,
        friction.handler,
        friction.mensaje.replace('|', "/")
    );
    text.push_str(&block);
    fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(json!({"written": true, "path": audit_path_for_json(repo, &path)}))
}

fn agent_exec_row_key(row: &AgentExecutionAuditRow) -> String {
    format!(
        "agent_exec|{}|{}|{}|{}|{}|{}",
        row.agent_id.trim(),
        row.thinking_profile.trim(),
        row.llm_provider.trim(),
        row.resolved_model.trim(),
        row.phase_id.trim(),
        row.timestamp.trim()
    )
}

fn parse_existing_agent_exec_rows(body: &str) -> std::collections::HashSet<String> {
    let mut keys = std::collections::HashSet::new();
    let Some(idx) = body.find("## Ejecuciones de Agente") else {
        return keys;
    };
    for line in body[idx..].lines() {
        let line = line.trim();
        if !line.starts_with('|') || line.contains("---") || line.contains("thinking_profile") {
            continue;
        }
        let cols: Vec<&str> = line
            .split('|')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if cols.len() >= 6 {
            keys.insert(format!(
                "agent_exec|{}|{}|{}|{}|{}|{}",
                cols[0], cols[1], cols[2], cols[3], cols[4], cols[5]
            ));
        }
    }
    keys
}

/// Registra una fila en la sección dedicada `## Ejecuciones de Agente` de `docs/audits/{tracker_ref}.md`,
/// sin alterar la tabla de 4 columnas ni `KARMA2_ENTITY_TYPES` (AUT-122).
pub fn append_agent_execution(
    repo: &Path,
    tracker_ref: &str,
    row: &AgentExecutionAuditRow,
    require_active: bool,
) -> Result<Value, String> {
    if require_active && !fetch_llm_audit_active(repo, tracker_ref)? {
        return Ok(json!({"skipped": true, "reason": "llm_audit_inactive"}));
    }
    let path = audit_path(repo, tracker_ref)?;
    ensure_audit_shell(repo, &path, tracker_ref)?;
    let mut text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let existing = parse_existing_agent_exec_rows(&text);
    let key = agent_exec_row_key(row);
    if existing.contains(&key) {
        return Ok(json!({
            "skipped": true,
            "reason": "duplicate_row",
            "path": audit_path_for_json(repo, &path),
        }));
    }
    if !text.contains("## Ejecuciones de Agente") {
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(
            "\n## Ejecuciones de Agente\n\n| agent_id | thinking_profile | llm_provider | resolved_model | phase_id | timestamp |\n| --- | --- | --- | --- | --- | --- |\n",
        );
    }
    let model_cell = if row.resolved_model.trim().is_empty() {
        "none"
    } else {
        row.resolved_model.trim()
    };
    let line = format!(
        "| {} | {} | {} | {} | {} | {} |\n",
        row.agent_id.trim(),
        row.thinking_profile.trim(),
        row.llm_provider.trim(),
        model_cell,
        row.phase_id.trim(),
        row.timestamp.trim()
    );
    text.push_str(&line);
    fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(json!({"written": true, "path": audit_path_for_json(repo, &path)}))
}

/// Hook best-effort tras cada fase de agente en procesos de ciclo (`feature`, `bug-fix`, `refactorization`).
pub fn maybe_record_agent_phase_execution(
    repo: &Path,
    process_name: &str,
    phase_id: &str,
    process_inputs: &Value,
    phase_entry: &Value,
) {
    if !matches!(process_name, "feature" | "bug-fix" | "refactorization") {
        return;
    }
    let Some(tracker_ref) = resolve_tracker_ref_for_peaje(repo, process_inputs) else {
        return;
    };
    let agents: Vec<String> = phase_entry
        .get("agent_ids")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let agent_id = if agents.is_empty() {
        "unknown".to_string()
    } else {
        agents.join(",")
    };
    let thinking_profile = phase_entry
        .get("thinking_profile")
        .and_then(|v| v.as_str())
        .unwrap_or("execution")
        .to_string();
    let llm_provider = phase_entry
        .get("llm_provider")
        .and_then(|v| v.as_str())
        .unwrap_or("unconfigured")
        .to_string();
    let resolved_model = phase_entry
        .get("resolved_model")
        .and_then(|v| v.as_str())
        .unwrap_or("none")
        .to_string();
    let timestamp = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let row = AgentExecutionAuditRow {
        agent_id,
        thinking_profile,
        llm_provider,
        resolved_model,
        phase_id: phase_id.to_string(),
        timestamp,
    };
    let _ = append_agent_execution(repo, &tracker_ref, &row, false);
}

/// AUT-215: true si el ciclo ya cruzó umbral físico remoto (push/PR) — no mutar `docs/audits/`.
pub fn lifecycle_audit_fs_frozen(state: &Value) -> bool {
    let pr_ok = |v: Option<&Value>| {
        v.and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_some()
    };
    if pr_ok(state.get("pr_url")) {
        return true;
    }
    if state.get("delivery_push").is_some() {
        return true;
    }
    if pr_ok(state.get("delivery_close").and_then(|d| d.get("pr_url"))) {
        return true;
    }
    // Defensa: delivery_push aún no copiado; fase hija «Publicación remota» executed.
    let phases = state
        .get("delivery_close")
        .and_then(|d| d.get("execution_report"))
        .and_then(|r| r.get("phases"))
        .and_then(|v| v.as_array())
        .or_else(|| {
            state
                .get("execution_report")
                .and_then(|r| r.get("phases"))
                .and_then(|v| v.as_array())
        });
    phases
        .map(|phases| {
            phases.iter().any(|p| {
                p.get("phase_name").and_then(|v| v.as_str()) == Some("Publicación remota")
                    && p.get("status").and_then(|v| v.as_str()) == Some("executed")
            })
        })
        .unwrap_or(false)
}

pub fn maybe_record_friction_on_failure(
    repo: &Path,
    process_name: &str,
    process_inputs: &Value,
    state: &Value,
    success: bool,
    exit_code: i32,
) {
    if success || exit_code == 0 {
        return;
    }
    if !matches!(process_name, "feature" | "bug-fix" | "refactorization") {
        return;
    }
    if lifecycle_audit_fs_frozen(state) {
        return;
    }
    let tracker_ref = match resolve_tracker_ref_for_peaje(repo, process_inputs) {
        Some(t) => t,
        None => return,
    };
    let failed = state.get("phase_reports").and_then(|v| v.as_array()).map(|arr| {
        super::phase_terminal::aggregate_execution_terminal(arr, state)
    });
    let (handler, error_code, mensaje) = if let Some(v) = failed {
        if let Some(fp) = v.failed_phase.as_ref() {
            (
                fp.handler.clone().unwrap_or_else(|| "execute-process".into()),
                fp.code.clone().unwrap_or_else(|| "PROCESS_FAILED".into()),
                fp.error.clone().unwrap_or_default(),
            )
        } else {
            ("execute-process".into(), "PROCESS_FAILED".into(), String::new())
        }
    } else {
        ("execute-process".into(), "PROCESS_FAILED".into(), String::new())
    };
    let friction = FrictionRow {
        comando: format!("./sddia-run.sh --process {process_name}"),
        success: false,
        error_code,
        handler,
        mensaje,
    };
    let _ = append_friction(repo, &tracker_ref, &friction, true);
}

/// Registra el peaje de un ciclo lifecycle; resultado observable en `thermodynamic_toll.llm_process_peaje`.
pub fn maybe_record_process_peaje(
    repo: &Path,
    process_name: &str,
    process_inputs: &Value,
    state: &Value,
    _success: bool,
    _exit_code: i32,
) -> Value {
    if !matches!(process_name, "feature" | "bug-fix" | "refactorization") {
        return json!(null);
    }
    let Some(tracker_ref) = resolve_tracker_ref_for_peaje(repo, process_inputs) else {
        return json!({"skipped": true, "reason": "no_tracker_ref"});
    };
    // AUT-215 AC-1: freeze FS post-publicación remota (peaje ya flush en Snapshot o no mutar trackeados).
    if lifecycle_audit_fs_frozen(state) {
        return json!({
            "skipped": true,
            "reason": "post_remote_publication_audit_freeze",
            "tracker_ref": tracker_ref,
        });
    }
    let project_id = match project_binding::tracker_config_for_inputs(repo, process_inputs) {
        Ok(cfg) => cfg.and_then(|tc| tc.project_id),
        Err(e) => {
            return json!({
                "tracker_ref": tracker_ref,
                "error": e,
            });
        }
    };
    let issue = match fetch_issue(
        repo,
        &tracker_ref,
        "llm-interaction-audit",
        project_id.as_deref(),
    ) {
        Ok(i) => i,
        Err(e) => {
            return json!({
                "tracker_ref": tracker_ref,
                "error": e,
            });
        }
    };
    let desc = match issue.get("description").and_then(|v| v.as_str()) {
        Some(d) => d,
        None => {
            return json!({
                "tracker_ref": tracker_ref,
                "error": "fetch_issue sin description",
            });
        }
    };
    match lifecycle_peaje_audit_blocked(desc) {
        Ok(true) => {
            return json!({
                "tracker_ref": tracker_ref,
                "skipped": true,
                "reason": "llm_audit_inactive",
            });
        }
        Ok(false) => {}
        Err(e) => {
            return json!({
                "tracker_ref": tracker_ref,
                "error": e,
            });
        }
    }
    let timestamp = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let row = InteractionRow {
        entity_type: "process".into(),
        entity_id: process_name.to_string(),
        invoked_by: "execute-process".into(),
        timestamp,
    };
    match append_interaction(repo, &tracker_ref, &row, false) {
        Ok(mut v) => {
            if let Some(obj) = v.as_object_mut() {
                obj.insert("tracker_ref".into(), json!(tracker_ref));
            }
            v
        }
        Err(e) => json!({
            "tracker_ref": tracker_ref,
            "error": e,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_peaje_absent_llm_audit_is_not_blocked() {
        let raw = "---\ntracker_ref: X\n---\n\n# b\n";
        assert!(!lifecycle_peaje_audit_blocked(raw).unwrap());
    }

    #[test]
    fn lifecycle_peaje_inactive_is_blocked() {
        let raw = "---\nllm_audit: inactive\ntracker_ref: X\n---\n\n# b\n";
        assert!(lifecycle_peaje_audit_blocked(raw).unwrap());
    }

    #[test]
    fn inactive_without_field() {
        let raw = "---\ntracker_ref: X\n---\n\n# b\n";
        assert_eq!(llm_audit_mode_from_description(raw).unwrap(), INACTIVE);
    }

    #[test]
    fn active_when_set() {
        let raw = "---\nllm_audit: active\ntracker_ref: X\n---\n\n# b\n";
        assert_eq!(llm_audit_mode_from_description(raw).unwrap(), ACTIVE);
    }

    #[test]
    fn dedup_row() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("docs/audits")).unwrap();
        let row = InteractionRow {
            entity_type: "process".into(),
            entity_id: "feature".into(),
            invoked_by: "execute-process".into(),
            timestamp: "2026-10-26T12:00:00Z".into(),
        };
        let r1 = append_interaction(repo, "LAB-1", &row, false).unwrap();
        assert_eq!(r1.get("written"), Some(&json!(true)));
        let r2 = append_interaction(repo, "LAB-1", &row, false).unwrap();
        assert_eq!(r2.get("reason"), Some(&json!("duplicate_row")));
    }

    #[test]
    fn shell_has_uuid_v4_and_karma2_header() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("docs/audits")).unwrap();
        let row = InteractionRow {
            entity_type: "tool".into(),
            entity_id: "git-manager".into(),
            invoked_by: "tekton".into(),
            timestamp: "2026-10-28T18:00:01Z".into(),
        };
        append_interaction(repo, "AUT-10", &row, false).unwrap();
        let text = fs::read_to_string(repo.join("docs/audits/AUT-10.md")).unwrap();
        assert!(text.contains("uuid:"));
        assert!(text.contains("entity_type"));
        assert!(text.contains("| tool | git-manager | tekton | 2026-10-28T18:00:01Z |"));
    }

    #[test]
    fn rejects_invalid_entity_type() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("docs/audits")).unwrap();
        let row = InteractionRow {
            entity_type: "agent".into(),
            entity_id: "x".into(),
            invoked_by: "y".into(),
            timestamp: "2026-10-28T18:00:00Z".into(),
        };
        assert!(normalize_entity_type("process").is_ok());
        assert!(append_interaction(repo, "LAB-1", &row, false).is_err());
    }

    #[test]
    fn lifecycle_audit_fs_frozen_true_on_delivery_push_or_pr_url() {
        assert!(lifecycle_audit_fs_frozen(&json!({"delivery_push": {"ok": true}})));
        assert!(lifecycle_audit_fs_frozen(&json!({
            "pr_url": "https://github.com/o/r/pull/1"
        })));
        assert!(lifecycle_audit_fs_frozen(&json!({
            "delivery_close": {"pr_url": "https://github.com/o/r/pull/2"}
        })));
        assert!(lifecycle_audit_fs_frozen(&json!({
            "delivery_close": {
                "execution_report": {
                    "phases": [{
                        "phase_name": "Publicación remota",
                        "status": "executed"
                    }]
                }
            }
        })));
        assert!(!lifecycle_audit_fs_frozen(&json!({})));
        assert!(!lifecycle_audit_fs_frozen(&json!({"pr_url": "  "})));
    }

    /// T-FREEZE-1: peaje con `delivery_push` no muta `docs/audits/`.
    #[test]
    fn t_freeze_1_peaje_skips_fs_after_delivery_push() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("docs/audits")).unwrap();
        let inputs = json!({"tracker_ref": "AUT-215"});
        let state = json!({"delivery_push": {"ok": true}});
        let peaje = maybe_record_process_peaje(repo, "bug-fix", &inputs, &state, true, 0);
        assert_eq!(peaje.get("skipped"), Some(&json!(true)));
        assert_eq!(
            peaje.get("reason"),
            Some(&json!("post_remote_publication_audit_freeze"))
        );
        assert!(!repo.join("docs/audits/AUT-215.md").exists());
    }

    /// T-FREEZE-2: sin umbral remoto, peaje no responde freeze (regresión predicado).
    #[test]
    fn t_freeze_2_peaje_without_threshold_is_not_freeze() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        let inputs = json!({"tracker_ref": "AUT-215"});
        let state = json!({});
        assert!(!lifecycle_audit_fs_frozen(&state));
        let peaje = maybe_record_process_peaje(repo, "bug-fix", &inputs, &state, true, 0);
        assert_ne!(
            peaje.get("reason"),
            Some(&json!("post_remote_publication_audit_freeze"))
        );
    }

    /// Fricción post-push no escribe audits.
    #[test]
    fn t_freeze_friction_skips_fs_when_frozen() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("docs/audits")).unwrap();
        let inputs = json!({"tracker_ref": "AUT-215"});
        let state = json!({
            "delivery_push": {"ok": true},
            "phase_reports": [{"status": "failed", "phase_name": "X"}]
        });
        maybe_record_friction_on_failure(repo, "bug-fix", &inputs, &state, false, 1);
        assert!(!repo.join("docs/audits/AUT-215.md").exists());
    }

    #[test]
    fn append_agent_execution_creates_dedicated_section_and_preserves_4col_table() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("docs/audits")).unwrap();
        let row4 = InteractionRow {
            entity_type: "process".into(),
            entity_id: "feature".into(),
            invoked_by: "execute-process".into(),
            timestamp: "2026-11-23T19:00:00Z".into(),
        };
        append_interaction(repo, "AUT-122", &row4, false).unwrap();

        let agent_row = AgentExecutionAuditRow {
            agent_id: "mayeuta".into(),
            thinking_profile: "reasoning".into(),
            llm_provider: "antigravity".into(),
            resolved_model: "gemini-2.5-pro".into(),
            phase_id: "stabilization".into(),
            timestamp: "2026-11-23T19:00:05Z".into(),
        };
        let r1 = append_agent_execution(repo, "AUT-122", &agent_row, false).unwrap();
        assert_eq!(r1.get("written"), Some(&json!(true)));
        let r2 = append_agent_execution(repo, "AUT-122", &agent_row, false).unwrap();
        assert_eq!(r2.get("reason"), Some(&json!("duplicate_row")));

        let text = fs::read_to_string(repo.join("docs/audits/AUT-122.md")).unwrap();
        assert!(text.contains("| entity_type | entity_id | invoked_by | timestamp |"));
        assert!(text.contains("## Ejecuciones de Agente"));
        assert!(text.contains("| mayeuta | reasoning | antigravity | gemini-2.5-pro | stabilization | 2026-11-23T19:00:05Z |"));
    }

    #[test]
    fn aut269_append_interaction_path_relative() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("docs/audits")).unwrap();
        let row = InteractionRow {
            entity_type: "process".into(),
            entity_id: "bug-fix".into(),
            invoked_by: "execute-process".into(),
            timestamp: "2026-12-15T00:00:00Z".into(),
        };
        let out = append_interaction(repo, "AUT-269", &row, false).expect("append");
        let path = out.get("path").and_then(|v| v.as_str()).unwrap_or("");
        assert_eq!(path, "docs/audits/AUT-269.md");
        assert!(!path.starts_with('/'), "peaje path no host: {path}");
    }
}
