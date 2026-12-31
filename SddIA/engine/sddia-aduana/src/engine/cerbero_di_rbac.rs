//! Cerbero RBAC post-gate pre-inject (PBI-042 Hito 3 — R5).
//! AUT-328: autorización granular por operación de `tool:sw-cycle-persist`.

use super::capability_di_resolver::ResolvedBinding;
use crate::core::frontmatter::parse_frontmatter;
use crate::engine::ports::{self, ProcessDef};
use crate::engine::radamanto_cfg::load_radamanto_config;
use chrono::Utc;
use serde_json::{json, Value};
use serde_yaml::Value as YamlValue;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const SKIP_ENV: &str = "SDDIA_LAB_SKIP_CAPABILITY_DI";
const PERSIST_PROVIDER: &str = "tool:sw-cycle-persist";
const AUDIT_KIT_PROVIDER: &str = "tool:sddia-audit-kit";

struct GranularToolRbac {
    slug: &'static str,
    provider: &'static str,
    op_prefix: &'static str,
    allowed_ops_map_key: &'static str,
}

const GRANULAR_TOOL_TABLE: &[GranularToolRbac] = &[
    GranularToolRbac {
        slug: "sw-cycle-persist",
        provider: PERSIST_PROVIDER,
        op_prefix: "tool:sw-cycle-persist#",
        allowed_ops_map_key: "sw-cycle-persist",
    },
    GranularToolRbac {
        slug: "sddia-audit-kit",
        provider: AUDIT_KIT_PROVIDER,
        op_prefix: "tool:sddia-audit-kit#",
        allowed_ops_map_key: "sddia-audit-kit",
    },
];

fn granular_tool_entry(tool_name: &str) -> Option<&'static GranularToolRbac> {
    GRANULAR_TOOL_TABLE.iter().find(|e| e.slug == tool_name)
}
const ORDINARY_CONTEXT: &str = "filesystem-ops";
const QA_CONTEXT: &str = "quality-assurance";

const ORDINARY_OPS: &[&str] = &[
    "read",
    "write",
    "patch_state",
    "validate",
    "resolve_persist_ref",
    "read_validacion",
    "check_open_acs",
    "verify_diff_seal",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CerberoDiCode {
    RbacDenied,
    EntityRevoked,
    ConfigError,
    CapsuleKindMismatch,
    QuotaExceeded,
}

impl CerberoDiCode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RbacDenied => "CERBERO_RBAC_DENIED",
            Self::EntityRevoked => "CERBERO_ENTITY_REVOKED",
            Self::ConfigError => "CERBERO_CONFIG_ERROR",
            Self::CapsuleKindMismatch => "CERBERO_CAPSULE_KIND_MISMATCH",
            Self::QuotaExceeded => "PROVIDER_QUOTA_EXCEEDED",
        }
    }
}

/// Registra incidente de cruce taxonómico `skill` vs `tool` en el bus/DLQ de Cerbero (fail-soft).
pub fn record_capsule_kind_mismatch(
    repo: &Path,
    asset_id: &str,
    requested_kind: &str,
    catalog_kind: &str,
) {
    let reason = format!(
        "CapsuleKindMismatch: '{asset_id}' está catalogado como '{catalog_kind}' pero se invocó como '{requested_kind}'"
    );
    eprintln!("[cerbero-rbac] {reason}");
    let ev = json!({
        "event_id": Uuid::new_v4().to_string(),
        "event_type": "Cerbero_Capsule_Kind_Mismatch",
        "occurred_at": Utc::now().to_rfc3339(),
        "payload": {
            "code": CerberoDiCode::CapsuleKindMismatch.as_str(),
            "asset_id": asset_id,
            "requested_kind": requested_kind,
            "catalog_kind": catalog_kind,
            "reason": reason,
        },
        "emitter": "cerbero_di_rbac",
    });
    let _ = ports::ports().publish_dead_letter(repo, &ev, &reason);
}

#[derive(Debug, Clone)]
pub struct CerberoDiError {
    pub code: CerberoDiCode,
    pub message: String,
}

