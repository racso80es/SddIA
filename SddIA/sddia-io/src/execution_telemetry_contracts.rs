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
    ContrabandoSustrato,
    EsperaSincronaOSondeo,
    PegamentoCognitivo,
    ProcessInterrupted,
    CapabilityProviderMismatch,
    AgentVerdictBlocked,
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
pub struct LlmPhaseUsageDto {
    pub phase: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_phase: Vec<LlmPhaseUsageDto>,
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

pub fn execution_telemetry_schema_catalog() -> &'static [(&'static str, &'static str, &'static str)]
{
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
        || trimmed.starts_with("validacion.md frontmatter YAML ilegible:")
    {
        FrictionCodeDto::YamlFrontmatterInvalid
    } else if trimmed.starts_with("global APTO con fases abiertas:")
        || trimmed.starts_with("fases abiertas en plan/execution: ")
    {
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
    } else if trimmed == "Plan v2 con fases abiertas"
        || trimmed == "APTO v2 con criterios o checks abiertos"
    {
        FrictionCodeDto::AptoCoherenceOpenPhases
    } else if trimmed == "global no apto se exige apto"
        || trimmed == "apto_coherence_v2_narrative_integrity"
        || trimmed == "plan: StateIntegrityMismatch: state integrity mismatch: state_sha256"
        || trimmed
            == "plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256"
        || trimmed
            == "objectives: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256"
        || trimmed
            == "execution: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256"
    {
        FrictionCodeDto::DocCoherence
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
            "CONTRABANDO_SUSTRATO" => FrictionCodeDto::ContrabandoSustrato,
            "ESPERA_SINCRONA_O_SONDEO" => FrictionCodeDto::EsperaSincronaOSondeo,
            "PEGAMENTO_COGNITIVO" => FrictionCodeDto::PegamentoCognitivo,
            "PROCESS_INTERRUPTED" => FrictionCodeDto::ProcessInterrupted,
            "CAPABILITY_PROVIDER_MISMATCH" => FrictionCodeDto::CapabilityProviderMismatch,
            "gate-entity-no-anemia failed" => FrictionCodeDto::EntityAnemiaViolation,
            "Plan v2 con fases abiertas" => FrictionCodeDto::AptoCoherenceOpenPhases,
            "APTO v2 con criterios o checks abiertos" => FrictionCodeDto::AptoCoherenceOpenPhases,
            "apto_coherence_v2_narrative_integrity" => FrictionCodeDto::DocCoherence,
            "plan: StateIntegrityMismatch: state integrity mismatch: state_sha256" => {
                FrictionCodeDto::DocCoherence
            }
            "plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256" => {
                FrictionCodeDto::DocCoherence
            }
            "objectives: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256" => {
                FrictionCodeDto::DocCoherence
            }
            "execution: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256" => {
                FrictionCodeDto::DocCoherence
            }
            "global no apto se exige apto" => FrictionCodeDto::DocCoherence,
            "global no apto; se exige apto" => FrictionCodeDto::DocCoherence,
            "SNAPSHOT_DIRTY_SKIPPED" => FrictionCodeDto::DirtyWorktreeUnclosed,
            _ => classify_agent_prose(trimmed),
        }
    };
    FrictionCodeEntryDto {
        code,
        raw_code: raw.to_string(),
    }
}

fn strip_inline_markdown(s: &str) -> String {
    s.replace("**", "").replace("__", "").replace('`', "")
}

fn strip_initial_bullet(s: &str) -> &str {
    let t = s.trim_start();
    for prefix in ["- ", "* ", "> "] {
        if let Some(rest) = t.strip_prefix(prefix) {
            return rest.trim_start();
        }
    }
    t
}

fn token_trim_for_prose(token: &str) -> &str {
    token.trim_matches(|c: char| {
        matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '[' | ']' | '`')
    })
}

fn token_is_ephemeral_instance_path(token: &str) -> bool {
    let t = token_trim_for_prose(token);
    t.starts_with(".SddIA/workspaces/")
        || t.starts_with(".SddIA/telemetry/")
        || t.starts_with(".SddIA/state/")
}

