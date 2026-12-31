//! Handlers de fase con cápsulas skill/tool/action (P5).

use super::capsules::{
    invoke_action, invoke_shell_executor, invoke_tool_capsule_json, skill_git_invoke,
    unwrap_tool_body,
};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static GH_PR_URL_RE: OnceLock<Regex> = OnceLock::new();

fn gh_pr_url_re() -> &'static Regex {
    GH_PR_URL_RE.get_or_init(|| {
        Regex::new(r"https://github\.com/[^\s/]+/[^\s/]+/pull/\d+").expect("gh pr url regex")
    })
}

fn env_truthy(key: &str) -> bool {
    std::env::var(key)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Paridad con `assert_safe_token` de `shell-executor` (sin invocar la cápsula).
fn is_shell_token_safe(token: &str) -> bool {
    !token.chars().any(|c| "\n\r;|><`".contains(c))
        && !token.contains("&&")
        && !token.contains("$(")
        && !token.contains('&')
}

/// Saneo determinista para tokens que GitHub admite pero argv de `shell-executor` rechaza.
/// No relaja la allowlist: el token resultante debe pasar `is_shell_token_safe`.
fn sanitize_shell_argv_token(token: &str) -> String {
    let mut s = token.replace("$(", "(");
    s = s.replace("&&", " and ");
    s = s.replace('&', " and ");
    s = s.replace('>', " gt ");
    s = s.replace('<', " lt ");
    s = s.replace('|', "/");
    s = s.replace(';', ",");
    s = s.replace(['\n', '\r'], " ");
    s = s.replace('`', "'");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_arguments_index(err: &str) -> Option<usize> {
    let rest = err.split("arguments[").nth(1)?;
    rest.split(']').next()?.parse().ok()
}

fn classify_delivery_error(err: &str) -> Option<&'static str> {
    if err.contains("path --body-file no pasa preflight") {
        return Some("PR_BODY_METACHAR");
    }
    if err.contains("forbidden shell metacharacters")
        || err.contains("no pasa preflight de token seguro")
    {
        if let Some(idx) = parse_arguments_index(err) {
            return Some(match idx {
                3 => "PR_TITLE_METACHAR",
                9 => "PR_BODY_METACHAR",
                _ => "SHELL_METACHAR",
            });
        }
        if err.contains("pr_title") {
            return Some("PR_TITLE_METACHAR");
        }
        if err.contains("body-file") || err.contains("pr_body") {
            return Some("PR_BODY_METACHAR");
        }
        return Some("SHELL_METACHAR");
    }
    None
}

fn friction_for_delivery_error_code(code: &str) -> Option<&'static str> {
    match code {
        "BRANCH_SYMBOLIC_HEAD" => Some("F-DCC-BRANCH-SYMBOLIC-HEAD"),
        "PR_TITLE_METACHAR" => Some("F-DCC-PR-TITLE-METACHAR"),
        "PR_BODY_METACHAR" => Some("F-DCC-PR-BODY-METACHAR"),
        "SHELL_METACHAR" => Some("F-DCC-SHELL-METACHAR"),
        "PR_URL_MISSING" => Some("F-DCC-PR-URL-MISSING"),
        _ => None,
    }
}

const DCC_FORJA_GH_ATTEMPTED: &str = "dcc_forja_gh_attempted";
const DCC_FORJA_BLOCKED_BEFORE_GH: &str = "dcc_forja_blocked_before_gh";

fn mark_dcc_forja_blocked_before_gh(state: &mut Value) {
    if let Some(obj) = state.as_object_mut() {
        obj.insert(DCC_FORJA_BLOCKED_BEFORE_GH.into(), json!(true));
    }
}

fn mark_dcc_forja_gh_attempted(state: &mut Value) {
    if let Some(obj) = state.as_object_mut() {
        obj.insert(DCC_FORJA_GH_ATTEMPTED.into(), json!(true));
    }
}

fn pr_url_from_state_or_inputs(state: &Value, inputs: &Value) -> Option<String> {
    if let Some(u) = state
        .get("pr_url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(u.to_string());
    }
    inputs
        .get("pr_url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn try_gh_pr_view_url(repo: &Path, branch: &str) -> Option<String> {
    if branch.is_empty() || !is_shell_token_safe(branch) {
        return None;
    }
    let view = invoke_shell_executor(
        repo,
        "gh",
        &[
            "pr".into(),
            "view".into(),
            branch.to_string(),
            "--json".into(),
            "url".into(),
            "-q".into(),
            ".url".into(),
        ],
    )
    .ok()?;
    view.get("stdout")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Sello Presentación: preset → `gh pr view` solo si forja quedó blocked antes de `gh` y no intentó view tras create.
fn resolve_pr_url_for_presented_seal(
    repo: &Path,
    branch: &str,
    state: &Value,
    inputs: &Value,
) -> Option<String> {
    if let Some(u) = pr_url_from_state_or_inputs(state, inputs) {
        return Some(u);
    }
    if state
        .get(DCC_FORJA_GH_ATTEMPTED)
        .and_then(|v| v.as_bool())
        == Some(true)
    {
        return None;
    }
    if state
        .get(DCC_FORJA_BLOCKED_BEFORE_GH)
        .and_then(|v| v.as_bool())
        != Some(true)
    {
        return None;
    }
    try_gh_pr_view_url(repo, branch)
}

fn format_delivery_error(error_code: &str, msg: &str) -> String {
    format!("[{error_code}] {msg}")
}

fn delivery_phase_failed(handler: &str, error_code: &str, msg: &str) -> Value {
    let mut v = json!({
        "status": "failed",
        "handler": handler,
        "error_code": error_code,
        "error": format_delivery_error(error_code, msg),
    });
    if let Some(fid) = friction_for_delivery_error_code(error_code) {
        v["friction_id"] = json!(fid);
    }
    v
}

fn delivery_phase_blocked(handler: &str, error_code: &str, msg: &str) -> Value {
    let mut v = delivery_phase_failed(handler, error_code, msg);
    v["status"] = json!("blocked");
    v
}

fn git_porcelain_stdout(data: &Value) -> String {
    data.get("gitStdout")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn git_commit_hash(data: &Value) -> Option<Value> {
    data.get("commitHash")
        .or_else(|| data.get("commit_hash"))
        .cloned()
}

use super::git_porcelain::unescape_git_cquoted_path;
fn parse_porcelain_paths(git_stdout: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for line in git_stdout.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        let raw = if let Some(rest) = line.strip_prefix("?? ") {
            rest.trim()
        } else if line.len() >= 4 {
            let rest = line[3..].trim();
            if let Some(idx) = rest.find(" -> ") {
                rest[idx + 4..].trim()
            } else {
                rest
            }
        } else {
            continue;
        };
        let path = unescape_git_cquoted_path(raw);
        if !path.is_empty() {
            paths.push(path);
        }
    }
    let mut seen = HashSet::new();
    paths
        .into_iter()
        .filter(|p| seen.insert(p.clone()))
        .collect()
}

fn should_preserve_untracked_todos(path: &str, pbi_ref: Option<&str>) -> bool {
    let norm = path.trim_start_matches("./");
    if !norm.starts_with("docs/todos/") {
        return false;
    }
    if let Some(pbi) = pbi_ref {
        if norm == pbi.trim_start_matches("./") {
            return false;
        }
    }
    true
}

/// Specimen 1e62e8b851f8: `git add -A -- …/.dev` aborta por `**/.dev/*`.
fn snapshot_path_is_ignored_vault(path: &str) -> bool {
    let n = path
        .trim_start_matches("./")
        .trim_end_matches('/')
        .replace('\\', "/");
    if n.contains("/.dev/") || n.ends_with("/.dev") || n == ".dev" {
        let fname = n.rsplit('/').next().unwrap_or("");
        return fname != ".env.example" && fname != ".env.test.example";
    }
    n.ends_with("/starter-kit/.SddIA") || n.contains("/starter-kit/.SddIA/")
}

fn is_agent_handoff_path(path: &str) -> bool {
    let n = path
        .trim_start_matches("./")
        .trim_end_matches('/')
        .replace('\\', "/");
    n == "_agent_handoff.md" || n.ends_with("/_agent_handoff.md")
}

fn should_omit_from_snapshot(path: &str, pbi_ref: Option<&str>) -> bool {
    should_preserve_untracked_todos(path, pbi_ref)
        || snapshot_path_is_ignored_vault(path)
        || is_agent_handoff_path(path)
}

/// Instancia local `.SddIA/**` (no el starter-kit). AUT-147: ni untracked ni M/A.
fn snapshot_path_is_instance_vault(path: &str) -> bool {
    let n = path
        .trim_start_matches("./")
        .trim_end_matches('/')
        .replace('\\', "/");
    n == ".SddIA" || n.starts_with(".SddIA/")
}

fn porcelain_xy(line: &str) -> String {
    if line.starts_with("?? ") {
        return "??".to_string();
    }
    if line.len() >= 2 {
        return line[..2].to_string();
    }
    String::new()
}

/// Borrado explícito (`D` / ` D` / `DD`). `M`/`A`/`??` no cuentan.
fn porcelain_is_explicit_delete(xy: &str) -> bool {
    let flags: String = xy.chars().filter(|c| !c.is_whitespace()).collect();
    !flags.is_empty() && flags.chars().all(|c| c == 'D')
}

fn porcelain_untracked_paths(git_stdout: &str) -> HashSet<String> {
    let mut set = HashSet::new();
    for line in git_stdout.lines() {
        if let Some(rest) = line.strip_prefix("?? ") {
            for p in parse_porcelain_paths(&format!("?? {rest}")) {
                set.insert(p);
            }
        }
    }
    set
}

fn porcelain_status_by_path(porcelain: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for line in porcelain.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let xy = porcelain_xy(line);
        for path in parse_porcelain_paths(line) {
            map.insert(path, xy.clone());
        }
    }
    map
}

fn snapshot_keeps_instance_vault_path(path: &str, xy: Option<&str>) -> bool {
    if !snapshot_path_is_instance_vault(path) {
        return true;
    }
    xy.is_some_and(porcelain_is_explicit_delete)
}

fn filter_snapshot_commit_files(
    files: Vec<String>,
    porcelain: &str,
    pbi_ref: Option<&str>,
) -> Vec<String> {
    let untracked = porcelain_untracked_paths(porcelain);
    let status = porcelain_status_by_path(porcelain);
    files
        .into_iter()
        .filter(|p| {
            if !snapshot_keeps_instance_vault_path(p, status.get(p).map(String::as_str)) {
                return false;
            }
            !untracked.contains(p) || !should_omit_from_snapshot(p, pbi_ref)
        })
        .collect()
}

/// Rama local marcada con `*` en salida `git branch -v` (`branch_list`). `None` si detached o sin línea activa.
pub(crate) fn parse_star_branch_from_branch_list(git_stdout: &str) -> Option<String> {
    for line in git_stdout.lines() {
        let t = line.trim();
        if !t.starts_with('*') {
            continue;
        }
        let rest = t.trim_start_matches('*').trim();
        if rest.is_empty() {
            return None;
        }
        let lower = rest.to_lowercase();
        if lower.contains("head detached") {
            return None;
        }
        let name = rest.split_whitespace().next()?;
        return Some(name.to_string());
    }
    None
}

pub(crate) fn snapshot_branch_aligned(current: Option<&str>, branch_name: &str) -> bool {
    current.is_some_and(|c| c.eq_ignore_ascii_case(branch_name))
}

/// Tras snapshot commit: ambos refs deben avanzar respecto a `before` (hex 40).
pub(crate) fn snapshot_hash_advanced(
    before: Option<&str>,
    head_after: Option<&str>,
    branch_after: Option<&str>,
) -> bool {
    let Some(b) = before.filter(|s| s.len() == 40) else {
        return false;
    };
    let Some(h) = head_after.filter(|s| s.len() == 40) else {
        return false;
    };
    let Some(br) = branch_after.filter(|s| s.len() == 40) else {
        return false;
    };
    h != b && br != b
}

fn porcelain_excluding_preserved_untracked_todos(porcelain: &str, pbi_ref: Option<&str>) -> String {
    porcelain
        .lines()
        .filter(|line| {
            let paths = parse_porcelain_paths(line);
            let Some(path) = paths.first() else {
                return true;
            };
            if !snapshot_keeps_instance_vault_path(path, Some(&porcelain_xy(line))) {
                return false;
            }
            if line.starts_with("?? ") && should_omit_from_snapshot(path, pbi_ref) {
                return false;
            }
            true
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Directorio efímero fuera del worktree versionado (AUT-246).
fn resolve_pr_body_file_dir(repo: &Path, inputs: &Value, state: &Value) -> Result<PathBuf, String> {
    let tag = str_field(inputs, "execution_id")
        .or_else(|| {
            state
                .get("execution_id")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| format!("pid-{}", std::process::id()));
    let dir = std::env::temp_dir()
        .join("sddia-pr-body")
        .join(tag);
    if let Some(persist_ref) = str_field(inputs, "persist_ref") {
        let legacy = repo.join(persist_ref).join(".tmp/pr-body.md");
        let _ = std::fs::remove_file(legacy);
    }
    Ok(dir)
}

struct PrBodyFileGuard(PathBuf);

impl Drop for PrBodyFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        if let Some(parent) = self.0.parent() {
            let _ = std::fs::remove_dir(parent);
            if let Some(grand) = parent.parent() {
                if grand.ends_with("sddia-pr-body") {
                    let _ = std::fs::remove_dir(grand);
                }
            }
        }
    }
}

fn write_pr_body_file(dir: &Path, content: &str) -> Result<(String, PrBodyFileGuard), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let file_path = dir.join("pr-body.md");
    std::fs::write(&file_path, content).map_err(|e| e.to_string())?;
    let abs = file_path
        .canonicalize()
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .to_string();
    if !is_shell_token_safe(&abs) {
        return Err(format!(
            "path --body-file no pasa preflight de token seguro: {abs}"
        ));
    }
    Ok((abs, PrBodyFileGuard(file_path)))
}

fn parse_gh_pr_url(stdout: &str) -> Option<String> {
    for line in stdout.lines().rev() {
        if let Some(m) = gh_pr_url_re().find(line) {
            return Some(m.as_str().to_string());
        }
    }
    gh_pr_url_re()
        .find(stdout)
        .map(|m| m.as_str().to_string())
}

fn delivery_pr_title(inputs: &Value) -> String {
    if let Some(title) = str_field(inputs, "pr_title") {
        return title;
    }
    if let Some(branch) = str_field(inputs, "branch_name") {
        return format!("feat: {branch}");
    }
    "feat: delivery-close-cycle".into()
}

fn run_eda_audit_scan(repo: &Path) -> Result<Value, String> {
    super::eda_coverage::scan_orphans(repo)
}

fn backfill_manifest_active(repo: &Path, persist_ref: Option<&str>) -> bool {
    let Some(persist_ref) = persist_ref.filter(|s| !s.is_empty()) else {
        return false;
    };
    let manifest = repo.join(persist_ref).join("backfill-manifest.json");
    let Ok(text) = std::fs::read_to_string(&manifest) else {
        return false;
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    data.get("correlation_id").is_some() && data.get("merkle_anchored") != Some(&json!(true))
}

pub fn capsule_eda_genomic_audit_gate(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    let report = run_eda_audit_scan(repo)?;
    let orphan_count = report
        .get("orphan_count")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as i64;
    if let Some(obj) = state.as_object_mut() {
        obj.insert("eda_audit".into(), report.clone());
    }
    let persist_ref = str_field(inputs, "persist_ref");
    let (verdict, noise) = if orphan_count > 0
        && backfill_manifest_active(repo, persist_ref.as_deref())
    {
        ("warn", Some("backfill Fase C en curso"))
    } else if orphan_count > 0 {
        ("block", Some("Ruido de Sistema"))
    } else {
        ("pass", None)
    };
    let mut entry = json!({
        "status": if verdict == "block" { "blocked" } else { "executed" },
        "handler": "eda-genomic-audit",
        "argos_verdict": verdict,
        "orphan_count": orphan_count,
    });
    if let Some(n) = noise {
        entry["argos_noise"] = json!(n);
    }
    Ok(entry)
}

fn resolve_sddia_qa_bin(repo: &Path) -> Result<PathBuf, String> {
    super::capsule_paths::resolve_native_bin_by_profiles(repo, "sddia-qa").ok_or_else(|| {
        let primary = super::capsule_paths::primary_native_bin_path(repo, "sddia-qa");
        format!(
            "sddia-qa no encontrado en {} (compilar: cd SddIA && cargo build --release -p sddia-qa)",
            primary.display()
        )
    })
}

/// Peaje anti-anemia in-process sobre entidades tocadas en `base_ref...HEAD`; `Some` = bloqueo.
fn index_anemia_gate(repo: &Path, base_ref: &str, state: &mut Value) -> Option<Value> {
    let detail = match super::entity_no_anemia::scan_changed(repo, base_ref) {
        Ok(rep) if rep.ok => return None,
        Ok(rep) => json!({
            "failed_command": "gate-entity-no-anemia --if-touched",
            "base_ref": base_ref,
            "violation_count": rep.violation_count,
            "violations": rep.violations.iter().take(20).collect::<Vec<_>>(),
        }),
        Err(e) => json!({
            "failed_command": "gate-entity-no-anemia --if-touched",
            "base_ref": base_ref,
            "error": e,
        }),
    };
    if let Some(obj) = state.as_object_mut() {
        obj.insert("index_integrity_gate".into(), detail);
    }
    Some(json!({
        "status": "blocked",
        "handler": "index-integrity-audit",
        "exitCode": 1,
        "message": "gate-entity-no-anemia failed",
        "friction_id": "F-DCC-INDEX-INTEGRITY",
    }))
}

pub fn capsule_index_integrity_audit_gate(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    if env_truthy("SDDIA_LAB_SKIP_INDEX_INTEGRITY") {
        return Ok(json!({
            "status": "skipped",
            "handler": "index-integrity-audit",
            "reason": "SDDIA_LAB_SKIP_INDEX_INTEGRITY",
            "skipped": true,
        }));
    }
    let base_ref = str_field(inputs, "base_ref")
        .unwrap_or_else(|| super::entity_no_anemia::default_base_ref(repo));
    if let Some(blocked) = index_anemia_gate(repo, &base_ref, state) {
        return Ok(blocked);
    }
    let bin = resolve_sddia_qa_bin(repo)?;
    for cmd in ["verify-process-integrity", "verify-tools-index"] {
        let out = std::process::Command::new(&bin)
            .arg(cmd)
            .current_dir(repo)
            .output()
            .map_err(|e| format!("{cmd} spawn: {e}"))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Some(obj) = state.as_object_mut() {
                obj.insert(
                    "index_integrity_gate".into(),
                    json!({
                        "failed_command": cmd,
                        "stderr": stderr.to_string(),
                        "stdout": stdout.to_string(),
                    }),
                );
            }
            return Ok(json!({
                "status": "blocked",
                "handler": "index-integrity-audit",
                "exitCode": out.status.code().unwrap_or(1),
                "message": format!("{cmd} failed"),
                "friction_id": "F-DCC-INDEX-INTEGRITY",
            }));
        }
    }
    if let Some(obj) = state.as_object_mut() {
        obj.insert(
            "index_integrity_gate".into(),
            json!({"status": "pass", "commands": ["gate-entity-no-anemia --if-touched", "verify-process-integrity", "verify-tools-index"], "base_ref": base_ref}),
        );
    }
    Ok(json!({
        "status": "executed",
        "handler": "index-integrity-audit",
        "exitCode": 0,
    }))
}

pub fn evolution_gate_args() -> [&'static str; 4] {
    ["gate-evolution", "--json", "--range", "--sync-base"]
}


fn evolution_write_is_noop(body: &Value) -> bool {
    let skipped = body
        .pointer("/result/skipped")
        .map(|v| {
            v.as_bool() == Some(true)
                || v.as_str().map(|s| !s.trim().is_empty()).unwrap_or(false)
        })
        .unwrap_or(false);
    let idempotent = body
        .pointer("/result/idempotent")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    skipped || idempotent
}

fn evolution_paths_from_write(body: &Value) -> Vec<String> {
    let mut files = Vec::new();
    if let Some(id) = body
        .pointer("/result/id_cambio")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        files.push(format!("SddIA/evolution/{id}.md"));
    }
    files.push("SddIA/evolution/Evolution_log.md".into());
    files
}

fn synthesize_dcc_evolution_intent(inputs: &Value) -> Value {
    let title = str_field(inputs, "branch_name")
        .or_else(|| str_field(inputs, "persist_ref"))
        .unwrap_or_else(|| "delivery-close-cycle".into());
    let impact = str_field(inputs, "tracker_ref")
        .or_else(|| str_field(inputs, "persist_ref"))
        .unwrap_or_else(|| "genomic material".into());
    json!({
        "schema": "sddia.evolution.intent",
        "version": "1.0.0",
        "data": {
            "title": title,
            "motive": "auto-seal DCC: material SddIA/ sin registro cubierto",
            "impact_summary": impact,
            "change_type": "modificacion"
        }
    })
}

fn run_evolution_write_request_file(
    repo: &Path,
    bin: &Path,
    path: &str,
) -> Result<(Value, i32), String> {
    let out = std::process::Command::new(bin)
        .args(["evolution-write", "--json", "--request-file", path])
        .current_dir(repo)
        .output()
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let body: Value = serde_json::from_str(stdout.trim()).unwrap_or(json!({}));
    Ok((body, out.status.code().unwrap_or(1)))
}

fn run_evolution_write_stdin(repo: &Path, bin: &Path, payload: &Value) -> Result<(Value, i32), String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let raw = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let mut child = Command::new(bin)
        .args(["evolution-write", "--json"])
        .current_dir(repo)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("evolution-write spawn: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(raw.as_bytes())
            .map_err(|e| format!("evolution-write stdin: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("evolution-write wait: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let body: Value = serde_json::from_str(stdout.trim()).unwrap_or(json!({}));
    Ok((body, out.status.code().unwrap_or(1)))
}

fn commit_evolution_materialization(repo: &Path, body: &Value) -> Result<Value, String> {
    let files = evolution_paths_from_write(body);
    skill_git_invoke(
        repo,
        "commit",
        &json!({
            "message": "delivery-close: materializar evolution",
            "files": files,
        }),
    )
}

/// Prerrequisito DCC: materializar evolution vía `evolution-write` + commit acotado
/// a `SddIA/evolution/` ANTES de Aduana / sello diff. Auto-sintetiza intent si ausente
/// y `source_process` ∈ {feature, bug-fix, refactorization}. Lab: `SDDIA_LAB_SKIP_EVOLUTION_WRITE`.
pub fn capsule_evolution_write_before_digest(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Value {
    let mut entry = json!({
        "phase_name": "Materializar evolution",
        "delegates_to": ["tool:sddia-qa"],
        "handler": "evolution-write-prereq",
    });
    if env_truthy("SDDIA_LAB_SKIP_EVOLUTION_WRITE") {
        entry["status"] = json!("skipped");
        entry["skipped"] = json!(true);
        entry["reason"] = json!("SDDIA_LAB_SKIP_EVOLUTION_WRITE");
        return entry;
    }

    let intent_file = str_field(inputs, "evolution_intent_file").or_else(|| {
        state
            .get("evolution_intent_path")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    });

    let source_process = str_field(inputs, "source_process").unwrap_or_default();
    let auto_seal_eligible = matches!(
        source_process.as_str(),
        "feature" | "bug-fix" | "refactorization"
    );

    if intent_file.is_none() && !auto_seal_eligible {
        entry["status"] = json!("executed");
        entry["wrote"] = json!(false);
        entry["message"] = json!(
            "Materializar evolution no-op: sin evolution_intent_file y source_process fuera de feature|bug-fix|refactorization"
        );
        return entry;
    }

    let bin = match resolve_sddia_qa_bin(repo) {
        Ok(b) => b,
        Err(e) => {
            entry["status"] = json!("failed");
            entry["error"] = json!(e);
            return entry;
        }
    };

    let write_outcome = if let Some(ref path) = intent_file {
        entry["intent_file"] = json!(path);
        entry["intent_mode"] = json!("explicit");
        run_evolution_write_request_file(repo, &bin, path)
    } else {
        entry["intent_mode"] = json!("synthetic");
        let intent = synthesize_dcc_evolution_intent(inputs);
        run_evolution_write_stdin(repo, &bin, &intent)
    };

    let (body, exit_code) = match write_outcome {
        Ok(v) => v,
        Err(e) => {
            entry["status"] = json!("failed");
            entry["error"] = json!(e);
            return entry;
        }
    };
    if let Some(obj) = state.as_object_mut() {
        obj.insert("evolution_write".into(), body.clone());
    }
    entry["exitCode"] = json!(exit_code);

    let success = body.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
    if !success {
        entry["status"] = json!("blocked");
        entry["friction_id"] = json!("F-DCC-EVOLUTION-WRITE-REQUIRED");
        entry["wrote"] = json!(false);
        entry["message"] = json!(body
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("evolution-write falló; registro debe existir/commiteado antes de Sello diff"));
        return entry;
    }

    if evolution_write_is_noop(&body) {
        if prior_evol_material_unregistered(state) {
            entry["status"] = json!("blocked");
            entry["friction_id"] = json!("F-DCC-EVOLUTION-WRITE-REQUIRED");
            entry["wrote"] = json!(false);
            entry["message"] = json!(
                "EVOL_MATERIAL_UNREGISTERED previo sin evolution-write efectivo; materializar intent sddia.evolution.intent antes del sello diff_digest"
            );
            return entry;
        }
        entry["status"] = json!("executed");
        entry["wrote"] = json!(false);
        entry["message"] = json!(
            "Materializar evolution no-op: evolution-write skipped/idempotent (sin material genómico o ya cubierto)"
        );
        return entry;
    }

    match commit_evolution_materialization(repo, &body) {
        Ok(data) => {
            entry["status"] = json!("executed");
            entry["wrote"] = json!(true);
            entry["evolution_commit"] = data;
            entry["message"] = json!(
                "Materializar evolution: registro escrito y commit acotado a SddIA/evolution/ vía skill:git-manager"
            );
            entry
        }
        Err(e) => {
            entry["status"] = json!("blocked");
            entry["friction_id"] = json!("F-DCC-EVOLUTION-WRITE-REQUIRED");
            entry["wrote"] = json!(false);
            entry["message"] = json!(format!(
                "evolution-write OK pero commit SddIA/evolution/ falló: {e}"
            ));
            entry
        }
    }
}

fn prior_evol_material_unregistered(state: &Value) -> bool {
    state
        .pointer("/evolution_gate/result/reason_codes")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .any(|c| c.as_str() == Some("EVOL_MATERIAL_UNREGISTERED"))
        })
        .or_else(|| {
            state
                .get("evolution_gate")
                .and_then(|g| g.get("reason_codes"))
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .any(|c| c.as_str() == Some("EVOL_MATERIAL_UNREGISTERED"))
                })
        })
        .unwrap_or(false)
}

