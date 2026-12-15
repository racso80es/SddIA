//! DTOs ProcessExecutionTelemetry (AUT-163 / AUT-169).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProcessExecutionStatusDto {
    Completed,
    StoppedAfter,
    AwaitingAgents,
    Blocked,
    Failed,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FrictionCodeDto {
    QaAttestationRequired,
    InputValidationMissing,
    YamlFrontmatterInvalid,
    AptoCoherenceOpenPhases,
    EntityAnemiaViolation,
    ProcessFracturedStalled,
    ProcessFracturedHardCap,
    ProcessFracturedLoop,
    HeadlessShellDenied,
    CosmeticMdDirty,
    EvolMaterialUnregistered,
    DocCoherence,
    PrePrSuiteFail,
    KaTor01Drift,
    DirtyWorktreeUnclosed,
    ReviewVerdictContractInvalid,
    ValidacionMdAbsent,
    CerberoRbacDenied,
    ParentalCloseGateBlocked,
    Unclassified,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FrictionCodeEntryDto {
    pub code: FrictionCodeDto,
    pub raw_code: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LlmUsageSourceDto {
    ProviderReported,
    Unavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LlmUsageDto {
    pub source: LlmUsageSourceDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PhaseTelemetryDto {
    pub phase_name: String,
    pub status: ProcessExecutionStatusDto,
    pub started_at_utc: Option<String>,
    pub finished_at_utc: Option<String>,
    pub duration_ms: Option<i64>,
    pub reason: Option<String>,
    pub friction_code: Option<FrictionCodeEntryDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ProcessExecutionTelemetryDto {
    pub event_id: String,
    pub execution_id: String,
    pub correlation_id: Option<String>,
    pub tracker_ref: Option<String>,
    pub process_name: String,
    pub started_at_utc: String,
    pub finished_at_utc: String,
    pub duration_ms: i64,
    pub exit_code: i32,
    pub status: ProcessExecutionStatusDto,
    pub phases: Vec<PhaseTelemetryDto>,
    pub friction_codes: Vec<FrictionCodeEntryDto>,
    pub llm_usage: LlmUsageDto,
}

impl ProcessExecutionTelemetryDto {
    pub const SCHEMA_ID: &'static str = "sddia.process.execution-telemetry";
    pub const SCHEMA_VERSION: &'static str = "1.1.0";
}

pub fn execution_telemetry_schema_catalog() -> &'static [(&'static str, &'static str, &'static str)] {
    &[(
        ProcessExecutionTelemetryDto::SCHEMA_ID,
        ProcessExecutionTelemetryDto::SCHEMA_VERSION,
        "sddia.process.execution-telemetry",
    )]
}

pub fn map_friction_code(raw: &str) -> FrictionCodeEntryDto {
    let trimmed = raw.trim();
    let code = if trimmed == "diff material sin evolution correlacionada" {
        FrictionCodeDto::EvolMaterialUnregistered
    } else if trimmed.starts_with("suite pre-PR falló") {
        FrictionCodeDto::PrePrSuiteFail
    } else if trimmed.starts_with("validacion parse:")
        || trimmed.starts_with("ValidacionManifest:")
    {
        FrictionCodeDto::YamlFrontmatterInvalid
    } else if trimmed.starts_with("global APTO con fases abiertas:") {
        FrictionCodeDto::AptoCoherenceOpenPhases
    } else if trimmed.starts_with("fases abiertas en plan/execution: ") {
        FrictionCodeDto::AptoCoherenceOpenPhases
    } else if trimmed.starts_with("árbol no cerrado:") {
        FrictionCodeDto::DirtyWorktreeUnclosed
    } else if trimmed.starts_with("review_verdict_contract_invalid") {
        FrictionCodeDto::ReviewVerdictContractInvalid
    } else if trimmed.starts_with("global APTO incoherente con ") {
        FrictionCodeDto::DocCoherence
    } else if trimmed.starts_with("CERBERO_RBAC_DENIED") {
        FrictionCodeDto::CerberoRbacDenied
    } else if trimmed.starts_with("FAIL_F2_DOC") || trimmed.starts_with("apto_coherence") {
        FrictionCodeDto::DocCoherence
    } else if trimmed
        == "hito/hijo no cierra el PBI padre ni el tracker mientras haya AC abiertos sin refine de reducción"
        || trimmed
            == "prohibido narrar ciclo cerrado en el padre con AC abiertos sin refine de reducción"
        || trimmed
            == "narración/success parental con tokens de hito/diferimiento sin refine sellado previo"
    {
        FrictionCodeDto::ParentalCloseGateBlocked
    } else if trimmed.contains("Shell Rejected")
        || (trimmed.starts_with("- Desbloqueo:") && trimmed.contains("Shell"))
    {
        FrictionCodeDto::HeadlessShellDenied
    } else if trimmed.contains("Sin escritura de `validacion.md`") {
        FrictionCodeDto::ValidacionMdAbsent
    } else {
        match trimmed {
            "validacion.md ausente" => FrictionCodeDto::ValidacionMdAbsent,
            "execution.md contiene literales bloqueantes de doc_closure" => {
                FrictionCodeDto::DocCoherence
            }
            "qa_attestation_required" => FrictionCodeDto::QaAttestationRequired,
            "INPUT_VALIDATION" => FrictionCodeDto::InputValidationMissing,
            "validacion_unreadable" => FrictionCodeDto::YamlFrontmatterInvalid,
            "apto_coherence_execution_blocked" => FrictionCodeDto::AptoCoherenceOpenPhases,
            "gate_entity_no_anemia" => FrictionCodeDto::EntityAnemiaViolation,
            "process_stalled" => FrictionCodeDto::ProcessFracturedStalled,
            "hard_cap_exceeded" => FrictionCodeDto::ProcessFracturedHardCap,
            "loop_detected" => FrictionCodeDto::ProcessFracturedLoop,
            "HEADLESS_SHELL_DENIED" => FrictionCodeDto::HeadlessShellDenied,
            "COSMETIC_MD_DIRTY" => FrictionCodeDto::CosmeticMdDirty,
            "EVOL_MATERIAL_UNREGISTERED" => FrictionCodeDto::EvolMaterialUnregistered,
            "KA_TOR_01_DRIFT" => FrictionCodeDto::KaTor01Drift,
            _ => FrictionCodeDto::Unclassified,
        }
    };
    FrictionCodeEntryDto {
        code,
        raw_code: raw.to_string(),
    }
}

fn u64_field(v: &Value, keys: &[&str]) -> Option<u64> {
    for k in keys {
        if let Some(n) = v.get(*k).and_then(|x| x.as_u64()) {
            return Some(n);
        }
        if let Some(n) = v.get(*k).and_then(|x| x.as_i64()).filter(|&n| n >= 0) {
            return Some(n as u64);
        }
        if let Some(n) = v
            .get(*k)
            .and_then(|x| x.as_f64())
            .filter(|n| n.is_finite() && *n >= 0.0 && n.fract() == 0.0)
        {
            return Some(n as u64);
        }
    }
    None
}

fn f64_field(v: &Value, keys: &[&str]) -> Option<f64> {
    for k in keys {
        if let Some(n) = v.get(*k).and_then(|x| x.as_f64()).filter(|n| n.is_finite()) {
            return Some(n);
        }
    }
    None
}

fn string_field(v: &Value, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(s) = v
            .get(*k)
            .and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(s.to_string());
        }
    }
    None
}

fn unavailable_llm() -> LlmUsageDto {
    LlmUsageDto {
        source: LlmUsageSourceDto::Unavailable,
        input_tokens: None,
        output_tokens: None,
        total_tokens: None,
        cached_tokens: None,
        cost_usd: None,
        model: None,
        provider: None,
    }
}

/// Filtro A: solo literales del proveedor / thermodynamic_cost; nunca `unwrap_or(0)` sintético.
pub fn build_llm_usage_from_provider(
    usage: Option<&Value>,
    thermodynamic_cost: Option<&Value>,
) -> LlmUsageDto {
    let mut input: Option<u64> = None;
    let mut output: Option<u64> = None;
    let mut total: Option<u64> = None;
    let mut cached: Option<u64> = None;
    let mut cost: Option<f64> = None;
    let mut model: Option<String> = None;
    let mut provider: Option<String> = None;

    if let Some(u) = usage.filter(|v| v.is_object()) {
        input = u64_field(u, &["input_tokens", "inputTokens", "prompt_tokens", "tokens_in"]);
        output = u64_field(
            u,
            &["output_tokens", "outputTokens", "completion_tokens", "tokens_out"],
        );
        total = u64_field(u, &["total_tokens", "totalTokens"]);
        cached = u64_field(
            u,
            &[
                "cached_tokens",
                "cacheReadTokens",
                "cache_read_tokens",
                "cache_read_input_tokens",
            ],
        );
        cost = f64_field(u, &["cost_usd", "cost"]);
        model = string_field(u, &["model"]);
        provider = string_field(u, &["provider"]);
    }

    if let Some(tc) = thermodynamic_cost.filter(|v| v.is_object()) {
        if input.is_none() {
            input = u64_field(tc, &["tokens_in", "input_tokens", "prompt_tokens"]);
        }
        if output.is_none() {
            output = u64_field(tc, &["tokens_out", "output_tokens", "completion_tokens"]);
        }
        if total.is_none() {
            total = u64_field(tc, &["total_tokens"]);
        }
        if cached.is_none() {
            cached = u64_field(
                tc,
                &[
                    "cached_tokens",
                    "cacheReadTokens",
                    "cache_read_tokens",
                    "cache_read_input_tokens",
                ],
            );
        }
        if cost.is_none() {
            cost = f64_field(tc, &["cost_usd", "cost"]);
        }
        // thermodynamic_cost legacy: no inventar model/provider desde recibo.
    }

    if input.is_none()
        && output.is_none()
        && total.is_none()
        && cached.is_none()
        && cost.is_none()
        && model.is_none()
        && provider.is_none()
    {
        return unavailable_llm();
    }

    if total.is_none() {
        if let (Some(i), Some(o)) = (input, output) {
            total = Some(i.saturating_add(o));
        }
    }

    LlmUsageDto {
        source: LlmUsageSourceDto::ProviderReported,
        input_tokens: input,
        output_tokens: output,
        total_tokens: total,
        cached_tokens: cached,
        cost_usd: cost,
        model,
        provider,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn friction_table_known_codes() {
        let e = map_friction_code("loop_detected");
        assert_eq!(e.code, FrictionCodeDto::ProcessFracturedLoop);
        assert_eq!(e.raw_code, "loop_detected");
    }

    #[test]
    fn friction_unclassified_preserves_raw() {
        let e = map_friction_code("custom_noise");
        assert_eq!(e.code, FrictionCodeDto::Unclassified);
        assert_eq!(e.raw_code, "custom_noise");
    }

    #[test]
    fn aut227_five_friction_cubets_and_precedence() {
        assert_eq!(
            map_friction_code("validacion.md ausente").code,
            FrictionCodeDto::ValidacionMdAbsent
        );
        assert_eq!(
            map_friction_code("execution.md contiene literales bloqueantes de doc_closure").code,
            FrictionCodeDto::DocCoherence
        );
        assert_eq!(
            map_friction_code("global APTO incoherente con execution.verdict=blocked status=failed")
                .code,
            FrictionCodeDto::DocCoherence
        );
        assert_eq!(
            map_friction_code(
                "global APTO incoherente con matriz AC/CA no cerrada: AC-1, AC-2"
            )
            .code,
            FrictionCodeDto::DocCoherence
        );
        assert_eq!(
            map_friction_code("CERBERO_RBAC_DENIED").code,
            FrictionCodeDto::CerberoRbacDenied
        );
        assert_eq!(
            map_friction_code(
                "CERBERO_RBAC_DENIED: create_issue no está en el alcance de execution-contexts §2.10"
            )
            .code,
            FrictionCodeDto::CerberoRbacDenied
        );
        assert_eq!(
            map_friction_code("fases abiertas en plan/execution: doc_closure, delivery_close")
                .code,
            FrictionCodeDto::AptoCoherenceOpenPhases
        );
        // Precedencia: prefijo AUT-225 conservado frente a UNCLASSIFIED.
        assert_eq!(
            map_friction_code("global APTO con fases abiertas: doc_closure").code,
            FrictionCodeDto::AptoCoherenceOpenPhases
        );
        assert_eq!(
            map_friction_code("apto_coherence_open_phases").code,
            FrictionCodeDto::DocCoherence
        );
        assert_eq!(map_friction_code("custom_noise").code, FrictionCodeDto::Unclassified);
    }

    #[test]
    fn aut225_four_prefixes_and_edges() {
        assert_eq!(
            map_friction_code("validacion parse: did not find expected key").code,
            FrictionCodeDto::YamlFrontmatterInvalid
        );
        assert_eq!(
            map_friction_code("  validacion parse: x  ").code,
            FrictionCodeDto::YamlFrontmatterInvalid
        );
        assert_eq!(
            map_friction_code("global APTO con fases abiertas: doc_closure, delivery_close").code,
            FrictionCodeDto::AptoCoherenceOpenPhases
        );
        assert_eq!(
            map_friction_code("árbol no cerrado: .SddIA/lab-linear-store.json").code,
            FrictionCodeDto::DirtyWorktreeUnclosed
        );
        assert_eq!(
            map_friction_code(
                "review_verdict_contract_invalid: falta verdict.json en .SddIA/workspaces/pull-request-review/x/verdict.json"
            )
            .code,
            FrictionCodeDto::ReviewVerdictContractInvalid
        );
        assert_eq!(
            map_friction_code("apto_coherence_open_phases").code,
            FrictionCodeDto::DocCoherence
        );
        assert_ne!(
            map_friction_code("validacion_unreadable").code,
            FrictionCodeDto::Unclassified
        );
    }

    #[test]
    fn aut245_three_unclassified_rollup_buckets() {
        let parental = map_friction_code(
            "hito/hijo no cierra el PBI padre ni el tracker mientras haya AC abiertos sin refine de reducción",
        );
        assert_eq!(parental.code, FrictionCodeDto::ParentalCloseGateBlocked);
        assert_eq!(
            map_friction_code(
                "prohibido narrar ciclo cerrado en el padre con AC abiertos sin refine de reducción"
            )
            .code,
            FrictionCodeDto::ParentalCloseGateBlocked
        );
        assert_eq!(
            map_friction_code(
                "narración/success parental con tokens de hito/diferimiento sin refine sellado previo"
            )
            .code,
            FrictionCodeDto::ParentalCloseGateBlocked
        );
        assert_eq!(
            map_friction_code(
                "- Non-blocking: Shell Rejected (sin gitStdout); handoff leído al inicio, ausente ahora."
            )
            .code,
            FrictionCodeDto::HeadlessShellDenied
        );
        assert_eq!(
            map_friction_code("- Sin escritura de `validacion.md` ni de `docs/todos/`").code,
            FrictionCodeDto::ValidacionMdAbsent
        );
        assert_eq!(map_friction_code("custom_noise").code, FrictionCodeDto::Unclassified);
    }

    #[test]
    fn aut253_validacion_manifest_and_bullet_shell() {
        let vm_raw = "ValidacionManifest: missing field `result`";
        let vm = map_friction_code(vm_raw);
        assert_eq!(vm.code, FrictionCodeDto::YamlFrontmatterInvalid);
        assert_eq!(vm.raw_code, vm_raw);

        let bullet_raw = "- Desbloqueo: Shell + re-oráculos T0–T4 + commits.";
        let bullet = map_friction_code(bullet_raw);
        assert_eq!(bullet.code, FrictionCodeDto::HeadlessShellDenied);
        assert_eq!(bullet.raw_code, bullet_raw);

        assert_eq!(
            map_friction_code("custom_noise").code,
            FrictionCodeDto::Unclassified
        );
        assert_eq!(
            map_friction_code(
                "- Non-blocking: Shell Rejected (sin gitStdout); handoff leído al inicio, ausente ahora."
            )
            .code,
            FrictionCodeDto::HeadlessShellDenied
        );
        assert_eq!(
            map_friction_code("validacion parse: did not find expected key").code,
            FrictionCodeDto::YamlFrontmatterInvalid
        );
    }

    #[test]
    fn aut209_friction_corpus_typed() {
        let evol = map_friction_code("diff material sin evolution correlacionada");
        assert_eq!(evol.code, FrictionCodeDto::EvolMaterialUnregistered);
        let doc = map_friction_code("FAIL_F2_DOC: faltan artefactos");
        assert_eq!(doc.code, FrictionCodeDto::DocCoherence);
        let apto = map_friction_code("apto_coherence_open_phases");
        assert_eq!(apto.code, FrictionCodeDto::DocCoherence);
        let suite = map_friction_code("suite pre-PR falló (exit 1); detalle en stderr/stdout del reporte de fase");
        assert_eq!(suite.code, FrictionCodeDto::PrePrSuiteFail);
    }

    #[test]
    fn llm_usage_unavailable_when_empty() {
        let u = build_llm_usage_from_provider(None, None);
        assert_eq!(u.source, LlmUsageSourceDto::Unavailable);
        assert!(u.input_tokens.is_none());
        assert!(u.output_tokens.is_none());
        assert!(u.cached_tokens.is_none());
        assert!(u.model.is_none());
        assert!(u.provider.is_none());
    }

    #[test]
    fn llm_usage_null_not_zero() {
        let u = build_llm_usage_from_provider(Some(&json!({"input_tokens": 3})), None);
        assert_eq!(u.source, LlmUsageSourceDto::ProviderReported);
        assert_eq!(u.input_tokens, Some(3));
        assert!(u.output_tokens.is_none());
        assert!(u.total_tokens.is_none());
        assert!(u.cached_tokens.is_none());
    }

    #[test]
    fn llm_usage_sum_literals_only_when_both_present() {
        let u = build_llm_usage_from_provider(
            Some(&json!({"input_tokens": 2, "output_tokens": 5})),
            None,
        );
        assert_eq!(u.total_tokens, Some(7));
    }

    #[test]
    fn llm_usage_thermodynamic_cost_keys() {
        let u = build_llm_usage_from_provider(
            None,
            Some(&json!({"tokens_in": 1, "tokens_out": 4})),
        );
        assert_eq!(u.input_tokens, Some(1));
        assert_eq!(u.output_tokens, Some(4));
        assert_eq!(u.total_tokens, Some(5));
    }

    #[test]
    fn llm_usage_cached_model_provider_aliases() {
        let u = build_llm_usage_from_provider(
            Some(&json!({
                "inputTokens": 10,
                "outputTokens": 2,
                "cacheReadTokens": 4,
                "model": "composer-2.5",
                "provider": "cursor"
            })),
            None,
        );
        assert_eq!(u.source, LlmUsageSourceDto::ProviderReported);
        assert_eq!(u.input_tokens, Some(10));
        assert_eq!(u.output_tokens, Some(2));
        assert_eq!(u.cached_tokens, Some(4));
        assert_eq!(u.model.as_deref(), Some("composer-2.5"));
        assert_eq!(u.provider.as_deref(), Some("cursor"));
        assert_eq!(u.total_tokens, Some(12));
    }

    #[test]
    fn llm_usage_model_only_is_provider_reported() {
        let u = build_llm_usage_from_provider(Some(&json!({"model": "gpt-test"})), None);
        assert_eq!(u.source, LlmUsageSourceDto::ProviderReported);
        assert_eq!(u.model.as_deref(), Some("gpt-test"));
        assert!(u.input_tokens.is_none());
        assert!(u.cost_usd.is_none());
    }

    #[test]
    fn schema_version_is_v110() {
        assert_eq!(ProcessExecutionTelemetryDto::SCHEMA_VERSION, "1.1.0");
    }
}