fn cap_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    s.chars().take(max).collect()
}

/// Prosa de fase bloqueada: markdown, viñetas, DA-2 y tope 200 caracteres (AUT-365).
pub fn normalize_friction_prose(raw: &str) -> String {
    let stripped = strip_inline_markdown(raw);
    let bullet = strip_initial_bullet(stripped.trim());
    let mut out = String::new();
    for token in bullet.split_whitespace() {
        let t = token_trim_for_prose(token);
        if t.is_empty()
            || token_is_absolute_host_path(t)
            || token_is_timestamp(t)
            || token_is_ephemeral_instance_path(t)
        {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(t);
    }
    let collapsed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    cap_chars(&collapsed, 200)
}

fn classify_agent_prose(trimmed: &str) -> FrictionCodeDto {
    let md = strip_inline_markdown(trimmed);
    let plain = strip_initial_bullet(md.trim());
    if plain.is_empty() {
        return FrictionCodeDto::Unclassified;
    }
    if plain.contains("stale_count") || plain.contains("rebuild release") {
        return FrictionCodeDto::KaTor01Drift;
    }
    let lower = plain.to_ascii_lowercase();
    if lower.starts_with("veredicto: blocked")
        || lower.starts_with("veredicto: no_apto")
        || lower.starts_with("veredicto: no apto")
        || lower.starts_with("verdict: blocked")
    {
        return FrictionCodeDto::AgentVerdictBlocked;
    }
    let mut segment = String::new();
    for ch in plain.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            segment.push(ch);
        } else if segment == "NO_APTO" {
            return FrictionCodeDto::AgentVerdictBlocked;
        } else {
            segment.clear();
        }
    }
    if segment == "NO_APTO" {
        return FrictionCodeDto::AgentVerdictBlocked;
    }
    if plain.len() >= 3 {
        let b = plain.as_bytes();
        if b[0] == b'B' && b[1] == b'F' && b[2] == b'-' {
            if let Some(next) = plain.chars().nth(3) {
                if next.is_ascii_digit() {
                    return FrictionCodeDto::AgentVerdictBlocked;
                }
            }
        }
    }
    FrictionCodeDto::Unclassified
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FrictionSeverity {
    Friction,
    Fracture,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FrictionOrigin {
    Engine,
    Gate,
    BoundaryBackend,
    Agent,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AnomalyStatus {
    Observed,
    PendingTriage,
    Promoted,
    Linked,
    Dismissed,
    Recovered,
}

/// Registro determinista de anomalía. No extiende el ledger histórico
/// (`FrictionCodeEntryDto` / `PhaseTelemetryDto` siguen `deny_unknown_fields`).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AnomalyRecord {
    pub fingerprint: String,
    pub code: FrictionCodeDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_code: Option<String>,
    pub severity: FrictionSeverity,
    pub origin: FrictionOrigin,
    pub status: AnomalyStatus,
    pub occurrences: u64,
    pub duration_ms_impacted: i64,
    pub pareto_score: f64,
    pub execution_ids: Vec<String>,
    pub tracker_refs: Vec<String>,
    pub first_seen_at_utc: String,
    pub last_seen_at_utc: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracker_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dismiss_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram_notified_at_utc: Option<String>,
    /// Instante UTC de la transición a `Recovered`. Ausente en registros previos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovered_at_utc: Option<String>,
    /// Ventanas limpias consecutivas. `0` en JSON legado.
    #[serde(default)]
    pub clean_windows_count: u64,
}

fn enum_token<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn token_is_absolute_host_path(token: &str) -> bool {
    let t = token
        .trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '[' | ']' | '`'));
    if t.starts_with('/') || t.starts_with("~/") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

fn token_is_timestamp(token: &str) -> bool {
    let t = token.trim_matches(|c: char| matches!(c, ',' | ';' | '.' | '"' | '\'' | '`'));
    let bytes = t.as_bytes();
    if bytes.len() < 10 {
        return false;
    }
    bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[0..4].iter().all(u8::is_ascii_digit)
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[8..10].iter().all(u8::is_ascii_digit)
}