/// Materializa registro evolution vía `sddia-qa evolution-write` si `evolution_intent` está en inputs.
pub fn capsule_evolution_materialize(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Result<Option<Value>, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    if env_truthy("SDDIA_LAB_SKIP_EVOLUTION_GATE") {
        return Ok(None);
    }
    let intent = inputs.get("evolution_intent");
    let Some(intent) = intent.filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let bin = resolve_sddia_qa_bin(repo)?;
    let payload = serde_json::to_string(intent).map_err(|e| e.to_string())?;
    let mut child = Command::new(&bin)
        .args(["evolution-write", "--json"])
        .current_dir(repo)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("evolution-write spawn: {e}"))?;
  if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(payload.as_bytes())
            .map_err(|e| format!("evolution-write stdin: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("evolution-write wait: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let body: Value = serde_json::from_str(stdout.trim())
        .map_err(|e| format!("evolution-write JSON inválido: {e}"))?;
    if let Some(obj) = state.as_object_mut() {
        obj.insert("evolution_write".into(), body.clone());
    }
    let success = body.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
    let exit_code = body
        .get("exitCode")
        .and_then(|v| v.as_i64())
        .unwrap_or(if success { 0 } else { 2 }) as i32;
    let skipped = body
        .pointer("/result/skipped")
        .and_then(|v| v.as_str())
        .is_some()
        || body.pointer("/result/skipped").and_then(|v| v.as_bool()) == Some(true);
    if success || skipped {
        return Ok(Some(json!({
            "status": if skipped { "skipped" } else { "executed" },
            "handler": "evolution-materialize",
            "exitCode": exit_code,
            "skipped": skipped,
            "id_cambio": body.pointer("/result/id_cambio").cloned(),
        })));
    }
    Ok(Some(json!({
        "status": "blocked",
        "handler": "evolution-materialize",
        "exitCode": exit_code,
        "message": body.get("message").cloned().unwrap_or(Value::Null),
        "reason_codes": body.pointer("/result/reason_codes").cloned().unwrap_or(json!([])),
    })))
}

pub fn capsule_evolution_audit_gate(
    repo: &Path,
    _inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    if env_truthy("SDDIA_LAB_SKIP_EVOLUTION_GATE") {
        return Ok(json!({
            "status": "skipped",
            "handler": "evolution-audit",
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_EVOLUTION_GATE",
        }));
    }
    let bin = resolve_sddia_qa_bin(repo)?;
    let out = std::process::Command::new(&bin)
        .args(evolution_gate_args())
        .current_dir(repo)
        .output()
        .map_err(|e| format!("gate-evolution spawn: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let body: Value = serde_json::from_str(stdout.trim())
        .map_err(|e| format!("gate-evolution JSON inválido: {e}"))?;
    if let Some(obj) = state.as_object_mut() {
        obj.insert("evolution_gate".into(), body.clone());
    }
    let success = body.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
    let exit_code = body
        .get("exitCode")
        .and_then(|v| v.as_i64())
        .unwrap_or(if success { 0 } else { 2 }) as i32;
    let skipped = body.pointer("/result/skipped").is_some();
    if success || skipped {
        return Ok(json!({
            "status": "executed",
            "handler": "evolution-audit",
            "exitCode": exit_code,
            "skipped": skipped,
            "base_resolution": body.pointer("/result/base_resolution").cloned(),
        }));
    }
    Ok(json!({
        "status": "blocked",
        "handler": "evolution-audit",
        "exitCode": exit_code,
        "message": body.get("message").cloned().unwrap_or(Value::Null),
        "reason_codes": body.pointer("/result/reason_codes").cloned().unwrap_or(json!([])),
    }))
}

/// AUT-215 L2: adelantar peaje lifecycle al Snapshot (antes de porcelain/commit). Best-effort.
fn flush_lifecycle_peaje_pre_snapshot(repo: &Path, inputs: &Value, state: &mut Value) {
    let source = inputs
        .get("source_process")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if !matches!(source, "feature" | "bug-fix" | "refactorization") {
        return;
    }
    let peaje = super::llm_interaction_audit::maybe_record_process_peaje(
        repo, source, inputs, state, true, 0,
    );
    if let Some(obj) = state.as_object_mut() {
        obj.insert("snapshot_llm_peaje_flush".into(), peaje);
    }
}

/// AUT-176 H1: sanear `<persist_ref>/_agent_handoff.md` antes del Snapshot final
/// (elimina untracked o restaura tracked dirty a HEAD; preserva `validacion.md` y resto).
fn sanitize_handoff_pre_snapshot(repo: &Path, inputs: &Value, state: &mut Value) {
    let persist = str_field(inputs, "persist_ref")
        .or_else(|| {
            state
                .get("inputs")
                .and_then(|i| str_field(i, "persist_ref"))
        })
        .or_else(|| {
            state
                .get("workspace")
                .and_then(|w| w.get("persist_ref"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        });
    let hygiene = match persist.as_deref() {
        None | Some("") => json!({"skipped": true, "reason": "persist_ref_absent"}),
        Some(p) => match super::pull_request_review::sanitize_persist_handoff(repo, p) {
            Ok(v) => v,
            Err(e) => json!({
                "status": "failed",
                "handler": "sanitize-persist-handoff",
                "error": e,
            }),
        },
    };
    if let Some(obj) = state.as_object_mut() {
        obj.insert("snapshot_handoff_hygiene".into(), hygiene);
    }
}

pub fn capsule_delivery_snapshot_final_with_repo(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    if env_truthy("SDDIA_LAB_SKIP_SNAPSHOT") {
        return Ok(json!({
            "status": "executed",
            "handler": "delivery-snapshot-final",
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_SNAPSHOT",
        }));
    }
    let branch = str_field(inputs, "branch_name")
        .ok_or("branch_name es obligatorio para Snapshot final")?;

    flush_lifecycle_peaje_pre_snapshot(repo, inputs, state);
    sanitize_handoff_pre_snapshot(repo, inputs, state);

    let branch_ref = format!("refs/heads/{}", branch);
    let hash_before_data = match skill_git_invoke(
        repo,
        "get_last_commit",
        &json!({"ref": branch_ref}),
    ) {
        Ok(d) => d,
        Err(_) => {
            if let Err(e) = skill_git_invoke(
                repo,
                "checkout",
                &json!({"branch_name": branch, "create_if_not_exists": true}),
            ) {
                return Ok(delivery_phase_failed(
                    "delivery-snapshot-final",
                    "SNAPSHOT_BRANCH_CHECKOUT",
                    &e,
                ));
            }
            skill_git_invoke(repo, "get_last_commit", &json!({"ref": branch_ref}))?
        }
    };
    let hash_before = git_commit_hash(&hash_before_data);

    let status_data = skill_git_invoke(repo, "status", &json!({}))?;
    let porcelain = git_porcelain_stdout(&status_data);

    if porcelain.trim().is_empty() {
        if let Some(obj) = state.as_object_mut() {
            if let Some(h) = &hash_before {
                obj.insert("snapshot_commit_hash".into(), h.clone());
            }
        }
        return Ok(json!({
            "status": "executed",
            "handler": "delivery-snapshot-final",
            "commit_hash": hash_before,
            "branch": branch,
            "consolidated": false,
        }));
    }

    let pbi_ref = str_field(inputs, "pbi_ref");
    let all_files = parse_porcelain_paths(&porcelain);
    let files = filter_snapshot_commit_files(all_files.clone(), &porcelain, pbi_ref.as_deref());
    if files.is_empty() {
        let remaining =
            porcelain_excluding_preserved_untracked_todos(&porcelain, pbi_ref.as_deref());
        if remaining.trim().is_empty() && !all_files.is_empty() {
            if let Some(obj) = state.as_object_mut() {
                if let Some(h) = &hash_before {
                    obj.insert("snapshot_commit_hash".into(), h.clone());
                }
            }
            return Ok(json!({
                "status": "executed",
                "handler": "delivery-snapshot-final",
                "commit_hash": hash_before,
                "branch": branch,
                "consolidated": false,
                "preserved_untracked_todos": true,
            }));
        }
        return Ok(delivery_phase_failed(
            "delivery-snapshot-final",
            "SNAPSHOT_DIRTY_SKIPPED",
            "porcelain no vacío pero sin paths parseables",
        ));
    }
    let files_count = files.len();

    let branch_list_data = skill_git_invoke(repo, "branch_list", &json!({}))?;
    let branch_stdout = branch_list_data
        .get("gitStdout")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let current_branch = parse_star_branch_from_branch_list(branch_stdout);
    if !snapshot_branch_aligned(current_branch.as_deref(), &branch) {
        let detail = current_branch
            .map(|c| format!("current={c}"))
            .unwrap_or_else(|| "current=(detached o sin rama activa)".into());
        return Ok(delivery_phase_failed(
            "delivery-snapshot-final",
            "SNAPSHOT_BRANCH_MISMATCH",
            &format!("{detail}; expected={branch}"),
        ));
    }

    let commit_data = match skill_git_invoke(
        repo,
        "commit",
        &json!({
            "message": "delivery-close: snapshot final consolidado",
            "files": files,
        }),
    ) {
        Ok(d) => d,
        Err(e) => {
            return Ok(delivery_phase_failed(
                "delivery-snapshot-final",
                "SNAPSHOT_DIRTY_SKIPPED",
                &e,
            ));
        }
    };
    let commit_log = format!(
        "{}{}",
        commit_data
            .get("gitStdout")
            .and_then(|v| v.as_str())
            .unwrap_or(""),
        commit_data
            .get("gitStderr")
            .and_then(|v| v.as_str())
            .unwrap_or("")
    );

    let status_after_data = skill_git_invoke(repo, "status", &json!({}))?;
    let porcelain_after = porcelain_excluding_preserved_untracked_todos(
        &git_porcelain_stdout(&status_after_data),
        pbi_ref.as_deref(),
    );
    if !porcelain_after.trim().is_empty() {
        return Ok(delivery_phase_failed(
            "delivery-snapshot-final",
            "SNAPSHOT_DIRTY_SKIPPED",
            "working tree sigue sucio tras commit de snapshot",
        ));
    }

    let hash_after_data =
        skill_git_invoke(repo, "get_last_commit", &json!({"ref": branch_ref}))?;
    let hash_after = git_commit_hash(&hash_after_data);
    let head_after_data = skill_git_invoke(repo, "get_last_commit", &json!({"ref": "HEAD"}))?;
    let hash_head_after = git_commit_hash(&head_after_data);

    let before_hex = hash_before.as_ref().and_then(|v| v.as_str());
    let head_hex = hash_head_after.as_ref().and_then(|v| v.as_str());
    let branch_hex = hash_after.as_ref().and_then(|v| v.as_str());
    if !snapshot_hash_advanced(before_hex, head_hex, branch_hex) {
        let mut msg = "hash_after == hash_before; snapshot no consolidó WIP".to_string();
        let log_trim = commit_log.trim();
        if !log_trim.is_empty() {
            msg.push_str("; git: ");
            msg.push_str(log_trim);
        }
        return Ok(delivery_phase_failed(
            "delivery-snapshot-final",
            "SNAPSHOT_DIRTY_SKIPPED",
            &msg,
        ));
    }

    if let Some(obj) = state.as_object_mut() {
        if let Some(h) = &hash_after {
            obj.insert("snapshot_commit_hash".into(), h.clone());
        }
    }
    Ok(json!({
        "status": "executed",
        "handler": "delivery-snapshot-final",
        "commit_hash": hash_after,
        "branch": branch,
        "consolidated": true,
        "files_committed": files_count,
    }))
}

/// AUT-252: sonda `git rev-parse --verify --quiet` sin heredar stdout/stderr del padre.
/// `--quiet` solo suprime el error si la ref no existe; si existe Git imprime el SHA a stdout.
fn remote_tracking_ref_exists(repo: &Path, origin_ref: &str) -> bool {
    std::process::Command::new("git")
        .args(["rev-parse", "--verify", "--quiet", origin_ref])
        .current_dir(repo)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn capsule_delivery_impact_assessment(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Value {
    if env_truthy("SDDIA_LAB_SKIP_IMPACT_ASSESSMENT") {
        return json!({
            "status": "skipped",
            "handler": "delivery-impact-assessment",
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_IMPACT_ASSESSMENT",
        });
    }
    let source = inputs.get("source_process").and_then(|v| v.as_str()).unwrap_or("");
    if !matches!(source, "feature" | "bug-fix" | "refactorization") {
        return json!({
            "status": "skipped",
            "handler": "delivery-impact-assessment",
            "skipped": true,
            "reason": "source_process no elegible para impacto SddIA",
        });
    }
    let target = str_field(inputs, "target_branch").unwrap_or_else(|| "main".into());
    let origin_ref = format!("origin/{target}");
    let ref_spec = if remote_tracking_ref_exists(repo, &origin_ref) {
        format!("{origin_ref}...HEAD")
    } else {
        format!("{target}...HEAD")
    };
    let data = match skill_git_invoke(
        repo,
        "diff_name_only",
        &json!({"ref_spec": ref_spec}),
    ) {
        Ok(d) => d,
        Err(e) => {
            return json!({
                "status": "executed",
                "handler": "delivery-impact-assessment",
                "impact": "unknown",
                "sddia_paths": [],
                "ref_spec": ref_spec,
                "error": e,
            });
        }
    };
    let files: Vec<String> = data
        .get("files")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let cfg = match crate::core::paths::load_paths_config(repo) {
        Ok(c) => c,
        Err(_) => {
            return json!({
                "status": "executed",
                "handler": "delivery-impact-assessment",
                "impact": "none",
                "sddia_paths": [],
            });
        }
    };
    let evo = cfg
        .pointer("/directories/evolution")
        .and_then(|v| v.as_str())
        .unwrap_or("SddIA/evolution");
    let mut prefixes = Vec::new();
    if let Some(dirs) = cfg.get("directories").and_then(|v| v.as_object()) {
        for val in dirs.values() {
            if let Some(s) = val.as_str() {
                let norm = s.trim().trim_end_matches('/');
                if norm.starts_with("SddIA/")
                    && norm != evo.trim_end_matches('/')
                    && !norm.starts_with(&format!("{}/", evo.trim_end_matches('/')))
                {
                    prefixes.push(format!("{norm}/"));
                }
            } else if let Some(arr) = val.as_array() {
                for item in arr {
                    if let Some(s) = item.as_str() {
                        let norm = s.trim().trim_end_matches('/');
                        if norm.starts_with("SddIA/") {
                            prefixes.push(format!("{norm}/"));
                        }
                    }
                }
            }
        }
    }
    let sddia_paths: Vec<String> = files
        .into_iter()
        .filter(|p| {
            let p = p.replace('\\', "/");
            prefixes.iter().any(|prefix| {
                let base = prefix.trim_end_matches('/');
                p == base || p.starts_with(prefix) || p.starts_with(&format!("{base}/"))
            })
        })
        .collect();
    let impact = if sddia_paths.is_empty() { "none" } else { "material" };
    if let Some(obj) = state.as_object_mut() {
        obj.insert("sddia_impact".into(), json!(impact));
        obj.insert("sddia_paths".into(), json!(sddia_paths.clone()));
    }
    json!({
        "status": "executed",
        "handler": "delivery-impact-assessment",
        "impact": impact,
        "sddia_paths": sddia_paths,
        "ref_spec": ref_spec,
    })
}

pub fn capsule_delivery_remote_push(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    let branch = str_field(inputs, "branch_name")
        .ok_or("branch_name es obligatorio para Publicación remota")?;
    if env_truthy("SDDIA_LAB_SKIP_GIT_PUSH") {
        return Ok(json!({
            "status": "executed",
            "handler": "delivery-remote-push",
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_GIT_PUSH",
        }));
    }
    let prev_hook_guard = std::env::var("SDDIA_HOOK_DELIVERY_CLOSE").ok();
    std::env::set_var("SDDIA_HOOK_DELIVERY_CLOSE", "1");
    let push_result = skill_git_invoke(
        repo,
        "push",
        &json!({"remote": "origin", "branch": branch, "force": false}),
    );
    if let Some(v) = prev_hook_guard {
        std::env::set_var("SDDIA_HOOK_DELIVERY_CLOSE", v);
    } else {
        std::env::remove_var("SDDIA_HOOK_DELIVERY_CLOSE");
    }
    let data = push_result?;
    if let Some(obj) = state.as_object_mut() {
        obj.insert("delivery_push".into(), data.clone());
    }
    Ok(json!({
        "status": "executed",
        "handler": "delivery-remote-push",
        "result": data,
    }))
}

pub fn capsule_delivery_gh_pr(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    let branch = str_field(inputs, "branch_name")
        .ok_or("branch_name es obligatorio para Apertura en forja")?;
    if branch.eq_ignore_ascii_case("head") {
        mark_dcc_forja_blocked_before_gh(state);
        return Ok(delivery_phase_blocked(
            "delivery-gh-pr",
            "BRANCH_SYMBOLIC_HEAD",
            "branch_name=HEAD no es una rama; gh --head HEAD → Head ref must be a branch",
        ));
    }
    if let Some(preset) = str_field(inputs, "pr_url") {
        if let Some(obj) = state.as_object_mut() {
            obj.insert("pr_url".into(), json!(preset));
        }
        return Ok(json!({
            "status": "executed",
            "handler": "delivery-gh-pr",
            "pr_url": preset,
            "simulated": true,
            "source": "inputs.pr_url",
        }));
    }
    if env_truthy("SDDIA_LAB_SIMULATE_GH_PR") {
        let pr_url = format!(
            "https://github.com/lab-simulated/SddIA/pull/0-{}",
            branch.replace('/', "-")
        );
        if let Some(obj) = state.as_object_mut() {
            obj.insert("pr_url".into(), json!(pr_url));
        }
        return Ok(json!({
            "status": "executed",
            "handler": "delivery-gh-pr",
            "pr_url": pr_url,
            "simulated": true,
        }));
    }
    let target = str_field(inputs, "target_branch").unwrap_or_else(|| "main".into());
    let title_raw = delivery_pr_title(inputs);
    let title = sanitize_shell_argv_token(&title_raw);
    if title.is_empty() || !is_shell_token_safe(&title) {
        mark_dcc_forja_blocked_before_gh(state);
        let mut blocked = delivery_phase_blocked(
            "delivery-gh-pr",
            "PR_TITLE_METACHAR",
            "pr_title no produce token argv seguro (índice 3)",
        );
        blocked["field"] = json!("pr_title");
        blocked["argv_index"] = json!(3);
        blocked["pr_title_original"] = json!(title_raw);
        return Ok(blocked);
    }
    if !is_shell_token_safe(&branch) {
        mark_dcc_forja_blocked_before_gh(state);
        let mut blocked = delivery_phase_blocked(
            "delivery-gh-pr",
            "SHELL_METACHAR",
            "branch_name no pasa preflight de token seguro (índice 5)",
        );
        blocked["field"] = json!("branch_name");
        blocked["argv_index"] = json!(5);
        return Ok(blocked);
    }
    if !is_shell_token_safe(&target) {
        mark_dcc_forja_blocked_before_gh(state);
        let mut blocked = delivery_phase_blocked(
            "delivery-gh-pr",
            "SHELL_METACHAR",
            "target_branch no pasa preflight de token seguro (índice 7)",
        );
        blocked["field"] = json!("target_branch");
        blocked["argv_index"] = json!(7);
        return Ok(blocked);
    }
    let mut args = vec![
        "pr".into(),
        "create".into(),
        "--title".into(),
        title.clone(),
        "--head".into(),
        branch.clone(),
        "--base".into(),
        target,
    ];
    let mut pr_body_guard: Option<PrBodyFileGuard> = None;
    if let Some(body) = str_field(inputs, "pr_body") {
        let body_dir = resolve_pr_body_file_dir(repo, inputs, state)?;
        let body_path = match write_pr_body_file(&body_dir, &body) {
            Ok((p, guard)) => {
                pr_body_guard = Some(guard);
                p
            }
            Err(e) => {
                mark_dcc_forja_blocked_before_gh(state);
                return Ok(delivery_phase_failed(
                    "delivery-gh-pr",
                    "PR_BODY_METACHAR",
                    &e,
                ));
            }
        };
        args.push("--body-file".into());
        args.push(body_path);
    } else {
        args.push("--fill".into());
    }
    for (i, token) in args.iter().enumerate() {
        if is_shell_token_safe(token) {
            continue;
        }
        let code = match i {
            3 => "PR_TITLE_METACHAR",
            9 => "PR_BODY_METACHAR",
            _ => "SHELL_METACHAR",
        };
        let mut blocked = delivery_phase_blocked(
            "delivery-gh-pr",
            code,
            &format!("arguments[{i}] no pasa preflight de token seguro"),
        );
        blocked["argv_index"] = json!(i);
        mark_dcc_forja_blocked_before_gh(state);
        return Ok(blocked);
    }
    mark_dcc_forja_gh_attempted(state);
    let data = match invoke_shell_executor(repo, "gh", &args) {
        Ok(d) => d,
        Err(e) => {
            if let Some(code) = classify_delivery_error(&e) {
                return Ok(delivery_phase_failed("delivery-gh-pr", code, &e));
            }
            return Err(e);
        }
    };
    let stdout = data.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
    let stderr = data.get("stderr").and_then(|v| v.as_str()).unwrap_or("");
    let mut pr_url = parse_gh_pr_url(stdout).or_else(|| parse_gh_pr_url(stderr));
    if pr_url.is_none() {
        pr_url = try_gh_pr_view_url(repo, &branch);
    }
    let pr_url = pr_url.ok_or_else(|| {
        format!(
            "no se pudo resolver pr_url desde gh; gh_stdout={}; gh_stderr={}",
            stdout.chars().take(500).collect::<String>(),
            stderr.chars().take(500).collect::<String>(),
        )
    })?;
    drop(pr_body_guard);
    if let Some(obj) = state.as_object_mut() {
        obj.insert("pr_url".into(), json!(pr_url));
        if title != title_raw {
            obj.insert("pr_title_original".into(), json!(title_raw.clone()));
            obj.insert("pr_title".into(), json!(title.clone()));
        }
    }
    let mut out = json!({
        "status": "executed",
        "handler": "delivery-gh-pr",
        "pr_url": pr_url,
        "gh_stdout": stdout.chars().take(500).collect::<String>(),
    });
    if title != title_raw {
        out["pr_title_original"] = json!(title_raw);
        out["pr_title"] = json!(title);
    }
    Ok(out)
}

pub fn capsule_delivery_emit_presented(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    let branch = str_field(inputs, "branch_name")
        .ok_or("branch_name es obligatorio para Sello Presentación ECST")?;
    let Some(pr_url) = resolve_pr_url_for_presented_seal(repo, &branch, state, inputs) else {
        return Ok(delivery_phase_blocked(
            "delivery-emit-pr-presented",
            "PR_URL_MISSING",
            "pr_url obligatorio para Sello Presentación ECST (evita PullRequest_Presented incompleto → DLT Argos/IOTA); traza 186c785103d8",
        ));
    };
    if let Some(obj) = state.as_object_mut() {
        obj.insert("pr_url".into(), json!(pr_url.clone()));
    }
    let mut action_inputs = json!({
        "branch": branch,
        "status": inputs.get("status").unwrap_or(&json!("presented")),
        "emitter_agent": "delivery-close-cycle",
        "pr_url": pr_url,
    });
    if let Some(corr) = str_field(inputs, "correlation_id") {
        action_inputs["correlation_id"] = json!(corr);
    }
    if let Some(profile) = str_field(inputs, "qa_profile").or_else(|| {
        state
            .get("qa_profile")
            .and_then(|v| v.as_str())
            .map(str::to_string)
    }) {
        action_inputs["qa_profile"] = json!(profile);
    }
    let persist_ref = str_field(inputs, "persist_ref").or_else(|| {
        state
            .get("workspace")
            .and_then(|w| w.get("persist_ref"))
            .and_then(|v| v.as_str())
            .map(str::to_string)
    });
    if let Some(tr) = str_field(inputs, "tracker_ref") {
        action_inputs["tracker_ref"] = json!(tr);
    }
    if let Some(persist) = persist_ref.as_deref() {
        super::tracker_pbi_meta::attach_tracker_ref_from_persist(repo, persist, &mut action_inputs);
    }
    let seal = invoke_action(repo, "emit-pr-presented-event", &action_inputs)?;
    let handoff = state.get("handoff").cloned().unwrap_or(json!({}));
    let mut merged_handoff = handoff;
    if let Some(s) = seal.as_object() {
        if let Some(m) = merged_handoff.as_object_mut() {
            for (k, v) in s {
                m.insert(k.clone(), v.clone());
            }
        }
    }
    if let Some(obj) = state.as_object_mut() {
        obj.insert("handoff".into(), merged_handoff);
        if let Some(eid) = seal.get("event_id") {
            obj.insert("event_id".into(), eid.clone());
        }
        if let Some(tp) = seal.get("event_uri") {
            obj.insert("event_uri".into(), tp.clone());
        }
    }
    let lifecycle_pr = super::lifecycle_phase_action::apply_pr_opened_fail_soft(
        repo,
        inputs,
        "delivery-close-cycle",
    );
    let mut entry = json!({
        "status": "executed",
        "handler": "delivery-emit-pr-presented",
        "lifecycle_pr_opened": lifecycle_pr,
    });
    if let Some(obj) = seal.as_object() {
        for (k, v) in obj {
            entry[k.clone()] = v.clone();
        }
    }
    Ok(entry)
}

pub fn capsule_delivery_local_hygiene(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Value {
    if env_truthy("SDDIA_LAB_SKIP_HIGIENE") {
        return json!({
            "status": "executed",
            "handler": "delivery-local-hygiene",
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_HIGIENE",
            "closed_branch": null,
            "note": "higiene parcial en laboratorio; delete requiere SDDIA_LAB_DELETE_FEATURE_BRANCH",
        });
    }
    let persist = str_field(inputs, "persist_ref").or_else(|| {
        state
            .get("workspace")
            .and_then(|w| w.get("persist_ref"))
            .and_then(|v| v.as_str())
            .map(str::to_string)
    });
    let mut entry = json!({
        "status": "executed",
        "handler": "delivery-local-hygiene",
        "closed_branch": null,
        "note": "higiene parcial en laboratorio; delete requiere SDDIA_LAB_DELETE_FEATURE_BRANCH",
    });
    // AUT-215 AC-2: sanea solo `_agent_handoff.md` (restore HEAD / remove untracked).
    let hygiene = match persist.as_deref() {
        None | Some("") => json!({"skipped": true, "reason": "persist_ref_absent"}),
        Some(p) => match super::pull_request_review::sanitize_persist_handoff(repo, p) {
            Ok(v) => v,
            Err(e) => json!({
                "status": "failed",
                "handler": "sanitize-persist-handoff",
                "error": e,
            }),
        },
    };
    entry["handoff_hygiene"] = hygiene;
    entry
}

pub fn execute_delivery_close_phase(
    repo: &Path,
    phase_name: &str,
    inputs: &Value,
    state: &mut Value,
) -> Option<Result<Value, String>> {
    match phase_name {
        "Snapshot final" => Some(capsule_delivery_snapshot_final_with_repo(repo, inputs, state)),
        "Impacto SddIA condicional" => Some(Ok(capsule_delivery_impact_assessment(repo, inputs, state))),
        "Publicación remota" => Some(capsule_delivery_remote_push(repo, inputs, state)),
        "Apertura en forja" => Some(capsule_delivery_gh_pr(repo, inputs, state)),
        "Sello Presentación ECST" => Some(capsule_delivery_emit_presented(repo, inputs, state)),
        "Higiene local" => Some(Ok(capsule_delivery_local_hygiene(repo, inputs, state))),
        _ => None,
    }
}

fn delegate_prefix(d: &str) -> Option<(&str, &str)> {
    for prefix in ["skill:", "tool:"] {
        if let Some(name) = d.strip_prefix(prefix) {
            if !name.is_empty() {
                return Some((prefix.trim_end_matches(':'), name));
            }
        }
    }
    None
}

fn build_capsule_payload(
    repo: &Path,
    process_name: &str,
    phase_name: &str,
    kind: &str,
    name: &str,
    inputs: &Value,
    state: &Value,
) -> Result<Value, String> {
    let capsule_id = format!("{kind}:{name}");
    match super::phase_invocation_stdio::resolve_invocation_payload(
        repo,
        process_name,
        phase_name,
        &capsule_id,
        inputs,
        state,
    ) {
        Ok(Some(inv)) => return Ok(inv),
        Ok(None) => {}
        Err(e) => return Err(e),
    }
    if kind == "tool" && name == "io-choke" {
        return Ok(json!({
            "workspace_path": inputs.get("workspace_path"),
            "target_file": inputs.get("target_file").unwrap_or(&json!(".capsule-smoke-target")),
        }));
    }
    Ok(inputs.clone())
}

/// Intenta invocar delegados skill:/tool: con cápsula resoluble (P5).
/// Si hay `di_bindings`, inyecta `di_binding` en el payload stdin (R2).
/// Post-invoke: valida payload real vs schema contrato (R8).
pub fn try_invoke_delegates(
    repo: &Path,
    delegates: &[Value],
    inputs: &Value,
    di_bindings: &[super::capability_di_resolver::ResolvedBinding],
    process_name: &str,
    phase_name: &str,
    state: &mut Value,
) -> Option<Value> {
    let mut capsule_missing = false;
    let mut last_err: Option<String> = None;
    for d in delegates {
        let s = d.as_str()?;
        if s == "skill:git-manager" {
            continue;
        }
        let Some((kind, name)) = delegate_prefix(s) else {
            continue;
        };
        let base = match build_capsule_payload(
            repo, process_name, phase_name, kind, name, inputs, state,
        ) {
            Ok(v) => v,
            Err(e) => {
                return Some(json!({
                    "status": "failed",
                    "handler": "phase-invocation-stdio",
                    "error": e,
                }));
            }
        };
        let payload =
            super::capability_di_resolver::merge_first_di_binding(&base, di_bindings);
        if kind == "tool" {
            let auth_payload = json!({
                "process_inputs": inputs,
                "request": payload.get("request").cloned().unwrap_or_else(|| payload.clone()),
            });
            if let Err(e) = sddia_aduana::engine::cerbero_di_rbac::authorize_granular_tool_invoke(
                repo,
                name,
                &auth_payload,
                Some(process_name),
            ) {
                sddia_aduana::engine::cerbero_di_rbac::write_cerbero_di_dead_letter(
                    repo,
                    &e,
                    phase_name,
                    process_name,
                );
                return Some(json!({
                    "status": "failed",
                    "handler": "cerbero-di-rbac",
                    "error": e.message,
                    "cerbero_di_code": e.code.as_str(),
                }));
            }
        }
        // H9/qa.probe: validar envelope sddia-io (success/exitCode), no el `result` interno.
        match invoke_tool_capsule_json(repo, name, &payload, true) {
            Ok(cap) => {
                if cap.exit_code != 0 || cap.body.get("success") == Some(&json!(false)) {
                    let err = cap
                        .body
                        .get("error")
                        .and_then(|v| v.as_str())
                        .unwrap_or("tool failed")
                        .to_string();
                    last_err = Some(err);
                    continue;
                }
                if let Some(b) = di_bindings.first() {
                    if let Err(out_err) =
                        super::capability_di_output_validator::validate_output_payload(
                            repo, b, &cap.body,
                        )
                    {
                        super::capability_di_output_validator::write_output_dead_letter(
                            repo,
                            &out_err,
                            phase_name,
                            process_name,
                            &b.contract,
                        );
                        return Some(json!({
                            "status": "failed",
                            "handler": "capability-di-output-validator",
                            "error": out_err.message,
                            "output_validator_code": out_err.code.as_str(),
                        }));
                    }
                }
                let body = unwrap_tool_body(&cap.body);
                let capsule_id = format!("{kind}:{name}");
                if let Some(receipt) =
                    super::telemetry_receipt::extract_from_capsule_body(&cap.body, &capsule_id)
                {
                    super::telemetry_receipt::accumulate_in_state(state, receipt, &capsule_id);
                }
                let mut out = json!({
                    "status": "executed",
                    "handler": format!("capsule-{kind}-{name}"),
                    "capsule_result": body,
                });
                if let Some(b) = di_bindings.first() {
                    out["di_binding"] = super::capability_di_resolver::di_binding_object(b);
                }
                return Some(out);
            }
            Err(e) if e.contains("no encontrada") => {
                capsule_missing = true;
            }
            Err(e) => {
                last_err = Some(e);
            }
        }
    }
    if let Some(e) = last_err {
        return Some(json!({
            "status": "failed",
            "handler": "capsule-invoke",
            "error": e,
        }));
    }
    if capsule_missing {
        return None;
    }
    None
}

fn delivery_pr_title_feature(inputs: &Value) -> String {
    if let Some(title) = str_field(inputs, "pr_title") {
        return title;
    }
    if let Some(branch) = str_field(inputs, "branch_name") {
        return format!("feat: {branch}");
    }
    "feat: delivery-close-cycle".into()
}

pub fn capsule_feature_pbi_archive(
    repo: &Path,
    inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    let Some(persist_ref) = str_field(inputs, "persist_ref") else {
        return Ok(json!({
            "status": "executed",
            "handler": "feature-pbi-archive",
            "skipped": true,
            "reason": "persist_ref ausente",
        }));
    };
    let Ok(persist) = super::cycle_persist::PersistRef::parse_existing(&persist_ref) else {
        return Ok(json!({
            "status": "executed",
            "handler": "feature-pbi-archive",
            "skipped": true,
            "reason": "persist_ref inválido",
        }));
    };
    if let Err(fault) = super::apto_coherence::validate_doc_closure_coherence(repo, &persist_ref) {
        return Ok(json!({
            "status": "blocked",
            "handler": "feature-pbi-archive",
            "friction_id": fault.friction_id,
            "message": fault.message,
            "reasons": fault.reasons,
            "skipped": false,
        }));
    }
    if env_truthy("SDDIA_LAB_SKIP_PBI_ARCHIVE") {
        return Ok(json!({
            "status": "executed",
            "handler": "feature-pbi-archive",
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_PBI_ARCHIVE",
        }));
    }
    let art_fs = super::cycle_persist::RepoArtifactFs::new(repo);
    let gate = super::done_gate::resolve_done_gate(repo, &persist_ref).unwrap_or(
        super::project_binding::DoneGate::Git,
    );
    if gate != super::project_binding::DoneGate::Git {
        match super::done_gate::check_linear_closure(repo, &persist_ref, gate) {
            Ok(super::done_gate::LinearClosure::Satisfied) => {
                return Ok(json!({
                    "status": "executed",
                    "handler": "feature-pbi-archive",
                    "done_gate": gate.as_str(),
                    "archive_deferred": true,
                    "reason": "linear done_gate: archivado vía tracker-markdown-apply",
                }));
            }
            Ok(super::done_gate::LinearClosure::Rejected { tracker_ref, state }) => {
                return Err(format!(
                    "DONE_GATE_LINEAR: tracker_ref {tracker_ref} en estado {state}; se exige done en Linear"
                ));
            }
            Ok(super::done_gate::LinearClosure::FallbackGit { warn }) => {
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("done_gate_warn".into(), json!(warn));
                }
            }
            Err(e) => return Err(e),
        }
    }
    match sw_cycle_persist::ops::feature_pbi_archive_skip_phase(&art_fs, &persist)? {
        Some(skip) if skip.is_null() => {
            let val_rel = super::cycle_persist::persist_file_rel(&persist, "validacion.md");
            if !super::cycle_persist::ArtifactFsPort::exists(&art_fs, &val_rel) {
                return Ok(json!({
                    "status": "executed",
                    "handler": "feature-pbi-archive",
                    "skipped": true,
                    "reason": "validacion.md ausente",
                }));
            }
            let manifest = match super::cycle_persist::read_cycle_validacion(&art_fs, &persist) {
                Ok(m) => m,
                Err(_) => {
                    return Ok(json!({
                        "status": "executed",
                        "handler": "feature-pbi-archive",
                        "skipped": true,
                        "reason": "validacion.md ausente",
                    }));
                }
            };
            let global_v = manifest
                .global
                .as_deref()
                .unwrap_or("")
                .trim()
                .to_uppercase();
            if global_v != "APTO" {
                let g = manifest.global.as_deref().unwrap_or("?");
                return Ok(json!({
                    "status": "executed",
                    "handler": "feature-pbi-archive",
                    "skipped": true,
                    "reason": format!("global={g}"),
                }));
            }
            let fm = super::cycle_persist::read_frontmatter_map(&art_fs, &val_rel)?;
            let archived = fm.get("pbi_archived");
            let ok_archived = matches!(archived, Some(v) if v.as_bool() == Some(true))
                || archived
                    .and_then(|v| v.as_str())
                    .map(|s| matches!(s.to_lowercase().as_str(), "true" | "1"))
                    .unwrap_or(false);
            if !ok_archived {
                return Ok(json!({
                    "status": "executed",
                    "handler": "feature-pbi-archive",
                    "skipped": true,
                    "reason": "pbi_archived != true",
                }));
            }
        }
        Some(skip) => return Ok(skip),
        None => {}
    }
    let pbi_path = if let Some(todo) = str_field(inputs, "related_todo") {
        let p = repo.join(todo.replace('\\', "/"));
        if p.is_file() { Some(p) } else { None }
    } else if let Some(rel) = super::cycle_persist::read_persist_frontmatter_field(
        &art_fs,
        &persist,
        "objectives.md",
        "related_todo",
    ) {
        let p = repo.join(rel.replace('\\', "/"));
        if p.is_file() { Some(p) } else { None }
    } else {
        None
    };
    let Some(pbi_path) = pbi_path else {
        return Ok(json!({
            "status": "executed",
            "handler": "feature-pbi-archive",
            "skipped": true,
            "reason": "related_todo no resuelto",
        }));
    };
    let rel = pbi_path
        .strip_prefix(repo)
        .unwrap_or(&pbi_path)
        .to_string_lossy()
        .replace('\\', "/");
    let layout = super::tracker_lifecycle_port::todo_layout(repo)?;
    let pending_prefix = format!("{}/", layout.pending.trim_end_matches('/'));
    let done_prefix = format!("{}/", layout.done.trim_end_matches('/'));
    if rel.starts_with(&done_prefix) {
        if let Some(obj) = state.as_object_mut() {
            obj.insert("pbi_archived_path".into(), json!(rel));
        }
        return Ok(json!({
            "status": "executed",
            "handler": "feature-pbi-archive",
            "already_archived": true,
            "pbi_path": rel,
        }));
    }
    if !rel.contains(&pending_prefix) {
        return Ok(json!({
            "status": "executed",
            "handler": "feature-pbi-archive",
            "skipped": true,
            "reason": format!("PBI fuera del bucket abierto: {rel}"),
        }));
    }
    let done_dir = repo.join(&layout.done);
    std::fs::create_dir_all(&done_dir).map_err(|e| e.to_string())?;
    let dest = done_dir.join(pbi_path.file_name().ok_or("nombre PBI inválido")?);
    if dest.is_file() {
        let dest_rel = dest
            .strip_prefix(repo)
            .unwrap_or(&dest)
            .to_string_lossy()
            .replace('\\', "/");
        if let Some(obj) = state.as_object_mut() {
            obj.insert("pbi_archived_path".into(), json!(dest_rel));
        }
        return Ok(json!({
            "status": "executed",
            "handler": "feature-pbi-archive",
            "already_archived": true,
            "pbi_path": dest_rel,
        }));
    }
    std::fs::rename(&pbi_path, &dest).map_err(|e| e.to_string())?;
    let dest_rel = dest
        .strip_prefix(repo)
        .unwrap_or(&dest)
        .to_string_lossy()
        .replace('\\', "/");
    if let Some(obj) = state.as_object_mut() {
        obj.insert("pbi_archived_path".into(), json!(dest_rel));
    }
    Ok(json!({
        "status": "executed",
        "handler": "feature-pbi-archive",
        "archived": true,
        "pbi_path": dest_rel,
    }))
}

fn envelope_data(envelope: &Value) -> &Value {
    envelope.get("data").unwrap_or(envelope)
}

fn envelope_child_phases(envelope: &Value) -> Option<&Vec<Value>> {
    let report = envelope
        .get("execution_report")
        .or_else(|| envelope_data(envelope).get("execution_report"));
    report.and_then(|r| r.get("phases")).and_then(|v| v.as_array())
}

fn envelope_has_physical_threshold(envelope: &Value) -> bool {
    let data = envelope_data(envelope);
    let pr_ok = |v: Option<&Value>| {
        v.and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_some()
    };
    if pr_ok(data.get("pr_url")) {
        return true;
    }
    if data.get("delivery_push").is_some() {
        return true;
    }
    if pr_ok(data.get("delivery_close").and_then(|d| d.get("pr_url"))) {
        return true;
    }
    // Defensa: data.delivery_push aún no copiado; fase de publicación remota executed.
    envelope_child_phases(envelope)
        .map(|phases| {
            phases.iter().any(|p| {
                p.get("phase_name").and_then(|v| v.as_str()) == Some("Publicación remota")
                    && p.get("status").and_then(|v| v.as_str()) == Some("executed")
            })
        })
        .unwrap_or(false)
}

fn dcc_error_is_secondary(err: &str) -> bool {
    let el = err.to_lowercase();
    el.contains("timeout")
        || el.contains("telemetry")
        || el.contains("receipt")
        || el.contains("validaci")
        || el.contains("higiene")
        || el.contains("impacto")
        || el.contains("telemetry_io")
}

fn dcc_phase_is_secondary(phase_name: &str) -> bool {
    // Paridad con delivery_close::is_dcc_secondary_phase (no importar: ciclo de módulos).
    matches!(
        phase_name,
        "Impacto SddIA condicional" | "Higiene local"
    )
}

fn child_phases_fail_soft(envelope: &Value) -> bool {
    envelope_child_phases(envelope)
        .map(|phases| {
            phases
                .iter()
                .any(|p| p.get("fail_soft").and_then(|v| v.as_bool()) == Some(true))
        })
        .unwrap_or(false)
}

fn child_has_causal_hard_fail(envelope: &Value) -> bool {
    envelope_child_phases(envelope)
        .map(|phases| {
            phases.iter().any(|p| {
                let status = p.get("status").and_then(|v| v.as_str()).unwrap_or("");
                let hard = matches!(status, "failed" | "blocked")
                    && p.get("fail_soft").and_then(|v| v.as_bool()) != Some(true);
                if !hard {
                    return false;
                }
                let name = p.get("phase_name").and_then(|v| v.as_str()).unwrap_or("");
                !dcc_phase_is_secondary(name)
            })
        })
        .unwrap_or(false)
}

/// L-FAILSOFT-PADRE: DCC hijo cruzó umbral físico y el fallo es cola secundaria.
pub(crate) fn feature_dcc_parent_fail_soft(envelope: &Value) -> bool {
    if envelope.get("success") == Some(&json!(true)) {
        return false;
    }
    if !envelope_has_physical_threshold(envelope) {
        return false;
    }
    if child_has_causal_hard_fail(envelope) {
        return false;
    }
    if envelope_data(envelope)
        .get("telemetry_io_failed")
        .and_then(|v| v.as_bool())
        == Some(true)
        || envelope_data(envelope)
            .pointer("/thermodynamic_toll/telemetry_io_failed")
            .and_then(|v| v.as_bool())
            == Some(true)
    {
        return true;
    }
    let err = envelope
        .get("error")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    child_phases_fail_soft(envelope) || dcc_error_is_secondary(err)
}

fn copy_delivery_close_into_state(state: &mut Value, data: &Value) {
    if let Some(obj) = state.as_object_mut() {
        for key in [
            "pr_url",
            "event_id",
            "event_uri",
            "closed_branch",
            "snapshot_commit_hash",
            "delivery_push",
        ] {
            if let Some(v) = data.get(key) {
                obj.insert(key.into(), v.clone());
            }
        }
        obj.insert("delivery_close".into(), data.clone());
        if let Some(v) = data.get("blocking_findings") {
            obj.insert("blocking_findings".into(), v.clone());
        }
        if let Some(v) = data.get("blocked_phase") {
            obj.insert("blocked_phase".into(), v.clone());
        }
        if let Some(v) = data.get("execution_id") {
            obj.insert("child_execution_id".into(), v.clone());
        }
    }
}

fn dcc_child_causal_blocked(envelope: &Value) -> bool {
    if let Some(phases) = envelope
        .pointer("/execution_report/phases")
        .and_then(|v| v.as_array())
    {
        for phase in phases {
            if phase.get("fail_soft").and_then(|v| v.as_bool()) == Some(true) {
                continue;
            }
            match phase.get("status").and_then(|v| v.as_str()) {
                Some("blocked") => return true,
                Some("failed") | Some("interrupted") => return false,
                _ => {}
            }
        }
    }
    envelope
        .get("data")
        .and_then(|d| d.get("blocked_phase"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .is_some()
}

/// D6: fase padre a partir del envelope hijo DCC (nunca colapsa hard-fail a Err).
pub(crate) fn parent_phase_from_dcc_child_envelope(envelope: &Value, fail_soft: bool) -> Value {
    let data = envelope.get("data").cloned().unwrap_or_else(|| envelope.clone());
    let err = envelope
        .get("error")
        .and_then(|v| v.as_str())
        .unwrap_or("subproceso falló")
        .to_string();
    let findings = data
        .get("blocking_findings")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let blocked_phase = data.get("blocked_phase").cloned().unwrap_or(Value::Null);
    let child_eid = data.get("execution_id").cloned().unwrap_or(Value::Null);
    let status = if fail_soft {
        "failed"
    } else if dcc_child_causal_blocked(envelope) {
        "blocked"
    } else {
        "failed"
    };
    let mut entry = json!({
        "status": status,
        "handler": "feature-delivery-close",
        "child_process": "delivery-close-cycle",
        "error": err,
        "blocking_findings": findings,
        "blocked_phase": blocked_phase,
        "child_execution_id": child_eid,
        "delivery_close": data,
    });
    if fail_soft {
        entry["fail_soft"] = json!(true);
    }
    entry
}

fn parent_execution_id(inputs: &Value, state: &Value) -> Option<String> {
    str_field(inputs, "execution_id").or_else(|| {
        state
            .get("execution_id")
            .and_then(|v| v.as_str())
            .map(str::to_string)
    })
}

/// Inputs stdin del subproceso DCC desde un proceso padre feature/bug-fix/refactorization.
pub fn build_parent_delivery_close_child_inputs(
    parent_process_name: &str,
    inputs: &Value,
    state: &Value,
    branch: &str,
    persist_ref: &str,
) -> Value {
    let source = str_field(inputs, "source_process").unwrap_or_else(|| {
        if matches!(
            parent_process_name,
            "feature" | "bug-fix" | "refactorization"
        ) {
            parent_process_name.to_string()
        } else {
            "feature".to_string()
        }
    });
    let mut child_inputs = json!({
        "source_process": source,
        "persist_ref": persist_ref,
        "branch_name": branch,
        "pr_title": delivery_pr_title_feature(inputs),
        "target_branch": inputs.get("target_branch").or(inputs.get("base_branch")).unwrap_or(&json!("main")),
    });
    if let Some(body) = str_field(inputs, "pr_body") {
        child_inputs["pr_body"] = json!(body);
    }
    if let Some(tr) = str_field(inputs, "tracker_ref") {
        child_inputs["tracker_ref"] = json!(tr);
    }
    if let Some(url) = str_field(inputs, "pr_url") {
        child_inputs["pr_url"] = json!(url);
    }
    if let Some(corr) = str_field(inputs, "correlation_id") {
        child_inputs["correlation_id"] = json!(corr);
    } else if let Some(parent_eid) = parent_execution_id(inputs, state) {
        child_inputs["correlation_id"] = json!(parent_eid);
    }
    child_inputs
}

pub fn capsule_feature_invoke_delivery_close(
    repo: &Path,
    parent_process_name: &str,
    inputs: &Value,
    state: &mut Value,
) -> Result<Value, String> {
    if env_truthy("SDDIA_LAB_SKIP_DELIVERY_CLOSE") {
        return Ok(json!({
            "status": "executed",
            "handler": "feature-delivery-close",
            "skipped": true,
            "reason": "SDDIA_LAB_SKIP_DELIVERY_CLOSE",
        }));
    }
    let branch = str_field(inputs, "branch_name").or_else(|| {
        state
            .get("workspace")
            .and_then(|w| w.get("branch_name"))
            .and_then(|v| v.as_str())
            .map(str::to_string)
    });
    let persist_ref = str_field(inputs, "persist_ref").or_else(|| {
        state
            .get("workspace")
            .and_then(|w| w.get("persist_ref"))
            .and_then(|v| v.as_str())
            .map(str::to_string)
    });
    let branch = branch.ok_or("branch_name es obligatorio para Cierre de entrega")?;
    let persist_ref = persist_ref.ok_or("persist_ref es obligatorio para Cierre de entrega")?;
    if !repo.join(&persist_ref).join("validacion.md").is_file() {
        return Ok(json!({
            "status": "awaiting_agents",
            "handler": "feature-delivery-close",
            "skipped": true,
            "reason": "validacion.md ausente",
        }));
    }
    let child_inputs = build_parent_delivery_close_child_inputs(
        parent_process_name,
        inputs,
        state,
        &branch,
        &persist_ref,
    );
    let envelope =
        super::invoke_orchestrator::invoke_process_full(repo, "delivery-close-cycle", &child_inputs)?;
    let data = envelope.get("data").cloned().unwrap_or(envelope.clone());
    copy_delivery_close_into_state(state, &data);
    if envelope.get("success") == Some(&json!(true)) {
        return Ok(json!({
            "status": "executed",
            "handler": "feature-delivery-close",
            "child_process": "delivery-close-cycle",
            "delivery_close": data,
        }));
    }
    let err = envelope
        .get("error")
        .and_then(|v| v.as_str())
        .unwrap_or("subproceso falló")
        .to_string();
    if feature_dcc_parent_fail_soft(&envelope) {
        return Ok(parent_phase_from_dcc_child_envelope(&envelope, true));
    }
    let _ = err;
    Ok(parent_phase_from_dcc_child_envelope(&envelope, false))
}

pub fn execute_feature_phase(
    repo: &Path,
    parent_process_name: &str,
    phase_name: &str,
    inputs: &Value,
    state: &mut Value,
) -> Option<Result<Value, String>> {
    match phase_name {
        "Cierre documental en rama" => Some(capsule_feature_pbi_archive(repo, inputs, state)),
        "Cierre de entrega" => Some(capsule_feature_invoke_delivery_close(
            repo,
            parent_process_name,
            inputs,
            state,
        )),
        _ => None,
    }
}

#[cfg(test)]
mod emit_presented_tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        let mut here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        here.pop();
        here.pop();
        here.pop();
        here
    }

    #[test]
    fn resolve_pr_url_prefers_state_over_inputs() {
        let _repo = repo_root();
        let state = json!({"pr_url": "https://github.com/o/r/pull/31"});
        let inputs = json!({"pr_url": "https://github.com/o/r/pull/0"});
        let got = pr_url_from_state_or_inputs(&state, &inputs);
        assert_eq!(got.as_deref(), Some("https://github.com/o/r/pull/31"));
    }

    #[test]
    fn presented_seal_skips_gh_view_without_forja_blocked_flag() {
        let repo = repo_root();
        let state = json!({});
        let inputs = json!({});
        assert!(
            resolve_pr_url_for_presented_seal(&repo, "fix/no-pr-aut31", &state, &inputs).is_none()
        );
    }

    #[test]
    fn presented_seal_skips_gh_view_when_forja_already_attempted_gh() {
        let repo = repo_root();
        let state = json!({
            "dcc_forja_blocked_before_gh": true,
            "dcc_forja_gh_attempted": true,
        });
        let inputs = json!({});
        assert!(
            resolve_pr_url_for_presented_seal(&repo, "fix/no-pr-aut31", &state, &inputs).is_none()
        );
    }

    #[test]
    fn presented_seal_uses_state_pr_url_without_gh() {
        let repo = repo_root();
        let state = json!({"pr_url": "https://github.com/o/r/pull/99"});
        let inputs = json!({});
        let got =
            resolve_pr_url_for_presented_seal(&repo, "fix/unused", &state, &inputs).unwrap();
        assert_eq!(got, "https://github.com/o/r/pull/99");
    }

    #[test]
    fn emit_presented_blocks_missing_pr_url() {
        let repo = repo_root();
        let inputs = json!({"branch_name": "fix/demo-no-pr-aut31-186c785103d8"});
        let mut state = json!({});
        let out = capsule_delivery_emit_presented(&repo, &inputs, &mut state)
            .expect("missing pr_url must Ok(blocked), not Err");
        assert_eq!(out["status"], "blocked");
        assert_eq!(out["error_code"], "PR_URL_MISSING");
        assert_eq!(out["friction_id"], "F-DCC-PR-URL-MISSING");
        let err = out["error"].as_str().unwrap_or("");
        assert!(err.contains("pr_url obligatorio"), "got: {err}");
        assert!(err.contains("186c785103d8"), "got: {err}");
    }
}

#[cfg(test)]
mod delivery_close_kaizen_tests {
    use super::*;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use serde_json::json;
    use std::path::PathBuf;

    fn feat(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Feature, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn fix(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Fix, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn art(persist: &str, file: &str) -> String {
        format!("{persist}/{file}")
    }

    fn repo_root() -> PathBuf {
        let mut here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        here.pop();
        here.pop();
        here.pop();
        here
    }

    #[test]
    fn parse_porcelain_paths_untracked_and_modified() {
        let new_file = art(&fix("new"), "file.md");
        let stdout = format!("?? {new_file}\n M SddIA/engine/foo.rs\n");
        let paths = parse_porcelain_paths(&stdout);
        assert_eq!(
            paths,
            vec![
                new_file,
                "SddIA/engine/foo.rs".to_string(),
            ]
        );
    }

    #[test]
    fn parse_porcelain_paths_rename() {
        let stdout = "R  old/path.md -> new/path.md\n";
        let paths = parse_porcelain_paths(stdout);
        assert_eq!(paths, vec!["new/path.md".to_string()]);
    }

    #[test]
    fn parse_porcelain_paths_cquoted_unicode_and_delete() {
        // Em-dash U+2014 = \342\200\224 ; ó U+00F3 = \303\255 in "vacío"
        let kaizen = fix("kaizen-delivery-close-snapshot-pr-body");
        let stdout = format!(
            concat!(
                " D \"docs/todos/pending/[Kaizen] delivery-close \\342\\200\\224 snapshot vac\\303\\255o.md\"\n",
                "?? \"docs/todos/done/[Kaizen] delivery-close \\342\\200\\224 snapshot vac\\303\\255o.md\"\n",
                "?? {}/\n",
            ),
            kaizen
        );
        let paths = parse_porcelain_paths(&stdout);
        assert_eq!(
            paths,
            vec![
                "docs/todos/pending/[Kaizen] delivery-close — snapshot vacío.md".to_string(),
                "docs/todos/done/[Kaizen] delivery-close — snapshot vacío.md".to_string(),
                kaizen,
            ]
        );
    }

    #[test]
    fn porcelain_excluding_preserved_untracked_todos_filters_ajeno() {
        let obj = art(&feat("x"), "objectives.md");
        let stdout = format!("?? docs/todos/pending/[KAIZEN] otro.md\n M {obj}\n");
        let out = porcelain_excluding_preserved_untracked_todos(&stdout, None);
        assert!(!out.contains("docs/todos/pending"));
        assert!(out.contains(&obj));
    }

    #[test]
    fn filter_snapshot_commit_files_skips_untracked_todos_ajeno() {
        let plan = art(&feat("x"), "plan.md");
        let porcelain = format!("?? docs/todos/pending/[KAIZEN] otro.md\n M {plan}\n");
        let all = parse_porcelain_paths(&porcelain);
        let files = filter_snapshot_commit_files(all, &porcelain, None);
        assert_eq!(files, vec![plan]);
    }

    #[test]
    fn filter_snapshot_skips_starter_kit_dev_vault() {
        let plan = art(&feat("x"), "plan.md");
        let porcelain = format!(
            "?? SddIA/scripts/starter-kit/.SddIA/.dev\n?? SddIA/scripts/starter-kit/.SddIA/\n M {plan}\n"
        );
        let all = parse_porcelain_paths(&porcelain);
        let files = filter_snapshot_commit_files(all, &porcelain, None);
        assert_eq!(files, vec![plan.clone()]);
        let remaining = porcelain_excluding_preserved_untracked_todos(&porcelain, None);
        assert!(remaining.contains(&plan));
        assert!(!remaining.contains("starter-kit"));
    }

    #[test]
    fn aut147_snapshot_drops_instance_vault_mutations_keeps_deletes() {
        let plan = art(&feat("x"), "plan.md");
        let porcelain = format!(
            concat!(
                " M .SddIA/lab-linear-store.json\n",
                "M  .SddIA/observability/map-snapshot.json\n",
                "?? .SddIA/state/forge-pbi/nuevo.json\n",
                "D  .SddIA/state/forge-pbi/1e6db2e7.json\n",
                " M {}\n",
            ),
            plan
        );
        let all = parse_porcelain_paths(&porcelain);
        let files = filter_snapshot_commit_files(all, &porcelain, None);
        assert_eq!(
            files,
            vec![
                ".SddIA/state/forge-pbi/1e6db2e7.json".to_string(),
                plan.clone(),
            ]
        );
        let remaining = porcelain_excluding_preserved_untracked_todos(&porcelain, None);
        assert!(!remaining.contains("lab-linear-store"));
        assert!(!remaining.contains("map-snapshot"));
        assert!(!remaining.contains("nuevo.json"));
        assert!(remaining.contains("1e6db2e7.json"));
        assert!(remaining.contains(&plan));
    }

    #[test]
    fn snapshot_vault_keeps_env_example() {
        assert!(!snapshot_path_is_ignored_vault(
            "SddIA/scripts/starter-kit/.SddIA/.dev/.env.example"
        ));
        assert!(snapshot_path_is_ignored_vault(
            "SddIA/scripts/starter-kit/.SddIA/.dev"
        ));
    }

    #[test]
    fn pr_body_file_path_is_safe_token() {
        let repo = repo_root();
        let inputs = json!({"execution_id": "test-pr-body-safe-token"});
        let dir = resolve_pr_body_file_dir(&repo, &inputs, &json!({})).expect("dir");
        let body = "## Summary\n- línea 1\n- línea 2\n";
        let (path, _guard) = write_pr_body_file(&dir, body).expect("write pr-body");
        assert!(is_shell_token_safe(&path));
        assert!(path.ends_with("pr-body.md"));
        assert!(
            !path.contains(&fix("kaizen-delivery-close-snapshot-pr-body")),
            "pr-body no debe materializarse bajo persist_ref"
        );
    }

    #[test]
    fn sanitize_shell_argv_token_specimen_gt() {
        let raw = "feat: kaizen CI — steps >1 min (cache integrity + ingest itest)";
        let out = sanitize_shell_argv_token(raw);
        assert!(!out.contains('>'));
        assert!(is_shell_token_safe(&out));
        assert!(out.contains("gt"));
        assert!(out.contains("1 min"));
    }

    #[test]
    fn map_shell_metachar_error_to_pr_body_metachar() {
        let err = "arguments[9] contains forbidden shell metacharacters";
        assert_eq!(classify_delivery_error(err), Some("PR_BODY_METACHAR"));
    }

    #[test]
    fn map_arguments_3_to_pr_title_metachar() {
        let err = "arguments[3] contains forbidden shell metacharacters";
        assert_eq!(classify_delivery_error(err), Some("PR_TITLE_METACHAR"));
        let wrapped = "[PR_BODY_METACHAR] arguments[3] contains forbidden shell metacharacters";
        assert_eq!(classify_delivery_error(wrapped), Some("PR_TITLE_METACHAR"));
    }

    #[test]
    fn delivery_phase_failed_stamps_title_friction() {
        let entry = delivery_phase_failed(
            "delivery-gh-pr",
            "PR_TITLE_METACHAR",
            "arguments[3] contains forbidden shell metacharacters",
        );
        assert_eq!(
            entry.get("friction_id").and_then(|v| v.as_str()),
            Some("F-DCC-PR-TITLE-METACHAR")
        );
        assert_eq!(
            entry.get("error_code").and_then(|v| v.as_str()),
            Some("PR_TITLE_METACHAR")
        );
    }

    #[test]
    fn snapshot_dirty_failure_sets_error_code() {
        let entry = delivery_phase_failed(
            "delivery-snapshot-final",
            "SNAPSHOT_DIRTY_SKIPPED",
            "hash_after == hash_before",
        );
        assert_eq!(entry.get("status").and_then(|v| v.as_str()), Some("failed"));
        assert_eq!(
            entry.get("error_code").and_then(|v| v.as_str()),
            Some("SNAPSHOT_DIRTY_SKIPPED")
        );
        assert!(
            entry
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .starts_with("[SNAPSHOT_DIRTY_SKIPPED]")
        );
    }

    #[test]
    fn parse_star_branch_from_branch_list_local() {
        let stdout = "* Fix_Events_Multiple abc1234 msg\n  main def5678\n";
        assert_eq!(
            parse_star_branch_from_branch_list(stdout).as_deref(),
            Some("Fix_Events_Multiple")
        );
        let detached = "* (HEAD detached at abc1234)\n";
        assert!(parse_star_branch_from_branch_list(detached).is_none());
    }

    #[test]
    fn snapshot_branch_aligned_requires_exact_name() {
        assert!(snapshot_branch_aligned(Some("fix/foo"), "fix/foo"));
        assert!(!snapshot_branch_aligned(Some("main"), "fix/foo"));
        assert!(!snapshot_branch_aligned(None, "fix/foo"));
    }

    #[test]
    fn snapshot_hash_advanced_requires_both_refs_move() {
        let b = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let h = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        assert!(snapshot_hash_advanced(Some(b), Some(h), Some(h)));
        assert!(!snapshot_hash_advanced(Some(b), Some(b), Some(h)));
        assert!(!snapshot_hash_advanced(Some(b), Some(h), Some(b)));
    }

    #[test]
    fn snapshot_branch_mismatch_sets_error_code() {
        let entry = delivery_phase_failed(
            "delivery-snapshot-final",
            "SNAPSHOT_BRANCH_MISMATCH",
            "current=main; expected=fix/x",
        );
        assert_eq!(
            entry.get("error_code").and_then(|v| v.as_str()),
            Some("SNAPSHOT_BRANCH_MISMATCH")
        );
    }

    #[test]
    fn resolve_pr_body_file_dir_from_persist_ref() {
        let repo = repo_root();
        let persist = fix("kaizen-delivery-close-snapshot-pr-body");
        let inputs = json!({
            "persist_ref": persist.clone(),
            "execution_id": "test-resolve-pr-body-dir"
        });
        let state = json!({});
        let dir = resolve_pr_body_file_dir(&repo, &inputs, &state).expect("dir");
        assert!(dir.to_string_lossy().contains("sddia-pr-body"));
        assert!(!dir.starts_with(repo.join(&persist)));
    }

    #[test]
    fn pr_body_legacy_under_persist_tmp_is_removed_before_write() {
        let repo = repo_root();
        let persist = fix("aut246-pr-body-legacy-purge");
        let legacy_dir = repo.join(&persist).join(".tmp");
        std::fs::create_dir_all(&legacy_dir).unwrap();
        let legacy_file = legacy_dir.join("pr-body.md");
        std::fs::write(&legacy_file, "stale\n").unwrap();
        let inputs = json!({
            "persist_ref": persist.clone(),
            "execution_id": "test-legacy-purge"
        });
        let dir = resolve_pr_body_file_dir(&repo, &inputs, &json!({})).expect("dir");
        assert!(!legacy_file.exists(), "legacy persist_ref/.tmp/pr-body.md purgado");
        let (_path, guard) = write_pr_body_file(&dir, "ok\n").expect("write");
        drop(guard);
        assert!(!legacy_file.exists());
        let _ = std::fs::remove_dir_all(repo.join(&persist));
    }
}

#[cfg(test)]
mod evolution_audit_ca12_tests {
    use super::capsule_evolution_audit_gate;
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use uuid::Uuid;

    fn repo_root() -> PathBuf {
        let mut here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        here.pop();
        here.pop();
        here.pop();
        here
    }

    #[cfg(not(unix))]
    fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            let to = dst.join(entry.file_name());
            if ty.is_dir() {
                copy_dir_all(&entry.path(), &to)?;
            } else {
                fs::copy(entry.path(), to)?;
            }
        }
        Ok(())
    }

    struct Ca12Worktree {
        root: PathBuf,
        path: PathBuf,
    }

    impl Ca12Worktree {
        fn new() -> Self {
            let root = repo_root();
            let qa_src = root.join("SddIA/target/debug/sddia-qa");
            assert!(
                qa_src.is_file(),
                "compilar sddia-qa antes del test CA12: cd SddIA && cargo build -p sddia-qa"
            );
            let id = Uuid::new_v4().to_string();
            let path = root.join("target/ca12-worktrees").join(id);
            fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            let status = Command::new("git")
                .args(["worktree", "add", "-q", path.to_str().expect("wt path"), "HEAD"])
                .current_dir(&root)
                .status()
                .expect("git worktree add");
            assert!(status.success(), "worktree add failed");
            let target_src = root.join("SddIA/target");
            let target_dst = path.join("SddIA/target");
            if target_dst.exists() {
                let _ = fs::remove_dir_all(&target_dst);
            }
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink(&target_src, &target_dst).expect("symlink target");
            }
            #[cfg(not(unix))]
            {
                copy_dir_all(&target_src, &target_dst).expect("copy target");
            }
            Self { root, path }
        }

        fn commit_unregistered_probe(&self) {
            let probe = self.path.join("SddIA/tools/_ca12_smoke_probe.txt");
            fs::create_dir_all(probe.parent().expect("parent")).expect("mkdir probe");
            fs::write(&probe, "probe\n").expect("write probe");
            assert!(
                Command::new("git")
                    .args(["add", "SddIA/tools/_ca12_smoke_probe.txt"])
                    .current_dir(&self.path)
                    .status()
                    .expect("git add")
                    .success()
            );
            assert!(
                Command::new("git")
                    .args([
                        "-c",
                        "user.email=ca12@test",
                        "-c",
                        "user.name=ca12",
                        "commit",
                        "-m",
                        "test: ca12 unregistered material",
                        "--no-verify",
                    ])
                    .current_dir(&self.path)
                    .status()
                    .expect("git commit")
                    .success()
            );
        }
    }

    impl Drop for Ca12Worktree {
        fn drop(&mut self) {
            let _ = Command::new("git")
                .args(["worktree", "remove", "-f"])
                .arg(&self.path)
                .current_dir(&self.root)
                .status();
        }
    }

    #[test]
    fn evolution_gate_args_include_sync_base_not_if_touched() {
        let args = super::evolution_gate_args();
        assert_eq!(
            args,
            ["gate-evolution", "--json", "--range", "--sync-base"]
        );
        assert!(!args.contains(&"--if-touched"));
        assert!(!args.contains(&"--require-synced-base"));
    }

    #[test]
    fn evolution_audit_gate_skip_lab() {
        std::env::set_var("SDDIA_LAB_SKIP_EVOLUTION_GATE", "1");
        let repo = repo_root();
        let mut state = json!({});
        let result = capsule_evolution_audit_gate(&repo, &json!({}), &mut state)
            .expect("skip gate");
        std::env::remove_var("SDDIA_LAB_SKIP_EVOLUTION_GATE");
        assert_eq!(
            result.get("status").and_then(|v| v.as_str()),
            Some("skipped")
        );
    }

    #[test]
    fn pre_push_hook_runs_evolution_gate_only_when_no_branches_ca7() {
        let common = repo_root().join("SddIA/scripts/qa/git-hooks/hook_common.sh");
        let script = format!(
            r#"set -euo pipefail
source {common}
pre_push_hook_runs_evolution_gate 0
z0=$?
if pre_push_hook_runs_evolution_gate 1; then z1=0; else z1=1; fi
if pre_push_hook_runs_evolution_gate 2; then z2=0; else z2=1; fi
echo "z0=$z0 z1=$z1 z2=$z2"
[[ "$z0" -eq 0 && "$z1" -eq 1 && "$z2" -eq 1 ]]
"#,
            common = common.display()
        );
        let status = Command::new("bash")
            .args(["-c", &script])
            .status()
            .expect("bash");
        assert!(status.success(), "CA-7 predicado hook");
    }

    #[test]
    fn is_delete_push_uses_local_sha_zeros_not_remote() {
        let common = repo_root().join("SddIA/scripts/qa/git-hooks/hook_common.sh");
        let zeros = "0000000000000000000000000000000000000000";
        let real = "abc1230000000000000000000000000000000001";
        let script = format!(
            r#"set -euo pipefail
source {common}
if is_delete_push "{zeros}"; then d_local=1; else d_local=0; fi
if is_delete_push "{real}"; then d_real=1; else d_real=0; fi
echo "d_local=$d_local d_real=$d_real"
[[ "$d_local" -eq 1 && "$d_real" -eq 0 ]]
grep -q 'is_delete_push "$local_sha"' "{gate}"
! grep -q 'is_delete_push "$remote_sha"' "{gate}"
"#,
            common = common.display(),
            zeros = zeros,
            real = real,
            gate = repo_root()
                .join("SddIA/scripts/qa/git-hooks/pre_push_gate.sh")
                .display()
        );
        let status = Command::new("bash")
            .args(["-c", &script])
            .status()
            .expect("bash");
        assert!(status.success(), "is_delete_push local_sha protocol");
    }

    #[test]
    fn evolution_audit_gate_blocks_unregistered_material_ca12() {
        let wt = Ca12Worktree::new();
        wt.commit_unregistered_probe();
        let mut state = json!({});
        let result = capsule_evolution_audit_gate(&wt.path, &json!({}), &mut state)
            .expect("gate debe retornar veredicto parseable");
        assert_eq!(
            result.get("status").and_then(|v| v.as_str()),
            Some("blocked"),
            "result={result}"
        );
        let codes = result
            .get("reason_codes")
            .and_then(|v| v.as_array())
            .expect("reason_codes");
        assert!(
            codes
                .iter()
                .any(|c| c.as_str() == Some("EVOL_MATERIAL_UNREGISTERED")),
            "codes={codes:?}"
        );
    }
}

#[cfg(test)]
mod index_integrity_audit_tests {
    use super::capsule_index_integrity_audit_gate;
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use uuid::Uuid;

    fn repo_root() -> PathBuf {
        let mut here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        here.pop();
        here.pop();
        here.pop();
        here
    }

    #[test]
    fn index_integrity_gate_skip_lab() {
        std::env::set_var("SDDIA_LAB_SKIP_INDEX_INTEGRITY", "1");
        let repo = repo_root();
        let mut state = json!({});
        let result = capsule_index_integrity_audit_gate(&repo, &json!({}), &mut state)
            .expect("skip gate");
        std::env::remove_var("SDDIA_LAB_SKIP_INDEX_INTEGRITY");
        assert_eq!(
            result.get("status").and_then(|v| v.as_str()),
            Some("skipped")
        );
    }

    #[test]
    fn index_integrity_gate_blocks_corrupt_process_hash() {
        let root = repo_root();
        let qa = root.join("SddIA/target/debug/sddia-qa");
        if !qa.is_file() {
            eprintln!("skip: compilar sddia-qa antes del test");
            return;
        }
        let wt = root
            .join("target/index-integrity-worktrees")
            .join(Uuid::new_v4().to_string());
        fs::create_dir_all(wt.parent().expect("parent")).expect("mkdir");
        assert!(
            Command::new("git")
                .args(["worktree", "add", "-q", wt.to_str().expect("wt"), "HEAD"])
                .current_dir(&root)
                .status()
                .expect("worktree")
                .success()
        );
        let target_dst = wt.join("SddIA/target");
        if target_dst.exists() {
            let _ = fs::remove_dir_all(&target_dst);
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("SddIA/target"), &target_dst).expect("symlink");
        }
        let dcc = wt.join(
            "SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md",
        );
        let mut text = fs::read_to_string(&dcc).expect("read dcc");
        text = text
            .lines()
            .map(|line| {
                if line.trim_start().starts_with("hash_signature:") {
                    r#"hash_signature: "sha256:deadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef""#
                        .to_string()
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&dcc, text).expect("write corrupt hash");
        let mut state = json!({});
        let result =
            capsule_index_integrity_audit_gate(&wt, &json!({"base_ref": "HEAD"}), &mut state)
                .expect("gate veredicto");
        let _ = Command::new("git")
            .args(["worktree", "remove", "-f"])
            .arg(&wt)
            .current_dir(&root)
            .status();
        assert_eq!(
            result.get("status").and_then(|v| v.as_str()),
            Some("blocked"),
            "result={result}"
        );
        assert_eq!(
            result.get("friction_id").and_then(|v| v.as_str()),
            Some("F-DCC-INDEX-INTEGRITY")
        );
        assert_eq!(
            state["index_integrity_gate"]["failed_command"],
            "verify-process-integrity",
            "state={state}"
        );
    }

    #[test]
    fn index_anemia_gate_blocks_on_unresolvable_base() {
        let repo = repo_root();
        let mut state = json!({});
        let result = super::index_anemia_gate(&repo, "refs/heads/aut125-no-existe", &mut state)
            .expect("bloqueo");
        assert_eq!(result["status"], "blocked", "result={result}");
        assert_eq!(result["friction_id"], "F-DCC-INDEX-INTEGRITY");
        assert_eq!(
            state["index_integrity_gate"]["failed_command"],
            "gate-entity-no-anemia --if-touched"
        );
        assert!(state["index_integrity_gate"]["error"]
            .as_str()
            .unwrap_or("")
            .contains("no resoluble"));
    }

    #[test]
    fn index_anemia_gate_passes_on_empty_range() {
        let repo = repo_root();
        let mut state = json!({});
        assert!(super::index_anemia_gate(&repo, "HEAD", &mut state).is_none());
        assert!(state.get("index_integrity_gate").is_none());
    }
}

#[cfg(test)]
mod feature_dcc_parent_fail_soft_tests {
    use super::{build_parent_delivery_close_child_inputs, feature_dcc_parent_fail_soft};
    use serde_json::json;

    #[test]
    fn soft_when_pr_url_and_hygiene_error() {
        let envelope = json!({
            "success": false,
            "error": "fase \"Higiene local\" failed",
            "data": {"pr_url": "https://github.com/racso80es/SddIA/pull/185"}
        });
        assert!(feature_dcc_parent_fail_soft(&envelope));
    }

    #[test]
    fn soft_when_telemetry_io_failed_after_push() {
        let envelope = json!({
            "success": false,
            "error": "subproceso falló",
            "data": {
                "delivery_push": {"ok": true},
                "thermodynamic_toll": {"telemetry_io_failed": true}
            }
        });
        assert!(feature_dcc_parent_fail_soft(&envelope));
    }

    #[test]
    fn soft_when_push_and_child_fail_soft_phase() {
        let envelope = json!({
            "success": false,
            "error": "subproceso falló",
            "data": {"delivery_push": {"ok": true}},
            "execution_report": {
                "phases": [
                    {"phase_name": "Higiene local", "status": "failed", "fail_soft": true}
                ]
            }
        });
        assert!(feature_dcc_parent_fail_soft(&envelope));
    }

    #[test]
    fn hard_when_snapshot_failed_without_physical_threshold() {
        let envelope = json!({
            "success": false,
            "error": "fase \"Snapshot final\" failed",
            "data": {}
        });
        assert!(!feature_dcc_parent_fail_soft(&envelope));
    }

    #[test]
    fn hard_when_child_succeeded() {
        let envelope = json!({
            "success": true,
            "data": {"pr_url": "https://github.com/racso80es/SddIA/pull/1"}
        });
        assert!(!feature_dcc_parent_fail_soft(&envelope));
    }

    #[test]
    fn parent_dcc_child_inputs_use_bug_fix_source_and_correlation() {
        let inputs = json!({
            "execution_id": "8423ed3f-3a34-46a5-9e66-4893162fbfcf",
            "tracker_ref": "AUT-231",
            "branch_name": "fix/aut-231",
            "persist_ref": "docs/fixes/aut-231",
        });
        let state = json!({});
        let child = build_parent_delivery_close_child_inputs(
            "bug-fix",
            &inputs,
            &state,
            "fix/aut-231",
            "docs/fixes/aut-231",
        );
        assert_eq!(child["source_process"], "bug-fix");
        assert_eq!(
            child["correlation_id"],
            "8423ed3f-3a34-46a5-9e66-4893162fbfcf"
        );
        assert!(child.get("execution_id").is_none());
    }

    #[test]
    fn hard_when_push_but_apertura_failed_without_fail_soft() {
        let envelope = json!({
            "success": false,
            "error": "fase \"Apertura en forja\" failed",
            "data": {"delivery_push": {"ok": true}},
            "execution_report": {
                "phases": [
                    {"phase_name": "Publicación remota", "status": "executed"},
                    {"phase_name": "Apertura en forja", "status": "failed"}
                ]
            }
        });
        assert!(!feature_dcc_parent_fail_soft(&envelope));
    }

    #[test]
    fn physical_fallback_from_remote_phase_executed() {
        let envelope = json!({
            "success": false,
            "error": "fase \"Higiene local\" failed",
            "data": {},
            "execution_report": {
                "phases": [
                    {"phase_name": "Publicación remota", "status": "executed"},
                    {"phase_name": "Higiene local", "status": "failed", "fail_soft": true}
                ]
            }
        });
        assert!(feature_dcc_parent_fail_soft(&envelope));
    }

    #[test]
    fn aggregator_treats_parent_fail_soft_as_success() {
        let reports = vec![json!({
            "phase_name": "Cierre de entrega",
            "status": "failed",
            "fail_soft": true,
            "handler": "feature-delivery-close"
        })];
        let v = crate::engine::phase_terminal::aggregate_execution_terminal(&reports, &json!({}));
        assert!(v.success);
        assert_eq!(v.status_code, 0);
    }
}

#[cfg(test)]
mod evolution_write_before_digest_auto_seal_tests {
    use super::{
        capsule_evolution_write_before_digest, evolution_gate_args, evolution_paths_from_write,
        evolution_write_is_noop, synthesize_dcc_evolution_intent,
    };
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::{Mutex, OnceLock};
    use uuid::Uuid;

    /// Serializa mutaciones de `SDDIA_LAB_SKIP_EVOLUTION_WRITE` (proceso, no hilo).
    fn env_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// Identidad de laboratorio para `git-manager commit -m` (sin `-c` ni mutar `.git/config`).
    struct LabGitIdentityGuard {
        prev: [Option<String>; 4],
    }

    impl LabGitIdentityGuard {
        const KEYS: [&'static str; 4] = [
            "GIT_AUTHOR_NAME",
            "GIT_AUTHOR_EMAIL",
            "GIT_COMMITTER_NAME",
            "GIT_COMMITTER_EMAIL",
        ];

        fn enter(name: &str, email: &str) -> Self {
            let prev = [
                std::env::var(Self::KEYS[0]).ok(),
                std::env::var(Self::KEYS[1]).ok(),
                std::env::var(Self::KEYS[2]).ok(),
                std::env::var(Self::KEYS[3]).ok(),
            ];
            std::env::set_var(Self::KEYS[0], name);
            std::env::set_var(Self::KEYS[1], email);
            std::env::set_var(Self::KEYS[2], name);
            std::env::set_var(Self::KEYS[3], email);
            Self { prev }
        }
    }

    impl Drop for LabGitIdentityGuard {
        fn drop(&mut self) {
            for (key, prev) in Self::KEYS.iter().zip(self.prev.iter()) {
                match prev {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
            }
        }
    }

    fn repo_root() -> PathBuf {
        let mut here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        here.pop();
        here.pop();
        here.pop();
        here
    }

    #[test]
    fn t_auto_helpers_intent_paths_noop() {
        let _guard = env_lock();
        let intent = synthesize_dcc_evolution_intent(&json!({
            "branch_name": "fix/aut-213",
            "persist_ref": "docs/fixes/aut-213-dcc-evol-auto-seal",
            "tracker_ref": "AUT-213",
            "source_process": "bug-fix"
        }));
        assert_eq!(intent["schema"], "sddia.evolution.intent");
        assert_eq!(intent["version"], "1.0.0");
        assert_eq!(intent["data"]["title"], "fix/aut-213");
        assert_eq!(intent["data"]["change_type"], "modificacion");
        assert!(evolution_write_is_noop(&json!({"result": {"skipped": "L-SELF"}})));
        assert!(evolution_write_is_noop(&json!({"result": {"idempotent": true}})));
        assert!(!evolution_write_is_noop(&json!({"result": {"id_cambio": "x"}})));
        let files = evolution_paths_from_write(&json!({
            "result": {"id_cambio": "aaaaaaaa-1111-4111-8111-aaaaaaaaaaaa"}
        }));
        assert_eq!(
            files,
            vec![
                "SddIA/evolution/aaaaaaaa-1111-4111-8111-aaaaaaaaaaaa.md".to_string(),
                "SddIA/evolution/Evolution_log.md".to_string()
            ]
        );
        assert_eq!(
            evolution_gate_args(),
            ["gate-evolution", "--json", "--range", "--sync-base"]
        );
    }

    #[test]
    fn t_auto_4_lab_skip_evolution_write() {
        let _guard = env_lock();
        std::env::set_var("SDDIA_LAB_SKIP_EVOLUTION_WRITE", "1");
        let repo = repo_root();
        let mut state = json!({});
        let entry = capsule_evolution_write_before_digest(
            &repo,
            &json!({"source_process": "bug-fix"}),
            &mut state,
        );
        std::env::remove_var("SDDIA_LAB_SKIP_EVOLUTION_WRITE");
        assert_eq!(entry.get("status").and_then(|v| v.as_str()), Some("skipped"));
        assert_eq!(
            entry.get("reason").and_then(|v| v.as_str()),
            Some("SDDIA_LAB_SKIP_EVOLUTION_WRITE")
        );
    }

    #[test]
    fn t_auto_2_ineligible_source_process_noop() {
        let _guard = env_lock();
        let _ = std::env::remove_var("SDDIA_LAB_SKIP_EVOLUTION_WRITE");
        let repo = repo_root();
        let mut state = json!({});
        let entry = capsule_evolution_write_before_digest(
            &repo,
            &json!({"source_process": "delivery-close-cycle"}),
            &mut state,
        );
        assert_eq!(entry.get("status").and_then(|v| v.as_str()), Some("executed"));
        assert_eq!(entry.get("wrote").and_then(|v| v.as_bool()), Some(false));
        assert!(state.get("evolution_write").is_none());
    }

    #[test]
    fn t_auto_3_explicit_intent_file_precedes_synthetic() {
        let _guard = env_lock();
        let _ = std::env::remove_var("SDDIA_LAB_SKIP_EVOLUTION_WRITE");
        let root = repo_root();
        let qa = root.join("SddIA/target/debug/sddia-qa");
        if !qa.is_file() {
            eprintln!("skip: compilar sddia-qa antes del test T-AUTO-3");
            return;
        }
        let tmp = root
            .join("target/aut213-intent-files")
            .join(Uuid::new_v4().to_string());
        fs::create_dir_all(&tmp).expect("mkdir");
        let intent_path = tmp.join("intent.json");
        // Intent inválido a propósito: debe usar --request-file (modo explicit) y fallar contrato.
        fs::write(
            &intent_path,
            r#"{"schema":"sddia.evolution.intent","version":"1.0.0","data":{}}"#,
        )
        .expect("write intent");
        let mut state = json!({});
        let entry = capsule_evolution_write_before_digest(
            &root,
            &json!({
                "source_process": "bug-fix",
                "branch_name": "fix/aut-213",
                "evolution_intent_file": intent_path.to_string_lossy(),
            }),
            &mut state,
        );
        let _ = fs::remove_dir_all(&tmp);
        assert_eq!(
            entry.get("intent_mode").and_then(|v| v.as_str()),
            Some("explicit")
        );
        assert_ne!(
            entry.get("intent_mode").and_then(|v| v.as_str()),
            Some("synthetic")
        );
        assert_eq!(entry.get("wrote").and_then(|v| v.as_bool()), Some(false));
    }

    #[test]
    fn t_auto_1_auto_seal_writes_and_commits_evolution_only() {
        let _guard = env_lock();
        let _identity = LabGitIdentityGuard::enter("aut213", "aut213@test");
        let _ = std::env::remove_var("SDDIA_LAB_SKIP_EVOLUTION_WRITE");
        let root = repo_root();
        let qa = root.join("SddIA/target/debug/sddia-qa");
        if !qa.is_file() {
            eprintln!("skip: compilar sddia-qa antes del test T-AUTO-1");
            return;
        }
        let id = Uuid::new_v4().to_string();
        let path = root.join("target/aut213-worktrees").join(&id);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        assert!(
            Command::new("git")
                .args(["worktree", "add", "-q", path.to_str().expect("wt"), "HEAD"])
                .current_dir(&root)
                .status()
                .expect("worktree")
                .success()
        );
        // AUT-342: identidad solo vía -c en commit; no mutar .git/config del repo raíz.
        let target_dst = path.join("SddIA/target");
        if target_dst.exists() {
            let _ = fs::remove_dir_all(&target_dst);
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("SddIA/target"), &target_dst).expect("symlink");
        }
        let probe = path.join("SddIA/tools/_aut213_auto_seal_probe.txt");
        fs::create_dir_all(probe.parent().expect("parent")).expect("mkdir probe");
        fs::write(&probe, "aut-213 probe\n").expect("write probe");
        assert!(
            Command::new("git")
                .args(["add", "SddIA/tools/_aut213_auto_seal_probe.txt"])
                .current_dir(&path)
                .status()
                .expect("git add")
                .success()
        );
        assert!(
            Command::new("git")
                .args([
                    "-c",
                    "user.email=aut213@test",
                    "-c",
                    "user.name=aut213",
                    "commit",
                    "-m",
                    "test: aut-213 material probe",
                    "--no-verify",
                ])
                .current_dir(&path)
                .status()
                .expect("git commit")
                .success()
        );

        let mut state = json!({});
        let entry = capsule_evolution_write_before_digest(
            &path,
            &json!({
                "source_process": "bug-fix",
                "branch_name": format!("fix/aut-213-{id}"),
                "persist_ref": "docs/fixes/aut-213-dcc-evol-auto-seal",
                "tracker_ref": "AUT-213",
            }),
            &mut state,
        );

        let (status_out, _) = {
            let out = Command::new("git")
                .args(["status", "--porcelain"])
                .current_dir(&path)
                .output()
                .expect("status");
            (String::from_utf8_lossy(&out.stdout).to_string(), out.status)
        };
        let log_out = Command::new("git")
            .args(["log", "-1", "--name-only", "--pretty=format:"])
            .current_dir(&path)
            .output()
            .expect("log");
        let log_files = String::from_utf8_lossy(&log_out.stdout).to_string();
        let _ = Command::new("git")
            .args(["worktree", "remove", "-f"])
            .arg(&path)
            .current_dir(&root)
            .status();

        assert_eq!(
            entry.get("intent_mode").and_then(|v| v.as_str()),
            Some("synthetic"),
            "entry={entry}"
        );
        assert_eq!(
            entry.get("wrote").and_then(|v| v.as_bool()),
            Some(true),
            "entry={entry} state={state}"
        );
        assert_eq!(
            entry.get("status").and_then(|v| v.as_str()),
            Some("executed"),
            "entry={entry}"
        );
        assert!(
            status_out.trim().is_empty()
                || status_out.lines().all(|l| {
                    let t = l.trim();
                    t.is_empty()
                        || t.contains("SddIA/evolution/")
                        // symlink de harness hacia el target del host (binario sddia-qa)
                        || t.contains("SddIA/target")
                }),
            "worktree dirty fuera de evolution: {status_out}"
        );
        assert!(
            log_files.contains("SddIA/evolution/"),
            "último commit sin paths evolution: {log_files}"
        );
        assert!(
            !log_files.contains("SddIA/tools/_aut213_auto_seal_probe.txt"),
            "commit de materialización no debe incluir el probe: {log_files}"
        );
    }

    #[test]
    fn t_aut244_consecutive_evolution_write_single_commit() {
        let _guard = env_lock();
        let _identity = LabGitIdentityGuard::enter("aut244", "aut244@test");
        let _ = std::env::remove_var("SDDIA_LAB_SKIP_EVOLUTION_WRITE");
        let root = repo_root();
        let qa = root.join("SddIA/target/debug/sddia-qa");
        if !qa.is_file() {
            eprintln!("skip: compilar sddia-qa antes del test AUT-244");
            return;
        }
        let id = Uuid::new_v4().to_string();
        let path = root.join("target/aut244-worktrees").join(&id);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        // AUT-277: origin/main aísla el worktree de fichas evolution ya commiteadas en la rama activa.
        assert!(
            Command::new("git")
                .args([
                    "worktree",
                    "add",
                    "-q",
                    path.to_str().expect("wt"),
                    "origin/main",
                ])
                .current_dir(&root)
                .status()
                .expect("worktree")
                .success()
        );
        // AUT-342: identidad solo vía -c en commit; no mutar .git/config del repo raíz.
        let target_dst = path.join("SddIA/target");
        if target_dst.exists() {
            let _ = fs::remove_dir_all(&target_dst);
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("SddIA/target"), &target_dst).expect("symlink");
        }
        let probe = path.join("SddIA/tools/_aut244_retry_probe.txt");
        fs::create_dir_all(probe.parent().expect("parent")).expect("mkdir probe");
        fs::write(&probe, "aut-244 probe\n").expect("write probe");
        assert!(
            Command::new("git")
                .args(["add", "SddIA/tools/_aut244_retry_probe.txt"])
                .current_dir(&path)
                .status()
                .expect("git add")
                .success()
        );
        assert!(
            Command::new("git")
                .args([
                    "-c",
                    "user.email=aut244@test",
                    "-c",
                    "user.name=aut244",
                    "commit",
                    "-m",
                    "test: aut-244 material probe",
                    "--no-verify",
                ])
                .current_dir(&path)
                .status()
                .expect("git commit")
                .success()
        );

        let inputs = json!({
            "source_process": "bug-fix",
            "branch_name": format!("fix/aut-244-{id}"),
            "persist_ref": "docs/fixes/aut-244",
            "tracker_ref": "AUT-244",
        });
        let evo_records = |wt: &std::path::Path| -> Vec<String> {
            let out = Command::new("git")
                .args([
                    "diff",
                    "--name-only",
                    "origin/main...HEAD",
                    "--",
                    "SddIA/evolution/",
                ])
                .current_dir(wt)
                .output()
                .expect("diff evo");
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| l.ends_with(".md") && !l.contains("Evolution_log"))
                .map(|l| l.to_string())
                .collect()
        };
        let records_before = evo_records(&path);
        let mut state = json!({});
        let entry1 = capsule_evolution_write_before_digest(&path, &inputs, &mut state);
        assert_eq!(
            entry1.get("wrote").and_then(|v| v.as_bool()),
            Some(true),
            "primera pasada debe materializar: {entry1}"
        );

        let evo_count_before = {
            let out = Command::new("git")
                .args(["log", "--oneline", "--grep=materializar evolution"])
                .current_dir(&path)
                .output()
                .expect("log grep");
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| !l.is_empty())
                .count()
        };

        let mut state2 = json!({});
        let entry2 = capsule_evolution_write_before_digest(&path, &inputs, &mut state2);
        assert_eq!(
            entry2.get("wrote").and_then(|v| v.as_bool()),
            Some(false),
            "reintento DCC debe ser idempotente: {entry2}"
        );

        let evo_commits = {
            let out = Command::new("git")
                .args(["log", "--oneline", "--grep=materializar evolution"])
                .current_dir(&path)
                .output()
                .expect("log grep");
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| !l.is_empty())
                .count()
        };
        assert_eq!(
            evo_commits, evo_count_before,
            "reintento no debe añadir commit evolution"
        );

        let records_after = evo_records(&path);
        let added: Vec<&String> = records_after
            .iter()
            .filter(|f| !records_before.iter().any(|b| b == *f))
            .collect();
        assert_eq!(
            added.len(),
            1,
            "una sola ficha evolution nueva en rango (previas {}): {added:?}",
            records_before.len()
        );

        let _ = Command::new("git")
            .args(["worktree", "remove", "-f"])
            .arg(&path)
            .current_dir(&root)
            .status();
    }
}

#[cfg(test)]
mod resolve_sddia_qa_profile_precedence_tests {
    use super::resolve_sddia_qa_bin;
    use std::fs;
    use std::path::Path;
    use std::time::{Duration, SystemTime};

    fn write_cumulo_profiles(repo: &Path) {
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"compiled_capsules":{"native_root":"SddIA/target","profiles":["release","debug"]}}"#,
        )
        .unwrap();
    }

    fn touch_qa(path: &Path, when: SystemTime) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, b"\x7fELF").unwrap();
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_modified(when).unwrap();
    }

    /// T3a: ambos perfiles; debug más nuevo → Ok(release/sddia-qa).
    #[test]
    fn resolve_sddia_qa_bin_prefers_release_over_newer_debug() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        write_cumulo_profiles(repo);
        let now = SystemTime::now();
        touch_qa(
            &repo.join("SddIA/target/release/sddia-qa"),
            now - Duration::from_secs(90),
        );
        touch_qa(&repo.join("SddIA/target/debug/sddia-qa"), now);
        let got = resolve_sddia_qa_bin(repo).unwrap();
        assert!(got.ends_with("release/sddia-qa"), "{got:?}");
    }

    /// T3b: solo debug → Ok(debug); ninguno → Err.
    #[test]
    fn resolve_sddia_qa_bin_fallback_debug_or_err() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        write_cumulo_profiles(repo);
        let err = resolve_sddia_qa_bin(repo).unwrap_err();
        assert!(err.contains("sddia-qa no encontrado"), "{err}");
        touch_qa(&repo.join("SddIA/target/debug/sddia-qa"), SystemTime::now());
        let got = resolve_sddia_qa_bin(repo).unwrap();
        assert!(got.ends_with("debug/sddia-qa"), "{got:?}");
    }
}

