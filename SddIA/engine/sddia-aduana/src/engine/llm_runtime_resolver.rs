//! Resolver puro de configuración LLM multi-proveedor (AUT-378).

use serde_json::Value;

pub const CODE_SCHEMA_UNSUPPORTED: &str = "LLM_RUNTIME_SCHEMA_UNSUPPORTED";
pub const CODE_PROVIDER_UNCONFIGURED: &str = "LLM_RUNTIME_PROVIDER_UNCONFIGURED";
pub const CODE_EFFORT_INVALID: &str = "LLM_RUNTIME_EFFORT_INVALID";
pub const CODE_QUOTA_FALLBACK_INVALID: &str = "LLM_RUNTIME_QUOTA_FALLBACK_INVALID";
pub const CODE_PROFILE_KEY_INVALID: &str = "LLM_RUNTIME_PROFILE_KEY_INVALID";

const DEEP_AUDIT_PROCESSES: &[&str] = &["wave-zero-probe", "system-deep-audit"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LlmSchemaKind {
    V1,
    V2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffortLevel {
    Low,
    Medium,
    High,
}

impl EffortLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    fn parse(raw: &str) -> Result<Self, LlmResolveError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            _ => Err(LlmResolveError {
                code: CODE_EFFORT_INVALID.into(),
                message: format!("effort inválido: {raw}"),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuotaPolicy {
    FailClosed,
    Fallback {
        provider: String,
        model: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct LlmResolveQuery<'a> {
    pub process_name: &'a str,
    pub agent_ids: &'a [String],
    pub thinking_profile: &'a str,
    pub active_provider_env: Option<&'a str>,
}

#[derive(Debug, Clone)]
pub struct LlmRuntimeResolution {
    pub schema: LlmSchemaKind,
    pub provider_id: String,
    pub model: Option<String>,
    pub effort: Option<EffortLevel>,
    pub model_slot: String,
    pub quota: QuotaPolicy,
    pub matched_level: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmResolveError {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
struct MatrixEntry {
    provider: Option<String>,
    model: Option<String>,
    effort: Option<String>,
    model_slot: Option<String>,
}

fn parse_entry(v: &Value) -> MatrixEntry {
    match v {
        Value::String(s) => MatrixEntry {
            provider: non_empty(s),
            ..Default::default()
        },
        Value::Object(obj) => MatrixEntry {
            provider: obj
                .get("provider")
                .and_then(|x| x.as_str())
                .and_then(non_empty),
            model: obj
                .get("model")
                .and_then(|x| x.as_str())
                .and_then(non_empty),
            effort: obj
                .get("effort")
                .and_then(|x| x.as_str())
                .map(str::to_string),
            model_slot: obj
                .get("model_slot")
                .and_then(|x| x.as_str())
                .and_then(non_empty),
        },
        _ => MatrixEntry::default(),
    }
}

fn non_empty(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

fn schema_kind(cfg: &Value) -> Result<LlmSchemaKind, LlmResolveError> {
    let raw = cfg
        .get("schema_version")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if raw.is_empty() {
        return Ok(LlmSchemaKind::V1);
    }
    match raw {
        "1.0.0" => Ok(LlmSchemaKind::V1),
        "2.0.0" => Ok(LlmSchemaKind::V2),
        other => Err(LlmResolveError {
            code: CODE_SCHEMA_UNSUPPORTED.into(),
            message: format!("schema_version no soportado: {other}"),
        }),
    }
}

fn validate_by_profile_keys(cfg: &Value) -> Result<(), LlmResolveError> {
    let Some(obj) = cfg.get("by_profile").and_then(|v| v.as_object()) else {
        return Ok(());
    };
    for key in obj.keys() {
        let k = key.as_str();
        if k != "execution" && k != "audit" && k != "reasoning" {
            return Err(LlmResolveError {
                code: CODE_PROFILE_KEY_INVALID.into(),
                message: format!("clave by_profile inválida: {k}"),
            });
        }
    }
    Ok(())
}

fn entry_declares_provider(e: &MatrixEntry) -> bool {
    e.provider.as_ref().is_some_and(|s| !s.is_empty())
}

fn pick_winning_entry(cfg: &Value, query: &LlmResolveQuery<'_>) -> Option<(MatrixEntry, &'static str)> {
    if let Some(ppa) = cfg.get("by_process_agent").and_then(|v| v.as_object()) {
        if let Some(agents_map) = ppa.get(query.process_name).and_then(|v| v.as_object()) {
            for aid in query.agent_ids {
                if let Some(v) = agents_map.get(aid) {
                    let e = parse_entry(v);
                    if entry_declares_provider(&e) {
                        return Some((e, "by_process_agent"));
                    }
                }
            }
        }
    }
    if let Some(v) = cfg.get("by_process").and_then(|o| o.get(query.process_name)) {
        let e = parse_entry(v);
        if entry_declares_provider(&e) {
            return Some((e, "by_process"));
        }
    }
    if let Some(ba) = cfg.get("by_agent").and_then(|v| v.as_object()) {
        for aid in query.agent_ids {
            if let Some(v) = ba.get(aid) {
                let e = parse_entry(v);
                if entry_declares_provider(&e) {
                    return Some((e, "by_agent"));
                }
            }
        }
    }
    if matches!(query.thinking_profile, "execution" | "audit" | "reasoning") {
        if let Some(v) = cfg.get("by_profile").and_then(|o| o.get(query.thinking_profile)) {
            let e = parse_entry(v);
            if entry_declares_provider(&e) {
                return Some((e, "by_profile"));
            }
        }
    }
    None
}

fn resolve_provider_from_cfg(
    cfg: &Value,
    env: Option<&str>,
) -> Result<String, LlmResolveError> {
    if let Some(p) = cfg
        .get("active_provider")
        .and_then(|v| v.as_str())
        .and_then(non_empty)
    {
        return Ok(p);
    }
    if let Some(p) = env.and_then(non_empty) {
        return Ok(p);
    }
    Err(LlmResolveError {
        code: CODE_PROVIDER_UNCONFIGURED.into(),
        message: "sin proveedor LLM configurado".into(),
    })
}

fn compute_model_slot(
    cfg: &Value,
    process_name: &str,
    thinking_profile: &str,
    entry: &MatrixEntry,
) -> String {
    if DEEP_AUDIT_PROCESSES.contains(&process_name) {
        return "deep_audit".into();
    }
    if entry.model_slot.as_deref() == Some("deep_audit") {
        return "deep_audit".into();
    }
    if DEEP_AUDIT_PROCESSES.contains(&process_name) {
        if cfg
            .get("by_role")
            .and_then(|r| r.get("deep_audit"))
            .and_then(|v| v.get("model_slot"))
            .and_then(|v| v.as_str())
            == Some("deep_audit")
        {
            return "deep_audit".into();
        }
    }
    thinking_profile.to_string()
}

fn model_from_provider(cfg: &Value, provider: &str, slot: &str) -> Option<String> {
    cfg.get("providers")
        .and_then(|p| p.get(provider))
        .and_then(|p| p.get("models"))
        .and_then(|m| m.get(slot))
        .and_then(|v| v.as_str())
        .and_then(non_empty)
}

fn parse_effort_raw(raw: &str) -> Result<EffortLevel, LlmResolveError> {
    EffortLevel::parse(raw)
}

fn effort_from_entry_and_provider(
    cfg: &Value,
    provider: &str,
    entry_effort: Option<&str>,
) -> Result<Option<EffortLevel>, LlmResolveError> {
  if let Some(raw) = entry_effort {
    return Ok(Some(parse_effort_raw(raw)?));
  }
    if let Some(raw) = cfg
        .get("providers")
        .and_then(|p| p.get(provider))
        .and_then(|p| p.get("effort"))
        .and_then(|v| v.as_str())
    {
        return Ok(Some(parse_effort_raw(raw)?));
    }
    Ok(None)
}

pub fn parse_quota_policy(
    cfg: &Value,
    origin_provider: Option<&str>,
) -> Result<QuotaPolicy, LlmResolveError> {
    let mode = cfg
        .get("on_quota_exceeded")
        .and_then(|v| v.as_str())
        .unwrap_or("fail_closed")
        .trim();
    if mode.is_empty() || mode == "fail_closed" {
        return Ok(QuotaPolicy::FailClosed);
    }
    if mode != "fallback" {
        return Ok(QuotaPolicy::FailClosed);
    }
    let fb = cfg
        .get("fallback_provider")
        .and_then(|v| v.as_str())
        .and_then(non_empty);
    let Some(fb_prov) = fb else {
        return Err(LlmResolveError {
            code: CODE_QUOTA_FALLBACK_INVALID.into(),
            message: "fallback_provider obligatorio con on_quota_exceeded=fallback".into(),
        });
    };
    if origin_provider.map(|o| o == fb_prov.as_str()).unwrap_or(false) {
        return Err(LlmResolveError {
            code: CODE_QUOTA_FALLBACK_INVALID.into(),
            message: "fallback_provider debe ser distinto del proveedor origen".into(),
        });
    }
    let model = cfg
        .get("fallback_model")
        .and_then(|v| v.as_str())
        .and_then(non_empty);
    Ok(QuotaPolicy::Fallback {
        provider: fb_prov,
        model,
    })
}

fn resolve_v1(
    cfg: &Value,
    query: &LlmResolveQuery<'_>,
) -> Result<LlmRuntimeResolution, LlmResolveError> {
    let provider = resolve_provider_from_cfg(cfg, query.active_provider_env)?;
    let slot = query.thinking_profile.to_string();
    let model = model_from_provider(cfg, &provider, &slot);
    let matched = if cfg
        .get("active_provider")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .is_some()
    {
        "v1_active_provider"
    } else {
        "active_provider"
    };
    Ok(LlmRuntimeResolution {
        schema: LlmSchemaKind::V1,
        provider_id: provider,
        model,
        effort: None,
        model_slot: slot,
        quota: QuotaPolicy::FailClosed,
        matched_level: matched,
    })
}

fn resolve_v2(
    cfg: &Value,
    query: &LlmResolveQuery<'_>,
) -> Result<LlmRuntimeResolution, LlmResolveError> {
    validate_by_profile_keys(cfg)?;

    let (entry, matched_level) = if let Some(win) = pick_winning_entry(cfg, query) {
        win
    } else {
        let provider = resolve_provider_from_cfg(cfg, query.active_provider_env)?;
        let slot = compute_model_slot(cfg, query.process_name, query.thinking_profile, &MatrixEntry::default());
        let model = model_from_provider(cfg, &provider, &slot);
        let effort = effort_from_entry_and_provider(cfg, &provider, None)?;
        let quota = parse_quota_policy(cfg, Some(&provider))?;
        return Ok(LlmRuntimeResolution {
            schema: LlmSchemaKind::V2,
            provider_id: provider,
            model,
            effort,
            model_slot: slot,
            quota,
            matched_level: "active_provider",
        });
    };

    let provider = match entry.provider.clone() {
        Some(p) if !p.is_empty() => p,
        _ => resolve_provider_from_cfg(cfg, query.active_provider_env)?,
    };
    let slot = compute_model_slot(cfg, query.process_name, query.thinking_profile, &entry);
    let model = entry
        .model
        .clone()
        .or_else(|| model_from_provider(cfg, &provider, &slot));
    let effort = effort_from_entry_and_provider(
        cfg,
        &provider,
        entry.effort.as_deref(),
    )?;
    let quota = parse_quota_policy(cfg, Some(&provider))?;

    Ok(LlmRuntimeResolution {
        schema: LlmSchemaKind::V2,
        provider_id: provider,
        model,
        effort,
        model_slot: slot,
        quota,
        matched_level,
    })
}

pub fn resolve_llm_runtime(
    cfg: &Value,
    query: &LlmResolveQuery<'_>,
) -> Result<LlmRuntimeResolution, LlmResolveError> {
    match schema_kind(cfg)? {
        LlmSchemaKind::V1 => resolve_v1(cfg, query),
        LlmSchemaKind::V2 => resolve_v2(cfg, query),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn base_v2() -> Value {
        json!({
            "schema_version": "2.0.0",
            "active_provider": "cursor",
            "providers": {
                "cursor": { "models": {
                    "reasoning": "r-c", "audit": "a-c", "execution": "e-c", "deep_audit": "d-c"
                }},
                "antigravity": { "models": {
                    "reasoning": "r-a", "audit": "a-a", "execution": "e-a", "deep_audit": "d-a"
                }}
            },
            "by_profile": {
                "execution": { "provider": "cursor" },
                "audit": { "provider": "cursor" },
                "reasoning": { "provider": "cursor" }
            }
        })
    }

    fn q<'a>(
        process: &'a str,
        agents: &'a [String],
        profile: &'a str,
    ) -> LlmResolveQuery<'a> {
        LlmResolveQuery {
            process_name: process,
            agent_ids: agents,
            thinking_profile: profile,
            active_provider_env: None,
        }
    }

    #[test]
    fn aut378_precedence_process_agent_wins() {
        let mut cfg = base_v2();
        cfg["by_process"] = json!({ "feature": { "provider": "cursor" } });
        cfg["by_process_agent"] = json!({ "feature": { "dedalo": { "provider": "antigravity" } } });
        let agents = vec!["dedalo".into()];
        let r = resolve_llm_runtime(&cfg, &q("feature", &agents, "reasoning")).unwrap();
        assert_eq!(r.provider_id, "antigravity");
        assert_eq!(r.matched_level, "by_process_agent");
    }

    #[test]
    fn aut378_precedence_five_levels() {
        let agents = vec!["dedalo".into()];
        let cfg = json!({
            "schema_version": "2.0.0",
            "active_provider": "cursor",
            "providers": {
                "cursor": { "models": { "reasoning": "rc" } },
                "antigravity": { "models": { "reasoning": "ra" } },
                "local-llm": { "models": { "reasoning": "rl" } },
                "test": { "models": { "reasoning": "rt" } }
            },
            "by_profile": { "reasoning": { "provider": "test" } },
            "by_agent": { "dedalo": { "provider": "local-llm" } },
            "by_process": { "feature": { "provider": "antigravity" } }
        });
        let r = resolve_llm_runtime(&cfg, &q("feature", &agents, "reasoning")).unwrap();
        assert_eq!(r.provider_id, "antigravity");
        assert_eq!(r.matched_level, "by_process");

        let cfg2 = json!({
            "schema_version": "2.0.0",
            "active_provider": "cursor",
            "providers": {
                "cursor": { "models": { "reasoning": "rc" } },
                "antigravity": { "models": { "reasoning": "ra" } },
                "local-llm": { "models": { "reasoning": "rl" } },
                "test": { "models": { "reasoning": "rt" } }
            },
            "by_profile": { "reasoning": { "provider": "test" } },
            "by_agent": { "dedalo": { "provider": "local-llm" } }
        });
        let r2 = resolve_llm_runtime(&cfg2, &q("other", &agents, "reasoning")).unwrap();
        assert_eq!(r2.provider_id, "local-llm");
        assert_eq!(r2.matched_level, "by_agent");

        let cfg3 = json!({
            "schema_version": "2.0.0",
            "active_provider": "cursor",
            "providers": {
                "cursor": { "models": { "reasoning": "rc" } },
                "test": { "models": { "reasoning": "rt" } }
            },
            "by_profile": { "reasoning": { "provider": "test" } }
        });
        let r3 = resolve_llm_runtime(&cfg3, &q("other", &[], "reasoning")).unwrap();
        assert_eq!(r3.provider_id, "test");
        assert_eq!(r3.matched_level, "by_profile");
    }

    #[test]
    fn aut378_v1_missing_schema_only_active_provider() {
        let cfg = json!({
            "active_provider": "cursor",
            "by_agent": { "dedalo": { "provider": "antigravity" } },
            "providers": { "cursor": { "models": { "reasoning": "only-cursor" } } }
        });
        let agents = vec!["dedalo".into()];
        let r = resolve_llm_runtime(&cfg, &q("feature", &agents, "reasoning")).unwrap();
        assert_eq!(r.schema, LlmSchemaKind::V1);
        assert_eq!(r.provider_id, "cursor");
        assert_eq!(r.model.as_deref(), Some("only-cursor"));
    }

    #[test]
    fn aut378_v1_explicit_schema() {
        let cfg = json!({
            "schema_version": "1.0.0",
            "active_provider": "test",
            "providers": { "test": { "models": { "audit": "ta" } } }
        });
        let r = resolve_llm_runtime(&cfg, &q("p", &[], "audit")).unwrap();
        assert_eq!(r.schema, LlmSchemaKind::V1);
        assert_eq!(r.model.as_deref(), Some("ta"));
    }

    #[test]
    fn aut378_unknown_schema_fail_closed() {
        let cfg = json!({ "schema_version": "3.0.0", "active_provider": "cursor" });
        let err = resolve_llm_runtime(&cfg, &q("p", &[], "execution")).unwrap_err();
        assert_eq!(err.code, CODE_SCHEMA_UNSUPPORTED);
    }

    #[test]
    fn aut378_deep_audit_slot_on_system_deep_audit() {
        let cfg = base_v2();
        let r = resolve_llm_runtime(&cfg, &q("system-deep-audit", &[], "audit")).unwrap();
        assert_eq!(r.model_slot, "deep_audit");
        assert_eq!(r.model.as_deref(), Some("d-c"));
    }

    #[test]
    fn aut378_deep_audit_slot_on_wave_zero_probe() {
        let cfg = base_v2();
        let r = resolve_llm_runtime(&cfg, &q("wave-zero-probe", &[], "audit")).unwrap();
        assert_eq!(r.model_slot, "deep_audit");
    }

    #[test]
    fn aut378_audit_standard_keeps_audit_slot() {
        let cfg = base_v2();
        let agents = vec!["argos".into()];
        let r = resolve_llm_runtime(&cfg, &q("feature", &agents, "audit")).unwrap();
        assert_eq!(r.model_slot, "audit");
        assert_eq!(r.model.as_deref(), Some("a-c"));
    }

    #[test]
    fn aut378_by_profile_rejects_deep_audit_key() {
        let mut cfg = base_v2();
        cfg["by_profile"]["deep_audit"] = json!({ "provider": "cursor" });
        let err = resolve_llm_runtime(&cfg, &q("feature", &[], "audit")).unwrap_err();
        assert_eq!(err.code, CODE_PROFILE_KEY_INVALID);
    }

    #[test]
    fn aut378_effort_enum_and_invalid() {
        let mut cfg = base_v2();
        cfg["by_agent"]["dedalo"] = json!({ "provider": "cursor", "effort": "high" });
        let agents = vec!["dedalo".into()];
        let r = resolve_llm_runtime(&cfg, &q("feature", &agents, "reasoning")).unwrap();
        assert_eq!(r.effort, Some(EffortLevel::High));

        cfg["by_agent"]["dedalo"] = json!({ "provider": "cursor", "effort": "ultra" });
        let err = resolve_llm_runtime(&cfg, &q("feature", &agents, "reasoning")).unwrap_err();
        assert_eq!(err.code, CODE_EFFORT_INVALID);
    }

    #[test]
    fn aut378_quota_default_fail_closed() {
        let cfg = base_v2();
        let r = resolve_llm_runtime(&cfg, &q("feature", &[], "execution")).unwrap();
        assert_eq!(r.quota, QuotaPolicy::FailClosed);
    }

    #[test]
    fn aut378_quota_fallback_requires_distinct_provider() {
        let mut cfg = base_v2();
        cfg["on_quota_exceeded"] = json!("fallback");
        cfg["fallback_provider"] = json!("");
        assert_eq!(
            parse_quota_policy(&cfg, Some("cursor")).unwrap_err().code,
            CODE_QUOTA_FALLBACK_INVALID
        );
        cfg["fallback_provider"] = json!("cursor");
        assert_eq!(
            parse_quota_policy(&cfg, Some("cursor")).unwrap_err().code,
            CODE_QUOTA_FALLBACK_INVALID
        );
        cfg["fallback_provider"] = json!("antigravity");
        let qpol = parse_quota_policy(&cfg, Some("cursor")).unwrap();
        assert!(matches!(qpol, QuotaPolicy::Fallback { .. }));
    }

    #[test]
    fn aut378_thinking_profile_untouched() {
        let cfg = base_v2();
        for prof in ["execution", "audit", "reasoning", "deterministic"] {
            assert!(
                resolve_llm_runtime(&cfg, &q("feature", &[], prof)).is_ok(),
                "prof {prof}"
            );
        }
        assert!(EffortLevel::parse("deep_audit").is_err());
        let agents = vec!["argos".into()];
        let r = resolve_llm_runtime(&cfg, &q("feature", &agents, "audit")).unwrap();
        assert_eq!(r.model_slot, "audit");
    }
}