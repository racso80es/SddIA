//! Bloque memory_usage del sobre de cierre de sesión (AUT-308 / PBI-MEM2-05).
//! DOMAIN_BLIND: sin tipos del dominio software-engineering.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Contrato esperado del puerto de memoria (literales DOMAIN_BLIND).
pub const EXPECTED_MEMORY_CONTRACT: &str = "sddia.cognitive.memory";
pub const EXPECTED_MEMORY_CONTRACT_VERSION: &str = "1.1.0";
pub const EXPECTED_MEMORY_CONTRACT_RANGE: &str = "^1.0.0";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContractVersionHealthDto {
    pub expected_contract: String,
    pub expected_version: String,
    pub required_range: String,
    pub handshake_ok_count: u64,
    pub handshake_fail_count: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_observed_version: Option<String>,
    pub healthy: bool,
}

impl ContractVersionHealthDto {
    pub fn empty_healthy() -> Self {
        Self {
            expected_contract: EXPECTED_MEMORY_CONTRACT.into(),
            expected_version: EXPECTED_MEMORY_CONTRACT_VERSION.into(),
            required_range: EXPECTED_MEMORY_CONTRACT_RANGE.into(),
            handshake_ok_count: 0,
            handshake_fail_count: 0,
            last_observed_version: None,
            healthy: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionMemoryUsageDto {
    #[serde(default)]
    pub injection_rate: f64,
    pub useful_hit_rate: f64,
    pub memory_tokens_injected: u64,
    pub memory_query_duration_ms: u64,
    pub query_attempts: u64,
    pub inject_count: u64,
    pub clean_abstention_count: u64,
    pub error_abstention_count: u64,
    pub contract_version_health: ContractVersionHealthDto,
}

impl SessionMemoryUsageDto {
    /// Bloque determinista con ceros (sesión sin muestras elegibles).
    pub fn zeros() -> Self {
        Self {
            injection_rate: 0.0,
            useful_hit_rate: 0.0,
            memory_tokens_injected: 0,
            memory_query_duration_ms: 0,
            query_attempts: 0,
            inject_count: 0,
            clean_abstention_count: 0,
            error_abstention_count: 0,
            contract_version_health: ContractVersionHealthDto::empty_healthy(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InjectedAtomAnchorDto {
    pub source_uri: String,
    pub source_fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_hint: Option<String>,
}

fn path_token_is_absolute_host(raw: &str) -> bool {
    let t = raw.trim();
    if t.starts_with('/') || t.starts_with("~/") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

fn path_hint_from_source_uri(uri: &str) -> Option<String> {
    let t = uri.trim().trim_start_matches("./");
    if path_token_is_absolute_host(t) {
        return None;
    }
    if t.starts_with("docs/") || t.starts_with("SddIA/") || t.starts_with(".SddIA/") {
        Some(t.to_string())
    } else {
        None
    }
}

impl InjectedAtomAnchorDto {
    pub fn from_bounded_provenance(source_uri: &str, source_fingerprint: &str) -> Option<Self> {
        let uri = source_uri.trim();
        let fp = source_fingerprint.trim();
        if uri.is_empty() || fp.is_empty() || path_token_is_absolute_host(uri) {
            return None;
        }
        Some(Self {
            source_uri: uri.to_string(),
            source_fingerprint: fp.to_string(),
            path_hint: path_hint_from_source_uri(uri),
        })
    }
}

/// Muestra lateral emitida por el productor AUT-307 (no ledger de ejecuciones).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemoryQuerySampleDto {
    pub observed_at_utc: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// `inject` | `abstain`
    pub outcome: String,
    #[serde(default)]
    pub memory_query_error: bool,
    #[serde(default)]
    pub fragments_injected: u32,
    #[serde(default)]
    pub memory_tokens_injected: u64,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handshake_compatible: Option<bool>,
    #[serde(default)]
    pub injected_anchors: Vec<InjectedAtomAnchorDto>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionEvidenceIndex {
    pub tokens: BTreeSet<String>,
}

impl SessionEvidenceIndex {
    pub fn empty() -> Self {
        Self::default()
    }
}

fn path_like_token(s: &str) -> bool {
    s.starts_with("docs/") || s.starts_with("SddIA/") || s.starts_with(".SddIA/")
}

fn paths_cross(token_a: &str, token_b: &str) -> bool {
    let a = token_a.trim().trim_start_matches("./");
    let b = token_b.trim().trim_start_matches("./");
    if a == b {
        return true;
    }
    if !path_like_token(a) || !path_like_token(b) {
        return false;
    }
    a.starts_with(&format!("{b}/"))
        || b.starts_with(&format!("{a}/"))
}

/// Cruce determinista 0-LLM (AUT-319).
pub fn anchor_crosses(anchor: &InjectedAtomAnchorDto, evidence: &SessionEvidenceIndex) -> bool {
    if path_token_is_absolute_host(&anchor.source_uri)
        || path_token_is_absolute_host(&anchor.source_fingerprint)
    {
        return false;
    }
    let fp = anchor.source_fingerprint.trim();
    if !fp.is_empty() {
        if evidence.tokens.contains(fp) {
            return true;
        }
        if fp.len() >= 8 {
            for t in &evidence.tokens {
                if t.contains(fp) {
                    return true;
                }
            }
        }
    }
    let path_candidates: Vec<&str> = anchor
        .path_hint
        .as_deref()
        .into_iter()
        .chain(std::iter::once(anchor.source_uri.as_str()))
        .collect();
    for cand in path_candidates {
        if let Some(norm) = path_hint_from_source_uri(cand) {
            for t in &evidence.tokens {
                if paths_cross(&norm, t) {
                    return true;
                }
            }
        }
    }
    false
}

fn sample_is_useful_inject(sample: &MemoryQuerySampleDto, evidence: &SessionEvidenceIndex) -> bool {
    if sample.outcome != "inject" {
        return false;
    }
    sample
        .injected_anchors
        .iter()
        .any(|a| anchor_crosses(a, evidence))
}

/// Proxy de tokens alineado a la familia `token_cost` del contrato (ceil(len/4), vacío→1).
pub fn proxy_token_cost_bytes(len_bytes: usize) -> u64 {
    if len_bytes == 0 {
        1
    } else {
        ((len_bytes as f64) / 4.0).ceil() as u64
    }
}

pub fn aggregate_memory_samples_with_evidence(
    samples: &[MemoryQuerySampleDto],
    evidence: &SessionEvidenceIndex,
) -> SessionMemoryUsageDto {
    if samples.is_empty() {
        return SessionMemoryUsageDto::zeros();
    }

    let query_attempts = samples.len() as u64;
    let mut inject_count = 0u64;
    let mut useful_inject_count = 0u64;
    let mut clean_abstention_count = 0u64;
    let mut error_abstention_count = 0u64;
    let mut memory_tokens_injected = 0u64;
    let mut memory_query_duration_ms = 0u64;
    let mut handshake_ok_count = 0u64;
    let mut handshake_fail_count = 0u64;
    let mut last_observed_version: Option<String> = None;
    let mut last_compatible: Option<bool> = None;

    for s in samples {
        memory_query_duration_ms = memory_query_duration_ms.saturating_add(s.duration_ms);
        match s.outcome.as_str() {
            "inject" => {
                inject_count = inject_count.saturating_add(1);
                memory_tokens_injected =
                    memory_tokens_injected.saturating_add(s.memory_tokens_injected);
                if sample_is_useful_inject(s, evidence) {
                    useful_inject_count = useful_inject_count.saturating_add(1);
                }
            }
            "abstain" => {
                if s.memory_query_error {
                    error_abstention_count = error_abstention_count.saturating_add(1);
                } else {
                    clean_abstention_count = clean_abstention_count.saturating_add(1);
                }
            }
            _ => {}
        }
        if let Some(compat) = s.handshake_compatible {
            if compat {
                handshake_ok_count = handshake_ok_count.saturating_add(1);
            } else {
                handshake_fail_count = handshake_fail_count.saturating_add(1);
            }
            if let Some(ref v) = s.contract_version {
                last_observed_version = Some(v.clone());
            }
            last_compatible = Some(compat);
        }
    }

    let injection_rate = if query_attempts > 0 {
        (inject_count as f64) / (query_attempts as f64)
    } else {
        0.0
    };

    let useful_hit_rate = if query_attempts > 0 {
        (useful_inject_count as f64) / (query_attempts as f64)
    } else {
        0.0
    };

    let healthy = handshake_fail_count == 0
        && (handshake_ok_count == 0 || last_compatible == Some(true));

    SessionMemoryUsageDto {
        injection_rate,
        useful_hit_rate,
        memory_tokens_injected,
        memory_query_duration_ms,
        query_attempts,
        inject_count,
        clean_abstention_count,
        error_abstention_count,
        contract_version_health: ContractVersionHealthDto {
            expected_contract: EXPECTED_MEMORY_CONTRACT.into(),
            expected_version: EXPECTED_MEMORY_CONTRACT_VERSION.into(),
            required_range: EXPECTED_MEMORY_CONTRACT_RANGE.into(),
            handshake_ok_count,
            handshake_fail_count,
            last_observed_version,
            healthy,
        },
    }
}

pub fn aggregate_memory_samples(samples: &[MemoryQuerySampleDto]) -> SessionMemoryUsageDto {
    aggregate_memory_samples_with_evidence(samples, &SessionEvidenceIndex::empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(outcome: &str, err: bool, tokens: u64, dur: u64) -> MemoryQuerySampleDto {
        MemoryQuerySampleDto {
            observed_at_utc: "2026-12-20T10:00:00Z".into(),
            execution_id: None,
            process_name: Some("feature".into()),
            phase_name: Some("design".into()),
            agent: Some("dedalo".into()),
            outcome: outcome.into(),
            memory_query_error: err,
            fragments_injected: if outcome == "inject" { 1 } else { 0 },
            memory_tokens_injected: tokens,
            duration_ms: dur,
            contract_id: None,
            contract_version: None,
            handshake_compatible: None,
            injected_anchors: vec![],
        }
    }

    fn anchor_path(path: &str) -> InjectedAtomAnchorDto {
        InjectedAtomAnchorDto {
            source_uri: path.into(),
            source_fingerprint: format!("fp-{path}"),
            path_hint: path_hint_from_source_uri(path),
        }
    }

    #[test]
    fn aggregate_hit_rate_and_zeros() {
        let empty = aggregate_memory_samples(&[]);
        assert_eq!(empty.query_attempts, 0);
        assert_eq!(empty.useful_hit_rate, 0.0);
        assert_eq!(empty.injection_rate, 0.0);
        assert!(empty.contract_version_health.healthy);

        let samples = vec![
            sample("inject", false, 40, 10),
            sample("abstain", false, 0, 5),
            sample("abstain", true, 0, 3),
        ];
        let agg = aggregate_memory_samples(&samples);
        assert_eq!(agg.query_attempts, 3);
        assert_eq!(agg.inject_count, 1);
        assert_eq!(agg.clean_abstention_count, 1);
        assert_eq!(agg.error_abstention_count, 1);
        assert_eq!(agg.memory_tokens_injected, 40);
        assert_eq!(agg.memory_query_duration_ms, 18);
        assert!((agg.injection_rate - (1.0 / 3.0)).abs() < 1e-12);
        assert_eq!(agg.useful_hit_rate, 0.0);
        assert!(agg.contract_version_health.healthy);
    }

    #[test]
    fn ac3_useful_noise_abstain_rates() {
        let path_useful = "docs/features/aut-319-useful-hit-rate/spec.md";
        let mut useful = sample("inject", false, 10, 1);
        useful.injected_anchors = vec![anchor_path(path_useful)];
        let mut noise = sample("inject", false, 10, 1);
        noise.injected_anchors = vec![anchor_path("docs/features/other/spec.md")];
        let abstain = sample("abstain", false, 0, 1);

        let mut evidence = SessionEvidenceIndex::empty();
        evidence.tokens.insert(path_useful.into());

        let agg =
            aggregate_memory_samples_with_evidence(&[useful, noise, abstain], &evidence);
        assert_eq!(agg.query_attempts, 3);
        assert!((agg.injection_rate - (2.0 / 3.0)).abs() < 1e-12);
        assert!((agg.useful_hit_rate - (1.0 / 3.0)).abs() < 1e-12);
        assert_eq!(agg.clean_abstention_count, 1);
    }

    #[test]
    fn ac4_nine_injects_empty_evidence_fail_closed() {
        let samples: Vec<_> = (0..9)
            .map(|_| {
                let mut s = sample("inject", false, 1, 1);
                s.injected_anchors = vec![anchor_path(
                    "docs/features/aut-319-useful-hit-rate/spec.md",
                )];
                s
            })
            .collect();
        let agg = aggregate_memory_samples(&samples);
        assert!((agg.injection_rate - 1.0).abs() < 1e-12);
        assert_eq!(agg.useful_hit_rate, 0.0);
    }

    #[test]
    fn historical_session_dto_deserializes_without_injection_rate() {
        let json = r#"{"useful_hit_rate":0.5,"memory_tokens_injected":1,"memory_query_duration_ms":2,"query_attempts":3,"inject_count":1,"clean_abstention_count":0,"error_abstention_count":0,"contract_version_health":{"expected_contract":"sddia.cognitive.memory","expected_version":"1.1.0","required_range":"^1.0.0","handshake_ok_count":0,"handshake_fail_count":0,"healthy":true}}"#;
        let dto: SessionMemoryUsageDto = serde_json::from_str(json).unwrap();
        assert_eq!(dto.injection_rate, 0.0);
        assert_eq!(dto.useful_hit_rate, 0.5);
    }

    #[test]
    fn historical_sample_without_injected_anchors_deserializes() {
        let json = r#"{"observed_at_utc":"2026-12-20T10:00:00Z","outcome":"inject","fragments_injected":1,"memory_tokens_injected":4,"duration_ms":1}"#;
        let sample: MemoryQuerySampleDto = serde_json::from_str(json).unwrap();
        assert!(sample.injected_anchors.is_empty());
        let agg = aggregate_memory_samples(&[sample]);
        assert!((agg.injection_rate - 1.0).abs() < 1e-12);
        assert_eq!(agg.useful_hit_rate, 0.0);
    }

    #[test]
    fn useful_hit_rate_wire_is_number_not_null() {
        let dto = SessionMemoryUsageDto::zeros();
        let v = serde_json::to_value(&dto).unwrap();
        assert!(v.get("useful_hit_rate").unwrap().is_number());
        assert!(!v.get("useful_hit_rate").unwrap().is_null());
        let json = serde_json::to_string(&dto).unwrap();
        assert!(!json.contains("\"useful_hit_rate\":null"));
    }

    #[test]
    fn aggregate_handshake_fail_unhealthy() {
        let mut s = sample("inject", false, 4, 1);
        s.contract_id = Some(EXPECTED_MEMORY_CONTRACT.into());
        s.contract_version = Some("0.9.0".into());
        s.handshake_compatible = Some(false);
        let agg = aggregate_memory_samples(&[s]);
        assert!(!agg.contract_version_health.healthy);
        assert_eq!(agg.contract_version_health.handshake_fail_count, 1);
        assert_eq!(
            agg.contract_version_health.last_observed_version.as_deref(),
            Some("0.9.0")
        );
    }

    #[test]
    fn serde_roundtrip_session_memory_usage() {
        let dto = SessionMemoryUsageDto::zeros();
        let json = serde_json::to_string(&dto).unwrap();
        let back: SessionMemoryUsageDto = serde_json::from_str(&json).unwrap();
        assert_eq!(dto, back);
        assert!(!json.contains("software-engineering"));
        assert!(json.contains("injection_rate"));
        assert!(json.contains("useful_hit_rate"));
        assert!(!json.contains("\"useful_hit_rate\":null"));
    }

    #[test]
    fn proxy_token_cost_family() {
        assert_eq!(proxy_token_cost_bytes(0), 1);
        assert_eq!(proxy_token_cost_bytes(4), 1);
        assert_eq!(proxy_token_cost_bytes(5), 2);
    }

    #[test]
    fn mem2_05_ac4_session_memory_usage_lives_in_rollup() {
        let mem = SessionMemoryUsageDto::zeros();
        let mem_wire = serde_json::to_value(&mem).expect("memory serialize");
        let mem_obj = mem_wire.as_object().expect("memory object");
        assert!(mem_obj.contains_key("useful_hit_rate"));
        assert!(mem_obj.contains_key("injection_rate"));
        assert!(mem_obj.contains_key("memory_tokens_injected"));

        use sddia_io::{
            LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto, ProcessExecutionTelemetryDto,
        };
        let exec = ProcessExecutionTelemetryDto {
            event_id: "e-1".into(),
            execution_id: "x-1".into(),
            correlation_id: None,
            tracker_ref: None,
            process_name: "feature".into(),
            started_at_utc: "2026-12-20T10:00:00Z".into(),
            finished_at_utc: "2026-12-20T10:01:00Z".into(),
            duration_ms: 1,
            exit_code: 0,
            status: ProcessExecutionStatusDto::Completed,
            phases: vec![],
            friction_codes: vec![],
            llm_usage: LlmUsageDto {
                source: LlmUsageSourceDto::Unavailable,
                input_tokens: None,
                output_tokens: None,
                total_tokens: None,
                cached_tokens: None,
                cost_usd: None,
                model: None,
                provider: None,
                by_phase: Vec::new(),
            },
        };
        let exec_wire = serde_json::to_value(&exec).expect("exec serialize");
        let exec_obj = exec_wire.as_object().expect("exec object");
        assert!(!exec_obj.contains_key("useful_hit_rate"));
        assert!(!exec_obj.contains_key("memory_usage"));
        assert!(!exec_obj.contains_key("memory_tokens_injected"));
    }

    #[test]
    fn mem2_05_ac4_memory_types_not_in_execution_dto() {
        let mem = SessionMemoryUsageDto::zeros();
        let mem_json = serde_json::to_string(&mem).expect("mem");
        assert!(mem_json.contains("useful_hit_rate"));

        use sddia_io::{
            LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto, ProcessExecutionTelemetryDto,
        };
        let exec = ProcessExecutionTelemetryDto {
            event_id: "e-2".into(),
            execution_id: "x-2".into(),
            correlation_id: None,
            tracker_ref: None,
            process_name: "feature".into(),
            started_at_utc: "2026-12-20T10:00:00Z".into(),
            finished_at_utc: "2026-12-20T10:01:00Z".into(),
            duration_ms: 1,
            exit_code: 0,
            status: ProcessExecutionStatusDto::Completed,
            phases: vec![],
            friction_codes: vec![],
            llm_usage: LlmUsageDto {
                source: LlmUsageSourceDto::Unavailable,
                input_tokens: None,
                output_tokens: None,
                total_tokens: None,
                cached_tokens: None,
                cost_usd: None,
                model: None,
                provider: None,
                by_phase: Vec::new(),
            },
        };
        let exec_json = serde_json::to_string(&exec).expect("exec");
        assert!(!exec_json.contains("useful_hit_rate"));
        assert!(!exec_json.contains("SessionMemoryUsage"));
        assert_ne!(
            std::any::type_name::<SessionMemoryUsageDto>(),
            std::any::type_name::<ProcessExecutionTelemetryDto>()
        );
    }
}