#[cfg(test)]
mod aut215_dcc_hygiene_tests {
    use super::*;
    use serde_json::json;
    use std::process::Command;

    /// T-SNAP-1: flush peaje pre-Snapshot deja huella observable en state (best-effort).
    #[test]
    fn t_snap_1_flush_lifecycle_peaje_records_state() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"auditsPath":"docs/audits"}}"#,
        )
        .unwrap();
        let inputs = json!({
            "source_process": "bug-fix",
            "tracker_ref": "AUT-215",
        });
        let mut state = json!({});
        flush_lifecycle_peaje_pre_snapshot(repo, &inputs, &mut state);
        assert!(
            state.get("snapshot_llm_peaje_flush").is_some(),
            "expected flush marker: {state}"
        );
        // Sin Linear: no freeze; no exige written==true.
        assert_ne!(
            state["snapshot_llm_peaje_flush"].get("reason"),
            Some(&json!("post_remote_publication_audit_freeze"))
        );
    }

    #[test]
    fn t_hyg_capsule_local_hygiene_sanitizes_handoff() {
        let dir = std::env::temp_dir().join(format!("sddia-hyg-cap-{}", uuid::Uuid::new_v4()));
        let persist_rel = "docs/fixes/aut-215-cap";
        let persist = dir.join(persist_rel);
        std::fs::create_dir_all(&persist).unwrap();
        let run_git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(&dir)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(persist.join("_agent_handoff.md"), "v1\n").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);
        std::fs::write(persist.join("_agent_handoff.md"), "dirty\n").unwrap();

        let inputs = json!({"persist_ref": persist_rel});
        let mut state = json!({});
        let out = capsule_delivery_local_hygiene(&dir, &inputs, &mut state);
        assert_eq!(out["status"], "executed");
        assert_eq!(out["handoff_hygiene"]["action"], "restored_tracked");
        assert_eq!(
            std::fs::read_to_string(persist.join("_agent_handoff.md")).unwrap(),
            "v1\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn aut176_filter_snapshot_omits_untracked_agent_handoff() {
        let handoff = "docs/fixes/aut-176-demo/_agent_handoff.md";
        let validacion = "docs/fixes/aut-176-demo/validacion.md";
        let porcelain = format!("?? {handoff}\n?? {validacion}\n");
        let files = vec![handoff.to_string(), validacion.to_string()];
        let filtered = filter_snapshot_commit_files(files, &porcelain, Some("AUT-176"));
        assert_eq!(filtered, vec![validacion.to_string()]);

        let only_handoff = format!("?? {handoff}\n");
        let remaining =
            porcelain_excluding_preserved_untracked_todos(&only_handoff, Some("AUT-176"));
        assert!(
            remaining.trim().is_empty(),
            "handoff untracked solo no debe provocar SNAPSHOT_DIRTY_SKIPPED: {remaining}"
        );
    }

    #[test]
    fn aut176_snapshot_sanitizes_untracked_handoff_before_commit() {
        let dir = std::env::temp_dir().join(format!("sddia-aut176-snap-{}", uuid::Uuid::new_v4()));
        let persist_rel = "docs/fixes/aut-176-snap";
        let persist = dir.join(persist_rel);
        std::fs::create_dir_all(&persist).unwrap();
        let run_git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(&dir)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(persist.join("validacion.md"), "---\nglobal: APTO\n---\n").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);

        std::fs::write(persist.join("_agent_handoff.md"), "ephemeral transcript\n").unwrap();
        std::fs::write(
            persist.join("validacion.md"),
            "---\nglobal: APTO\nverdict: ok\n---\n",
        )
        .unwrap();

        let inputs = json!({});
        let mut state = json!({"workspace": {"persist_ref": persist_rel}});
        sanitize_handoff_pre_snapshot(&dir, &inputs, &mut state);

        assert!(
            !persist.join("_agent_handoff.md").exists(),
            "_agent_handoff.md untracked debe eliminarse antes del snapshot"
        );
        assert_eq!(
            state["snapshot_handoff_hygiene"]["action"],
            json!("removed_untracked")
        );
        assert_eq!(
            std::fs::read_to_string(persist.join("validacion.md")).unwrap(),
            "---\nglobal: APTO\nverdict: ok\n---\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn aut250_snapshot_handoff_fallback_state_inputs_persist_ref() {
        let dir = std::env::temp_dir().join(format!("sddia-aut250-snap-{}", uuid::Uuid::new_v4()));
        let persist_rel = "docs/fixes/aut-250-snap";
        let persist = dir.join(persist_rel);
        std::fs::create_dir_all(&persist).unwrap();
        let run_git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(&dir)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        std::fs::write(persist.join("validacion.md"), "---\nglobal: APTO\n---\n").unwrap();
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "init"]);
        std::fs::write(persist.join("_agent_handoff.md"), "ephemeral\n").unwrap();

        let inputs = json!({});
        let mut state = json!({"inputs": {"persist_ref": persist_rel}});
        sanitize_handoff_pre_snapshot(&dir, &inputs, &mut state);

        assert!(!persist.join("_agent_handoff.md").exists());
        assert_eq!(
            state["snapshot_handoff_hygiene"]["action"],
            json!("removed_untracked")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod aut252_dcc_stdout_sha_prefix_leak_tests {
    use super::*;
    use serde_json::json;
    use std::ffi::OsString;
    use std::process::{Command, Stdio};

    struct SkipImpactEnvGuard(Option<OsString>);

    impl Drop for SkipImpactEnvGuard {
        fn drop(&mut self) {
            match &self.0 {
                Some(v) => std::env::set_var("SDDIA_LAB_SKIP_IMPACT_ASSESSMENT", v),
                None => std::env::remove_var("SDDIA_LAB_SKIP_IMPACT_ASSESSMENT"),
            }
        }
    }

    fn run_git(dir: &std::path::Path, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// Captura el fd 1 del proceso de test mientras corre `f` (no el stdout del hijo ya redirigido).
    fn parent_stdout_during(f: impl FnOnce()) -> Vec<u8> {
        use std::io::Read;
        use std::os::fd::FromRawFd;
        let mut fds = [0i32; 2];
        assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0, "pipe");
        let saved = unsafe { libc::dup(1) };
        assert!(saved >= 0, "dup stdout");
        assert_eq!(unsafe { libc::dup2(fds[1], 1) }, 1, "dup2 pipe");
        f();
        let _ = std::io::Write::flush(&mut std::io::stdout());
        assert_eq!(unsafe { libc::dup2(saved, 1) }, 1, "restore stdout");
        unsafe {
            libc::close(saved);
            libc::close(fds[1]);
        }
        let mut file = unsafe { std::fs::File::from_raw_fd(fds[0]) };
        let mut buf = Vec::new();
        let _ = file.read_to_end(&mut buf);
        buf
    }

    fn assert_basenames_fit_ecryptfs(root: &std::path::Path) {
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let entries = match std::fs::read_dir(&dir) {
                Ok(e) => e,
                Err(_) => continue,
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name();
                let name = name.to_string_lossy();
                assert!(
                    name.len() <= 128,
                    "basename {} B > 128 (ecryptfs): {name}",
                    name.len()
                );
                if path.is_dir() {
                    stack.push(path);
                }
            }
        }
    }

    /// AC-3: `ref_spec` con `origin/<target>` presente; silencio estructural vía Stdio::null.
    #[test]
    fn aut252_impact_assessment_origin_ref_spec_silent_stdio() {
        let prev = std::env::var_os("SDDIA_LAB_SKIP_IMPACT_ASSESSMENT");
        std::env::remove_var("SDDIA_LAB_SKIP_IMPACT_ASSESSMENT");
        let _guard = SkipImpactEnvGuard(prev);

        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        run_git(repo, &["init", "-q"]);
        run_git(repo, &["config", "user.email", "test@example.com"]);
        run_git(repo, &["config", "user.name", "Test"]);
        run_git(repo, &["checkout", "-q", "-b", "main"]);
        std::fs::write(repo.join("seed.txt"), "seed\n").unwrap();
        run_git(repo, &["add", "."]);
        run_git(repo, &["commit", "-q", "-m", "seed"]);
        run_git(repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);

        assert!(remote_tracking_ref_exists(repo, "origin/main"));
        assert!(!remote_tracking_ref_exists(repo, "origin/nope"));

        // Sin Stdio::null, rev-parse escribe el SHA a Output.stdout (causa raíz).
        let leaky = Command::new("git")
            .args(["rev-parse", "--verify", "--quiet", "origin/main"])
            .current_dir(repo)
            .output()
            .expect("leaky rev-parse");
        assert!(leaky.status.success());
        let sha = String::from_utf8_lossy(&leaky.stdout).trim().to_string();
        assert_eq!(sha.len(), 40, "expected 40-hex SHA, got {sha:?}");
        assert!(sha.chars().all(|c| c.is_ascii_hexdigit()), "{sha}");

        // Con Stdio::null (misma política que el helper), stdout del hijo queda vacío.
        let silent = Command::new("git")
            .args(["rev-parse", "--verify", "--quiet", "origin/main"])
            .current_dir(repo)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .expect("silent rev-parse");
        assert!(silent.status.success());
        assert!(
            silent.stdout.is_empty(),
            "Stdio::null must swallow SHA: {:?}",
            silent.stdout
        );

        let inputs = json!({
            "source_process": "feature",
            "target_branch": "main",
        });
        let mut state = json!({});
        let mut out = json!(null);
        let captured = parent_stdout_during(|| {
            out = capsule_delivery_impact_assessment(repo, &inputs, &mut state);
        });
        let parent_out = String::from_utf8_lossy(&captured);
        assert!(
            !parent_out.contains(&sha),
            "SHA-40 leaked to parent stdout: {parent_out:?}"
        );
        assert!(
            !parent_out.lines().any(|line| {
                let t = line.trim();
                t.len() == 40 && t.chars().all(|c| c.is_ascii_hexdigit())
            }),
            "40-hex line on parent stdout: {parent_out:?}"
        );
        assert_eq!(
            out.get("ref_spec").and_then(|v| v.as_str()),
            Some("origin/main...HEAD"),
            "expected origin ref_spec (even on git-manager early-return): {out}"
        );

        run_git(repo, &["update-ref", "-d", "refs/remotes/origin/main"]);
        assert!(!remote_tracking_ref_exists(repo, "origin/main"));
        let mut state_missing = json!({});
        let missing = capsule_delivery_impact_assessment(repo, &inputs, &mut state_missing);
        assert_eq!(
            missing.get("ref_spec").and_then(|v| v.as_str()),
            Some("main...HEAD"),
            "fallback ref_spec: {missing}"
        );
        assert_basenames_fit_ecryptfs(repo);
    }
}