fn env_skip() -> bool {
    std::env::var(SKIP_ENV)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

fn provider_fs_path(repo: &Path, provider: &str) -> Option<PathBuf> {
    let (kind, name) = provider.split_once(':')?;
    let rel = match kind {
        "skill" => format!("SddIA/skills/{name}.md"),
        "action" => format!("SddIA/actions/{name}.md"),
        "tool" => format!("SddIA/tools/{name}.md"),
        _ => return None,
    };
    let p = repo.join(rel);
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

fn yaml_contexts(fm: &HashMap<String, YamlValue>) -> Vec<String> {
    let Some(ctx) = fm.get("context") else {
        return vec![];
    };
    match ctx {
        YamlValue::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                vec![]
            } else {
                vec![t.to_string()]
            }
        }
        YamlValue::Sequence(seq) => seq
            .iter()
            .filter_map(|v| {
                v.as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .collect(),
        _ => vec![],
    }
}

fn revoked_path(repo: &Path) -> Result<PathBuf, String> {
    let cfg = load_radamanto_config(repo)?;
    let rel = cfg
        .get("revoked_entities")
        .and_then(|v| v.as_str())
        .unwrap_or(".SddIA/cerbero/revoked_entities.json");
    Ok(repo.join(rel.trim_start_matches("./")))
}

fn is_entity_revoked(repo: &Path, entity_id: &str) -> Result<bool, String> {
    let path = revoked_path(repo)?;
    if !path.is_file() {
        return Ok(false);
    }
    let data: Value =
        serde_json::from_str(&fs::read_to_string(&path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    for key in ["revoked", "permanent"] {
        if data
            .get(key)
            .and_then(|v| v.as_object())
            .map(|m| m.contains_key(entity_id))
            .unwrap_or(false)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Políticas del solicitante: `target_executor_rbac.allowed_policies` o `context[]` del proceso.
pub fn resolve_requester_policies(process_def: &ProcessDef, process_inputs: &Value) -> Vec<String> {
    if let Some(arr) = process_inputs
        .get("target_executor_rbac")
        .and_then(|v| v.get("allowed_policies"))
        .and_then(|v| v.as_array())
    {
        let policies: Vec<String> = arr
            .iter()
            .filter_map(|v| {
                v.as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .collect();
        if !policies.is_empty() {
            return policies;
        }
    }
    if let Some(YamlValue::Sequence(seq)) = process_def.get("context") {
        return seq
            .iter()
            .filter_map(|v| {
                v.as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .collect();
    }
    if let Some(YamlValue::String(s)) = process_def.get("context") {
        return s
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect();
    }
    vec![]
}

fn is_tool_op_grant_token(p: &str) -> bool {
    let t = p.trim();
    t.starts_with("tool:") && t.contains('#')
}

fn persist_policies_for_context(requester_policies: &[String]) -> Vec<String> {
    requester_policies
        .iter()
        .filter(|p| !is_tool_op_grant_token(p))
        .cloned()
        .collect()
}

fn provider_allowed_for_requester(
    provider: &str,
    provider_contexts: &[String],
    requester_policies: &[String],
) -> bool {
    if provider == "action:crypto-broker" {
        return requester_policies.iter().any(|p| p == "cryptography-broker");
    }
    if provider_contexts.is_empty() {
        return false;
    }
    let allowed: HashSet<_> = persist_policies_for_context(requester_policies)
        .into_iter()
        .collect();
    provider_contexts.iter().any(|c| allowed.contains(c))
}

fn normalize_tool_op_token(prefix: &str, raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    if let Some(rest) = t.strip_prefix(prefix) {
        let op = rest.trim();
        if op.is_empty() {
            None
        } else {
            Some(op.to_string())
        }
    } else if t.contains(':') || t.contains('#') {
        None
    } else {
        Some(t.to_string())
    }
}

fn normalize_granular_op_token(entry: &GranularToolRbac, raw: &str) -> Option<String> {
    normalize_tool_op_token(entry.op_prefix, raw)
}

fn collect_ops_from_array(
    out: &mut HashSet<String>,
    entry: &GranularToolRbac,
    arr: &[Value],
) {
    for item in arr {
        if let Some(s) = item.as_str() {
            if let Some(op) = normalize_granular_op_token(entry, s) {
                out.insert(op);
            } else if entry.slug == "sddia-audit-kit" && !s.contains('#') && !s.trim().is_empty() {
                out.insert(s.trim().to_string());
            }
        }
    }
}

/// Recolecta grants de operación de `sw-cycle-persist` (lista, mapa o token `#op`).
fn collect_granular_tool_op_grants(
    entry: &GranularToolRbac,
    process_inputs: &Value,
    requester_policies: &[String],
) -> HashSet<String> {
    let mut out = HashSet::new();
    if let Some(allowed_ops) = process_inputs
        .get("target_executor_rbac")
        .and_then(|v| v.get("allowed_ops"))
    {
        if let Some(arr) = allowed_ops.as_array() {
            collect_ops_from_array(&mut out, entry, arr);
        } else if let Some(map) = allowed_ops.as_object() {
            if let Some(arr) = map
                .get(entry.allowed_ops_map_key)
                .and_then(|v| v.as_array())
            {
                collect_ops_from_array(&mut out, entry, arr);
            }
        }
    }
    if let Some(arr) = process_inputs
        .get("target_executor_rbac")
        .and_then(|v| v.get("allowed_policies"))
        .and_then(|v| v.as_array())
    {
        for item in arr {
            if let Some(s) = item.as_str() {
                if s.trim().starts_with(entry.op_prefix) {
                    if let Some(op) = normalize_granular_op_token(entry, s) {
                        out.insert(op);
                    }
                }
            }
        }
    }
    for policy in requester_policies {
        if policy.trim().starts_with(entry.op_prefix) {
            if let Some(op) = normalize_granular_op_token(entry, policy) {
                out.insert(op);
            }
        }
    }
    out
}

pub fn collect_persist_op_grants(
    process_inputs: &Value,
    requester_policies: &[String],
) -> HashSet<String> {
    collect_granular_tool_op_grants(
        granular_tool_entry("sw-cycle-persist").expect("table"),
        process_inputs,
        requester_policies,
    )
}

/// Grants de operación para `tool:sddia-audit-kit` (tokens `#op` y mapa allowed_ops).
pub fn collect_audit_kit_op_grants(
    process_inputs: &Value,
    requester_policies: &[String],
) -> HashSet<String> {
    collect_granular_tool_op_grants(
        granular_tool_entry("sddia-audit-kit").expect("table"),
        process_inputs,
        requester_policies,
    )
}

fn tool_op_deny(provider: &str, op: &str, cause: &str) -> CerberoDiError {
    CerberoDiError {
        code: CerberoDiCode::RbacDenied,
        message: format!("RBAC deny: provider '{provider}' op='{op}' cause={cause}"),
    }
}

fn persist_deny(op: &str, cause: &str) -> CerberoDiError {
    tool_op_deny(PERSIST_PROVIDER, op, cause)
}

fn audit_kit_deny(op: &str, cause: &str) -> CerberoDiError {
    tool_op_deny(AUDIT_KIT_PROVIDER, op, cause)
}

fn has_qa_permission(requester_policies: &[String]) -> bool {
    requester_policies.iter().any(|p| p == QA_CONTEXT)
}

fn has_ordinary_persist_permission(requester_policies: &[String]) -> bool {
    requester_policies.iter().any(|p| p == ORDINARY_CONTEXT)
}

/// Autoriza una operación de `sw-cycle-persist`. Deny → `CerberoDiCode::RbacDenied`.
pub fn authorize_persist_operation(
    requester_policies: &[String],
    op_grants: &HashSet<String>,
    op: &str,
) -> Result<(), CerberoDiError> {
    let op = op.trim();
    if op.is_empty() {
        return Err(persist_deny(op, "unknown-op"));
    }
    if op == "reseal_validacion" {
        return Err(persist_deny(op, "reseal-forbidden"));
    }
    if ORDINARY_OPS.contains(&op) {
        if has_ordinary_persist_permission(requester_policies) {
            return Ok(());
        }
        return Err(persist_deny(op, "ordinary-missing"));
    }
    if op == "seal" {
        if !has_ordinary_persist_permission(requester_policies) {
            return Err(persist_deny(op, "ordinary-missing"));
        }
        if op_grants.contains("seal") {
            return Ok(());
        }
        return Err(persist_deny(op, "seal-grant-missing"));
    }
    Err(persist_deny(op, "unknown-op"))
}

/// Autoriza `tool:sddia-audit-kit` por operación (R2). Fail-closed.
pub fn authorize_audit_kit_operation(
    requester_policies: &[String],
    op_grants: &HashSet<String>,
    op: &str,
) -> Result<(), CerberoDiError> {
    let op = op.trim();
    if op.is_empty() {
        return Err(audit_kit_deny(op, "unknown-op"));
    }
    if !has_qa_permission(requester_policies) {
        return Err(audit_kit_deny(op, "qa-context-missing"));
    }
    match op {
        "snapshot" => Ok(()),
        "persist" => {
            if op_grants.contains("persist")
                || requester_policies
                    .iter()
                    .any(|p| p.trim() == "tool:sddia-audit-kit#persist")
            {
                Ok(())
            } else {
                Err(audit_kit_deny(op, "persist-grant-missing"))
            }
        }
        "seal" | _ => Err(audit_kit_deny(op, "unknown-op")),
    }
}

fn resolve_policies_for_tool_invoke(
    repo: &Path,
    payload: &Value,
    process_name: Option<&str>,
    op: &str,
    provider: &str,
) -> Result<Vec<String>, CerberoDiError> {
    let process_inputs = persist_inputs_from_payload(payload);
    let policies = if let Some(name) = process_name.filter(|s| !s.trim().is_empty()) {
        match ports::ports().load_process_def(repo, name) {
            Ok((_, def, _)) => resolve_requester_policies(&def, &process_inputs),
            Err(e) => {
                if process_inputs.get("target_executor_rbac").is_some() {
                    resolve_requester_policies(&ProcessDef::new(), &process_inputs)
                } else {
                    return Err(tool_op_deny(
                        provider,
                        op,
                        &format!("ordinary-missing ({e})"),
                    ));
                }
            }
        }
    } else if process_inputs.get("target_executor_rbac").is_some() {
        resolve_requester_policies(&ProcessDef::new(), &process_inputs)
    } else {
        return Err(tool_op_deny(provider, op, "ordinary-missing"));
    };
    if policies.is_empty() {
        return Err(tool_op_deny(provider, op, "ordinary-missing"));
    }
    Ok(policies)
}

fn authorize_granular_op(
    entry: &GranularToolRbac,
    requester_policies: &[String],
    op_grants: &HashSet<String>,
    op: &str,
) -> Result<(), CerberoDiError> {
    match entry.slug {
        "sw-cycle-persist" => authorize_persist_operation(requester_policies, op_grants, op),
        "sddia-audit-kit" => authorize_audit_kit_operation(requester_policies, op_grants, op),
        _ => Ok(()),
    }
}

/// Gate invoke-time unificado para tools con RBAC granular (tabla `tool:<slug>`).
pub fn authorize_granular_tool_invoke(
    repo: &Path,
    tool_name: &str,
    payload: &Value,
    process_name: Option<&str>,
) -> Result<(), CerberoDiError> {
    let Some(entry) = granular_tool_entry(tool_name) else {
        return Ok(());
    };
    let op = extract_persist_op(payload);
    let policies =
        resolve_policies_for_tool_invoke(repo, payload, process_name, &op, entry.provider)?;
    let process_inputs = persist_inputs_from_payload(payload);
    let grants = collect_granular_tool_op_grants(entry, &process_inputs, &policies);
    authorize_granular_op(entry, &policies, &grants, &op)
}

/// Fail-closed explícito ante señal de cuota del proveedor (Cerbero / runtime).
pub fn deny_on_provider_quota_exceeded(signal: &str) -> Result<(), CerberoDiError> {
    let t = signal.trim();
    if t.eq_ignore_ascii_case("quota_exceeded")
        || t.eq_ignore_ascii_case("rate_limited")
        || t == "PROVIDER_QUOTA_EXCEEDED"
    {
        return Err(CerberoDiError {
            code: CerberoDiCode::QuotaExceeded,
            message: "provider quota exceeded (fail-closed)".into(),
        });
    }
    Ok(())
}

pub fn extract_persist_op(payload: &Value) -> String {
    payload
        .get("request")
        .and_then(|r| r.get("op"))
        .and_then(|v| v.as_str())
        .or_else(|| payload.get("op").and_then(|v| v.as_str()))
        .unwrap_or("")
        .trim()
        .to_string()
}

fn persist_inputs_from_payload(payload: &Value) -> Value {
    payload
        .get("process_inputs")
        .cloned()
        .unwrap_or_else(|| payload.clone())
}

/// Gate invoke-time: extrae `op` y aplica RBAC granular. Fail-closed.
pub fn authorize_persist_invoke(
    repo: &Path,
    payload: &Value,
    process_name: Option<&str>,
) -> Result<(), CerberoDiError> {
    authorize_granular_tool_invoke(repo, "sw-cycle-persist", payload, process_name)
}

pub fn persist_requested_op(phase: &Value) -> Option<String> {
    phase
        .get("requested_op")
        .or_else(|| phase.get("persist_op"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub fn write_cerbero_di_dead_letter(
    repo: &Path,
    err: &CerberoDiError,
    phase_name: &str,
    process_name: &str,
) {
    let id = Uuid::new_v4();
    let payload = json!({
        "event_id": id.to_string(),
        "event_type": "Cerbero_Di_Rbac_Failed",
        "state": "dead-letter",
        "code": err.code.as_str(),
        "message": err.message,
        "process_name": process_name,
        "phase_name": phase_name,
        "emitted_at": Utc::now().to_rfc3339(),
        "emitter": "cerbero_di_rbac",
    });
    let _ = ports::ports().publish_dead_letter(repo, &payload, err.message.as_str());
}

/// Contextos `context` del genoma de una cápsula (`skill:name` / `tool:name`).
pub fn read_capsule_context_policies(repo: &Path, kind_label: &str, name: &str) -> Vec<String> {
    let entity_id = format!("{kind_label}:{name}");
    provider_fs_path(repo, &entity_id)
        .and_then(|p| parse_frontmatter(&p).ok())
        .map(|fm| yaml_contexts(&fm))
        .unwrap_or_default()
}

/// Cerbero de contexto de cápsula (AUT-354): independiente del payload DI.
pub fn validate_capsule_context_rbac(
    repo: &Path,
    kind_label: &str,
    name: &str,
    requester_policies: &[String],
) -> Result<(), CerberoDiError> {
    if env_skip() {
        return Ok(());
    }
    let entity_id = format!("{kind_label}:{name}");
    if is_entity_revoked(repo, &entity_id).map_err(|e| CerberoDiError {
        code: CerberoDiCode::ConfigError,
        message: e,
    })? {
        return Err(CerberoDiError {
            code: CerberoDiCode::EntityRevoked,
            message: format!("entidad '{entity_id}' revocada en revoked_entities"),
        });
    }
    let path = provider_fs_path(repo, &entity_id).ok_or_else(|| CerberoDiError {
        code: CerberoDiCode::ConfigError,
        message: format!("genoma no resoluble: {entity_id}"),
    })?;
    let fm = parse_frontmatter(&path).map_err(|e| CerberoDiError {
        code: CerberoDiCode::ConfigError,
        message: e,
    })?;
    let contexts = yaml_contexts(&fm);
    if !provider_allowed_for_requester(&entity_id, &contexts, requester_policies) {
        return Err(CerberoDiError {
            code: CerberoDiCode::RbacDenied,
            message: format!(
                "RBAC deny: capsule '{entity_id}' context={contexts:?} ∉ requester={requester_policies:?}"
            ),
        });
    }
    Ok(())
}

/// Valida RBAC Cerbero sobre proveedores resueltos. `Ok(())` si skip, sin bindings, o allow.
pub fn validate_di_rbac(
    repo: &Path,
    process_name: &str,
    phase_name: &str,
    requester_policies: &[String],
    bindings: &[ResolvedBinding],
) -> Result<(), CerberoDiError> {
    if env_skip() || bindings.is_empty() {
        return Ok(());
    }
    if requester_policies.is_empty() {
        return Err(CerberoDiError {
            code: CerberoDiCode::ConfigError,
            message: format!(
                "políticas solicitante vacías (process={process_name}, phase={phase_name})"
            ),
        });
    }

    for binding in bindings {
        let provider = &binding.provider;
        if is_entity_revoked(repo, provider).map_err(|e| CerberoDiError {
            code: CerberoDiCode::ConfigError,
            message: e,
        })? {
            return Err(CerberoDiError {
                code: CerberoDiCode::EntityRevoked,
                message: format!("proveedor '{provider}' revocado en revoked_entities"),
            });
        }

        let path = provider_fs_path(repo, provider).ok_or_else(|| CerberoDiError {
            code: CerberoDiCode::ConfigError,
            message: format!("proveedor no resoluble: {provider}"),
        })?;
        let fm = parse_frontmatter(&path).map_err(|e| CerberoDiError {
            code: CerberoDiCode::ConfigError,
            message: e,
        })?;
        let contexts = yaml_contexts(&fm);
        if !provider_allowed_for_requester(provider, &contexts, requester_policies) {
            return Err(CerberoDiError {
                code: CerberoDiCode::RbacDenied,
                message: format!(
                    "RBAC deny: provider '{provider}' context={contexts:?} ∉ requester={requester_policies:?}"
                ),
            });
        }
        if provider == PERSIST_PROVIDER
            && !has_ordinary_persist_permission(&persist_policies_for_context(requester_policies))
        {
            return Err(CerberoDiError {
                code: CerberoDiCode::RbacDenied,
                message: format!(
                    "RBAC deny: provider '{provider}' exige {ORDINARY_CONTEXT}; bind no concede seal"
                ),
            });
        }
    }
    Ok(())
}

/// Workspace de un despacho cognitivo. Cerbero niega la ruta si el agente está revocado.
pub fn authorize_dispatch_workspace(
    repo: &Path,
    agent: &str,
    event_id: &str,
) -> Result<PathBuf, String> {
    let agent = agent.trim();
    let event_id = event_id.trim();
    if agent.is_empty() || event_id.is_empty() {
        return Err("workspace cognitivo sin agente o evento".into());
    }
    for id in [format!("agent:{agent}"), agent.to_string()] {
        if is_entity_revoked(repo, &id)? {
            return Err(format!("cerbero revocó {id}"));
        }
    }
    let path = repo
        .join(".SddIA/workspaces/eda-dispatch")
        .join(event_id)
        .join(agent);
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;

    fn write_md(dir: &Path, rel: &str, body: &str) {
        let p = dir.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut f = fs::File::create(p).unwrap();
        f.write_all(body.as_bytes()).unwrap();
    }

    fn fixture_repo() -> tempfile::TempDir {
        let td = tempfile::tempdir().unwrap();
        let root = td.path();
        write_md(
            root,
            "SddIA/core/cumulo.paths.json",
            r#"{
  "event_bus": "./.events",
  "eda_bus": { "dead_letter": "dead-letter" },
  "directories": { "process": "SddIA/process" }
}"#,
        );
        write_md(
            root,
            "SddIA/skills/filesystem-manager.md",
            r#"---
name: filesystem-manager
context: filesystem-ops
provides:
  - id: "doc:closure"
    contract: "doc.closure"
    version: "1.0.0"
---
"#,
        );
        write_md(
            root,
            "SddIA/tools/sw-cycle-persist.md",
            r#"---
name: sw-cycle-persist
context: filesystem-ops
---
"#,
        );
        write_md(
            root,
            "SddIA/actions/crypto-broker.md",
            r#"---
name: crypto-broker
context: quality-assurance
---
"#,
        );
        td
    }

    fn persist_binding() -> super::super::capability_di_resolver::ResolvedBinding {
        super::super::capability_di_resolver::ResolvedBinding {
            capability_id: "persist:cycle".into(),
            contract: "fs.persist".into(),
            provider: "tool:sw-cycle-persist".into(),
            provider_md_rel: "directories.tools/sw-cycle-persist.md".into(),
            contract_schema_rel: "x".into(),
            version: "1.0.0".into(),
        }
    }

    #[test]
    fn ac_r5_gate_pass_cerbero_deny() {
        let td = fixture_repo();
        let bindings = vec![super::super::capability_di_resolver::ResolvedBinding {
            capability_id: "doc:closure".into(),
            contract: "doc.closure".into(),
            provider: "skill:filesystem-manager".into(),
            provider_md_rel: "directories.skills/filesystem-manager.md".into(),
            contract_schema_rel: "SddIA/library/norms/capability-contracts/doc.closure.schema.json"
                .into(),
            version: "1.0.0".into(),
        }];
        let policies = vec!["knowledge-management".into()];
        let err = validate_di_rbac(td.path(), "feature", "lab", &policies, &bindings).unwrap_err();
        assert_eq!(err.code, CerberoDiCode::RbacDenied);
        assert_eq!(err.code.as_str(), "CERBERO_RBAC_DENIED");
    }

    #[test]
    fn ac_r5_allow_when_context_matches() {
        let td = fixture_repo();
        let bindings = vec![super::super::capability_di_resolver::ResolvedBinding {
            capability_id: "doc:closure".into(),
            contract: "doc.closure".into(),
            provider: "skill:filesystem-manager".into(),
            provider_md_rel: "directories.skills/filesystem-manager.md".into(),
            contract_schema_rel: "x".into(),
            version: "1.0.0".into(),
        }];
        validate_di_rbac(
            td.path(),
            "feature",
            "lab",
            &["filesystem-ops".into()],
            &bindings,
        )
        .expect("allow");
    }

    #[test]
    fn resolve_policies_from_inputs() {
        let mut def = ProcessDef::new();
        def.insert(
            "context".into(),
            YamlValue::Sequence(vec![YamlValue::String("ecosystem-evolution".into())]),
        );
        let inputs = json!({
            "target_executor_rbac": {
                "allowed_policies": ["knowledge-management"]
            }
        });
        let p = resolve_requester_policies(&def, &inputs);
        assert_eq!(p, vec!["knowledge-management"]);
    }

    fn ordinary_policies() -> Vec<String> {
        vec!["filesystem-ops".into()]
    }

    #[test]
    fn ac_aut328_allow_ordinary_read() {
        let grants = collect_persist_op_grants(&json!({}), &ordinary_policies());
        authorize_persist_operation(&ordinary_policies(), &grants, "read").expect("read");
    }

    #[test]
    fn ac_aut328_allow_ordinary_write() {
        let grants = collect_persist_op_grants(&json!({}), &ordinary_policies());
        authorize_persist_operation(&ordinary_policies(), &grants, "write").expect("write");
    }

    #[test]
    fn ac_aut328_allow_ordinary_patch_state() {
        let grants = collect_persist_op_grants(&json!({}), &ordinary_policies());
        authorize_persist_operation(&ordinary_policies(), &grants, "patch_state")
            .expect("patch_state");
    }

    #[test]
    fn ac_aut328_allow_ordinary_validate() {
        let grants = collect_persist_op_grants(&json!({}), &ordinary_policies());
        authorize_persist_operation(&ordinary_policies(), &grants, "validate").expect("validate");
    }

    #[test]
    fn ac_aut328_allow_ordinary_v1_reads() {
        let grants = collect_persist_op_grants(&json!({}), &ordinary_policies());
        for op in [
            "resolve_persist_ref",
            "read_validacion",
            "check_open_acs",
            "verify_diff_seal",
        ] {
            authorize_persist_operation(&ordinary_policies(), &grants, op).expect(op);
        }
    }

    #[test]
    fn ac_aut328_deny_seal_without_grant() {
        let grants = collect_persist_op_grants(&json!({}), &ordinary_policies());
        let err =
            authorize_persist_operation(&ordinary_policies(), &grants, "seal").unwrap_err();
        assert_eq!(err.code, CerberoDiCode::RbacDenied);
        assert_eq!(err.code.as_str(), "CERBERO_RBAC_DENIED");
        assert!(err.message.contains("seal-grant-missing"));
        assert!(err.message.contains("tool:sw-cycle-persist"));
    }

    #[test]
    fn ac_aut328_allow_seal_with_hash_token() {
        let policies = vec![
            "filesystem-ops".into(),
            "tool:sw-cycle-persist#seal".into(),
        ];
        let grants = collect_persist_op_grants(&json!({}), &policies);
        authorize_persist_operation(&policies, &grants, "seal").expect("seal hash token");
    }

    #[test]
    fn ac_aut328_allow_seal_with_allowed_ops() {
        let inputs = json!({
            "target_executor_rbac": {
                "allowed_policies": ["filesystem-ops"],
                "allowed_ops": ["seal"]
            }
        });
        let policies = ordinary_policies();
        let grants = collect_persist_op_grants(&inputs, &policies);
        authorize_persist_operation(&policies, &grants, "seal").expect("seal allowed_ops");

        let inputs_map = json!({
            "target_executor_rbac": {
                "allowed_ops": { "sw-cycle-persist": ["seal"] }
            }
        });
        let grants_map = collect_persist_op_grants(&inputs_map, &policies);
        authorize_persist_operation(&policies, &grants_map, "seal").expect("seal map");
    }

    #[test]
    fn ac_aut328_deny_reseal_and_unknown() {
        let grants = HashSet::new();
        let reseal =
            authorize_persist_operation(&ordinary_policies(), &grants, "reseal_validacion")
                .unwrap_err();
        assert_eq!(reseal.code, CerberoDiCode::RbacDenied);
        assert!(reseal.message.contains("reseal-forbidden"));
        let unknown =
            authorize_persist_operation(&ordinary_policies(), &grants, "not-an-op").unwrap_err();
        assert!(unknown.message.contains("unknown-op"));
        let empty = authorize_persist_operation(&ordinary_policies(), &grants, "").unwrap_err();
        assert!(empty.message.contains("unknown-op"));
    }

    #[test]
    fn ac_aut328_deny_is_rbac_denied() {
        let td = fixture_repo();
        let err = authorize_persist_operation(&ordinary_policies(), &HashSet::new(), "seal")
            .unwrap_err();
        assert_eq!(err.code.as_str(), "CERBERO_RBAC_DENIED");
        write_cerbero_di_dead_letter(td.path(), &err, "invoke", "feature");
    }

    #[test]
    fn ac_aut328_bind_allows_persist_provider_without_granting_seal() {
        let td = fixture_repo();
        validate_di_rbac(
            td.path(),
            "feature",
            "lab",
            &ordinary_policies(),
            &[persist_binding()],
        )
        .expect("bind ordinario");
        let err = authorize_persist_operation(&ordinary_policies(), &HashSet::new(), "seal")
            .unwrap_err();
        assert_eq!(err.code, CerberoDiCode::RbacDenied);
    }

    #[test]
    fn ac_aut328_crypto_broker_and_context_allow_intact() {
        let td = fixture_repo();
        let crypto = super::super::capability_di_resolver::ResolvedBinding {
            capability_id: "crypto:broker".into(),
            contract: "crypto.broker".into(),
            provider: "action:crypto-broker".into(),
            provider_md_rel: "directories.actions/crypto-broker.md".into(),
            contract_schema_rel: "x".into(),
            version: "1.0.0".into(),
        };
        validate_di_rbac(
            td.path(),
            "feature",
            "lab",
            &["cryptography-broker".into()],
            &[crypto.clone()],
        )
        .expect("crypto-broker");
        let denied = validate_di_rbac(
            td.path(),
            "feature",
            "lab",
            &["filesystem-ops".into()],
            &[crypto],
        )
        .unwrap_err();
        assert_eq!(denied.code, CerberoDiCode::RbacDenied);
        validate_di_rbac(
            td.path(),
            "feature",
            "lab",
            &["filesystem-ops".into()],
            &[super::super::capability_di_resolver::ResolvedBinding {
                capability_id: "doc:closure".into(),
                contract: "doc.closure".into(),
                provider: "skill:filesystem-manager".into(),
                provider_md_rel: "x".into(),
                contract_schema_rel: "x".into(),
                version: "1.0.0".into(),
            }],
        )
        .expect("filesystem-manager");
    }

    #[test]
    fn ac_aut328_invoke_fail_closed_without_process() {
        let td = fixture_repo();
        let err = authorize_persist_invoke(
            td.path(),
            &json!({"request": {"op": "seal"}}),
            None,
        )
        .unwrap_err();
        assert_eq!(err.code, CerberoDiCode::RbacDenied);
    }

    #[test]
    fn ac_aut328_collect_ignores_foreign_tool_token() {
        let policies = vec![
            "filesystem-ops".into(),
            "tool:other#seal".into(),
            "tool:sw-cycle-persist#".into(),
        ];
        let grants = collect_persist_op_grants(&json!({}), &policies);
        assert!(!grants.contains("seal"));
    }

    fn qa_policies() -> Vec<String> {
        vec!["quality-assurance".into()]
    }

    #[test]
    fn ac_aut357_audit_kit_snapshot_allow() {
        let grants = collect_audit_kit_op_grants(&json!({}), &qa_policies());
        authorize_audit_kit_operation(&qa_policies(), &grants, "snapshot").expect("snapshot");
    }

    #[test]
    fn ac_aut357_audit_kit_persist_requires_grant() {
        let grants = collect_audit_kit_op_grants(&json!({}), &qa_policies());
        let err =
            authorize_audit_kit_operation(&qa_policies(), &grants, "persist").unwrap_err();
        assert_eq!(err.code, CerberoDiCode::RbacDenied);
    }

    #[test]
    fn ac_aut357_audit_kit_persist_with_grant() {
        let policies = vec![
            "quality-assurance".into(),
            "tool:sddia-audit-kit#persist".into(),
        ];
        let grants = collect_audit_kit_op_grants(&json!({}), &policies);
        authorize_audit_kit_operation(&policies, &grants, "persist").expect("persist");
    }

    #[test]
    fn ac_aut357_quota_exceeded_fail_closed() {
        let err = deny_on_provider_quota_exceeded("quota_exceeded").unwrap_err();
        assert_eq!(err.code, CerberoDiCode::QuotaExceeded);
    }

    #[test]
    fn ac_aut357_audit_kit_empty_op_denied() {
        let err = authorize_audit_kit_operation(&qa_policies(), &HashSet::new(), "").unwrap_err();
        assert_eq!(err.code, CerberoDiCode::RbacDenied);
    }

    #[test]
    fn ac_aut357_audit_kit_seal_op_denied() {
        let err =
            authorize_audit_kit_operation(&qa_policies(), &HashSet::new(), "seal").unwrap_err();
        assert_eq!(err.code, CerberoDiCode::RbacDenied);
    }

    #[test]
    fn ac_aut357_r3_allowed_ops_without_policies_uses_process_context() {
        let def: ProcessDef = serde_yaml::from_str(
            "context:\n  - quality-assurance\n  - tool:sddia-audit-kit#persist\n",
        )
        .unwrap();
        let inputs = json!({
            "target_executor_rbac": {
                "allowed_ops": { "sddia-audit-kit": ["persist"] }
            }
        });
        let policies = resolve_requester_policies(&def, &inputs);
        assert!(policies.iter().any(|p| p == "quality-assurance"));
        let grants = collect_audit_kit_op_grants(&inputs, &policies);
        authorize_audit_kit_operation(&policies, &grants, "snapshot").expect("snapshot");
    }

    #[test]
    fn ac_aut357_r3_persist_grant_from_allowed_ops_map() {
        let def: ProcessDef = serde_yaml::from_str("context:\n  - quality-assurance\n").unwrap();
        let inputs = json!({
            "target_executor_rbac": {
                "allowed_ops": { "sddia-audit-kit": ["persist"] }
            }
        });
        let policies = resolve_requester_policies(&def, &inputs);
        let grants = collect_audit_kit_op_grants(&inputs, &policies);
        authorize_audit_kit_operation(&policies, &grants, "persist").expect("persist");
    }

    #[test]
    fn ac_aut357_r3_granular_invoke_accepts_table_entry() {
        assert!(granular_tool_entry("sddia-audit-kit").is_some());
        assert!(granular_tool_entry("sw-cycle-persist").is_some());
    }
}