/// Texto estable: sin marcas de tiempo ni rutas absolutas de host.
fn normalize_stable_text(raw: &str) -> String {
    let mut out = String::new();
    for token in raw.split_whitespace() {
        if token_is_absolute_host_path(token) || token_is_timestamp(token) {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(token);
    }
    out
}

/// Huella sin ventana temporal. El código canónico sale de `map_friction_code`;
/// si queda `Unclassified`, entra el `raw` normalizado. El contexto se estabiliza igual.
pub fn anomaly_fingerprint(severity: FrictionSeverity, raw: &str, context: &str) -> String {
    let mapped = map_friction_code(raw);
    let identity = if mapped.code == FrictionCodeDto::Unclassified {
        normalize_stable_text(raw)
    } else {
        enum_token(&mapped.code)
    };
    format!(
        "{}|{}|{}",
        enum_token(&severity),
        identity,
        normalize_stable_text(context)
    )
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
        by_phase: Vec::new(),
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
        input = u64_field(
            u,
            &["input_tokens", "inputTokens", "prompt_tokens", "tokens_in"],
        );
        output = u64_field(
            u,
            &[
                "output_tokens",
                "outputTokens",
                "completion_tokens",
                "tokens_out",
            ],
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
        by_phase: Vec::new(),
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
            map_friction_code(
                "global APTO incoherente con execution.verdict=blocked status=failed"
            )
            .code,
            FrictionCodeDto::DocCoherence
        );
        assert_eq!(
            map_friction_code("global APTO incoherente con matriz AC/CA no cerrada: AC-1, AC-2")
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
            map_friction_code("fases abiertas en plan/execution: doc_closure, delivery_close").code,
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
        assert_eq!(
            map_friction_code("custom_noise").code,
            FrictionCodeDto::Unclassified
        );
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
        assert_eq!(
            map_friction_code("custom_noise").code,
            FrictionCodeDto::Unclassified
        );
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
        let suite = map_friction_code(
            "suite pre-PR falló (exit 1); detalle en stderr/stdout del reporte de fase",
        );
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
        let u =
            build_llm_usage_from_provider(None, Some(&json!({"tokens_in": 1, "tokens_out": 4})));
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

    #[test]
    fn aut261_boundary_codes_are_exact_literals() {
        assert_eq!(
            map_friction_code("CONTRABANDO_SUSTRATO").code,
            FrictionCodeDto::ContrabandoSustrato
        );
        assert_eq!(
            map_friction_code("  ESPERA_SINCRONA_O_SONDEO  ").code,
            FrictionCodeDto::EsperaSincronaOSondeo
        );
        assert_eq!(
            map_friction_code("PEGAMENTO_COGNITIVO").code,
            FrictionCodeDto::PegamentoCognitivo
        );
        assert_eq!(
            map_friction_code("prefix CONTRABANDO_SUSTRATO").code,
            FrictionCodeDto::Unclassified
        );
        let wire = serde_json::to_value(FrictionCodeDto::PegamentoCognitivo).expect("token");
        assert_eq!(wire.as_str(), Some("PEGAMENTO_COGNITIVO"));
    }

    #[test]
    fn aut261_historical_ledger_denies_unknown_and_keeps_old_shape() {
        let phase = json!({
            "phase_name": "execution",
            "status": "completed",
            "started_at_utc": null,
            "finished_at_utc": null,
            "duration_ms": null,
            "reason": null,
            "friction_code": {
                "code": "QA_ATTESTATION_REQUIRED",
                "raw_code": "qa_attestation_required"
            }
        });
        let parsed: PhaseTelemetryDto = serde_json::from_value(phase).expect("ledger historico");
        assert_eq!(
            parsed.friction_code.expect("entry").code,
            FrictionCodeDto::QaAttestationRequired
        );
        let extra = json!({
            "code": "INPUT_VALIDATION",
            "raw_code": "INPUT_VALIDATION",
            "fingerprint": "no-en-el-ledger"
        });
        assert!(serde_json::from_value::<FrictionCodeEntryDto>(extra).is_err());
    }

    #[test]
    fn aut261_anomaly_record_roundtrip_and_fingerprint_ignores_window() {
        let ctx_a = "gate boundary 2026-12-16T14:27:25Z";
        let ctx_b = "gate boundary 2026-01-01T00:00:00Z";
        let fp_a = anomaly_fingerprint(FrictionSeverity::Friction, "CONTRABANDO_SUSTRATO", ctx_a);
        let fp_b = anomaly_fingerprint(FrictionSeverity::Friction, "CONTRABANDO_SUSTRATO", ctx_b);
        assert_eq!(fp_a, fp_b);
        assert!(!fp_a.contains("2026"));
        assert!(!fp_a.contains('/'));
        assert_eq!(fp_a, "friction|CONTRABANDO_SUSTRATO|gate boundary");

        let mut raw_with_path = String::from("custom_noise ");
        raw_with_path.push('/');
        raw_with_path.push_str("var/tmp/secret.rs");
        let noisy = anomaly_fingerprint(FrictionSeverity::Fracture, &raw_with_path, "ctx");
        let clean = anomaly_fingerprint(FrictionSeverity::Fracture, "custom_noise", "ctx");
        assert_eq!(noisy, clean);
        assert!(!noisy.contains("tmp"));

        let record = AnomalyRecord {
            fingerprint: fp_a.clone(),
            code: FrictionCodeDto::ContrabandoSustrato,
            raw_code: Some("CONTRABANDO_SUSTRATO".into()),
            severity: FrictionSeverity::Friction,
            origin: FrictionOrigin::BoundaryBackend,
            status: AnomalyStatus::PendingTriage,
            occurrences: 2,
            duration_ms_impacted: 40,
            pareto_score: 1.0,
            execution_ids: vec!["exec-a".into()],
            tracker_refs: vec!["ITEM-1".into()],
            first_seen_at_utc: "2026-12-16T00:00:00Z".into(),
            last_seen_at_utc: "2026-12-16T00:00:01Z".into(),
            tracker_ref: None,
            dismiss_reason: None,
            telegram_notified_at_utc: None,
            recovered_at_utc: None,
            clean_windows_count: 0,
        };
        let wire = serde_json::to_value(&record).expect("serialize");
        assert!(wire.get("tracker_ref").is_none());
        assert!(wire.get("dismiss_reason").is_none());
        assert!(wire.get("telegram_notified_at_utc").is_none());
        let back: AnomalyRecord = serde_json::from_value(wire).expect("deserialize");
        assert_eq!(back, record);
        assert_eq!(back.fingerprint, fp_a);
    }

    #[test]
    fn aut263_anomaly_record_telegram_notified_at_utc_is_retrocompatible() {
        let legacy = json!({
            "fingerprint": "friction|CONTRABANDO_SUSTRATO|gate",
            "code": "CONTRABANDO_SUSTRATO",
            "severity": "friction",
            "origin": "engine",
            "status": "pending_triage",
            "occurrences": 1,
            "duration_ms_impacted": 0,
            "pareto_score": 0.0,
            "execution_ids": [],
            "tracker_refs": [],
            "first_seen_at_utc": "2026-12-16T00:00:00Z",
            "last_seen_at_utc": "2026-12-16T00:00:00Z"
        });
        let parsed: AnomalyRecord = serde_json::from_value(legacy).expect("sin sello");
        assert!(parsed.telegram_notified_at_utc.is_none());
        let stamped = json!({
            "fingerprint": "friction|CONTRABANDO_SUSTRATO|gate",
            "code": "CONTRABANDO_SUSTRATO",
            "severity": "friction",
            "origin": "engine",
            "status": "pending_triage",
            "occurrences": 1,
            "duration_ms_impacted": 0,
            "pareto_score": 0.0,
            "execution_ids": [],
            "tracker_refs": [],
            "first_seen_at_utc": "2026-12-16T00:00:00Z",
            "last_seen_at_utc": "2026-12-16T00:00:00Z",
            "telegram_notified_at_utc": "2026-12-16T01:00:00Z"
        });
        let with_stamp: AnomalyRecord = serde_json::from_value(stamped).expect("con sello");
        assert_eq!(
            with_stamp.telegram_notified_at_utc.as_deref(),
            Some("2026-12-16T01:00:00Z")
        );
        let wire = serde_json::to_value(&with_stamp).expect("serialize");
        assert_eq!(
            wire.get("telegram_notified_at_utc")
                .and_then(|v| v.as_str()),
            Some("2026-12-16T01:00:00Z")
        );
    }

    #[test]
    fn aut264_anomaly_record_hysteresis_fields_are_retrocompatible() {
        let legacy = json!({
            "fingerprint": "friction|CONTRABANDO_SUSTRATO|gate",
            "code": "CONTRABANDO_SUSTRATO",
            "severity": "friction",
            "origin": "engine",
            "status": "observed",
            "occurrences": 1,
            "duration_ms_impacted": 0,
            "pareto_score": 0.0,
            "execution_ids": [],
            "tracker_refs": [],
            "first_seen_at_utc": "2026-12-16T00:00:00Z",
            "last_seen_at_utc": "2026-12-16T00:00:00Z"
        });
        let parsed: AnomalyRecord = serde_json::from_value(legacy).expect("json legado");
        assert!(parsed.recovered_at_utc.is_none());
        assert_eq!(parsed.clean_windows_count, 0);
        let mut stamped = parsed.clone();
        stamped.status = AnomalyStatus::Recovered;
        stamped.recovered_at_utc = Some("2026-12-16T02:00:00Z".into());
        stamped.clean_windows_count = 3;
        let wire = serde_json::to_value(&stamped).expect("serialize");
        assert_eq!(
            wire.get("recovered_at_utc").and_then(|v| v.as_str()),
            Some("2026-12-16T02:00:00Z")
        );
        assert_eq!(
            wire.get("clean_windows_count").and_then(|v| v.as_u64()),
            Some(3)
        );
        let back: AnomalyRecord = serde_json::from_value(wire).expect("roundtrip");
        assert_eq!(back, stamped);
        let quiet = AnomalyRecord {
            recovered_at_utc: None,
            clean_windows_count: 0,
            ..stamped
        };
        let quiet_wire = serde_json::to_value(&quiet).expect("serialize none");
        assert!(quiet_wire.get("recovered_at_utc").is_none());
        assert_eq!(
            quiet_wire
                .get("clean_windows_count")
                .and_then(|v| v.as_u64()),
            Some(0)
        );
    }

    #[test]
    fn aut333_maps_process_interrupted_exact() {
        let exact = map_friction_code("PROCESS_INTERRUPTED");
        assert_eq!(exact.code, FrictionCodeDto::ProcessInterrupted);
        assert_eq!(exact.raw_code, "PROCESS_INTERRUPTED");
        let padded = map_friction_code("  PROCESS_INTERRUPTED  ");
        assert_eq!(padded.code, FrictionCodeDto::ProcessInterrupted);
        assert_eq!(padded.raw_code, "  PROCESS_INTERRUPTED  ");
    }

    #[test]
    fn aut333_maps_capability_provider_mismatch_exact() {
        let exact = map_friction_code("CAPABILITY_PROVIDER_MISMATCH");
        assert_eq!(exact.code, FrictionCodeDto::CapabilityProviderMismatch);
        assert_eq!(exact.raw_code, "CAPABILITY_PROVIDER_MISMATCH");
        let padded = map_friction_code("  CAPABILITY_PROVIDER_MISMATCH  ");
        assert_eq!(padded.code, FrictionCodeDto::CapabilityProviderMismatch);
        assert_eq!(padded.raw_code, "  CAPABILITY_PROVIDER_MISMATCH  ");
    }

    #[test]
    fn aut333_maps_validacion_yaml_ilegible_prefix() {
        let pareto = "validacion.md frontmatter YAML ilegible: frontmatter yaml: mapping values are not allowed in this context at line 56 column 127";
        let e = map_friction_code(pareto);
        assert_eq!(e.code, FrictionCodeDto::YamlFrontmatterInvalid);
        assert_eq!(e.raw_code, pareto);
        let other = "validacion.md frontmatter YAML ilegible: did not find expected key";
        let mapped_other = map_friction_code(other);
        assert_eq!(mapped_other.code, FrictionCodeDto::YamlFrontmatterInvalid);
        assert_eq!(mapped_other.raw_code, other);
    }

    #[test]
    fn aut333_exact_literals_reject_affixes() {
        assert_eq!(
            map_friction_code("prefix PROCESS_INTERRUPTED").code,
            FrictionCodeDto::Unclassified
        );
        assert_eq!(
            map_friction_code("CAPABILITY_PROVIDER_MISMATCH extra").code,
            FrictionCodeDto::Unclassified
        );
        assert_eq!(
            map_friction_code("execution.md frontmatter YAML ilegible").code,
            FrictionCodeDto::Unclassified
        );
    }

    #[test]
    fn aut333_serde_tokens_and_regression() {
        let interrupted = serde_json::to_value(FrictionCodeDto::ProcessInterrupted).expect("token");
        assert_eq!(interrupted.as_str(), Some("PROCESS_INTERRUPTED"));
        let mismatch =
            serde_json::to_value(FrictionCodeDto::CapabilityProviderMismatch).expect("token");
        assert_eq!(mismatch.as_str(), Some("CAPABILITY_PROVIDER_MISMATCH"));
        assert_eq!(
            map_friction_code("custom_noise").code,
            FrictionCodeDto::Unclassified
        );
        assert_eq!(
            map_friction_code("validacion parse: did not find expected key").code,
            FrictionCodeDto::YamlFrontmatterInvalid
        );
        assert_eq!(
            map_friction_code("ValidacionManifest: missing field `result`").code,
            FrictionCodeDto::YamlFrontmatterInvalid
        );
        assert_eq!(
            map_friction_code("validacion_unreadable").code,
            FrictionCodeDto::YamlFrontmatterInvalid
        );
        assert_eq!(
            map_friction_code("loop_detected").code,
            FrictionCodeDto::ProcessFracturedLoop
        );
        assert_eq!(
            map_friction_code("CONTRABANDO_SUSTRATO").code,
            FrictionCodeDto::ContrabandoSustrato
        );
        assert_eq!(ProcessExecutionTelemetryDto::SCHEMA_VERSION, "1.1.0");
    }


    const AUT384_ROLLUP_SIX: &[(&str, FrictionCodeDto)] = &[
        (
            "Plan v2 con fases abiertas",
            FrictionCodeDto::AptoCoherenceOpenPhases,
        ),
        (
            "APTO v2 con criterios o checks abiertos",
            FrictionCodeDto::AptoCoherenceOpenPhases,
        ),
        (
            "plan: StateIntegrityMismatch: state integrity mismatch: state_sha256",
            FrictionCodeDto::DocCoherence,
        ),
        (
            "plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256",
            FrictionCodeDto::DocCoherence,
        ),
        (
            "objectives: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256",
            FrictionCodeDto::DocCoherence,
        ),
        (
            "execution: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256",
            FrictionCodeDto::DocCoherence,
        ),
        ("global no apto se exige apto", FrictionCodeDto::DocCoherence),
    ];

    #[test]
    fn aut384_six_persistence_v2_literals_are_classified() {
        for (raw, expected) in AUT384_ROLLUP_SIX {
            let e = map_friction_code(raw);
            assert_eq!(e.code, *expected, "raw={raw}");
            assert_ne!(e.code, FrictionCodeDto::Unclassified);
            assert_eq!(e.raw_code, *raw);
        }
    }

    #[test]
    fn aut386_apto_coherence_v2_narrative_integrity_friction_id_maps_doc_coherence() {
        let raw = "apto_coherence_v2_narrative_integrity";
        let e = map_friction_code(raw);
        assert_eq!(e.code, FrictionCodeDto::DocCoherence);
        assert_eq!(e.raw_code, raw);
    }

    #[test]
    fn aut384_seal_ssot_semicolon_form_maps_doc_coherence() {
        let raw = "global no apto; se exige apto";
        let e = map_friction_code(raw);
        assert_eq!(e.code, FrictionCodeDto::DocCoherence);
        assert_eq!(e.raw_code, raw);
    }

    #[test]
    fn aut384_trimmed_padding_still_classifies() {
        let cases: &[(&str, FrictionCodeDto)] = &[
            ("  Plan v2 con fases abiertas  ", FrictionCodeDto::AptoCoherenceOpenPhases),
            (
                "  APTO v2 con criterios o checks abiertos  ",
                FrictionCodeDto::AptoCoherenceOpenPhases,
            ),
            ("  global no apto se exige apto  ", FrictionCodeDto::DocCoherence),
        ];
        for (input, expected_code) in cases {
            let e = map_friction_code(input);
            assert_eq!(e.code, *expected_code);
            assert_eq!(e.raw_code, *input);
        }
    }

    #[test]
    fn aut384_exact_literals_reject_affixes() {
        for (raw, _) in AUT384_ROLLUP_SIX {
            assert_eq!(
                map_friction_code(&format!("prefix {raw}")).code,
                FrictionCodeDto::Unclassified,
            );
            assert_eq!(
                map_friction_code(&format!("{raw} extra")).code,
                FrictionCodeDto::Unclassified,
            );
        }
        let semicolon = "global no apto; se exige apto";
        assert_eq!(
            map_friction_code(&format!("{semicolon} tail")).code,
            FrictionCodeDto::Unclassified,
        );
        assert_eq!(
            map_friction_code(&format!("x {semicolon}")).code,
            FrictionCodeDto::Unclassified,
        );
    }

    #[test]
    fn aut384_schema_version_and_dto_abi_unchanged() {
        assert_eq!(ProcessExecutionTelemetryDto::SCHEMA_VERSION, "1.1.0");
        let apto = serde_json::to_value(FrictionCodeDto::AptoCoherenceOpenPhases).expect("serde");
        assert_eq!(apto.as_str(), Some("APTO_COHERENCE_OPEN_PHASES"));
        let doc = serde_json::to_value(FrictionCodeDto::DocCoherence).expect("serde");
        assert_eq!(doc.as_str(), Some("DOC_COHERENCE"));
        let extra = serde_json::from_str::<FrictionCodeEntryDto>(
            r#"{"code":"QA_ATTESTATION_REQUIRED","raw_code":"x","hack":true}"#,
        );
        assert!(extra.is_err());
    }

    const AUT365_P1: &str = "Veredicto: **blocked**.";
    const AUT365_P2: &str = "Veredicto: **blocked** (requiere rebuild release de `execute-process` y `sddia-qa` fuera de la aduana MCP para cerrar `stale_count: 0`).";
    const AUT365_P3: &str = "- **Bloqueos (`NO_APTO`, BF-1…BF-7):** (1) las 3 acciones omiten el modo determinista y el contrato de lectura única; (2) el plan no refleja el estado real del workspace; (3) Argos exige parche quirúrgico sin handlers nuevos ni rutas absolutas de host en tests --lib; continúa con viñetas y decoración markdown que hoy fragmentan friction_pareto en UNCLASSIFIED…";
    const AUT365_P4: &str = "gate-entity-no-anemia failed";
    const AUT365_P5: &str = "SNAPSHOT_DIRTY_SKIPPED";
    const AUT365_P6: &str = " - `BF-3R` (`AC-4`) y `BF-4R` (`AC-5`): `cerbero_di_rbac.rs` duplica la comprobación de RBAC y omite el código estructurado en fases blocked de Verificación Argos; el rollup del 2026-12-31 registra esta prosa como UNCLASSIFIED hasta AUT-365…";

    #[test]
    fn aut365_pareto_prose_maps_to_canonical_codes() {
        assert_eq!(
            map_friction_code(AUT365_P1).code,
            FrictionCodeDto::AgentVerdictBlocked
        );
        assert_eq!(
            map_friction_code(AUT365_P2).code,
            FrictionCodeDto::KaTor01Drift
        );
        assert_eq!(
            map_friction_code(AUT365_P3).code,
            FrictionCodeDto::AgentVerdictBlocked
        );
        assert_eq!(
            map_friction_code(AUT365_P4).code,
            FrictionCodeDto::EntityAnemiaViolation
        );
        assert_eq!(
            map_friction_code(AUT365_P5).code,
            FrictionCodeDto::DirtyWorktreeUnclosed
        );
        assert_eq!(
            map_friction_code(AUT365_P6).code,
            FrictionCodeDto::AgentVerdictBlocked
        );
    }

    #[test]
    fn aut365_stale_rebuild_precedes_verdict() {
        assert_eq!(
            map_friction_code(AUT365_P2).code,
            FrictionCodeDto::KaTor01Drift
        );
        assert_ne!(
            map_friction_code(AUT365_P2).code,
            FrictionCodeDto::AgentVerdictBlocked
        );
    }

    #[test]
    fn aut365_exact_literals_reject_affixes() {
        assert_eq!(
            map_friction_code("x SNAPSHOT_DIRTY_SKIPPED").code,
            FrictionCodeDto::Unclassified
        );
        assert_eq!(
            map_friction_code("gate-entity-no-anemia failed x").code,
            FrictionCodeDto::Unclassified
        );
        assert_eq!(
            map_friction_code("prefix CONTRABANDO_SUSTRATO").code,
            FrictionCodeDto::Unclassified
        );
        assert_eq!(
            map_friction_code("ESPERA_SINCRONA_O_SONDEO tail").code,
            FrictionCodeDto::Unclassified
        );
        assert_eq!(
            map_friction_code("PEGAMENTO_COGNITIVO extra").code,
            FrictionCodeDto::Unclassified
        );
        assert_eq!(
            map_friction_code("execution.md frontmatter YAML ilegible").code,
            FrictionCodeDto::Unclassified
        );
    }

    #[test]
    fn aut365_normalize_prose_strips_markdown_and_bullets() {
        let raw = "- **Veredicto:** `blocked` con __énfasis__";
        let once = normalize_friction_prose(raw);
        assert!(!once.contains("**"));
        assert!(!once.contains('`'));
        assert!(!once.starts_with("- "));
        assert_eq!(normalize_friction_prose(&once), once);
    }

    #[test]
    fn aut365_normalize_prose_drops_da2_paths() {
        let host = ['/', 'h', 'o', 'm', 'e', '/', 'u', '/', 's', 'e', 'c', 'r', 'e', 't']
            .iter()
            .collect::<String>();
        let raw = format!(
            "bloqueo en {host} y .SddIA/workspaces/bug-fix/exec-id/agent_stream.ndjson 2026-12-31T08:00:00Z",
            host = host
        );
        let n = normalize_friction_prose(&raw);
        assert!(!n.contains(&host));
        assert!(!n.contains(".SddIA/workspaces/"));
        assert!(!n.contains("2026-12-31"));
    }

    #[test]
    fn aut365_normalize_prose_caps_on_char_boundary() {
        let n = normalize_friction_prose(AUT365_P3);
        assert!(n.chars().count() <= 200);
        assert!(!n.contains("**"));
        std::panic::catch_unwind(|| n.chars().last()).expect("char boundary ok");
    }

    #[test]
    fn aut365_agent_verdict_blocked_serde_token_abi_110() {
        let wire = serde_json::to_value(FrictionCodeDto::AgentVerdictBlocked).expect("serde");
        assert_eq!(wire.as_str(), Some("AGENT_VERDICT_BLOCKED"));
        assert_eq!(ProcessExecutionTelemetryDto::SCHEMA_VERSION, "1.1.0");
        let extra = serde_json::from_str::<FrictionCodeEntryDto>(
            r#"{"code":"QA_ATTESTATION_REQUIRED","raw_code":"x","hack":true}"#,
        );
        assert!(extra.is_err());
    }
}