#[cfg(test)]
mod aut351_parent_dcc_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn aut351_parent_copies_child_blocking_findings() {
        let envelope = json!({
            "success": false,
            "error": "delivery-close-cycle con fases blocked/failed",
            "data": {
                "execution_id": "child-dcc-aut351",
                "blocked_phase": "Gate pre-PR QA",
                "blocking_findings": ["friction_id:worktree_not_closed"],
                "workspace_path": ".SddIA/workspaces/delivery-close-cycle/child-dcc-aut351"
            },
            "execution_report": {
                "phases": [{
                    "phase_name": "Gate pre-PR QA",
                    "status": "blocked",
                    "friction_id": "worktree_not_closed"
                }]
            }
        });
        let phase = parent_phase_from_dcc_child_envelope(&envelope, false);
        assert_eq!(phase["status"], "blocked");
        assert_eq!(
            phase["blocking_findings"],
            json!(["friction_id:worktree_not_closed"])
        );
        assert_eq!(phase["blocked_phase"], "Gate pre-PR QA");
        assert_eq!(phase["child_execution_id"], "child-dcc-aut351");
        assert!(phase.get("fail_soft").is_none());

        let mut state = json!({});
        copy_delivery_close_into_state(&mut state, envelope.get("data").unwrap());
        assert_eq!(
            state["blocking_findings"],
            json!(["friction_id:worktree_not_closed"])
        );
        assert_eq!(state["blocked_phase"], "Gate pre-PR QA");
        assert_eq!(state["child_execution_id"], "child-dcc-aut351");
    }
}
